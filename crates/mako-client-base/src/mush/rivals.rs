//! Você contra cada jogador (`Rivals` do Java): quantas vezes você matou ele e ele matou você. Fica só no computador.

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use serde::{Deserialize, Serialize};

const MAX: usize = 5000;
const SAVE_EVERY: Duration = Duration::from_secs(15);
const FILE: &str = "rivals.json";

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Score {
    pub won: u32,
    pub lost: u32,
    /// Quando vocês se encontraram por último.
    #[serde(skip)]
    pub(super) met: u64,
}

#[derive(Debug, Default)]
pub struct Rivals {
    file: Option<PathBuf>,
    scores: HashMap<String, Score>,
    meetings: u64,
    changed: bool,
    saved: Option<Instant>,
}

fn read(file: &Path) -> Option<HashMap<String, Score>> {
    serde_json::from_slice(&std::fs::read(file).ok()?).ok()
}

impl Rivals {
    /// O arquivo do ZETTEN em Rust ou, na primeira vez, uma cópia do que o Java já sabe (o do Java só é lido).
    pub fn load() -> Self {
        let file = mako_mods::config_dir().map(|dir| dir.join(FILE));
        let java = || {
            let dir = mako_mods::java_profiles_dir()?;
            read(&dir.parent()?.join(FILE))
        };
        let scores = file.as_deref().and_then(read).or_else(java);
        let mut rivals = Self::default();
        rivals.file = file;
        rivals.scores = scores.unwrap_or_default();
        rivals
    }

    pub fn won(&mut self, nick: &str) {
        self.touch(nick).won += 1;
    }

    pub fn lost(&mut self, nick: &str) {
        self.touch(nick).lost += 1;
    }

    pub fn of(&self, nick: &str) -> Option<Score> {
        self.scores.get(&nick.to_lowercase()).copied()
    }

    fn touch(&mut self, nick: &str) -> &mut Score {
        let nick = nick.to_lowercase();
        if self.scores.len() >= MAX && !self.scores.contains_key(&nick) {
            let oldest = self.scores.iter().min_by_key(|(_, score)| score.met);
            if let Some(oldest) = oldest.map(|(nick, _)| nick.clone()) {
                self.scores.remove(&oldest);
            }
        }
        self.changed = true;
        self.meetings += 1;
        let score = self.scores.entry(nick).or_default();
        score.met = self.meetings;
        score
    }

    /// Grava se mudou; no meio da partida, no máximo a cada 15 s.
    pub fn save(&mut self, force: bool) {
        let recent = self.saved.is_some_and(|saved| saved.elapsed() < SAVE_EVERY);
        if !self.changed || (recent && !force) {
            return;
        }
        self.changed = false;
        self.saved = Some(Instant::now());
        let Some(file) = &self.file else { return };
        let text = serde_json::to_vec(&self.scores).unwrap_or_default();
        let temporary = file.with_extension("json.tmp");
        let saved =
            std::fs::write(&temporary, text).and_then(|()| std::fs::rename(&temporary, file));
        if let Err(error) = saved {
            log::info!("rivais: {error}");
        }
    }
}

impl Drop for Rivals {
    fn drop(&mut self) {
        self.save(true);
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;

    #[test]
    fn zetten_rivals_are_remembered_between_games() {
        let dir = tempfile::tempdir().unwrap();
        let file = dir.path().join(FILE);
        let mut rivals = Rivals::default();
        rivals.file = Some(file.clone());
        rivals.won("Fulano");
        rivals.won("FULANO");
        rivals.lost("Beltrano");
        rivals.save(true);
        let again = read(&file).unwrap();
        assert_eq!((again["fulano"].won, again["beltrano"].lost), (2, 1));
        assert_eq!(rivals.of("Ninguém"), None);
    }
}
