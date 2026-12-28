//! Leva os pacotes da conexão até o gravador. A conexão nasce numa thread e o gravador liga e desliga quando o jogador
//! quer, então os dois se encontram aqui.

use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, LazyLock, Mutex, MutexGuard, PoisonError};
use std::time::Duration;

use mako_protocol::PacketTap;

use super::packets;
use super::recorder::{Job, Recorder};

#[derive(Debug, Default)]
struct State {
    recorder: Option<Recorder>,
    /// A conexão que está sendo gravada.
    live: Option<u64>,
}

#[derive(Debug, Default)]
pub struct Feed {
    on: AtomicBool,
    next: AtomicU64,
    mended: AtomicBool,
    state: Mutex<State>,
}

static FEED: LazyLock<Feed> = LazyLock::new(Feed::default);

pub fn feed() -> &'static Feed {
    &FEED
}

impl Feed {
    fn state(&self) -> MutexGuard<'_, State> {
        self.state.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// O ouvido de uma conexão nova, e o número dela.
    pub fn tap(&'static self, server: String, player: String) -> (u64, PacketTap) {
        let id = self.next.fetch_add(1, Ordering::Relaxed) + 1;
        let listen = move |raw: &[u8]| self.received(id, raw, &server, &player);
        (id, PacketTap(Arc::new(listen)))
    }

    /// Thread da rede: só copia e vai embora.
    fn received(&self, id: u64, raw: &[u8], server: &str, player: &str) {
        if !self.on.load(Ordering::Relaxed) {
            return;
        }
        let mut state = self.state();
        let State { recorder, live } = &mut *state;
        let Some(recorder) = recorder else {
            return;
        };
        if *live != Some(id) {
            // Conexão nova começa pela entrada no mundo. Outra coisa: o gravador foi ligado com você já dentro, e o
            // próximo tick conta o que falta.
            if packets::id(raw) != Some(packets::JOIN) {
                return;
            }
            recorder.send(Job::Connected {
                server: server.to_owned(),
                player: player.to_owned(),
            });
            *live = Some(id);
        }
        recorder.packet(raw);
    }

    /// Liga ou desliga o gravador.
    pub fn record(&self, on: bool, dir: Option<PathBuf>, max: usize) {
        if on == self.on.load(Ordering::Relaxed) {
            return;
        }
        if !on {
            self.stop(Duration::ZERO);
            return;
        }
        let Some(dir) = dir else {
            return;
        };
        let mend = !self.mended.swap(true, Ordering::Relaxed);
        match Recorder::start(dir, max, mend) {
            Ok(recorder) => {
                *self.state() = State {
                    recorder: Some(recorder),
                    live: None,
                };
                self.on.store(true, Ordering::Relaxed);
            }
            Err(error) => log::warn!("Replay: o gravador não ligou: {error}"),
        }
    }

    /// Fecha o que estava gravando e espera o disco, no máximo este tempo.
    pub fn stop(&self, wait: Duration) {
        self.on.store(false, Ordering::Relaxed);
        let State { recorder, .. } = std::mem::take(&mut *self.state());
        if let Some(recorder) = recorder {
            recorder.close(wait);
        }
    }

    pub fn recording(&self) -> bool {
        self.on.load(Ordering::Relaxed)
    }

    /// A conexão que está sendo gravada.
    pub fn live(&self) -> Option<u64> {
        self.state().live.filter(|_| self.recording())
    }

    /// Ligado com você já dentro de um servidor: o que o gravador perdeu.
    pub fn catch_up(&self, id: u64, server: String, player: String, known: Vec<Vec<u8>>) {
        let mut state = self.state();
        let State { recorder, live } = &mut *state;
        let Some(recorder) = recorder else {
            return;
        };
        if *live == Some(id) {
            return;
        }
        recorder.send(Job::Connected { server, player });
        for raw in known {
            recorder.send(Job::Seed(raw));
        }
        *live = Some(id);
    }

    pub fn disconnected(&self) {
        let mut state = self.state();
        if state.live.take().is_some()
            && let Some(recorder) = &state.recorder
        {
            recorder.send(Job::Disconnected);
        }
    }

    pub fn send(&self, jobs: impl IntoIterator<Item = Job>) {
        let state = self.state();
        if let Some(recorder) = state.recorder.as_ref().filter(|_| state.live.is_some()) {
            for job in jobs {
                recorder.send(job);
            }
        }
    }

    /// Um pacote que o servidor só manda aos outros (os seus sons, o bloco que você quebrou).
    pub fn own_packet(&self, raw: &[u8]) {
        let state = self.state();
        if let Some(recorder) = state.recorder.as_ref().filter(|_| state.live.is_some()) {
            recorder.packet(raw);
        }
    }

    pub fn set_max(&self, max: usize) {
        if let Some(recorder) = &self.state().recorder {
            recorder.set_max(max);
        }
    }

    pub fn take_saved(&self) -> Option<String> {
        self.state().recorder.as_ref()?.take_saved()
    }
}
