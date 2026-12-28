//! Os números de um jogador no Mush, da API pública (`MushPlayer` do Java).

use serde_json::{Map, Value};

use super::mode::Mode;

const GRAY: u32 = 0xaa_aaaa;
const WHITE: u32 = 0xff_ffff;

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Stats {
    pub level: u32,
    /// O nível com as cores do Mush, já com §.
    pub level_text: String,
    pub wins: u32,
    pub losses: u32,
    pub winstreak: u32,
    pub best_winstreak: u32,
    pub final_kills: u32,
    pub final_deaths: u32,
    pub kills: u32,
    pub deaths: u32,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Player {
    pub name: String,
    pub clan: String,
    pub clan_color: u32,
    pub rank_color: u32,
    bedwars: Stats,
    /// Como veio da API, para trocar de modo sem buscar de novo.
    duels: Map<String, Value>,
}

/// O que se sabe de um nick.
#[derive(Debug, Clone, PartialEq)]
pub enum Lookup {
    Loading,
    /// A API não conhece: no Mush quase sempre é alguém usando /nick.
    Nick,
    Error,
    Found(std::sync::Arc<Player>),
}

fn ratio(a: u32, b: u32) -> f64 {
    f64::from(a) / f64::from(b.max(1))
}

impl Stats {
    fn read(from: &Map<String, Value>, prefix: &str) -> Self {
        let key = |name: &str| format!("{prefix}{name}");
        let number = |name: &str| number(from.get(&key(name)));
        let level = number("level");
        let badge = from.get(&key("level_badge"));
        let badge = badge
            .and_then(|badge| badge.get("format"))
            .and_then(Value::as_str);
        Self {
            level,
            level_text: badge.map_or_else(|| format!("§7[{level}✫]"), colors),
            wins: number("wins"),
            losses: number("losses"),
            winstreak: number("winstreak"),
            best_winstreak: number("max_winstreak"),
            final_kills: number("final_kills"),
            final_deaths: number("final_deaths"),
            kills: number("kills"),
            deaths: number("deaths"),
        }
    }

    pub fn fkdr(&self) -> f64 {
        ratio(self.final_kills, self.final_deaths)
    }

    pub fn kdr(&self) -> f64 {
        ratio(self.kills, self.deaths)
    }

    pub fn wlr(&self) -> f64 {
        ratio(self.wins, self.losses)
    }

    /// O número que diz o perigo no modo: FKDR no BedWars, KDR nos duels.
    pub fn danger(&self, mode: Mode) -> f64 {
        if mode.finals() {
            self.fkdr()
        } else {
            self.kdr()
        }
    }
}

impl Lookup {
    pub fn parse(json: &str) -> Self {
        let Ok(root) = serde_json::from_str::<Value>(json) else {
            return Self::Error;
        };
        if !root.is_object() {
            return Self::Error;
        }
        let known = root.get("success").and_then(Value::as_bool) == Some(true);
        let Some(found) = root.get("response").filter(|r| known && r.is_object()) else {
            return Self::Nick;
        };
        let text = |object: Option<&Value>, key: &str| {
            let text = object.and_then(|object| object.get(key));
            text.and_then(Value::as_str).unwrap_or_default().to_owned()
        };
        let stats = |mode: &str| {
            let stats = found.get("stats").and_then(|stats| stats.get(mode));
            stats
                .and_then(Value::as_object)
                .cloned()
                .unwrap_or_default()
        };
        let clan = found.get("clan");
        let tag = found.get("best_tag").filter(|tag| tag.is_object());
        let tag = tag.or_else(|| found.get("rank_tag"));
        Self::Found(std::sync::Arc::new(Player {
            name: text(found.get("account"), "username"),
            clan: text(clan, "tag"),
            clan_color: hex(&text(clan, "tag_color")).unwrap_or(GRAY),
            rank_color: hex(&text(tag, "color")).unwrap_or(WHITE),
            bedwars: Stats::read(&stats("bedwars"), ""),
            duels: stats("duels"),
        }))
    }
}

impl Player {
    pub fn stats(&self, mode: Mode) -> Stats {
        if mode.finals() {
            self.bedwars.clone()
        } else {
            Stats::read(&self.duels, &format!("{}_", mode.prefix))
        }
    }
}

fn number(value: Option<&Value>) -> u32 {
    let value = value.and_then(|v| v.as_f64().or_else(|| v.as_str()?.parse().ok()));
    value.map_or(0, |v| v.clamp(0.0, f64::from(u32::MAX)) as u32)
}

/// "&5[68&l✣&5]" vira "§5[68§l✣§5]".
fn colors(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut chars = text.chars().peekable();
    while let Some(c) = chars.next() {
        let code = chars
            .peek()
            .is_some_and(|next| "0123456789abcdefklmnor".contains(next.to_ascii_lowercase()));
        out.push(if c == '&' && code { '§' } else { c });
    }
    out
}

fn hex(text: &str) -> Option<u32> {
    let text = text.trim();
    let text = text.strip_prefix('#').unwrap_or(text);
    (text.len() == 6)
        .then(|| u32::from_str_radix(text, 16).ok())
        .flatten()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::mush::mode::{BEDWARS, MODES};

    #[test]
    fn zetten_the_answer_of_the_server_becomes_numbers() {
        let json = r##"{"success":true,"response":{"account":{"username":"Fulano"},
            "best_tag":{"color":"#ff55ff"},"clan":{"tag":"ZTN","tag_color":"#55ffff"},
            "stats":{"bedwars":{"level":68,"level_badge":{"format":"&5[68&l✣&5]"},"wins":10,"losses":4,
            "final_kills":30,"final_deaths":10},"duels":{"bed_fight_level":3,"bed_fight_kills":8,
            "bed_fight_deaths":2,"bed_fight_max_winstreak":7}}}}"##;
        let Lookup::Found(player) = Lookup::parse(json) else {
            panic!("não leu");
        };
        assert_eq!((player.clan.as_str(), player.rank_color), ("ZTN", 0xff55ff));
        let bedwars = player.stats(BEDWARS);
        assert_eq!(bedwars.level_text, "§5[68§l✣§5]");
        assert_eq!((bedwars.fkdr(), bedwars.wlr()), (3.0, 2.5));
        let fight = player.stats(MODES[1]);
        assert_eq!((fight.kdr(), fight.best_winstreak), (4.0, 7));
        assert_eq!(fight.level_text, "§7[3✫]");
    }

    #[test]
    fn zetten_unknown_nicks_and_broken_answers_are_told_apart() {
        assert_eq!(Lookup::parse(r#"{"success":false}"#), Lookup::Nick);
        assert_eq!(Lookup::parse("<html>"), Lookup::Error);
    }
}
