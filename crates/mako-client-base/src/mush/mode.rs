//! Modos do Mush (`MushMode` do Java).

use super::strip;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Mode {
    /// O começo das chaves em `stats.duels`; vazio no BedWars.
    pub prefix: &'static str,
    pub label: &'static str,
    /// O que procurar no placar.
    keywords: &'static [&'static str],
}

const fn mode(
    prefix: &'static str,
    label: &'static str,
    keywords: &'static [&'static str],
) -> Mode {
    Mode {
        prefix,
        label,
        keywords,
    }
}

/// Na ordem do Java, sem o "Auto". O BedWars é o primeiro.
pub const MODES: [Mode; 16] = [
    mode("", "BedWars", &["bed wars", "bedwars"]),
    mode("bed_fight", "Bed Fight", &["bed fight", "bedfight", "bf "]),
    mode("bed_rush", "Bed Rush", &["bed rush", "bedrush"]),
    mode(
        "soup_simulator",
        "Soup Simulator",
        &["simulator", "simulador"],
    ),
    mode("soup", "Sopa", &["sopa", "soup"]),
    mode("sumo", "Sumo", &["sumo"]),
    mode("boxing", "Boxing", &["boxing", "boxe"]),
    mode("bridge", "Bridge", &["bridge", "ponte"]),
    mode("fireball_fight", "Fireball Fight", &["fireball"]),
    mode("pearl_fight", "Pearl Fight", &["pearl"]),
    mode("uhc", "UHC", &["uhc"]),
    mode("combo", "Combo", &["combo"]),
    mode("gapple", "Gapple", &["gapple", "maçã"]),
    mode("no_debuff", "No Debuff", &["nodebuff", "no debuff"]),
    mode("gladiator", "Gladiator", &["gladiator", "gladiador"]),
    mode("lava", "Lava", &["lava"]),
];
pub const BEDWARS: Mode = MODES[0];

impl Mode {
    /// Só o BedWars tem abate final.
    pub fn finals(self) -> bool {
        self.prefix.is_empty()
    }

    /// O modo pelo placar, ou nada quando ele não diz.
    pub fn known(title: &str, lines: &[String]) -> Option<Self> {
        let title = strip(title).to_lowercase();
        let bedwars = |text: &str| BEDWARS.keywords.iter().any(|word| text.contains(word));
        if bedwars(&title) {
            return Some(BEDWARS);
        }
        let mut all = format!(" {title} ");
        for line in lines {
            all += &strip(line).to_lowercase();
            all.push(' ');
        }
        let other = MODES[1..]
            .iter()
            .find(|mode| mode.keywords.iter().any(|word| all.contains(word)));
        other.copied().or_else(|| bedwars(&all).then_some(BEDWARS))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn zetten_the_board_tells_the_mode() {
        let lines = |text: &str| vec![text.to_owned()];
        assert_eq!(Mode::known("§b§lBED WARS", &[]), Some(BEDWARS));
        let fight = Mode::known("§lDUELS", &lines("§fModo: §aBed Fight"));
        assert_eq!(fight.map(|mode| mode.label), Some("Bed Fight"));
        assert_eq!(Mode::known("LOBBY", &lines("mush.com.br")), None);
    }
}
