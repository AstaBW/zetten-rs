//! Acompanha a sua partida pelo que o servidor escreve para todo mundo, chat e placar (`MatchTracker` do Java, só com o
//! que o Replay usa).

use std::sync::LazyLock;

use regex::Regex;

use super::line::MatchLine;
use super::map::MushMap;
use super::mode::{BEDWARS, Mode};
use super::strip;

const SETTLE_MS: u64 = 1500;
const JOIN_MS: u64 = 15_000;

static OWN_TEAM: LazyLock<Option<Regex>> =
    LazyLock::new(|| Regex::new(r"^\p{Lu} (\p{Lu}\p{L}+):.*$").ok());

/// A partida acabou.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Ended {
    /// Nada = não deu para saber.
    pub won: Option<bool>,
    pub kills: u32,
    pub finals: u32,
    pub beds: u32,
    pub deaths: u32,
}

/// Uma partida. Tudo aqui volta ao zero na próxima.
#[derive(Debug, Default)]
struct Match {
    active: bool,
    final_death: bool,
    /// Contagem regressiva vista: a partida começa aqui, a não ser que ela seja cancelada.
    start_at: Option<u64>,
    started: u64,
    over_at: Option<u64>,
    victory_xp_at: Option<u64>,
    kills: u32,
    finals: u32,
    beds: u32,
    deaths: u32,
    won: Option<bool>,
    team: Option<String>,
    map: String,
    size: String,
}

#[derive(Debug)]
pub struct MatchTracker {
    now: Match,
    map: MushMap,
    mode: Mode,
    world: u64,
}

impl Default for MatchTracker {
    fn default() -> Self {
        Self {
            now: Match::default(),
            map: MushMap::default(),
            mode: BEDWARS,
            world: 0,
        }
    }
}

impl MatchTracker {
    /// `me` é o seu nick. Devolve a partida de antes, se foi agora que ela acabou.
    pub fn message(&mut self, line: &MatchLine, me: &str, at: u64) -> Option<Ended> {
        let is_me = |name: &str| name.eq_ignore_ascii_case(me);
        match line {
            MatchLine::Countdown(seconds) => {
                // A de antes já acabou, mesmo sem o aviso.
                let ended = self.finish();
                self.now.start_at = Some(at + seconds * 1000);
                return ended;
            }
            MatchLine::Start => self.begin(at),
            MatchLine::Team(team) => self.now.team = Some(team.clone()),
            MatchLine::Death { who, by, last } => {
                let mine = by.as_deref().is_some_and(is_me);
                if self.now.over_at.is_none() && (mine || is_me(who)) {
                    self.ensure(at);
                    if mine {
                        self.now.kills += 1;
                        self.now.finals += u32::from(*last);
                    } else {
                        self.now.deaths += 1;
                        self.now.final_death |= last;
                    }
                }
            }
            MatchLine::Bed { by, .. } => {
                self.ensure(at);
                self.now.beds += u32::from(is_me(by));
            }
            MatchLine::VictoryXp => {
                self.now.victory_xp_at = Some(at);
                if self.now.active {
                    self.now.won = Some(true);
                }
            }
            MatchLine::Winner(winner) if self.now.active => {
                self.now.won = self.now.won.or_else(|| self.wins(winner, me));
                self.now.over_at.get_or_insert(at);
            }
            // Resultado de uma partida que não é a sua.
            MatchLine::Won(_) if !self.now.active && self.now.start_at.is_none() => {}
            MatchLine::Won(who) => {
                self.ensure(at);
                if is_me(who) {
                    self.now.won = Some(true);
                } else {
                    self.now.won.get_or_insert(false);
                }
                self.now.over_at.get_or_insert(at);
            }
            MatchLine::Duration if self.now.active => {
                self.now.over_at.get_or_insert(at);
            }
            MatchLine::Winner(_) | MatchLine::Duration | MatchLine::Xp => {}
        }
        None
    }

    /// O vencedor anunciado é o seu time, ou você está na lista?
    fn wins(&self, winner: &str, me: &str) -> Option<bool> {
        let winner = winner.to_lowercase();
        let me = me.to_lowercase();
        if winner
            .split(|c: char| c == ',' || c.is_whitespace())
            .any(|nick| !nick.is_empty() && nick == me)
        {
            return Some(true);
        }
        let team = self.now.team.as_ref()?;
        Some(winner == team.to_lowercase())
    }

