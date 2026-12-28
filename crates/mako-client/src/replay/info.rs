//! O que a lista de replays mostra de uma gravação (`ReplayInfo` do Java). Vai em JSON dentro do próprio arquivo.

use serde::{Deserialize, Deserializer, Serialize};

/// Quanto mostrar antes do "O jogo iniciou".
const LEAD: i32 = 60;
pub const TICKS_PER_SECOND: i32 = 20;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "UPPERCASE")]
pub enum Kind {
    Start,
    Kill,
    Final,
    Bed,
    Death,
    End,
    User,
}

/// Na ordem em que o arquivo numera.
const KINDS: [Kind; 7] = [
    Kind::Start,
    Kind::Kill,
    Kind::Final,
    Kind::Bed,
    Kind::Death,
    Kind::End,
    Kind::User,
];

impl Kind {
    pub fn code(self) -> u8 {
        KINDS.iter().position(|kind| *kind == self).unwrap_or(0) as u8
    }

    pub fn from_code(code: u8) -> Self {
        KINDS.get(usize::from(code)).copied().unwrap_or(Self::User)
    }
}

/// Um momento da gravação, que aparece na barra de tempo.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Mark {
    pub tick: i32,
    pub kind: Kind,
    /// Quem morreu, time da cama...; vazio quando o tipo já diz tudo.
    pub text: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Info {
    /// Nome dado pelo jogador; vazio = o nome sai do modo e do mapa.
    #[serde(deserialize_with = "or_empty")]
    pub title: String,
    #[serde(deserialize_with = "or_empty")]
    pub server: String,
    #[serde(deserialize_with = "or_empty")]
    pub mode: String,
    #[serde(deserialize_with = "or_empty")]
    pub map: String,
    #[serde(deserialize_with = "or_empty")]
    pub size: String,
    #[serde(deserialize_with = "or_empty")]
    pub player: String,
    /// Quando começou (ms desde 1970).
    pub at: i64,
    /// Duração, em ticks (20 por segundo).
    pub ticks: i32,
    /// De onde vale a pena assistir: pouco antes de a partida começar.
    pub start: i32,
    /// `None` = não deu para saber.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub won: Option<bool>,
    pub kills: i32,
    pub finals: i32,
    pub beds: i32,
    pub deaths: i32,
    /// Guardado pelo jogador: a limpeza automática não apaga.
    pub keep: bool,
    #[serde(deserialize_with = "marks")]
    pub marks: Vec<Mark>,
}

fn or_empty<'de, D: Deserializer<'de>>(from: D) -> Result<String, D::Error> {
    Ok(Option::deserialize(from)?.unwrap_or_default())
}

/// Um momento de um tipo que esta versão não conhece fica de fora; o resto continua valendo.
fn marks<'de, D: Deserializer<'de>>(from: D) -> Result<Vec<Mark>, D::Error> {
    let raw: Option<Vec<serde_json::Value>> = Option::deserialize(from)?;
    let mark = |value: serde_json::Value| {
        Some(Mark {
            tick: i32::try_from(value.get("tick")?.as_i64()?).ok()?,
            kind: serde_json::from_value(value.get("kind")?.clone()).ok()?,
            text: value
                .get("text")
                .and_then(serde_json::Value::as_str)
                .unwrap_or_default()
                .to_owned(),
        })
    };
    Ok(raw
        .unwrap_or_default()
        .into_iter()
        .filter_map(mark)
        .collect())
}

impl Info {
    pub fn mark(&mut self, mark: Mark) {
        match mark.kind {
            // Revanche no mesmo mapa: vale a primeira.
            Kind::Start if !self.marks.iter().any(|mark| mark.kind == Kind::Start) => {
                self.start = (mark.tick - LEAD).max(0);
            }
            Kind::Kill => self.kills += 1,
            Kind::Final => {
                self.kills += 1;
                self.finals += 1;
            }
            Kind::Bed => self.beds += 1,
            Kind::Death => self.deaths += 1,
            Kind::Start | Kind::End | Kind::User => {}
        }
        self.marks.push(mark);
    }

    /// O nome que aparece na lista: o que o jogador deu, ou "Bed Wars 4v4 · Geared", ou o servidor.
    pub fn name(&self) -> String {
        if !self.title.is_empty() {
            return self.title.clone();
        }
        if self.mode.is_empty() {
            return if self.server.is_empty() {
                "Replay".into()
            } else {
                self.server.clone()
            };
        }
        let mut name = self.mode.clone();
        if !self.size.is_empty() {
            name += " ";
            name += &self.size;
        }
        if !self.map.is_empty() {
            name += " · ";
            name += &self.map;
        }
        name
    }

    /// Duração do que se assiste, em segundos.
    pub fn seconds(&self) -> i32 {
        (self.ticks - self.start).max(0) / TICKS_PER_SECOND
    }

    /// Números que um arquivo estragado pode trazer fora do lugar.
    pub fn clean(mut self) -> Self {
        self.ticks = self.ticks.max(0);
        self.start = self.start.clamp(0, self.ticks);
        self
    }
}

/// "4:07" ou "1:02:09".
pub fn time(seconds: i32) -> String {
    let s = seconds.max(0);
    if s >= 3600 {
        format!("{}:{:02}:{:02}", s / 3600, s / 60 % 60, s % 60)
    } else {
        format!("{}:{:02}", s / 60, s % 60)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn mark(tick: i32, kind: Kind) -> Mark {
        Mark {
            tick,
            kind,
            text: String::new(),
        }
    }

    #[test]
    fn zetten_replay_marks_count_and_name_the_match() {
        let mut info = Info::default();
        assert_eq!(info.name(), "Replay");
        info.server = "mush.com.br".into();
        assert_eq!(info.name(), "mush.com.br");
        info.mode = "BedWars".into();
        info.size = "4v4".into();
        info.map = "Geared".into();
        assert_eq!(info.name(), "BedWars 4v4 · Geared");
        for (tick, kind) in [
            (100, Kind::Start),
            (400, Kind::Kill),
            (500, Kind::Final),
            (600, Kind::Bed),
            (700, Kind::Death),
            (900, Kind::Start),
        ] {
            info.mark(mark(tick, kind));
        }
        info.ticks = 5040;
        assert_eq!((info.start, info.kills, info.finals), (40, 2, 1));
        assert_eq!((info.beds, info.deaths, info.seconds()), (1, 1, 250));
        assert_eq!(time(info.seconds()), "4:10");
        assert_eq!(time(3729), "1:02:09");
    }

    #[test]
    fn zetten_replay_summary_forgives_what_it_does_not_know() {
        let json = r#"{"title":null,"mode":"Sumo","ticks":10,"start":99,"novo":1,
            "marks":[{"tick":5,"kind":"KILL","text":"Ana"},{"tick":6,"kind":"DANCE"},null,{"tick":7,"kind":"END","text":null}]}"#;
        let info: Info = serde_json::from_str(json).unwrap();
        let info = info.clean();
        assert_eq!((info.title.as_str(), info.start, info.won), ("", 10, None));
        assert_eq!(info.marks.len(), 2);
        assert_eq!(info.marks[0].text, "Ana");
        let back = serde_json::to_string(&info).unwrap();
        assert!(back.contains(r#""kind":"KILL""#) && !back.contains("won"));
    }
}
