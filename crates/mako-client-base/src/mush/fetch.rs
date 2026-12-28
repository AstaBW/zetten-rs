//! Busca os números do Mush em segundo plano, um nick por vez (`MushStats` do Java). A API aceita 60 consultas por
//! minuto: aqui vai no máximo uma a cada 1,2 s, e se ela reclamar a fila para por 30 s.

use std::collections::{HashMap, HashSet, VecDeque};
use std::io::Read;
use std::sync::{Arc, Condvar, Mutex, MutexGuard, PoisonError};
use std::time::{Duration, Instant};

use super::player::Lookup;

const API: &str = "https://mush.com.br/api/player/";
const GAP: Duration = Duration::from_millis(1200);
const BACKOFF: Duration = Duration::from_secs(30);
const KEEP: Duration = Duration::from_secs(15 * 60);
const KEEP_ERROR: Duration = Duration::from_secs(2 * 60);
const MAX_KNOWN: usize = 2000;
const MAX_BODY: u64 = 1_000_000;

#[derive(Debug, Default)]
struct Queue {
    waiting: VecDeque<String>,
    known: HashMap<String, (Lookup, Instant)>,
    working: bool,
}

#[derive(Debug, Default)]
struct Shared {
    queue: Mutex<Queue>,
    news: Condvar,
}

#[derive(Debug, Default, Clone)]
pub struct Fetcher {
    shared: Arc<Shared>,
    /// Nas fotos e nos testes ninguém vai à internet.
    pub offline: bool,
}

pub fn valid_name(name: &str) -> bool {
    (1..=16).contains(&name.len()) && name.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_')
}

impl Shared {
    fn lock(&self) -> MutexGuard<'_, Queue> {
        self.queue.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

impl Fetcher {
    /// O que já se sabe do jogador.
    pub fn get(&self, name: &str) -> Lookup {
        let queue = self.shared.lock();
        let known = queue.known.get(&name.to_lowercase());
        known.map_or(Lookup::Loading, |(lookup, _)| lookup.clone())
    }

    /// Quem está na partida agora: quem chegou entra na fila, quem saiu sai dela.
    pub fn track<'a>(&self, names: impl Iterator<Item = &'a str>) {
        let names: Vec<String> = names
            .filter(|name| valid_name(name))
            .map(str::to_lowercase)
            .collect();
        let wanted: HashSet<&String> = names.iter().collect();
        let now = Instant::now();
        let mut queue = self.shared.lock();
        queue.waiting.retain(|name| wanted.contains(name));
        for name in &names {
            let fresh = queue.known.get(name).is_some_and(|(_, until)| *until > now);
            if !fresh && !queue.waiting.contains(name) {
                queue.waiting.push_back(name.clone());
            }
        }
        if queue.waiting.is_empty() || self.offline {
            return;
        }
        if queue.working {
            self.shared.news.notify_all();
            return;
        }
        let shared = self.shared.clone();
        let worker = std::thread::Builder::new()
            .name("zetten-mush-stats".into())
            .spawn(move || work(&shared));
        queue.working = worker.is_ok();
    }
}

fn work(shared: &Shared) {
    let client = reqwest::blocking::Client::builder()
        .https_only(true)
        .user_agent("ZETTEN-Client")
        .connect_timeout(Duration::from_secs(5))
        .timeout(Duration::from_secs(8))
        .build();
    let Ok(client) = client else {
        shared.lock().working = false;
        return;
    };
    loop {
        let mut queue = shared.lock();
        if queue.waiting.is_empty() {
            let idle = Duration::from_secs(60);
            (queue, _) = shared
                .news
                .wait_timeout(queue, idle)
                .unwrap_or_else(PoisonError::into_inner);
        }
        // Continua na fila até ter resposta, para ninguém pedir de novo.
        let Some(name) = queue.waiting.front().cloned() else {
            // Ninguém mais pediu.
            queue.working = false;
            return;
        };
        drop(queue);
        let answer = fetch(&client, &name);
        let mut queue = shared.lock();
        let Some(lookup) = answer else {
            drop(queue);
            std::thread::sleep(BACKOFF);
            continue;
        };
        let now = Instant::now();
        let keep = if lookup == Lookup::Error {
            KEEP_ERROR
        } else {
            KEEP
        };
        queue.waiting.retain(|waiting| *waiting != name);
        queue.known.insert(name, (lookup, now + keep));
        if queue.known.len() > MAX_KNOWN {
            queue.known.retain(|_, (_, until)| *until > now);
        }
        drop(queue);
        std::thread::sleep(GAP);
    }
}

/// Nada quando o servidor pediu uma pausa.
fn fetch(client: &reqwest::blocking::Client, name: &str) -> Option<Lookup> {
    let request = client
        .get(format!("{API}{name}"))
        .header("Accept", "application/json");
    let answer = match request.send() {
        Ok(answer) => answer,
        Err(error) => {
            log::info!("números do Mush: {}", error.without_url());
            return Some(Lookup::Error);
        }
    };
    if answer.status().as_u16() == 429 {
        return None;
    }
    let mut body = String::new();
    match answer.take(MAX_BODY).read_to_string(&mut body) {
        Ok(_) => Some(Lookup::parse(&body)),
        Err(_) => Some(Lookup::Error),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn zetten_only_who_is_in_the_match_waits_for_an_answer() {
        let fetcher = Fetcher {
            offline: true,
            ..Fetcher::default()
        };
        fetcher.track(["Alfa", "Beta", "nome inválido", "Alfa"].into_iter());
        fetcher.track(["Beta", "Gama"].into_iter());
        assert_eq!(fetcher.shared.lock().waiting, ["beta", "gama"]);
        assert_eq!(fetcher.get("Beta"), Lookup::Loading);
    }
}
