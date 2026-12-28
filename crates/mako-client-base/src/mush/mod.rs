//! Os mods do Mush: a tabela com os números de quem está na partida (Mush Overlay) e o painel do BedWars (Mush BedWars).
//! Só usa o que o servidor já mostra a você e a API pública dele.

pub mod bedwars;
pub mod fetch;
pub mod line;
pub mod map;
pub mod mode;
pub mod player;
pub mod rivals;
pub mod stock;
pub mod teams;
pub mod tracker;

use std::collections::HashMap;
use std::time::Instant;

use mako_mods::{MUSH_BEDWARS, MUSH_OVERLAY, ModConfig};
use mako_world::scoreboard::Scoreboard;
use mako_world::{EntityKind, OBJECT_ITEM, PlayerInfo, SkinModel, World};

use bedwars::BedWars;
use fetch::Fetcher;
use line::MatchLine;
use mode::{BEDWARS, MODES, Mode};
use player::Lookup;
use rivals::{Rivals, Score};
use stock::{Chest, Ground, Stock};
use teams::{Team, Teams};

const TAB_KEY: i32 = 15;
/// Lobby lotado: não gasta a cota da API.
const MAX_PLAYERS: usize = 64;
const SETTLE_MS: u64 = 3000;
const RESPAWN_MS: u64 = 700;
const TRAP_MS: u64 = 6000;
/// Quanto o servidor pode demorar para abrir o baú clicado.
const ANSWER_MS: u64 = 1500;
const SAME_KILL_MS: u64 = 2500;
const HELD_SLOT: usize = 0;

/// O texto sem as cores.
pub fn strip(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut chars = text.chars();
    while let Some(c) = chars.next() {
        if c == '\u{a7}' {
            chars.next();
        } else {
            out.push(c);
        }
    }
    out
}

/// Uma linha da tabela.
#[derive(Debug, Clone)]
pub struct Row {
    pub uuid: u128,
    pub name: String,
    pub model: SkinModel,
    skin_url: Option<String>,
    /// Onde está o rosto na folha de skins.
    pub face: Option<u16>,
    pub lookup: Lookup,
    pub team: Option<Team>,
    /// A cor do nome no TAB, quando o time não é conhecido.
    pub color: Option<u32>,
    pub rival: Option<Score>,
    pub me: bool,
}

/// O que acontece agora em volta de você.
pub struct Scene<'a> {
    pub world: &'a World,
    pub local: &'a str,
    pub server: Option<&'a str>,
    pub feet: [f64; 3],
    pub on_ground: bool,
    /// O baú aberto: o número da janela, os minérios e se está vazio.
    pub chest: Option<(u8, stock::Ores, bool)>,
    pub held: &'a [i32],
}

/// Um abate visto no chat.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Kill {
    pub victim: String,
    pub last: bool,
}

#[derive(Debug)]
pub struct Mush {
    epoch: Instant,
    pub game: BedWars,
    pub stock: Stock,
    teams: Teams,
    /// O modo que o placar mostra.
    seen_mode: Option<Mode>,
    /// O modo da tabela.
    pub mode: Mode,
    pub visible: bool,
    toggled: bool,
    pub hide_tab: bool,
    pub rows: Vec<Row>,
    pub stats: Fetcher,
    pub rivals: Rivals,
    rivals_loaded: bool,
    /// A seta de cada um do seu time.
    pub arrows: HashMap<u128, u32>,
    over: bool,
    world: u64,
    world_at: u64,
    respawn_at: Option<u64>,
    second_at: u64,
    rows_at: u64,
    clicked: Option<([i32; 3], bool, u64)>,
    opened: Option<(u8, Option<([i32; 3], bool)>)>,
    last_kill: Option<(String, u64)>,
}

