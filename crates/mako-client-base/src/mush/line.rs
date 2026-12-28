//! As linhas do chat do Mush que contam a partida (`MatchLine` do Java). Só a frase inteira como o servidor escreve: um
//! jogador digitando a mesma coisa vem com o nick antes e não passa.

use std::sync::LazyLock;

use regex::{Captures, Regex};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MatchLine {
    /// "O jogo inicia em 5 segundos!"
    Countdown(u64),
    Start,
    Death {
        who: String,
        by: Option<String>,
        last: bool,
    },
    Bed {
        team: String,
        by: String,
    },
    /// "Vencedor: Time Vermelho", ou os nicks.
    Winner(String),
    /// "Fulano venceu."
    Won(String),
    /// A duração oficial.
    Duration,
    VictoryXp,
    /// O XP somado da partida.
    Xp,
    /// "Você entrou no time Cinza."
    Team(String),
}

/// O nick, com o símbolo que o servidor às vezes cola nele.
const NICK: &str = r"([A-Za-z0-9_]{1,16})[^\sA-Za-z0-9_.!:»]{0,3}";
const END: &str = r"(?: (?:PRIMEIRA )?KILL( FINAL)?!)?";

struct Patterns {
    killed: Regex,
    nth: Regex,
    slew: Regex,
    died: Regex,
    bed: Regex,
    countdown: Regex,
    start: Regex,
    winner: Regex,
    won: Regex,
    duration: Regex,
    victory: Regex,
    xp: Regex,
    team: Regex,
}

static PATTERNS: LazyLock<Option<Patterns>> = LazyLock::new(|| {
    let make = |text: String| {
        Regex::new(&text)
            .inspect_err(|error| log::warn!("frase do Mush: {error}"))
            .ok()
    };
    Some(Patterns {
        killed: make(format!(
            r"^{NICK} (?:morreu|foi morto\(a\)|foi jogado(?:\(a\))?|foi eliminado\(a\))(?: (?:no|em) \p{{L}}+)? (?:para|por) {NICK}[.!]?(?: enquanto [^:»]{{1,40}}\.)?{END}$"
        ))?,
        nth: make(format!(
            r"^{NICK} foi a [\d.,]+. kill(?: final)? de {NICK}\.{END}$"
        ))?,
        slew: make(format!(r"^{NICK} matou {NICK}[.!](?: ABATE( FINAL)?!)?$"))?,
        died: make(format!(
            r"^{NICK} (?:morreu|caiu)(?: [^:»]{{1,40}}?)?\.{END}$"
        ))?,
        bed: make(format!(
            r"^CAMA DESTRU.DA \S A Cama do (\p{{L}}+) foi (?:destru.da por|a [\d.,]+. cama destru.da de) {NICK}[.!]$"
        ))?,
        countdown: make(
            r"^O jogo (?:inicia|come.a|ir. (?:come.ar|iniciar)) em (\d{1,3}) segundos?[.!]$".into(),
        )?,
        start: make(r"^O jogo (?:iniciou|come.ou)[.!]$".into())?,
        winner: make(r"^Vencedor(?:es)?: (?:Time )?([^:»]{1,60})$".into())?,
        won: make(format!(r"^{NICK} venceu[.!]$"))?,
        duration: make(r"^(?:Tempo de|Dura..o da) partida: (?:\d{1,2}:)?\d{1,3}:\d{2}$".into())?,
        victory: make(r"^\+[\d.,]+ XP \(Vit.ria[^:»]*\)$".into())?,
        xp: make(r"^Voc. ganhou [\d.,]+ de XP nessa partida!$".into())?,
        team: make(r"^Voc. entrou no time (\p{L}+)\.$".into())?,
    })
});

