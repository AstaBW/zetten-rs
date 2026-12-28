//! Times da partida no Mush (`MushTeams` do Java). Quem manda é o placar lateral: no BedWars ele lista os times
//! ("§cV §fVermelho: §a✔ §7VOCÊ") e, nos duels, os jogadores na cor do time ("§cNick: §719ms").

use std::collections::HashMap;
use std::sync::LazyLock;

use regex::Regex;

use super::strip;

const FORGET_MS: u64 = 3000;
const SETTLED_MS: u64 = 5000;

static TEAM: LazyLock<Option<Regex>> =
    LazyLock::new(|| Regex::new(r"^\s*(\p{Lu}) \p{Lu}\p{L}+:.*$").ok());
static DUEL: LazyLock<Option<Regex>> =
    LazyLock::new(|| Regex::new(r"^\s*([A-Za-z0-9_]{1,16}): \d+ ?ms\s*$").ok());
static PREFIX: LazyLock<Option<Regex>> =
    LazyLock::new(|| Regex::new(r"^[\[(\s]*(\p{Lu})[\])\s]*$").ok());

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Team {
    /// "V", "A"... como o servidor mostra.
    pub letter: String,
    pub color: u32,
    code: char,
}

impl Team {
    fn new(letter: &str, code: char) -> Self {
        Self {
            letter: letter.to_owned(),
            color: color_of(code),
            code,
        }
    }
}

#[derive(Debug, Default)]
pub struct Teams {
    teams: Vec<Team>,
    named: HashMap<String, Team>,
    mine: Option<Team>,
    last_seen: u64,
    known: HashMap<String, (Team, u64)>,
}

/// As 16 cores do Minecraft.
pub fn color_of(code: char) -> u32 {
    let Some(i) = "0123456789abcdef".find(code).map(|i| i as u32) else {
        return 0xff_ffff;
    };
    let low = (i >> 3 & 1) * 85;
    let red = (i >> 2 & 1) * 170 + low + if i == 6 { 85 } else { 0 };
    red << 16 | ((i >> 1 & 1) * 170 + low) << 8 | ((i & 1) * 170 + low)
}

/// O código de cor que vale na letra número `index` do texto sem cores.
fn color_at(text: &str, index: usize) -> Option<char> {
    let mut color = None;
    let mut seen = 0;
    let mut chars = text.chars();
    while let Some(c) = chars.next() {
        if c == '\u{a7}' {
            match chars.next().map(|c| c.to_ascii_lowercase()) {
                Some(code) if code.is_ascii_hexdigit() => color = Some(code),
                Some('r') => color = Some('f'),
                _ => {}
            }
        } else {
            if seen == index {
                break;
            }
            seen += 1;
        }
    }
    color
}

/// A última cor do texto.
pub fn last_color(text: &str) -> Option<u32> {
    color_at(text, usize::MAX).map(color_of)
}

fn family(code: char) -> char {
    match code {
        '4' => 'c',
        '1' => '9',
        '2' => 'a',
        '3' => 'b',
        '5' => 'd',
        '8' => '7',
        other => other,
    }
}

/// Nos duels o placar não escreve o nome do time: a letra vem da cor.
fn letter(code: char) -> Option<&'static str> {
    match family(code) {
        'c' | 'a' => Some("V"),
        '9' | 'e' => Some("A"),
        '6' => Some("L"),
        'b' => Some("C"),
        'd' => Some("R"),
        _ => None,
    }
}

/// O time desta cor: a exata ou, se só houver um, o de um tom vizinho.
fn same(teams: &[Team], code: Option<char>) -> Option<&Team> {
    let code = code?;
    if let Some(team) = teams.iter().find(|team| team.code == code) {
        return Some(team);
    }
    let mut near = teams
        .iter()
        .filter(|team| family(team.code) == family(code));
    near.next().filter(|_| near.next().is_none())
}

fn letter_index(plain: &str, at: usize) -> usize {
    plain.get(..at).map_or(0, |before| before.chars().count())
}