impl Default for Mush {
    fn default() -> Self {
        Self {
            epoch: Instant::now(),
            game: BedWars::default(),
            stock: Stock::default(),
            teams: Teams::default(),
            seen_mode: None,
            mode: BEDWARS,
            visible: false,
            toggled: false,
            hide_tab: false,
            rows: Vec::new(),
            stats: Fetcher::default(),
            rivals: Rivals::default(),
            rivals_loaded: false,
            arrows: HashMap::new(),
            over: false,
            world: 1,
            world_at: 0,
            respawn_at: None,
            second_at: 0,
            rows_at: 0,
            clicked: None,
            opened: None,
            last_kill: None,
        }
    }
}

/// NPCs do servidor não entram na tabela.
fn is_npc(info: &PlayerInfo) -> bool {
    let name = info.name.as_bytes();
    let code = (8..=16).contains(&name.len())
        && name.iter().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f'))
        && name.iter().any(u8::is_ascii_digit);
    info.uuid >> 76 & 0xf == 2 || code
}

/// O que o servidor põe antes do nome no TAB.
fn prefix_of(board: &Scoreboard, info: &PlayerInfo) -> String {
    let prefix = board
        .team_of(&info.name)
        .map_or_else(String::new, |(_, team)| team.prefix.clone());
    if teams::last_color(&prefix).is_some() {
        return prefix;
    }
    let Some(shown) = &info.display_name else {
        return prefix;
    };
    // O servidor escreveu o nome direto, sem time no placar.
    let mut before = String::new();
    for span in crate::chat::parse(shown, &crate::chat::Translations::default()) {
        let color = span.color.map(|c| (c * 255.0).round() as u32);
        let color = color[0] << 16 | color[1] << 8 | color[2];
        let code = "0123456789abcdef"
            .chars()
            .find(|code| teams::color_of(*code) == color);
        before.extend(code.map(|code| format!("§{code}")));
        before += &span.text;
        if let Some(at) = before.find(&info.name) {
            before.truncate(at);
            return before;
        }
    }
    prefix
}

/// O título e as linhas do placar lateral, com cores.
pub fn sidebar(board: &Scoreboard, local: &str) -> Option<(String, Vec<String>)> {
    let name = crate::scoreboard_ui::sidebar_objective(board, local)?;
    let mut scores = Vec::new();
    board.sidebar_scores(name, &mut scores);
    let lines = scores.iter().rev().map(|(owner, _)| {
        let mut line = String::new();
        board.format_name(owner, &mut line);
        line
    });
    Some((board.objective(name)?.display_name.clone(), lines.collect()))
}

impl Mush {
    /// O relógio destes mods. Começa adiantado para caber uma partida que já estava andando.
    pub fn now(&self) -> u64 {
        10_000_000 + self.epoch.elapsed().as_millis() as u64
    }

    /// O servidor mandou você para outro lugar.
    pub fn world_changed(&mut self) {
        let now = self.now();
        self.world += 1;
        self.world_at = now;
        self.respawn_at = None;
        self.over = false;
        self.stock.clear();
        self.teams.clear();
        self.arrows.clear();
        self.seen_mode = None;
        self.game.tick(self.world, now);
        self.rivals.save(true);
    }

    /// Uma mensagem do servidor, sem cores. Devolve o seu abate, se foi um.
    pub fn message(&mut self, text: &str, local: &str) -> Option<Kill> {
        let now = self.now();
        self.game.message(text, now);
        if text.trim() == "Você renasceu!" {
            self.respawn_at = Some(now);
        }
        match MatchLine::parse(text)? {
            MatchLine::Start => self.over = false,
            line if line.over() => self.over = true,
            MatchLine::Death { who, by, last } => {
                let is_me = |name: &str| name.eq_ignore_ascii_case(local);
                if by.as_deref().is_some_and(is_me) {
                    if !self.over {
                        self.rivals.won(&who);
                    }
                    return Some(Kill { victim: who, last });
                }
                if let Some(by) = by.filter(|_| is_me(&who) && !self.over) {
                    self.rivals.lost(&by);
                }
            }
            _ => {}
        }
        None
    }