impl MatchLine {
    /// `text` sem cores.
    pub fn parse(text: &str) -> Option<Self> {
        let text = text.trim();
        if !(8..=120).contains(&text.chars().count()) {
            return None;
        }
        let patterns = PATTERNS.as_ref()?;
        let word = |found: &Captures<'_>, i: usize| found.get(i).map(|m| m.as_str().to_owned());
        let death = |who: Option<String>, by: Option<String>, last: bool| {
            let who = who?;
            let by = by.filter(|by| !by.eq_ignore_ascii_case(&who));
            Some(Self::Death { who, by, last })
        };
        for pattern in [&patterns.killed, &patterns.nth] {
            if let Some(m) = pattern.captures(text) {
                return death(word(&m, 1), word(&m, 2), m.get(3).is_some());
            }
        }
        if let Some(m) = patterns.slew.captures(text) {
            return death(word(&m, 2), word(&m, 1), m.get(3).is_some());
        }
        if let Some(m) = patterns.died.captures(text) {
            return death(word(&m, 1), None, m.get(2).is_some());
        }
        if let Some(m) = patterns.bed.captures(text) {
            return Some(Self::Bed {
                team: word(&m, 1)?,
                by: word(&m, 2)?,
            });
        }
        if let Some(m) = patterns.countdown.captures(text) {
            return Some(Self::Countdown(m[1].parse().ok()?));
        }
        if patterns.start.is_match(text) {
            return Some(Self::Start);
        }
        if let Some(m) = patterns.winner.captures(text) {
            return Some(Self::Winner(m[1].trim().to_owned()));
        }
        if let Some(m) = patterns.won.captures(text) {
            return Some(Self::Won(word(&m, 1)?));
        }
        if let Some(m) = patterns.team.captures(text) {
            return Some(Self::Team(word(&m, 1)?));
        }
        let plain = [
            (&patterns.duration, Self::Duration),
            (&patterns.victory, Self::VictoryXp),
            (&patterns.xp, Self::Xp),
        ];
        let mut plain = plain.into_iter();
        plain.find_map(|(pattern, line)| pattern.is_match(text).then_some(line))
    }

    /// O servidor já está mostrando o resultado?
    pub fn over(&self) -> bool {
        matches!(self, Self::Winner(_) | Self::Duration | Self::Xp)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn zetten_the_kill_messages_of_the_server_are_understood() {
        let death = |text: &str| match MatchLine::parse(text) {
            Some(MatchLine::Death { who, by, last }) => Some((who, by, last)),
            _ => None,
        };
        let is = |who: &str, by: Option<&str>, last| Some((who.into(), by.map(Into::into), last));
        assert_eq!(
            death("Fulano foi morto(a) por Beltrano. KILL FINAL!"),
            is("Fulano", Some("Beltrano"), true)
        );
        assert_eq!(
            death("Fulano+ foi jogado no void por Beltrano."),
            is("Fulano", Some("Beltrano"), false)
        );
        assert_eq!(death("Fulano caiu no void."), is("Fulano", None, false));
        assert_eq!(death("Zé: Fulano foi morto(a) por Beltrano."), None);
        assert_eq!(MatchLine::parse("O jogo iniciou!"), Some(MatchLine::Start));
        assert_eq!(
            MatchLine::parse("Você ganhou 1.250 de XP nessa partida!"),
            Some(MatchLine::Xp)
        );
    }

    #[test]
    fn zetten_the_other_lines_of_a_match_are_understood() {
        let parse = |text: &str| MatchLine::parse(text);
        assert_eq!(
            parse("CAMA DESTRUÍDA » A Cama do Azul foi destruída por Fulano+."),
            Some(MatchLine::Bed {
                team: "Azul".into(),
                by: "Fulano".into()
            })
        );
        assert_eq!(
            parse("O jogo inicia em 1 segundo!"),
            Some(MatchLine::Countdown(1))
        );
        assert_eq!(
            parse("Vencedor: Time Vermelho"),
            Some(MatchLine::Winner("Vermelho".into()))
        );
        assert_eq!(
            parse("Fulano venceu."),
            Some(MatchLine::Won("Fulano".into()))
        );
        assert_eq!(parse("Tempo de partida: 12:34"), Some(MatchLine::Duration));
        assert_eq!(parse("+25 XP (Vitória)"), Some(MatchLine::VictoryXp));
        assert_eq!(
            parse("Você entrou no time Cinza."),
            Some(MatchLine::Team("Cinza".into()))
        );
        for text in [
            "[VIP] Fulano: Beltrano morreu para Ciclano.",
            "Fulano » Beltrano morreu para Ciclano. KILL FINAL!",
            "Fulano: O jogo iniciou!",
            "O jogo atingiu 8 jogadores! O temporizador foi reduzido para 10 segundos.",
        ] {
            assert_eq!(parse(text), None, "{text}");
        }
    }
}
