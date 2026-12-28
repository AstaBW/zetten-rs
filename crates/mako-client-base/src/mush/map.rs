//! O mapa da partida no Mush (`MushMap` do Java). O nome só aparece no placar da sala de espera ("Mapa: Geared",
//! "Modo: 4v4"); durante a partida o placar mostra os times, então o que foi lido na espera continua valendo. Em
//! qualquer outro lugar ele é esquecido.

use super::strip;
use super::teams::Teams;

const FORGET_MS: u64 = 5000;

#[derive(Debug, Default)]
pub struct MushMap {
    teams: Teams,
    known: bool,
    name: String,
    size: String,
    last_seen: u64,
}

/// O que vem depois de "Mapa:", sem olhar maiúsculas.
fn after<'a>(line: &'a str, key: &str) -> Option<&'a str> {
    let head = line.get(..key.len())?;
    head.eq_ignore_ascii_case(key)
        .then(|| line[key.len()..].trim())
}

impl MushMap {
    /// Lê o placar; vazio = sem placar. Diz se o mapa de agora é conhecido.
    pub fn update(&mut self, lines: &[String], now: u64) -> bool {
        self.teams.update(lines, now);
        let (mut name, mut size) = (None, String::new());
        for line in lines {
            let plain = strip(line);
            let plain = plain.trim();
            if let Some(found) = after(plain, "mapa:") {
                name = Some(found.to_owned());
            } else if let Some(found) = after(plain, "modo:") {
                size = found.to_owned();
            }
        }
        if let Some(name) = name.filter(|name| !name.is_empty()) {
            self.known = true;
            self.name = name;
            self.size = size;
            self.last_seen = now;
        } else if self.teams.started() {
            self.last_seen = now;
        } else if self.known && now.saturating_sub(self.last_seen) > FORGET_MS {
            self.known = false;
        }
        self.known
    }

    /// O último mapa, como o servidor escreve ("Geared").
    pub fn name(&self) -> &str {
        &self.name
    }

    /// "4v4", "Solo"... ou vazio.
    pub fn size(&self) -> &str {
        &self.size
    }
}