    /// O chat e a morte na tela podem avisar do mesmo abate: só o primeiro vale.
    pub fn first_kill(&mut self, victim: &str) -> bool {
        let now = self.now();
        let victim = victim.to_lowercase();
        let again = self
            .last_kill
            .as_ref()
            .is_some_and(|(last, at)| *last == victim && now - at < SAME_KILL_MS);
        if !again {
            self.last_kill = Some((victim, now));
        }
        !again
    }

    /// Clique num baú de verdade: as lojas do servidor usam a mesma janela.
    pub fn clicked_chest(&mut self, world: &World, [x, y, z]: [i32; 3]) {
        const CHEST: u16 = 54;
        const ENDER_CHEST: u16 = 130;
        let id = |x: i32, z: i32| world.block(x, y, z).id();
        let block = id(x, z);
        if block != CHEST && block != ENDER_CHEST {
            return;
        }
        // O baú duplo são dois blocos com os mesmos itens: vale sempre o mesmo lado.
        let first = [(x - 1, z), (x, z - 1)]
            .into_iter()
            .find(|(x, z)| block == CHEST && id(*x, *z) == CHEST);
        let (x, z) = first.unwrap_or((x, z));
        self.clicked = Some(([x, y, z], block == ENDER_CHEST, self.now()));
    }

    fn open_chest(&mut self, chest: Option<(u8, stock::Ores, bool)>, now: u64) -> Option<Chest> {
        let Some((window, ores, empty)) = chest else {
            self.opened = None;
            return None;
        };
        let place = match self.opened {
            Some((open, place)) if open == window => place,
            _ => {
                let clicked = self.clicked.take();
                let place = clicked.filter(|(_, _, at)| now - at < ANSWER_MS);
                let place = place.map(|(at, ender, _)| (at, ender));
                self.opened = Some((window, place));
                place
            }
        };
        let (at, ender) = place?;
        Some(Chest {
            ender,
            at,
            ores,
            empty,
        })
    }

    /// A tecla do overlay no modo de abrir e fechar.
    pub fn toggle(&mut self) {
        self.toggled = !self.toggled;
    }

    /// Está numa partida de BedWars?
    pub fn in_bedwars(&self) -> bool {
        self.game.active() && self.seen_mode == Some(BEDWARS)
    }

    pub fn trap_fired(&self) -> bool {
        let at = self.game.trap_at();
        at.is_some_and(|at| self.now() - at < TRAP_MS)
    }

    /// Uma vez por quadro; o que é pesado roda poucas vezes por segundo.
    pub fn update(&mut self, config: &ModConfig, active: (bool, bool), scene: &Scene<'_>) {
        let (overlay, panel) = active;
        let now = self.now();
        let on_mush = scene
            .server
            .is_some_and(|server| server.to_lowercase().contains("mush"));
        if on_mush && !self.rivals_loaded {
            self.rivals_loaded = true;
            self.rivals = Rivals::load();
        }
        let chest = self.open_chest(scene.chest, now);
        if panel && self.in_bedwars() {
            self.stock.chest(chest, now);
        }
        if now - self.second_at >= 500 {
            self.second_at = now;
            self.rivals.save(false);
            let board = sidebar(&scene.world.scoreboard, scene.local);
            let lines = board.as_ref().map_or(&[][..], |(_, lines)| lines);
            let shown = board
                .as_ref()
                .and_then(|(title, lines)| Mode::known(title, lines));
            if on_mush && shown.is_some() {
                self.seen_mode = shown;
            }
            self.mode = match config.choice(MUSH_OVERLAY, "mode") {
                0 => shown.unwrap_or(BEDWARS),
                picked => MODES.get(picked - 1).copied().unwrap_or(BEDWARS),
            };
            self.teams.update(lines, now);
            self.arrows.clear();
            if panel {
                if on_mush && config.flag(MUSH_BEDWARS, "arrows") {
                    self.find_mates(scene, now);
                }
                self.look_at_base(config, scene, now);
            }
        }
        self.update_overlay(config, overlay, on_mush, scene, now);
    }