    /// Entrou no meio, ou o servidor não avisou o começo: vale a partir de agora.
    fn ensure(&mut self, at: u64) {
        if self.now.active {
            return;
        }
        // O XP da vitória pode ser a primeira notícia.
        let victory = self.now.victory_xp_at.is_some_and(|xp| at - xp < 3000);
        let start = self.now.start_at.filter(|start| *start <= at);
        self.begin(start.unwrap_or(at));
        if victory {
            self.now.won = Some(true);
        }
    }

    fn begin(&mut self, at: u64) {
        // "Você entrou no time Cinza." vem antes de começar.
        let team = self.now.team.take().filter(|_| !self.now.active);
        self.now = Match {
            active: true,
            started: at,
            team,
            ..Match::default()
        };
    }

    /// Uma vez por tick. `world` muda quando o servidor manda você para outro lugar.
    pub fn tick(&mut self, world: u64, at: u64) -> Option<Ended> {
        let mut ended = None;
        if world != self.world {
            self.world = world;
            let now = &self.now;
            // Da espera para o mapa o mundo também troca: só é saída se a partida já estava andando.
            let running = at.saturating_sub(now.started) > JOIN_MS
                || now.kills + now.deaths > 0
                || now.over_at.is_some();
            if now.active && running {
                ended = self.finish();
            } else if !now.active && now.start_at.is_some_and(|start| at > start + JOIN_MS) {
                self.now.start_at = None;
            }
        }
        // Espera o resto do resultado chegar.
        if self.now.over_at.is_some_and(|over| at - over >= SETTLE_MS) {
            ended = ended.or(self.finish());
        }
        ended
    }

    /// Uma vez por segundo: o placar diz o mapa, o modo e o seu time.
    pub fn second(&mut self, board: Option<(&str, &[String])>, at: u64) {
        let lines = board.map_or(&[][..], |(_, lines)| lines);
        let known = self.map.update(lines, at);
        if let Some((title, lines)) = board {
            for line in lines {
                let plain = strip(line);
                let plain = plain.trim();
                let own = OWN_TEAM.as_ref().and_then(|own| own.captures(plain));
                if let Some(own) = own.filter(|_| plain.to_uppercase().contains("VOC")) {
                    self.now.team = Some(own[1].to_owned());
                }
            }
            if !self.now.active || at.saturating_sub(self.now.started) < 5000 {
                self.mode = Mode::known(title, lines).unwrap_or(BEDWARS);
            }
        }
        if self.now.active && known {
            self.map.name().clone_into(&mut self.now.map);
            self.map.size().clone_into(&mut self.now.size);
        }
    }

    fn finish(&mut self) -> Option<Ended> {
        if !self.now.active {
            return None;
        }
        let done = std::mem::take(&mut self.now);
        // Saiu antes do fim sem ter sido eliminado: não é resultado. E sem nenhum número seu não há o que mostrar.
        let counts = (done.over_at.is_some() || done.final_death)
            && done.kills + done.deaths + done.beds > 0;
        counts.then_some(Ended {
            won: done.won.or(done.final_death.then_some(false)),
            kills: done.kills,
            finals: done.finals,
            beds: done.beds,
            deaths: done.deaths,
        })
    }

    /// Está no meio de uma partida?
    pub fn playing(&self) -> bool {
        self.now.active
    }

    /// O mapa e o tamanho desta partida, vazios enquanto não se sabe.
    pub fn map(&self) -> (&str, &str) {
        (&self.now.map, &self.now.size)
    }

    pub fn mode(&self) -> Mode {
        self.mode
    }
}

/// Os testes do Java, com as mesmas frases. Os nicks são inventados.
#[cfg(test)]
mod tests {
    use super::*;

    const ME: &str = "Eu_Mesmo";

    struct Game {
        tracker: MatchTracker,
        now: u64,
        ended: Vec<Ended>,
    }

    impl Game {
        fn new() -> Self {
            Self {
                tracker: MatchTracker::default(),
                now: 1_000_000,
                ended: Vec::new(),
            }
        }

        fn hear(&mut self, text: &str) {
            if let Some(line) = MatchLine::parse(text) {
                self.ended.extend(self.tracker.message(&line, ME, self.now));
            }
        }

