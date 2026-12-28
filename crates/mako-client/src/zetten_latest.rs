//! Um trabalho demorado feito fora do jogo, em que só o último pedido interessa.

use std::sync::mpsc::{Receiver, TryRecvError, channel};

#[derive(Debug)]
pub struct Latest<J, T> {
    wanted: Option<J>,
    running: Option<(J, Receiver<T>)>,
}

impl<J, T> Default for Latest<J, T> {
    fn default() -> Self {
        Self {
            wanted: None,
            running: None,
        }
    }
}

impl<J: Clone + Send + 'static, T: Send + 'static> Latest<J, T> {
    pub fn ask(&mut self, job: J) {
        self.wanted = Some(job);
    }

    /// O que está sendo feito ficou velho: faz de novo.
    pub fn again(&mut self) {
        if self.wanted.is_none() {
            self.wanted = self.running.as_ref().map(|(job, _)| job.clone());
        }
    }

    pub fn is_busy(&self) -> bool {
        self.wanted.is_some() || self.running.is_some()
    }

    /// O resultado do último pedido, uma vez; `work` faz o próximo quando há um esperando.
    pub fn poll(&mut self, work: impl FnOnce(J) -> T + Send + 'static) -> Option<T> {
        let mut done = None;
        if let Some((_, result)) = &self.running {
            match result.try_recv() {
                Ok(result) => done = Some(result),
                Err(TryRecvError::Empty) => return None,
                Err(TryRecvError::Disconnected) => {}
            }
            self.running = None;
        }
        let Some(job) = self.wanted.take() else {
            return done;
        };
        let (send, result) = channel();
        let copy = job.clone();
        let started = std::thread::Builder::new()
            .name("zetten-troca".into())
            .spawn(move || {
                let _ = send.send(work(copy));
            });
        match started {
            Ok(_) => self.running = Some((job, result)),
            Err(error) => log::warn!("a troca de pacotes não começou: {error}"),
        }
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn wait(latest: &mut Latest<u32, u32>) -> u32 {
        loop {
            if let Some(result) = latest.poll(|job| job * 10) {
                return result;
            }
            std::thread::yield_now();
        }
    }

    #[test]
    fn zetten_only_the_last_choice_arrives() {
        let mut latest = Latest::default();
        latest.ask(1);
        assert!(latest.poll(|job| job * 10).is_none());
        latest.ask(2);
        latest.ask(3);
        assert_eq!(wait(&mut latest), 30);
        assert!(!latest.is_busy());
        assert!(latest.poll(|job| job * 10).is_none());
    }

    #[test]
    fn zetten_a_stale_job_runs_again() {
        let mut latest = Latest::default();
        latest.again();
        assert!(!latest.is_busy());
        latest.ask(1);
        assert!(latest.poll(|job| job).is_none());
        latest.again();
        assert_eq!(wait(&mut latest), 10);
    }
}
