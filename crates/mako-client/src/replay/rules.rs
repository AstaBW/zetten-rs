//! O que vale guardar e quais momentos marcar (`ReplayModule` do Java).

use mako_client_base::mush::line::MatchLine;
use mako_client_base::mush::tracker::{Ended, MatchTracker};

use super::file::Record;
use super::info::Kind;
use super::recorder::Job;

/// Uma partida de verdade dura mais que isto (a espera do mapa novo pode trocar de mundo nos primeiros segundos).
const MATCH_TICKS: u32 = 20 * 20;
/// Servidor que não avisa a partida no chat: vale se teve briga.
const FIGHT_HITS: u32 = 3;
const FIGHT_TICKS: u32 = 45 * 20;
const ANY_TICKS: u32 = 10 * 20;

/// O que se sabe do mundo de agora.
#[derive(Debug, Default)]
pub struct Rules {
    ticks: u32,
    match_ticks: u32,
    pub hits: u32,
    kept: bool,
    started: bool,
    described: [String; 3],
}

pub fn mark(kind: Kind, text: &str) -> Job {
    Job::Write(Record::Mark(kind, text.to_owned()))
}

impl Rules {
    /// Uma vez por tick dentro do mundo.
    pub fn tick(&mut self, everything: bool, game: &MatchTracker) -> Vec<Job> {
        let mut jobs = Vec::new();
        self.ticks += 1;
        if game.playing() {
            if !self.started {
                self.started = true;
                jobs.push(mark(Kind::Start, ""));
            }
            self.match_ticks += 1;
            let (map, size) = game.map();
            let now = [game.mode().label, map, size];
            if self.ticks.is_multiple_of(20) && self.described != now {
                self.described = now.map(str::to_owned);
                let [mode, map, size] = self.described.clone();
                jobs.push(Job::Describe { mode, map, size });
            }
        }
        if !self.kept && self.worth(everything) {
            self.kept = true;
            jobs.push(Job::Keep);
        }
        jobs
    }

    /// Esta gravação já merece ficar?
    fn worth(&self, everything: bool) -> bool {
        if everything {
            return self.ticks >= ANY_TICKS;
        }
        self.match_ticks >= MATCH_TICKS || self.hits >= FIGHT_HITS && self.ticks >= FIGHT_TICKS
    }

    pub fn ended(&mut self, game: Ended) -> [Job; 2] {
        self.started = false;
        [Job::Won(game.won), mark(Kind::End, "")]
    }
}

/// Uma linha do chat: abates, camas e mortes viram marcas na barra de tempo.
pub fn line(line: &MatchLine, me: &str) -> Option<Job> {
    let is_me = |name: &str| name.eq_ignore_ascii_case(me);
    match line {
        MatchLine::Death { who, by, last } => {
            if by.as_deref().is_some_and(is_me) {
                Some(mark(if *last { Kind::Final } else { Kind::Kill }, who))
            } else {
                is_me(who).then(|| mark(Kind::Death, by.as_deref().unwrap_or_default()))
            }
        }
        MatchLine::Bed { team, by } if is_me(by) => Some(mark(Kind::Bed, team)),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn zetten_replay_knows_what_is_worth() {
        let worth = |everything, ticks, match_ticks, hits| {
            let rules = Rules {
                ticks,
                match_ticks,
                hits,
                ..Rules::default()
            };
            rules.worth(everything)
        };
        assert!(worth(true, 200, 0, 0) && !worth(true, 199, 0, 9));
        assert!(worth(false, 400, 400, 0) && !worth(false, 9000, 399, 0));
        assert!(worth(false, 900, 0, 3) && !worth(false, 899, 0, 3) && !worth(false, 9000, 0, 2));
    }

    #[test]
    fn zetten_replay_marks_come_from_the_chat() {
        let hear = |text: &str| {
            let job = line(&MatchLine::parse(text)?, "Eu_Mesmo")?;
            match job {
                Job::Write(Record::Mark(kind, text)) => Some((kind, text)),
                _ => None,
            }
        };
        let is = |kind, text: &str| Some((kind, text.to_owned()));
        assert_eq!(
            hear("Fulano morreu para Eu_Mesmo."),
            is(Kind::Kill, "Fulano")
        );
        assert_eq!(
            hear("Fulano morreu para eu_mesmo. KILL FINAL!"),
            is(Kind::Final, "Fulano")
        );
        assert_eq!(hear("Eu_Mesmo caiu no void."), is(Kind::Death, ""));
        assert_eq!(
            hear("CAMA DESTRUÍDA » A Cama do Azul foi destruída por Eu_Mesmo."),
            is(Kind::Bed, "Azul")
        );
        assert_eq!(hear("Fulano morreu para Beltrano."), None);
    }

    #[test]
    fn zetten_replay_match_starts_and_is_kept() {
        let mut rules = Rules::default();
        let mut game = MatchTracker::default();
        assert!(rules.tick(false, &game).is_empty());
        game.message(&MatchLine::Start, "Eu", 1000);
        let jobs: Vec<Job> = (0..400).flat_map(|_| rules.tick(false, &game)).collect();
        assert!(matches!(
            jobs[..],
            [
                Job::Write(Record::Mark(Kind::Start, _)),
                Job::Describe { .. },
                Job::Keep
            ]
        ));
    }
}