        fn say(&mut self, text: &str) {
            self.now += 1000;
            self.hear(text);
        }

        fn ticks(&mut self, count: u32, world: u64) {
            for _ in 0..count {
                self.now += 50;
                self.ended.extend(self.tracker.tick(world, self.now));
            }
        }

        fn board(&mut self, lines: &[&str]) {
            let lines: Vec<String> = lines.iter().map(|line| (*line).to_owned()).collect();
            self.tracker.second(Some(("BED WARS", &lines)), self.now);
        }
    }

    #[test]
    fn zetten_match_whole_bed_wars() {
        let mut game = Game::new();
        game.ticks(1, 1);
        game.board(&["§fMapa: §aGeared", "§fModo: §a4v4"]);
        game.say("O jogo inicia em 3 segundos!");
        game.say("O jogo iniciou!");
        game.board(&["§cV §fVermelho: §a✔ §7VOCÊ", "§9A §fAzul: §a✔"]);
        game.ticks(1, 1);
        assert_eq!(game.tracker.map(), ("Geared", "4v4"));
        for line in [
            "Fulano morreu no void para Eu_Mesmo.",
            "CAMA DESTRUÍDA » A Cama do Azul foi destruída por eu_mesmo.",
            "Fulano foi a 1.234ª kill final de Eu_Mesmo. KILL FINAL!",
            "Eu_Mesmo morreu para Beltrano+.",
            "Beltrano+ foi morto(a) por Eu_Mesmo. PRIMEIRA KILL FINAL!",
            "Ciclano morreu para Beltrano. KILL FINAL!",
            "TIME ELIMINADO » O Time Azul foi eliminado.",
            "Vencedor: Time Vermelho",
            "Tempo de partida: 12:34",
            "Você ganhou 1.420 de XP nessa partida!",
        ] {
            game.say(line);
        }
        assert!(game.ended.is_empty(), "espera o resto do placar");
        game.ticks(40, 1);
        let won = Ended {
            won: Some(true),
            kills: 3,
            finals: 2,
            beds: 1,
            deaths: 1,
        };
        assert_eq!(game.ended, [won]);
        assert!(!game.tracker.playing());
    }

    #[test]
    fn zetten_match_lost_by_the_final_kill() {
        let mut game = Game::new();
        game.ticks(1, 1);
        game.say("O jogo começou!");
        game.say("Fulano morreu para Eu_Mesmo.");
        game.say("Eu_Mesmo morreu para Fulano. KILL FINAL!");
        game.ticks(1, 2);
        assert_eq!(game.ended[0].won, Some(false));
        game.say("O jogo começou!");
        game.say("Fulano morreu para Eu_Mesmo.");
        game.ticks(1, 3);
        assert_eq!(game.ended.len(), 1, "saiu no meio sem ser eliminado");
    }

    #[test]
    fn zetten_match_duels_in_a_row() {
        let mut game = Game::new();
        game.say("O jogo inicia em 1 segundo!");
        game.say("Fulano morreu para Eu_Mesmo.");
        game.say("+25 XP (Vitória)");
        game.say("Eu_Mesmo venceu.");
        game.say("O jogo inicia em 3 segundos!");
        assert_eq!(game.ended[0].won, Some(true));
        game.say("Eu_Mesmo caiu no void.");
        game.say("Fulano venceu.");
        game.ticks(40, 1);
        let lost = game.ended[1];
        assert_eq!((lost.won, lost.kills, lost.deaths), (Some(false), 0, 1));
    }

    #[test]
    fn zetten_match_victory_xp_as_the_first_news() {
        let mut game = Game::new();
        game.say("O jogo inicia em 1 segundo!");
        game.now += 5000;
        game.hear("+25 XP (Vitória)");
        game.hear("CAMA DESTRUÍDA » A Cama do Azul foi destruída por Eu_Mesmo.");
        game.hear("Parceiro venceu.");
        game.ticks(40, 1);
        assert_eq!(game.ended[0].won, Some(true));
    }

    #[test]
    fn zetten_match_of_other_people_is_not_mine() {
        let mut game = Game::new();
        game.say("Fulano morreu para Beltrano.");
        game.say("Fulano venceu.");
        game.ticks(40, 1);
        game.say("O jogo iniciou!");
        game.say("Fulano venceu.");
        game.ticks(40, 1);
        assert!(game.ended.is_empty());
    }
}