impl Teams {
    /// Lê o placar. Ele pisca ao atualizar: espera um pouco antes de esquecer.
    pub fn update(&mut self, lines: &[String], now: u64) {
        let (Some(team_line), Some(duel_line)) = (TEAM.as_ref(), DUEL.as_ref()) else {
            return;
        };
        let mut found: Vec<Team> = Vec::new();
        let mut players = HashMap::new();
        let mut own = None;
        for line in lines {
            let plain = strip(line);
            if let Some(m) = team_line.captures(&plain).and_then(|c| c.get(1)) {
                let code = color_at(line, letter_index(&plain, m.start()));
                let team = Team::new(m.as_str(), code.unwrap_or('f'));
                if plain.to_uppercase().contains("VOC") {
                    own = Some(team.clone());
                }
                found.push(team);
                continue;
            }
            let Some(m) = duel_line.captures(&plain).and_then(|c| c.get(1)) else {
                continue;
            };
            let Some(code) = color_at(line, letter_index(&plain, m.start())) else {
                continue;
            };
            let Some(letter) = letter(code) else { continue };
            let team = same(&found, Some(code)).cloned().unwrap_or_else(|| {
                let team = Team::new(letter, code);
                found.push(team.clone());
                team
            });
            players.insert(m.as_str().to_lowercase(), team);
        }
        // Uma partida tem pelo menos dois times.
        if found.len() < 2 {
            if !self.teams.is_empty() && now.saturating_sub(self.last_seen) > FORGET_MS {
                self.clear();
            }
            return;
        }
        self.last_seen = now;
        self.teams = found;
        self.named = players;
        self.mine = own;
    }

    pub fn clear(&mut self) {
        *self = Self::default();
    }

    /// A partida começou e os times já são conhecidos?
    pub fn started(&self) -> bool {
        !self.teams.is_empty()
    }

    /// O time do jogador. `prefix` é o que o servidor põe antes do nome. Quem morre de vez vira espectador (nome
    /// cinza) e continua com o time que tinha.
    pub fn of(&mut self, player: &str, prefix: &str, own: bool, now: u64) -> Option<Team> {
        if !self.started() {
            return None;
        }
        let key = player.to_lowercase();
        let team = own
            .then(|| self.mine.clone())
            .flatten()
            .or_else(|| self.named.get(&key).cloned())
            .or_else(|| self.by_prefix(prefix).cloned());
        if let Some((old, since)) = self.known.get(&key) {
            let spectator = team.as_ref().is_some_and(|team| {
                family(team.code) == '7'
                    && family(old.code) != '7'
                    && now.saturating_sub(*since) > SETTLED_MS
            });
            if team.is_none() || spectator {
                return Some(old.clone());
            }
            if team.as_ref().is_some_and(|team| team.code == old.code) {
                return team;
            }
        }
        if let Some(team) = &team {
            self.known.insert(key, (team.clone(), now));
        }
        team
    }

    fn by_prefix(&self, prefix: &str) -> Option<&Team> {
        let plain = strip(prefix);
        let letter = PREFIX.as_ref()?.captures(&plain).and_then(|c| c.get(1));
        if let Some(m) = letter {
            // A própria lista traz a letra: "§cV §c".
            let code = color_at(prefix, letter_index(&plain, m.start()));
            let named = || self.teams.iter().filter(|team| team.letter == m.as_str());
            if let Some(team) = named().find(|team| Some(team.code) == code) {
                return Some(team);
            }
            if named().count() == 1 {
                return named().next();
            }
        }
        same(&self.teams, color_at(prefix, usize::MAX))
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;

    fn board() -> Vec<String> {
        [
            "§710/10",
            "§cV §fVermelho: §a✔",
            "§9A §fAzul: §a✔ §7VOCÊ",
            "§aV §fVerde: §c2",
        ]
        .map(str::to_owned)
        .to_vec()
    }

    #[test]
    fn zetten_the_board_says_who_is_in_each_team() {
        let mut teams = Teams::default();
        teams.update(&board(), 0);
        assert!(teams.started());
        let mine = teams.of("Eu", "", true, 0).unwrap();
        assert_eq!((mine.letter.as_str(), mine.color), ("A", 0x5555ff));
        let green = teams.of("Fulano", "§aV §a", false, 0).unwrap();
        assert_eq!(green.color, 0x55ff55);
        // Virou espectador (cinza): continua verde.
        let ghost = teams.of("Fulano", "§7", false, 9000).unwrap();
        assert_eq!(ghost.color, 0x55ff55);
        teams.update(&[], 1000);
        assert!(teams.started());
        teams.update(&[], 9000);
        assert!(!teams.started());
    }

    #[test]
    fn zetten_duels_name_the_players_on_the_board() {
        let mut teams = Teams::default();
        teams.update(
            &["§cAlfa: §719ms".to_owned(), "§9Beta: §7104 ms".to_owned()],
            0,
        );
        assert_eq!(teams.of("alfa", "", false, 0).unwrap().letter, "V");
        assert_eq!(teams.of("Beta", "", false, 0).unwrap().letter, "A");
    }

    #[test]
    fn zetten_the_colors_are_the_games() {
        assert_eq!(color_of('6'), 0xffaa00);
        assert_eq!(color_of('c'), 0xff5555);
        assert_eq!(color_of('0'), 0);
    }
}