    fn find_mates(&mut self, scene: &Scene<'_>, now: u64) {
        let board = &scene.world.scoreboard;
        let is_me = |info: &PlayerInfo| info.name.eq_ignore_ascii_case(scene.local);
        let me = scene.world.players.iter().find(|info| is_me(info));
        let me = me.map_or_else(String::new, |info| prefix_of(board, info));
        let Some(mine) = self.teams.of(scene.local, &me, true, now) else {
            return;
        };
        for info in scene.world.players.iter() {
            if is_me(info) || is_npc(info) {
                continue;
            }
            let team = self
                .teams
                .of(&info.name, &prefix_of(board, info), false, now);
            if team.is_some_and(|team| team.color == mine.color) {
                self.arrows.insert(info.uuid, mine.color);
            }
        }
    }

    /// Você nasce na sua ilha: uns segundos depois de começar ou de renascer, ainda está nela.
    fn look_at_base(&mut self, config: &ModConfig, scene: &Scene<'_>, now: u64) {
        if !self.in_bedwars() {
            self.stock.clear();
            return;
        }
        let begun = self
            .game
            .start()
            .map(|start| now.saturating_sub(start.max(self.world_at)));
        let back = self.respawn_at.map(|at| now.saturating_sub(at));
        let at_base = begun.is_some_and(|begun| (SETTLE_MS..SETTLE_MS * 3).contains(&begun))
            || back.is_some_and(|back| (RESPAWN_MS..SETTLE_MS).contains(&back));
        if self.stock.home().is_none() && scene.on_ground && at_base {
            self.stock.set_home(scene.feet);
        }
        if let Some(home) = self
            .stock
            .home()
            .filter(|_| config.flag(MUSH_BEDWARS, "base"))
        {
            let ground = ores_around(scene.world, home, scene.feet);
            self.stock.ground(ground, (scene.feet[0], scene.feet[2]));
        }
    }

    fn update_overlay(
        &mut self,
        config: &ModConfig,
        active: bool,
        on_mush: bool,
        scene: &Scene<'_>,
        now: u64,
    ) {
        let id = MUSH_OVERLAY;
        if !active || (config.flag(id, "only_mush") && !on_mush) {
            if !self.rows.is_empty() {
                self.stats.track(std::iter::empty());
                self.rows.clear();
            }
            self.visible = false;
            self.hide_tab = false;
            if !active {
                self.toggled = false;
            }
            return;
        }
        let bind = config.key(id, "key");
        let held = !bind.is_empty() && bind.codes().all(|code| scene.held.contains(&code));
        let show = config.choice(id, "show");
        let was = self.visible;
        self.visible = match show {
            1 => self.toggled,
            2 => true,
            _ => held,
        };
        // O TAB do jogo só some se a tecla do overlay for a do TAB (senão os dois aparecem juntos).
        let tab_key = show == 2
            || bind == mako_mods::KeyBind::single(TAB_KEY)
            || scene.held.contains(&TAB_KEY);
        self.hide_tab = self.visible && config.flag(id, "hide_tab") && tab_key;
        // Fechada, só acompanha quem entra e sai, para estar pronta ao abrir.
        let wait = if self.visible { 100 } else { 1000 };
        if now - self.rows_at < wait && was == self.visible {
            return;
        }
        self.rows_at = now;
        self.build_rows(config, scene, now);
    }

