//! Liga o gravador do Replay no jogo (`Recorder` e `ReplayModule` do ZETTEN em Java): conta a cada tick onde você está, o
//! que tem na mão e o que aconteceu na partida. Os pacotes do servidor chegam por outro caminho (`replay::feed`).

use mako_client_base::mush::line::MatchLine;
use mako_client_base::mush::{self, tracker::MatchTracker};
use mako_mods::REPLAY;
use mako_protocol::Packet;
use mako_protocol::play::clientbound::JoinGame;
use mako_protocol::play::sound::{SoundEffect, WorldEffect};
use mako_protocol::slot::write_slot;
use mako_world::ItemStack;

use super::*;
use crate::replay::feed;
use crate::replay::file::{self, Frame, Me, Record, Stats};
use crate::replay::info::Kind;
use crate::replay::recorder::Job;
use crate::replay::rules::{self, Rules};

const MAIN_SLOTS: usize = 36;
const SLOTS: usize = MAIN_SLOTS + ARMOR_SLOTS;
const EVERYTHING: usize = 1;
const BLOCK_BREAK: i32 = 2001;
const SECOND: u32 = 20;

#[derive(Debug, Default)]
pub(super) struct Recording {
    /// O que já foi pedido ao gravador: ligado, e quantos replays ficam.
    on: Option<usize>,
    pub rules: Rules,
    game: MatchTracker,
    world: u64,
    ticks: u32,
    /// Tempo de rede sem personagem (o mundo carregando).
    away: f32,
    /// Os blocos que você quebrou neste tick: o servidor só conta aos outros.
    pub broke: Vec<([i32; 3], BlockState)>,
    /// A conexão que já sabe tudo o que está embaixo.
    sent_to: Option<u64>,
    items: Vec<Option<ItemStack>>,
    stats: Option<Stats>,
    me: Option<Me>,
}

/// O espaço do inventário na janela do jogo, a partir do número que o replay usa.
pub(super) fn window_slot(slot: usize) -> usize {
    match slot {
        0..9 => MAIN_SLOTS + slot,
        9..MAIN_SLOTS => slot,
        _ => ARMOR_START + ARMOR_SLOTS - 1 - (slot - MAIN_SLOTS),
    }
}

/// A pasta dos replays, a mesma do ZETTEN em Java.
pub(super) fn folder() -> Option<std::path::PathBuf> {
    let other = std::env::var_os("ZETTEN_REPLAYS").filter(|_| cfg!(feature = "dev"));
    other
        .map(Into::into)
        .or_else(|| Some(crate::zetten_shelf::instance()?.join("replays")))
}

fn sound_packet(sound: &crate::sound::OwnSound) -> SoundEffect {
    let [x, y, z] = sound.at.map(|v| (v * 8.0) as i32);
    SoundEffect {
        name: sound.name.to_owned(),
        x,
        y,
        z,
        volume: sound.volume,
        pitch: (sound.pitch * 63.0).clamp(0.0, 255.0) as u8,
    }
}

fn send_own<P: Packet>(packet: &P) {
    match packet.encode() {
        Ok(raw) => feed().own_packet(&raw),
        Err(error) => log::warn!("Replay: {error}"),
    }
}

impl App {
    /// Liga e desliga o gravador junto com o mod.
    pub(super) fn recording_frame(&mut self) {
        // O jogo escondido só grava no teste que segue um roteiro.
        #[cfg(feature = "dev")]
        let hidden = self.options.smoke && self.rota.is_none();
        #[cfg(not(feature = "dev"))]
        let hidden = self.options.smoke;
        let wanted = self.mods.active(REPLAY)
            && !mako_mods::MAKO_EXTRAS
            && self.options.benchmark.is_none()
            && !hidden;
        let max = wanted.then(|| match self.mods.config.value(REPLAY, "max") {
            Some(mako_mods::SettingValue::Number(max)) => max as usize,
            _ => 20,
        });
        if self.recording.on == max {
            return;
        }
        self.recording.on = max;
        feed().record(wanted, folder(), max.unwrap_or_default());
        if let Some(max) = max {
            feed().set_max(max);
        }
        self.sounds.keep_own(wanted);
    }

