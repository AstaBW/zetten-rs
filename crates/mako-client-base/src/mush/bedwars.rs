//! O que o Mush avisa no chat durante o BedWars (`BedWarsTracker` do Java): quando os geradores sobem de nível, o que o
//! seu time melhorou e a armadilha. Os geradores sobem sempre no mesmo segundo da partida; cada aviso acerta o relógio
//! de novo, então entrar no meio também funciona.

use std::sync::LazyLock;

use regex::Regex;

use super::line::MatchLine;

/// Segundos de partida em que o diamante e a esmeralda viram nível II e III.
const RISES: [[u64; 2]; 2] = [[360, 1082], [721, 1443]];
/// Armadura, espada, regeneração, forja e pressa.
const UPGRADES: [&str; 5] = [
    "Reforço na Armadura",
    "Afiação nas Espadas",
    "Regeneração na Ilha",
    "Forja",
    "Sem tempo Irmão",
];
const TRAPS: [&str; 2] = ["É uma Cilada", "Fadiga"];
const JOIN_MS: u64 = 15_000;

static COUNT: LazyLock<Option<Regex>> =
    LazyLock::new(|| Regex::new(r"^O jogo inicia em (\d{1,3}) segundos?!$").ok());
static GENERATOR: LazyLock<Option<Regex>> = LazyLock::new(|| {
    Regex::new(r"^Geradores de (Diamante|Esmeralda) foram melhorados para o N.vel (II|III)[.!]?$")
        .ok()
});
static BOUGHT: LazyLock<Option<Regex>> = LazyLock::new(|| {
    Regex::new(r"^[A-Za-z0-9_]{1,16}\S{0,3} adquiriu a melhoria ([^:»]{3,40})$").ok()
});
static LEVEL: LazyLock<Option<Regex>> =
    LazyLock::new(|| Regex::new(r"^(.+?)(?: (I{1,3}|IV|V))?[.!]*$").ok());
static TRAP: LazyLock<Option<Regex>> =
    LazyLock::new(|| Regex::new(r"^ARMADILHA \S A sua Armadilha foi ativada!$").ok());

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct BedWars {
    active: bool,
    /// Quando a partida começou, se já dá para saber.
    start: Option<u64>,
    trap_at: Option<u64>,
    /// 0 = nível I.
    rises: [u8; 2],
    pub upgrades: [u8; 5],
    traps: [bool; 2],
    world: u64,
}

impl BedWars {
    /// `text` sem cores.
    pub fn message(&mut self, text: &str, now: u64) {
        let text = text.trim();
        if !(8..=120).contains(&text.chars().count()) {
            return;
        }
        let find = |pattern: &'static LazyLock<Option<Regex>>| {
            LazyLock::force(pattern)
                .as_ref()
                .and_then(|pattern| pattern.captures(text))
        };
        if find(&COUNT).is_some() {
            self.clear();
        } else if let Some(m) = find(&GENERATOR) {
            let generator = usize::from(&m[1] != "Diamante");
            let third = &m[2] == "III";
            self.active = true;
            self.rises[generator] = if third { 2 } else { 1 };
            let age = RISES[generator][usize::from(third)] * 1000;
            self.start = Some(now.saturating_sub(age).max(1));
        } else if let Some(m) = find(&BOUGHT) {
            self.bought(&m[1]);
        } else if find(&TRAP).is_some() {
            // Uma invasão gasta todas as armadas.
            self.active = true;
            self.traps = [false; 2];
            self.trap_at = Some(now);
        } else {
            match MatchLine::parse(text) {
                Some(MatchLine::Start) => {
                    self.clear();
                    self.active = true;
                    self.start = Some(now);
                }
                Some(line) if line.over() => self.clear(),
                _ => {}
            }
        }
    }

    fn bought(&mut self, what: &str) {
        let Some(m) = LEVEL.as_ref().and_then(|level| level.captures(what)) else {
            return;
        };
        let name = &m[1];
        if let Some(trap) = TRAPS.iter().position(|trap| *trap == name) {
            self.active = true;
            self.traps[trap] = true;
        } else if let Some(upgrade) = UPGRADES.iter().position(|upgrade| *upgrade == name) {
            self.active = true;
            let level = match m.get(2).map(|m| m.as_str()) {
                None => 1,
                Some("IV") => 4,
                Some("V") => 5,
                Some(roman) => roman.len() as u8,
            };
            self.upgrades[upgrade] = self.upgrades[upgrade].max(level);
        }
    }

    fn clear(&mut self) {
        *self = Self {
            world: self.world,
            ..Self::default()
        };
    }

    /// `world` muda quando o servidor manda você para outro lugar, da espera para o mapa também.
    pub fn tick(&mut self, world: u64, now: u64) {
        if world == self.world {
            return;
        }
        self.world = world;
        let fresh = self
            .start
            .is_some_and(|start| now.saturating_sub(start) <= JOIN_MS);
        if self.active && !fresh {
            self.clear();
        }
    }

    pub fn active(&self) -> bool {
        self.active
    }

    pub fn start(&self) -> Option<u64> {
        self.start
    }

    /// O nível do gerador, de 1 a 3: 0 é o diamante e 1 a esmeralda.
    pub fn level(&self, generator: usize) -> u8 {
        self.rises[generator] + 1
    }

    /// Segundos até o próximo nível, se der para saber.
    pub fn seconds_left(&self, generator: usize, now: u64) -> Option<u64> {
        let rise = RISES[generator].get(usize::from(self.rises[generator]))?;
        let at = self.start? + rise * 1000;
        Some((at.saturating_sub(now)).div_ceil(1000))
    }

    pub fn traps(&self) -> usize {
        self.traps.iter().filter(|armed| **armed).count()
    }

    pub fn trap_at(&self) -> Option<u64> {
        self.trap_at
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn zetten_a_match_counts_down_to_the_next_generator_level() {
        let mut game = BedWars::default();
        game.tick(1, 1);
        game.message("O jogo iniciou!", 1_000);
        assert!(game.active());
        assert_eq!(game.seconds_left(0, 1_000), Some(360));
        // O mapa carrega logo depois do começo.
        game.tick(2, 3_000);
        assert!(game.active());
        game.message(
            "Geradores de Diamante foram melhorados para o Nível II.",
            500_000,
        );
        assert_eq!(game.level(0), 2);
        assert_eq!(game.seconds_left(0, 500_000), Some(722));
        assert_eq!(game.seconds_left(1, 500_000), Some(361));
        game.tick(3, 600_000);
        assert!(!game.active());
    }

    #[test]
    fn zetten_upgrades_and_traps_come_from_the_chat() {
        let mut game = BedWars::default();
        game.message("Fulano adquiriu a melhoria Reforço na Armadura II", 1_000);
        game.message("Fulano adquiriu a melhoria É uma Cilada", 1_000);
        assert_eq!((game.upgrades[0], game.traps()), (2, 1));
        game.message("ARMADILHA » A sua Armadilha foi ativada!", 2_000);
        assert_eq!((game.traps(), game.trap_at()), (0, Some(2_000)));
        game.message("Beltrano: Fulano adquiriu a melhoria Forja", 2_000);
        assert_eq!(game.upgrades[3], 0);
    }
}