    fn build_rows(&mut self, config: &ModConfig, scene: &Scene<'_>, now: u64) {
        let board = &scene.world.scoreboard;
        let old = std::mem::take(&mut self.rows);
        let with_team = config.flag(MUSH_OVERLAY, "team");
        let with_rivals = config.flag(MUSH_OVERLAY, "rivals");
        let players = scene.world.players.iter();
        for info in players.filter(|info| !is_npc(info) && fetch::valid_name(&info.name)) {
            if self.rows.len() == MAX_PLAYERS {
                break;
            }
            let prefix = prefix_of(board, info);
            let me = info.name.eq_ignore_ascii_case(scene.local);
            let team = with_team
                .then(|| self.teams.of(&info.name, &prefix, me, now))
                .flatten();
            self.rows.push(Row {
                uuid: info.uuid,
                name: info.name.clone(),
                model: info.skin_model(),
                skin_url: info.textures.as_ref().and_then(|t| t.skin_url.clone()),
                face: old
                    .iter()
                    .find(|row| row.uuid == info.uuid)
                    .and_then(|row| row.face),
                lookup: self.stats.get(&info.name),
                team,
                color: teams::last_color(&prefix),
                rival: self.rivals.of(&info.name).filter(|_| with_rivals),
                me,
            });
        }
        self.stats
            .track(self.rows.iter().map(|row| row.name.as_str()));
        sort(&mut self.rows, config, self.mode);
    }

    pub fn resolve_faces(
        &mut self,
        mut slot_of: impl FnMut(&str) -> Option<u16>,
        own: Option<(u128, Option<u16>)>,
    ) {
        if !self.visible {
            return;
        }
        for row in &mut self.rows {
            row.face = match own {
                Some((uuid, slot)) if uuid == row.uuid => slot,
                _ => row.skin_url.as_deref().and_then(&mut slot_of),
            };
        }
    }
}

/// Quem tem números vem primeiro, do maior para o menor.
pub fn sort(rows: &mut Vec<Row>, config: &ModConfig, mode: Mode) {
    let by = config.choice(MUSH_OVERLAY, "sort");
    let value = |row: &Row| match &row.lookup {
        Lookup::Found(player) => {
            let stats = player.stats(mode);
            match by {
                1 => f64::from(stats.level),
                2 => f64::from(stats.wins),
                3 => f64::from(stats.winstreak),
                _ => stats.danger(mode),
            }
        }
        _ => -1.0,
    };
    let mut keyed: Vec<(f64, String, Row)> = std::mem::take(rows)
        .into_iter()
        .map(|row| (value(&row), row.name.to_lowercase(), row))
        .collect();
    keyed.sort_by(|a, b| b.0.total_cmp(&a.0).then_with(|| a.1.cmp(&b.1)));
    rows.extend(keyed.into_iter().map(|(_, _, row)| row));
    let most = match config.value(MUSH_OVERLAY, "max_rows") {
        Some(mako_mods::SettingValue::Number(most)) => most as usize,
        _ => 16,
    };
    rows.truncate(most);
}

fn ores_around(world: &World, home: [f64; 3], feet: [f64; 3]) -> Ground {
    const RADIUS: f64 = 14.0;
    const HEIGHT: f64 = 7.0;
    let mut ground = Ground::default();
    let (mut sum, mut stacks) = ((0.0, 0.0), 0.0);
    for (_, entity) in world.entities.iter() {
        let EntityKind::Object {
            kind: OBJECT_ITEM, ..
        } = entity.kind
        else {
            continue;
        };
        let (x, y, z) = entity.pos.to_blocks();
        let away = (x - feet[0]).abs().max((z - feet[2]).abs());
        ground.sight = ground.sight.max(away);
        let near = (x - home[0]).abs() <= RADIUS
            && (z - home[2]).abs() <= RADIUS
            && (y - home[1]).abs() <= HEIGHT;
        let ore = entity.equipment[HELD_SLOT]
            .as_ref()
            .and_then(|worn| stock::ore(worn.item));
        if let Some(ore) = ore.filter(|_| near) {
            ground.count[ore] += u32::from(entity.count);
            sum = (sum.0 + x, sum.1 + z);
            stacks += 1.0;
        }
    }
    ground.at = if stacks > 0.0 {
        (sum.0 / stacks, sum.1 / stacks)
    } else {
        (home[0], home[2])
    };
    ground
}