    /// O servidor mandou você para outro mundo.
    pub(super) fn recording_world_changed(&mut self) {
        self.recording.rules = Rules::default();
        self.recording.world += 1;
    }

    /// Uma linha do chat, em qualquer servidor.
    pub(super) fn recording_line(&mut self, text: &str) {
        let Some(line) = MatchLine::parse(text) else {
            return;
        };
        let me = self.hud.server_ui.local_name();
        feed().send(rules::line(&line, me));
        let now = self.zetten.mush.now();
        if let Some(ended) = self.recording.game.message(&line, me, now) {
            feed().send(self.recording.rules.ended(ended));
        }
    }

    /// A tecla de marcar um momento.
    pub(super) fn recording_key(&mut self, code: Option<i32>) {
        if feed().live().is_some()
            && self.mods.active(REPLAY)
            && self.mod_key_named(REPLAY, "mark_key", code, true)
        {
            feed().send([rules::mark(Kind::User, "")]);
            self.replay_notice("Momento marcado no replay");
        }
    }

    fn replay_notice(&mut self, text: &str) {
        let json = serde_json::json!({ "text": text }).to_string();
        self.hud.server_ui.action_bar.set(&json, &self.lang);
    }

    /// Conectado, mas sem personagem ainda: o tempo passa do mesmo jeito.
    pub(super) fn record_away(&mut self, elapsed: f32) {
        if self.net.is_none() || self.recording.on.is_none() {
            return;
        }
        self.recording.away += elapsed.clamp(0.0, 1.0);
        while f64::from(self.recording.away) >= TICK_SECONDS {
            self.recording.away -= TICK_SECONDS as f32;
            feed().send([Job::Write(Record::Frame(None))]);
        }
    }

    /// Depois dos ticks do jogo neste quadro.
    pub(super) fn record_ticks(&mut self, ticks: u32) {
        if ticks == 0 {
            return;
        }
        let now = self.zetten.mush.now();
        for _ in 0..ticks {
            self.recording.ticks = self.recording.ticks.wrapping_add(1);
            let ended = self.recording.game.tick(self.recording.world, now);
            if self.recording.ticks.is_multiple_of(SECOND) {
                let board = &self.world.scoreboard;
                let side = mush::sidebar(board, self.hud.server_ui.local_name());
                let side = side.as_ref().map(|(title, lines)| (&title[..], &lines[..]));
                self.recording.game.second(side, now);
            }
            if let Some(ended) = ended {
                feed().send(self.recording.rules.ended(ended));
            }
        }
        if self.recording.on.is_none() {
            self.recording.broke.clear();
            return;
        }
        self.catch_up_recording();
        let Some(live) = feed().live() else {
            self.recording.broke.clear();
            self.sounds.drain_own();
            return;
        };
        if self.recording.sent_to != Some(live) {
            self.recording.sent_to = Some(live);
            self.recording.items = vec![None; SLOTS];
            self.recording.stats = None;
            self.recording.me = None;
        }
        for sound in self.sounds.drain_own() {
            send_own(&sound_packet(&sound));
        }
        for (block, state) in std::mem::take(&mut self.recording.broke) {
            send_own(&WorldEffect {
                id: BLOCK_BREAK,
                position: Position {
                    x: block[0],
                    y: block[1],
                    z: block[2],
                },
                data: i32::from(state.id()) | i32::from(state.meta()) << 12,
                relative_volume_disabled: false,
            });
        }
        let mut jobs = Vec::new();
        self.record_changes(&mut jobs);
        let frame = self.recorded_frame();
        let everything = self.mods.config.choice(REPLAY, "record") == EVERYTHING;
        let Recording { rules, game, .. } = &mut self.recording;
        for _ in 0..ticks {
            jobs.extend(rules.tick(everything, game));
            jobs.push(Job::Write(Record::Frame(Some(frame))));
        }
        feed().send(jobs);
        if let Some(name) = feed().take_saved()
            && self.mods.config.flag(REPLAY, "notify")
        {
            self.replay_notice(&format!("Replay salvo: {name}"));
        }
    }

