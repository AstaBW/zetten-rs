//! Gravar configurações sem parar o jogo.
//!
//! Esperar o disco leva de 4 a 12 ms, e um clique num mod grava até três arquivos: dava uma travadinha. Aqui
//! quem grava é outra linha de execução. O mesmo arquivo pedido de novo antes da vez dele é gravado uma vez só.

use std::collections::VecDeque;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::{Condvar, Mutex, MutexGuard, OnceLock, PoisonError};
use std::time::Duration;

/// Quanto o fechamento do jogo espera por um disco parado.
const LAST_WAIT: Duration = Duration::from_secs(5);

#[derive(Default)]
struct Queue {
    waiting: VecDeque<(PathBuf, Vec<u8>)>,
    writing: bool,
    started: bool,
}

#[derive(Default)]
struct Saver {
    queue: Mutex<Queue>,
    changed: Condvar,
}

fn saver() -> &'static Saver {
    static SAVER: OnceLock<Saver> = OnceLock::new();
    SAVER.get_or_init(Saver::default)
}

impl Saver {
    fn lock(&self) -> MutexGuard<'_, Queue> {
        self.queue.lock().unwrap_or_else(PoisonError::into_inner)
    }

    fn run(&self) {
        let mut queue = self.lock();
        loop {
            let Some((path, bytes)) = queue.waiting.pop_front() else {
                queue = self
                    .changed
                    .wait(queue)
                    .unwrap_or_else(PoisonError::into_inner);
                continue;
            };
            queue.writing = true;
            drop(queue);
            if let Err(error) = write_whole(&path, &bytes) {
                log::warn!("cannot save {}: {error}", path.display());
            }
            queue = self.lock();
            queue.writing = false;
            self.changed.notify_all();
        }
    }
}

/// Grava num arquivo ao lado e troca pelo de verdade: quem fecha no meio não fica com metade.
pub fn write_whole(path: &Path, bytes: &[u8]) -> std::io::Result<()> {
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir)?;
    }
    let mut temp = path.as_os_str().to_owned();
    temp.push(".tmp");
    let mut file = std::fs::File::create(&temp)?;
    file.write_all(bytes)?;
    file.sync_all()?;
    drop(file);
    std::fs::rename(temp, path)
}

/// Pede a gravação e volta na hora.
pub fn write_later(path: &Path, bytes: Vec<u8>) {
    let saver = saver();
    let mut queue = saver.lock();
    if !queue.started {
        let thread = std::thread::Builder::new()
            .name("gravar-config".into())
            .spawn(|| self::saver().run());
        if let Err(error) = thread {
            log::warn!("cannot start the settings writer: {error}");
            drop(queue);
            if let Err(error) = write_whole(path, &bytes) {
                log::warn!("cannot save {}: {error}", path.display());
            }
            return;
        }
        queue.started = true;
    }
    match queue.waiting.iter_mut().find(|(known, _)| known == path) {
        Some((_, old)) => *old = bytes,
        None => queue.waiting.push_back((path.to_owned(), bytes)),
    }
    saver.changed.notify_all();
}

/// Espera o que foi pedido chegar ao disco: antes de ler de volta e ao fechar o jogo.
pub fn finish() {
    let saver = saver();
    let queue = saver.lock();
    let busy = |queue: &mut Queue| queue.writing || !queue.waiting.is_empty();
    let (_queue, wait) = saver
        .changed
        .wait_timeout_while(queue, LAST_WAIT, busy)
        .unwrap_or_else(PoisonError::into_inner);
    if wait.timed_out() {
        log::warn!("the disk did not finish saving the settings in time");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn zetten_the_last_text_asked_for_is_the_one_on_disk() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("mods").join("a.json");
        for n in 0..50 {
            write_later(&path, format!("vez {n}").into_bytes());
        }
        finish();
        assert_eq!(std::fs::read_to_string(&path).unwrap(), "vez 49");
        assert_eq!(
            std::fs::read_dir(path.parent().unwrap()).unwrap().count(),
            1
        );
    }
}