/// O que a prévia mostra quando não há partida.
pub fn sample_rows() -> Vec<Row> {
    const STRONG: &str = r##"{"success":true,"response":{"account":{"username":"Exemplo"},
        "best_tag":{"color":"#ff55ff"},"clan":{"tag":"ZTN","tag_color":"#55ffff"},"stats":{"bedwars":{
        "level":128,"level_badge":{"format":"&c[128&l❤&c]"},"wins":5915,"losses":1294,"winstreak":12,
        "final_kills":3678,"final_deaths":573,"kills":2475,"deaths":1871}}}}"##;
    const PLAIN: &str = r##"{"success":true,"response":{"account":{"username":"Jogador"},"stats":{
        "bedwars":{"level":12,"level_badge":{"format":"&7[12✫]"},"wins":40,"losses":120,"winstreak":0,
        "final_kills":90,"final_deaths":110,"kills":300,"deaths":280}}}}"##;
    let score = |won, lost| {
        Some(Score {
            won,
            lost,
            ..Score::default()
        })
    };
    let people = [
        ("Exemplo", Lookup::parse(STRONG), "§cV", score(3, 5)),
        ("Jogador", Lookup::parse(PLAIN), "§9A", score(7, 2)),
        ("Nickado", Lookup::Nick, "§aV", None),
    ];
    let mut teams = Teams::default();
    let board = ["§cV §fVermelho: §a✔", "§9A §fAzul: §a✔", "§aV §fVerde: §a✔"];
    teams.update(&board.map(str::to_owned), 0);
    let rows = people
        .into_iter()
        .enumerate()
        .map(|(i, (name, lookup, prefix, rival))| Row {
            uuid: i as u128,
            name: name.to_owned(),
            model: SkinModel::Classic,
            skin_url: None,
            face: None,
            lookup,
            team: teams.of(name, prefix, false, 0),
            color: None,
            rival,
            me: false,
        });
    rows.collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn zetten_kills_in_the_chat_count_for_the_rivals() {
        let mut mush = Mush::default();
        let kill = mush.message("Fulano foi morto(a) por Eu. KILL FINAL!", "eu");
        assert_eq!(
            kill,
            Some(Kill {
                victim: "Fulano".into(),
                last: true
            })
        );
        assert_eq!(mush.message("Eu foi morto(a) por Fulano.", "eu"), None);
        let score = mush.rivals.of("fulano");
        assert_eq!(score.map(|s| (s.won, s.lost)), Some((1, 1)));
        assert!(mush.first_kill("Fulano"));
        assert!(!mush.first_kill("FULANO"));
        // Depois do fim ninguém conta mais nada.
        mush.message("Vencedor: Time Azul", "eu");
        mush.message("Fulano foi morto(a) por Eu.", "eu");
        assert_eq!(mush.rivals.of("fulano").map(|s| s.won), Some(1));
    }

    #[test]
    fn zetten_shops_are_not_taken_for_chests() {
        let mut mush = Mush::default();
        let now = mush.now();
        assert_eq!(mush.open_chest(Some((1, [3, 0, 0, 0], false)), now), None);
        mush.open_chest(None, now);
        mush.clicked = Some(([4, 60, 0], false, now));
        let chest = mush.open_chest(Some((2, [3, 0, 0, 0], false)), now);
        assert_eq!(chest.map(|chest| chest.at), Some([4, 60, 0]));
    }

    #[test]
    fn zetten_the_strongest_player_comes_first() {
        let mut rows = sample_rows();
        rows.reverse();
        sort(&mut rows, &ModConfig::default(), BEDWARS);
        let names: Vec<_> = rows.iter().map(|row| row.name.as_str()).collect();
        assert_eq!(names, ["Exemplo", "Jogador", "Nickado"]);
    }
}