    /// Ligado com você já dentro de um servidor: conta ao gravador o que ele perdeu.
    fn catch_up_recording(&self) {
        let Some(net) = &self.net else {
            return;
        };
        let Some(entity_id) = net.own_entity_id() else {
            return;
        };
        if feed().live() == Some(net.replay_id()) {
            return;
        }
        let join = JoinGame {
            entity_id,
            gamemode: self.gamemode,
            dimension: net.dimension() as i8,
            difficulty: self.difficulty.unwrap_or(1),
            max_players: 60,
            level_type: if self.flat_world { "flat" } else { "default" }.into(),
            reduced_debug_info: false,
        };
        let mut known = Vec::new();
        known.extend(join.encode().ok());
        crate::replay::mirror::add_tab(&mut known, &self.world.players);
        crate::replay::mirror::add_board(&mut known, &self.world.scoreboard);
        let player = self.hud.server_ui.local_name().to_owned();
        feed().catch_up(net.replay_id(), net.address(), player, known);
    }

    /// Quem você é, o inventário e a vida: só o que mudou.
    fn record_changes(&mut self, jobs: &mut Vec<Job>) {
        let me = self.net.as_ref().map(|net| Me {
            entity_id: net.entity_id(),
            uuid: net.uuid().unwrap_or_default(),
            name: self.hud.server_ui.local_name().to_owned(),
            skin_parts: self.game_options.skin_parts_byte(),
        });
        if let Some(me) = me.filter(|me| self.recording.me.as_ref() != Some(me)) {
            self.recording.me = Some(me.clone());
            jobs.push(Job::Write(Record::Me(me)));
        }
        for (slot, sent) in self.recording.items.iter_mut().enumerate() {
            let now = self.world.inventory.slot(window_slot(slot));
            if now == sent.as_ref() {
                continue;
            }
            *sent = now.cloned();
            let mut raw = Vec::new();
            write_slot(&mut raw, now);
            jobs.push(Job::Write(Record::Item(slot as u8, raw)));
        }
        let (xp, level) = self.experience.unwrap_or_default();
        let stats = Stats {
            health: self.health.unwrap_or(MAX_HEALTH),
            absorption: self.absorption,
            xp,
            food: self.sim.player.food_level.clamp(0, 20) as u8,
            level,
            gamemode: self.gamemode,
        };
        if self.recording.stats != Some(stats) {
            self.recording.stats = Some(stats);
            jobs.push(Job::Write(Record::Stats(stats)));
        }
    }

    fn recorded_frame(&self) -> Frame {
        let p = &self.sim.player;
        let swing = self.self_model.sample().map_or(0.0, |sample| sample.swing);
        let flags = [
            (p.on_ground, file::GROUND),
            (p.sneaking, file::SNEAK),
            (p.sprinting, file::SPRINT),
            (swing > 0.0, file::SWING),
            (self.particles.own_potion.invisible, file::INVISIBLE),
            (self.own_burning, file::FIRE),
            (p.abilities.flying, file::FLYING),
        ];
        let using = self.clicker.use_ticks();
        Frame {
            pos: [p.x, p.y, p.z],
            yaw: p.yaw,
            pitch: p.pitch,
            flags: flags
                .iter()
                .fold(0, |all, (on, flag)| all | if *on { *flag } else { 0 }),
            swing,
            using: using.map_or(0, |using| using.remaining.max(1)),
            slot: self.world.inventory.selected() as u8,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn zetten_replay_slots_are_the_ones_of_the_java_inventory() {
        assert_eq!([0, 8, 9, 35].map(window_slot), [36, 44, 9, 35]);
        assert_eq!([36, 37, 38, 39].map(window_slot), [8, 7, 6, 5]);
    }
}
