//! Toca um replay dentro do próprio jogo (`Playback` do ZETTEN em Java): um mundo de verdade, alimentado pelos pacotes
//! gravados em vez de um servidor. O personagem do jogo vira só a câmera; quem você era na partida é mais um jogador,
//! movido pelos `Frame`s. Um tick gravado = um tick do jogo.

use std::io;

use mako_protocol::Packet;
use mako_protocol::play::clientbound::JoinGame;
use mako_protocol::slot::read_slot;
use mako_world::entities::{
    FLAG_BURNING, FLAG_INVISIBLE, FLAG_SNEAKING, FLAG_USING_ITEM, META_HEALTH,
};
use mako_world::{Effects, Entity, FixedPos, ItemStack, MetaValue};

use super::recording::window_slot;
use super::*;
use crate::animation::Given;
use crate::replay::camera::FreeCamera;
use crate::replay::file::{self, Frame, Me, Reader, Record, Stats};
use crate::replay::info::Info;
use crate::replay::library::Entry;
use crate::replay::packets;
use crate::zetten_replay_player::{Do, Player as Screen, Shown, View};
use crate::zetten_replays::ReplaysScreen;

/// O número da câmera no mundo: nenhum servidor usa.
const CAMERA_ID: i32 = i32::MIN + 7;
/// Quanto tempo por quadro para pular na gravação: a tela continua respondendo.
const SLICE: Duration = Duration::from_millis(45);
const ITEMS: usize = 40;
const HANDS: usize = 9;
const MAX_TICKS: u32 = 10;
const MAX_LAG: f64 = 0.25;
const SPRINT_FLAG: u8 = 0x08;
const META_ABSORPTION: usize = 17;
/// Os dois jeitos de usar um item: comer e beber acabam, o resto não.
const EATING: i32 = 32;
const HOLDING: i32 = 72000;
const POTION: u16 = 373;
const MILK: u16 = 335;
const SPLASH: i16 = 16384;
const AIM_REACH: f64 = 120.0;
const AIM_ROOM: f64 = 0.3;

pub(super) struct Playback {
    reader: Reader,
    info: Info,
    who: Me,
    items: Vec<Option<ItemStack>>,
    stats: Stats,
    frame: Option<Frame>,
    tick: i32,
    target: Option<i32>,
    from: i32,
    errors: u32,
    joined: bool,
    restart: bool,
    paused: bool,
    closing: bool,
    /// Acabou de pular na gravação.
    landed: bool,
    /// O mouse estava preso antes de recomeçar o mundo.
    regrab: bool,
    first: bool,
    speed: f32,
    clock: f64,
    view: View,
    watching: String,
    watched: Option<i32>,
    camera: FreeCamera,
    hud: bool,
    orbiting: bool,
    orbit: [f32; 2],
    distance: f64,
    using: Option<mako_physics::UseTicks>,
    /// As poções de quem gravou, enquanto a câmera não está nos olhos dele.
    effects: Effects,
    effects_away: bool,
    /// Os seus cosméticos, se o replay é da conta que está jogando.
    worn: Option<Arc<locker::Loadout>>,
    saved: Perspective,
    screen: Screen,
}

/// O nome que a pessoa lê quando o arquivo não abre.
const BROKEN: &str = "Este replay não abre: o arquivo está com defeito.";

fn failed(text: impl Into<String>) -> anyhow::Error {
    anyhow::anyhow!(text.into())
}

/// Quem gravou vem logo no começo, mas depois da entrada no mundo, que já precisa saber. O primeiro pode ainda ser o do
/// mundo anterior: vale o último antes de você aparecer.
fn who_plays(reader: &mut Reader) -> io::Result<Option<Me>> {
    let mut who = None;
    for _ in 0..100_000 {
        match reader.next()? {
            Some(Record::Me(me)) => who = Some(me),
            Some(Record::Frame(Some(_))) if who.is_some() => break,
            Some(_) => {}
            None => break,
        }
    }
    Ok(who)
}

fn fixed([x, y, z]: [f64; 3]) -> FixedPos {
    let part = |v: f64| (v * 32.0).floor() as i32;
    FixedPos {
        x: part(x),
        y: part(y),
        z: part(z),
    }
}

fn turn(degrees: f32) -> i8 {
    ((degrees * 256.0 / 360.0).floor() as i32) as u8 as i8
}

fn use_time(item: u16, damage: i16) -> i32 {
    let drinks = item == MILK || item == POTION && damage & SPLASH == 0;
    if drinks || mako_physics::is_food(item) {
        EATING
    } else {
        HOLDING
    }
}

impl Playback {
    fn open(entry: &Entry, saved: Perspective) -> io::Result<Self> {
        let mut reader = Reader::open(&entry.path)?;
        let info = reader.info.clone().clean();
        let who = who_plays(&mut reader)?.unwrap_or_else(|| Me {
            entity_id: CAMERA_ID + 1,
            uuid: u128::from(std::process::id()) << 64 | info.at as u64 as u128,
            name: if info.player.is_empty() {
                "Replay".into()
            } else {
                info.player.clone()
            },
            skin_parts: 0x7F,
        });
        Ok(Self {
            reader,
            watching: who.name.clone(),
            who,
            items: vec![None; ITEMS],
            stats: Stats::default(),
            frame: None,
            tick: 0,
            target: Some(info.start.max(1)),
            info,
            from: 0,
            errors: 0,
            joined: false,
            restart: true,
            paused: false,
            closing: false,
            landed: false,
            regrab: false,
            first: true,
            speed: 1.0,
            clock: 0.0,
            view: View::Eyes,
            watched: None,
            camera: FreeCamera::default(),
            hud: true,
            orbiting: false,
            orbit: [0.0; 2],
            distance: 4.0,
            using: None,
            effects: Effects::default(),
            effects_away: false,
            worn: None,
            saved,
            screen: Screen::default(),
        })
    }

    /// Quanto o mundo anda por segundo de verdade.
    fn rate(&self) -> f32 {
        if self.paused || self.target.is_some() {
            0.0
        } else {
            self.speed
        }
    }

    fn partial(&self) -> f64 {
        (self.clock / TICK_SECONDS).clamp(0.0, 1.0)
    }

    /// A câmera está nos olhos de quem?
    fn eyes(&self) -> Option<i32> {
        self.watched.filter(|_| self.view == View::Eyes)
    }

    fn eyes_of_mine(&self) -> bool {
        self.eyes() == Some(self.who.entity_id)
    }

    /// O HUD do jogo só faz sentido pelos seus olhos: dos outros o servidor não conta a vida nem os itens.
    fn shows_hud(&self) -> bool {
        self.hud && self.target.is_none() && self.eyes_of_mine()
    }

    fn progress(&self) -> f32 {
        match self.target {
            None => 1.0,
            Some(_) if self.restart => 0.0,
            Some(target) => {
                let whole = (target - self.from).max(1) as f32;
                // Nunca cheia enquanto falta alguma coisa.
                ((self.tick - self.from) as f32 / whole).clamp(0.0, 0.999)
            }
        }
    }

    fn seek(&mut self, to: i32) {
        let to = to.min(self.info.ticks).max(self.info.start).max(1);
        if to == self.tick && self.target.is_none() {
            return;
        }
        if to < self.tick {
            self.restart = true;
        }
        self.from = if self.restart { 0 } else { self.tick };
        self.target = Some(to);
    }

    fn pause(&mut self, pause: bool) {
        if !pause && self.tick >= self.info.ticks {
            // No fim, "tocar" é de novo.
            self.seek(self.info.start);
        }
        self.paused = pause;
    }

    fn scroll(&mut self, steps: i32) {
        match self.view {
            View::Free => self.camera.faster(steps),
            View::Follow => {
                self.distance = (self.distance * 1.15f64.powi(-steps)).clamp(1.5, 24.0);
            }
            View::Eyes => {}
        }
    }

    fn turn(&mut self, yaw: f32, pitch: f32) {
        match self.view {
            View::Free => self.camera.turn(yaw, pitch),
            View::Follow => {
                self.orbiting = true;
                self.orbit[0] += yaw;
                self.orbit[1] = (self.orbit[1] + pitch).clamp(-90.0, 90.0);
            }
            View::Eyes => {}
        }
    }
}

impl App {
    /// Um replay está na tela? Nada do que acontece nele é de um servidor.
    pub(super) fn in_replay(&self) -> bool {
        self.playback.is_some() || self.net.as_ref().is_some_and(NetSession::is_replay)
    }

    pub(super) fn replay_rate(&self) -> f32 {
        self.playback.as_ref().map_or(1.0, |play| play.rate())
    }

    /// Quem não aparece: o corpo de quem você está vendo pelos olhos.
    pub(super) fn replay_hides(&self) -> Option<i32> {
        self.playback.as_ref()?.eyes()
    }

    pub(super) fn replay_hud(&self) -> bool {
        self.playback.as_ref().is_none_or(|play| play.shows_hud())
    }

    /// Quem a câmera vê pelos olhos: a mão na tela é dele.
    pub(super) fn replay_hand(&self) -> Option<(u128, f32, Option<mako_physics::UseTicks>)> {
        let play = self.playback.as_ref()?;
        let id = play.eyes()?;
        let EntityKind::Player { uuid } = self.world.entities.get(id)?.kind else {
            return None;
        };
        let sample = self.animator.get(id)?.sample(play.partial() as f32);
        Some((uuid, sample.swing, play.using))
    }

    // ---- abrir e fechar

    /// Abre a lista dos replays.
    pub(super) fn open_replays(&mut self) {
        let on = self.mods.active(mako_mods::REPLAY);
        self.replays_screen = Some(ReplaysScreen::new(recording::folder(), on));
        self.set_grab(false);
    }

    /// Assiste a um replay; se havia um mundo aberto, você sai dele.
    pub(super) fn watch_replay(&mut self, entry: &Entry) {
        if self.playback.is_some() {
            return;
        }
        let play = match Playback::open(entry, self.perspective) {
            Ok(play) => play,
            Err(error) => {
                log::warn!("Replay não abre: {}: {error}", entry.path.display());
                self.notice(BROKEN);
                return;
            }
        };
        self.mod_menu.finish_edit(&self.mods);
        if self.in_game {
            self.leave_game(Page::Title);
        }
        self.mod_menu.close();
        self.replays_screen = None;
        self.playback = Some(Box::new(play));
    }

    fn end_playback(&mut self, play: &Playback) {
        self.set_grab(false);
        self.leave_game(Page::Title);
        self.perspective = play.saved;
        self.open_replays();
    }

    /// Um quadro do replay, no lugar da rede e da física.
    pub(super) fn step_playback(&mut self, elapsed: f32) {
        let Some(mut play) = self.playback.take() else {
            return;
        };
        if play.closing {
            self.end_playback(&play);
            return;
        }
        match self.play_frame(&mut play, elapsed) {
            Ok(()) => self.playback = Some(play),
            Err(error) => {
                log::error!("Replay: não deu para continuar: {error:#}");
                self.end_playback(&play);
                self.notice(BROKEN);
            }
        }
    }

    fn play_frame(&mut self, play: &mut Playback, elapsed: f32) -> Result<()> {
        let mine = play.who.name.eq_ignore_ascii_case(&self.options.name);
        play.worn = mine.then(locker::worn);
        if play.target.is_some() {
            if play.restart {
                self.begin_playback(play)?;
            }
            self.jump(play)?;
        }
        if play.target.is_none() && !play.paused {
            play.clock += f64::from(elapsed).clamp(0.0, MAX_LAG) * f64::from(play.speed);
            let mut ticks = 0;
            while play.clock >= TICK_SECONDS {
                play.clock -= TICK_SECONDS;
                ticks += 1;
                if ticks > MAX_TICKS || !self.tick_playback(play)? {
                    play.clock = 0.0;
                    break;
                }
            }
        }
        if play.first {
            return Ok(());
        }
        self.aim_playback(play, f64::from(elapsed));
        self.animator.set_partial(play.partial());
        self.sim.watch(play.partial());
        Ok(())
    }

    /// Mundo novo, do começo da gravação.
    fn begin_playback(&mut self, play: &mut Playback) -> Result<()> {
        play.restart = false;
        // A tela de jogo recomeça, mas o mouse continua como estava.
        play.regrab |= self.grabbed;
        self.reset_world();
        self.net = Some(NetSession::replay(play.who.uuid, play.info.server.clone()));
        self.server = None;
        self.enter_game();
        self.hud.server_ui.set_local_name(&play.who.name);
        play.reader.rewind()?;
        (play.tick, play.from, play.clock) = (0, 0, 0.0);
        play.joined = false;
        play.watched = None;
        play.frame = None;
        play.stats = Stats::default();
        play.items.fill(None);
        play.effects = Effects::default();
        play.effects_away = false;
        Ok(())
    }

    fn jump(&mut self, play: &mut Playback) -> Result<()> {
        let end = Instant::now() + SLICE;
        while play.target.is_some_and(|target| play.tick < target) {
            if !self.advance_playback(play, true)? {
                break;
            }
            if play.tick % 20 == 0 {
                self.playback_network(play)?;
            }
            if Instant::now() > end {
                return self.playback_network(play);
            }
        }
        self.playback_network(play)?;
        play.target = None;
        self.land(play)
    }

    /// Chegou: arruma o que normalmente se acerta em alguns ticks.
    fn land(&mut self, play: &mut Playback) -> Result<()> {
        if !play.joined {
            return Err(failed("a gravação não tem um mundo"));
        }
        self.animator.clear();
        self.animator.track(&self.world.entities);
        for _ in 0..4 {
            self.world.entities.tick_smoothing();
        }
        self.place(play, true);
        self.animator.step(&self.world.entities);
        self.particles.clear();
        self.sounds.reset();
        self.hud.server_ui.titles = Default::default();
        play.clock = 0.0;
        play.landed = true;
        if std::mem::take(&mut play.regrab) {
            self.set_grab(true);
        }
        if play.first {
            play.first = false;
            play.view = View::Eyes;
        }
        self.after_tick(play);
        Ok(())
    }

    // ---- andar na gravação

    fn tick_playback(&mut self, play: &mut Playback) -> Result<bool> {
        let going = match self.advance_playback(play, false) {
            Ok(going) => going,
            Err(error) => {
                log::warn!("Replay: parte do arquivo não abre: {error:#}");
                false
            }
        };
        self.playback_network(play)?;
        if !going {
            play.paused = true;
            return Ok(false);
        }
        self.place(play, false);
        self.tick_playback_world(play);
        self.animator.step(&self.world.entities);
        self.after_tick(play);
        Ok(true)
    }

    /// Lê até o próximo tick; `false` no fim da gravação.
    fn advance_playback(&mut self, play: &mut Playback, skipping: bool) -> Result<bool> {
        loop {
            match play.reader.next()? {
                None => return Ok(false),
                Some(Record::Packet(raw)) => self.replay_packet(play, &raw, skipping),
                Some(Record::Item(slot, raw)) => {
                    if let Some(item) = play.items.get_mut(usize::from(slot)) {
                        *item = read_slot(&mut raw.as_slice())?;
                    }
                }
                Some(Record::Stats(stats)) => play.stats = stats,
                Some(Record::Me(me)) => {
                    if me.entity_id != play.who.entity_id {
                        self.playback_network(play)?;
                        self.world.entities.remove(play.who.entity_id);
                    }
                    if let Some(net) = &mut self.net {
                        net.set_body(me.entity_id);
                    }
                    self.world
                        .entities
                        .set_skin_parts(me.entity_id, me.skin_parts);
                    play.who = me;
                }
                Some(Record::Frame(frame)) => {
                    play.tick += 1;
                    play.frame = frame;
                    if play.frame.is_some() {
                        self.body(play)?;
                    }
                    return Ok(true);
                }
                Some(Record::Mark(..) | Record::Keep) => {}
            }
        }
    }

    fn replay_packet(&mut self, play: &mut Playback, raw: &[u8], skipping: bool) {
        let Some(id) = packets::id(raw) else { return };
        if packets::dropped(id) || id == packets::RESPAWN || skipping && packets::moment(id) {
            return;
        }
        if id != packets::JOIN && !play.joined {
            return;
        }
        // Cama, modo de jogo, créditos e demo são da câmera, não da gravação.
        if id == packets::GAME_STATE && matches!(raw.get(1), Some(0 | 3..=5)) {
            return;
        }
        let Some(net) = &mut self.net else { return };
        let done = if id == packets::JOIN {
            JoinGame::decode(raw)
                .and_then(|join| {
                    JoinGame {
                        entity_id: CAMERA_ID,
                        gamemode: 3,
                        reduced_debug_info: false,
                        ..join
                    }
                    .encode()
                })
                .map_err(anyhow::Error::from)
                .and_then(|raw| net.feed(&raw))
                .map(|()| play.joined = true)
        } else {
            net.feed(raw)
        };
        // O jogo também segue em frente quando um pacote dá erro.
        if let Err(error) = done {
            play.errors += 1;
            if play.errors <= 5 {
                log::warn!("Replay: pacote {id:#04x} ignorado: {error:#}");
            }
        }
    }

    /// Faz valer os pacotes lidos. As poções são de quem gravou, mesmo com a câmera em outro lugar.
    fn playback_network(&mut self, play: &mut Playback) -> Result<()> {
        self.swap_effects(play);
        let done = self.update_network();
        self.swap_effects(play);
        done
    }

    fn swap_effects(&mut self, play: &mut Playback) {
        if play.effects_away {
            std::mem::swap(&mut self.world.effects, &mut play.effects);
        }
    }

    fn show_effects(&mut self, play: &mut Playback, show: bool) {
        if show == play.effects_away {
            std::mem::swap(&mut self.world.effects, &mut play.effects);
            play.effects_away = !show;
        }
    }

    // ---- você, como personagem

    /// O seu personagem existe no mundo? (nasce de novo se morreu e sumiu)
    fn body(&mut self, play: &mut Playback) -> Result<()> {
        let id = play.who.entity_id;
        if !play.joined || self.world.entities.get(id).is_some() || play.stats.health <= 0.0 {
            return Ok(());
        }
        // A entrada no mundo pode ainda estar na fila.
        self.playback_network(play)?;
        let Some(frame) = play.frame else {
            return Ok(());
        };
        let kind = EntityKind::Player {
            uuid: play.who.uuid,
        };
        let entity = Entity::new(kind, fixed(frame.pos), turn(frame.yaw), turn(frame.pitch));
        if !self.world.entities.spawn(id, entity) {
            return Ok(());
        }
        self.world.entities.set_skin_parts(id, play.who.skin_parts);
        if let Some(net) = &mut self.net {
            net.set_body(id);
        }
        self.animator.track(&self.world.entities);
        self.place(play, true);
        play.watched = None;
        Ok(())
    }

    /// Para onde você vai neste tick, e com o quê.
    fn place(&mut self, play: &Playback, now: bool) {
        let (Some(frame), id) = (play.frame, play.who.entity_id) else {
            return;
        };
        let Some(entity) = self.world.entities.get(id) else {
            return;
        };
        let mut flags = entity.flags
            & !(FLAG_BURNING | FLAG_SNEAKING | SPRINT_FLAG | FLAG_USING_ITEM | FLAG_INVISIBLE);
        for (flag, on) in [
            (FLAG_BURNING, frame.has(file::FIRE)),
            (FLAG_SNEAKING, frame.has(file::SNEAK)),
            (SPRINT_FLAG, frame.has(file::SPRINT)),
            (FLAG_USING_ITEM, frame.using > 0),
            (FLAG_INVISIBLE, frame.has(file::INVISIBLE)),
        ] {
            flags |= if on { flag } else { 0 };
        }
        let entities = &mut self.world.entities;
        let (yaw, pitch) = (turn(frame.yaw), turn(frame.pitch));
        let ground = frame.has(file::GROUND);
        entities.teleport(id, fixed(frame.pos), yaw, pitch, ground);
        entities.head_look(id, yaw);
        entities.set_flags(id, flags);
        if play.stats.health > 0.0 {
            let health = MetaValue::Float(play.stats.health);
            entities.apply_meta(id, META_HEALTH as u8, health);
        }
        let absorption = MetaValue::Float(play.stats.absorption);
        entities.apply_meta(id, META_ABSORPTION as u8, absorption);
        let held = usize::from(frame.slot).min(HANDS - 1);
        for (slot, item) in std::iter::once(held).chain(36..ITEMS).enumerate() {
            let worn = play.items[item].as_ref().map(Worn::from_stack);
            entities.set_equipment(id, slot as i16, worn);
        }
        let Some(motion) = self.animator.get_mut(id) else {
            return;
        };
        if play.stats.health > 0.0 {
            motion.revive();
        }
        let given = Given {
            pos: frame.pos,
            yaw: frame.yaw,
            pitch: frame.pitch,
            swing: frame.swing,
        };
        // Teleporte: aparece lá, não desliza.
        let far = motion
            .sample(1.0)
            .exact
            .distance_squared(DVec3::from(frame.pos))
            > 64.0;
        motion.give(given, now || far);
    }

    /// Depois do tick: a câmera em primeira pessoa igual à de quem ela vê.
    fn after_tick(&mut self, play: &mut Playback) {
        play.watched = self.replay_find(play, &play.watching);
        self.wear_eyes(play);
    }

    /// Primeira pessoa: o que a câmera segura e como ela balança.
    fn wear_eyes(&mut self, play: &mut Playback) {
        let seen = play.eyes();
        let mine = play.eyes_of_mine();
        self.free_fly = seen.is_none();
        self.gamemode = match seen {
            None => 3,
            Some(_) if mine => play.stats.gamemode & 7,
            Some(_) => 0,
        };
        self.show_effects(play, mine);
        let player = &mut self.sim.player;
        player.set_gamemode(self.gamemode);
        player.abilities.flying = false;
        player.fall_distance = 0.0;
        (player.motion_x, player.motion_y, player.motion_z) = (0.0, 0.0, 0.0);

        let inventory = &mut self.world.inventory;
        for (slot, item) in play.items.iter().enumerate() {
            let item = item.as_ref().filter(|_| mine);
            let at = window_slot(slot);
            if inventory.slot(at) != item {
                inventory.set_slot(at, item.cloned());
            }
        }
        let selected = play.frame.map_or(0, |frame| frame.slot).min(8);
        inventory.select(if mine { selected } else { 0 });
        if mine {
            let stats = play.stats;
            self.health = Some(stats.health.max(0.5));
            self.absorption = stats.absorption;
            self.experience = Some((stats.xp, stats.level));
            self.sim.player.food_level = i32::from(stats.food);
            let now = Instant::now();
            for effect in self.world.effects.iter() {
                self.potions
                    .applied(effect.id, effect.amplifier, effect.duration, now);
            }
        } else {
            self.health = Some(MAX_HEALTH);
            self.absorption = 0.0;
        }

        let found = seen.and_then(|id| {
            Some((
                id,
                self.world.entities.get(id)?.clone(),
                *self.animator.get(id)?,
            ))
        });
        let Some((id, entity, motion)) = found else {
            play.using = None;
            self.own_burning = false;
            self.particles.own_potion.invisible = false;
            self.view_bob.reset();
            self.view_hurt.reset();
            self.sim.player.sneaking = false;
            self.sim.player.sprinting = false;
            self.sim.player.on_ground = false;
            self.fov_ease = FovEase::default();
            return;
        };
        let held = entity.equipment[SLOT_HELD].clone();
        let left = match (&held, play.frame) {
            (Some(_), Some(frame)) if mine => frame.using,
            (Some(worn), _) if entity.is_using_item() => {
                let spent = self.use_draw.get(&id).copied().unwrap_or(0.0) as i32;
                (use_time(worn.item, worn.damage) - spent).max(1)
            }
            _ => 0,
        };
        play.using = held.as_ref().filter(|_| left > 0).map(|worn| {
            let max = use_time(worn.item, worn.damage).max(left);
            mako_physics::UseTicks {
                remaining: left,
                max,
            }
        });
        self.own_burning = entity.is_burning();
        self.particles.own_potion.invisible = entity.is_invisible();
        self.view_hurt.follow(motion.hurt_ticks());

        let step = motion.velocity();
        let moved = step.x.hypot(step.z);
        let walking = entity.on_ground && moved < 2.0;
        let player = &mut self.sim.player;
        player.sneaking = entity.is_sneaking();
        player.on_ground = entity.on_ground;
        let sprinting = entity.flags & SPRINT_FLAG != 0;
        if mine {
            player.set_sprinting(sprinting);
        } else {
            player.sprinting = sprinting;
        }
        let mut walker = player.clone();
        (walker.sneaking, walker.spectator) = (false, false);
        walker.on_ground = walking;
        (walker.x, walker.z) = (walker.prev_x, walker.prev_z);
        if walking {
            walker.x += step.x;
            walker.z += step.z;
            (walker.motion_x, walker.motion_z) = (step.x * 0.546, step.z * 0.546);
        }
        self.view_bob.tick(&walker, false, false);

        // A abertura da câmera sai da velocidade de quem você vê.
        let visual = &self.mods.visual;
        let keep = |uuid| !visual.suppresses_fov(uuid);
        let speed = if mine {
            player.movement_speed.value_where(keep)
        } else {
            let known = self.net.as_ref().and_then(|net| net.speed_of(id));
            known.map_or(f64::from(player.abilities.walk_speed), |speed| {
                speed.value_where(keep)
            })
        };
        let bow = play
            .using
            .filter(|_| held.as_ref().is_some_and(|worn| worn.item == ITEM_BOW));
        let bow = bow.map(|ticks| ticks.max - ticks.remaining);
        self.fov_ease.tick(if self.game_options.dynamic_fov {
            fov::target(false, speed, player.abilities.walk_speed, bow)
        } else {
            1.0
        });

        let (yaw, pitch) = motion.look(1.0);
        self.hand.set_look(yaw, pitch);
        let slot = self.world.inventory.selected();
        let held = held.map(|worn| Carried { slot, worn });
        // Depois de um pulo, ou parado, a mão já está no lugar: não há ticks para ela subir.
        let ticks = if play.paused || std::mem::take(&mut play.landed) {
            8
        } else {
            1
        };
        for _ in 0..ticks {
            self.hand.tick(held.clone());
        }
    }

    /// O que o mundo faz sozinho a cada tick, como em `run_physics`.
    fn tick_playback_world(&mut self, play: &mut Playback) {
        self.swap_effects(play);
        self.world.effects.tick();
        self.swap_effects(play);
        let player = &self.sim.player;
        let at = [player.x, player.y, player.z];
        let rain = self.weather.view().rain;
        let overworld = self.dimension == Dimension::Overworld;
        self.world.inventory.tick_pop();
        self.needles.tick(&NeedleView {
            x: player.x,
            z: player.z,
            yaw: player.yaw,
            spawn: self.spawn_point,
            time: self.gameplay_day_time(),
            overworld,
        });
        self.world.breaks.tick();
        self.world.tick_moving(&mut self.broken);
        self.particles.hit_style = self.mods.visual.hit_particles;
        self.particles.tick(&self.world);
        for cue in self.particles.drain_cues() {
            self.sounds.named(cue.name, cue.at, cue.volume, cue.pitch);
        }
        self.particles.entity_effects(&self.world, player);
        let cell = at.map(|v| v.floor() as i32);
        mako_particles::ambient(&mut self.particles.system, &self.world, cell);
        if overworld {
            mako_particles::rain_splashes(
                &mut self.particles.system,
                &self.world,
                at,
                rain,
                self.game_options.fancy_graphics,
            );
        }
        self.world.tiles.tick();
        self.world.tiles.drain_sounds().for_each(drop);
        self.ambient_sounds.clear();
        let sounds = &mut self.sounds;
        self.ambient.tick(
            &self.world,
            at,
            rain,
            &mut || sounds.roll(),
            &mut self.ambient_sounds,
        );
        for sound in &self.ambient_sounds {
            self.sounds
                .named(sound.event, sound.at, sound.volume, sound.pitch);
        }
        self.world.entities.tick_smoothing();
        self.mesh_broken();
    }

    // ---- câmera

    fn aim_playback(&mut self, play: &mut Playback, seconds: f64) {
        if play.view == View::Free {
            let axis = |plus: Action, minus: Action| {
                f64::from(i8::from(self.replay_holds(play, plus)))
                    - f64::from(i8::from(self.replay_holds(play, minus)))
            };
            let wish = [
                axis(Action::Forward, Action::Back),
                axis(Action::Left, Action::Right),
                axis(Action::Jump, Action::Sneak),
            ];
            let boost = self.replay_holds(play, Action::Sprint);
            play.camera.fly(seconds, wish, boost);
            self.put_camera(play.camera.at, play.camera.yaw, play.camera.pitch);
            return;
        }
        // Longe demais ou morto: a câmera espera onde está.
        let Some(id) = play.watched else { return };
        let (Some(motion), Some(entity)) = (self.animator.get(id), self.world.entities.get(id))
        else {
            return;
        };
        let partial = play.partial() as f32;
        let mut eye = motion.sample(partial).exact;
        eye.y += f64::from(if entity.is_sneaking() {
            SNEAKING_EYE_HEIGHT
        } else {
            PLAYER_EYE_HEIGHT
        });
        let (yaw, pitch) = motion.look(partial);
        if play.view == View::Eyes {
            self.put_camera(eye.to_array(), yaw, pitch);
            return;
        }
        if !play.orbiting {
            // Atrás dele, virando com calma.
            let ease = 1.0 - (-seconds * 4.0).exp();
            let away = crate::animation::wrap_degrees(yaw - play.orbit[0]);
            play.orbit = [play.orbit[0] + away * ease as f32, 18.0];
        }
        let [around, above] = play.orbit.map(|angle| f64::from(angle).to_radians());
        let back = DVec3::new(
            around.sin() * above.cos(),
            above.sin(),
            -around.cos() * above.cos(),
        );
        let end = eye + back * play.distance;
        let hit = trace_any_block_point(
            &self.world,
            eye.to_array(),
            end.to_array(),
            &mut self.camera_scratch,
        );
        let distance = hit.map_or(play.distance, |hit| {
            (DVec3::from(hit).distance(eye) - 0.25).max(0.3)
        });
        let at = eye + back * distance;
        self.put_camera(at.to_array(), play.orbit[0], play.orbit[1]);
    }

    /// Os olhos da câmera neste ponto.
    fn put_camera(&mut self, eye: [f64; 3], yaw: f32, pitch: f32) {
        self.camera.set_eye(DVec3::from(eye));
        self.camera.yaw = camera_yaw(yaw);
        self.camera.pitch = camera_pitch(pitch);
        let player = &mut self.sim.player;
        let height = f64::from(player.eye_height());
        player.set_position(eye[0], eye[1] - height, eye[2]);
        (player.prev_x, player.prev_y, player.prev_z) = (player.x, player.y, player.z);
        player.set_rotation(yaw, pitch);
        player.head_yaw = yaw;
    }

    /// A tecla está apertada agora?
    fn replay_holds(&self, play: &Playback, action: Action) -> bool {
        match self.game_options.keys.get(action) {
            Bind::None => false,
            Bind::Mouse(_) => play.screen.holds(self.game_options.keys.get(action)),
            Bind::Key(key) => crate::keybinds::input_code(Some(key), None)
                .is_some_and(|code| self.held_codes.contains(&code)),
        }
    }

    /// O mouse mexeu, preso ao replay.
    pub(super) fn replay_mouse(&mut self, delta: (f64, f64)) {
        let f = self.game_options.sensitivity * 0.6 + 0.2;
        let k = f * f * f * 8.0 * 0.15;
        let up = if self.game_options.invert_mouse {
            -1.0
        } else {
            1.0
        };
        if let Some(play) = &mut self.playback {
            play.turn(delta.0 as f32 * k, delta.1 as f32 * k * up);
        }
    }

    // ---- quem se vê

    fn name_of(&self, id: i32) -> Option<&str> {
        match self.world.entities.get(id)?.kind {
            EntityKind::Player { uuid } => Some(&self.world.players.known(uuid)?.name),
            _ => None,
        }
    }

    fn replay_find(&self, play: &Playback, name: &str) -> Option<i32> {
        let own = play.who.entity_id;
        if name == play.who.name && self.world.entities.get(own).is_some() {
            return Some(own);
        }
        let mut ids = self.world.entities.iter().map(|(id, _)| *id);
        ids.find(|&id| self.name_of(id) == Some(name))
    }

    /// Os jogadores perto da câmera, com você na frente. Fora do TAB é um boneco do servidor (loja, holograma).
    fn replay_players(&self, play: &Playback) -> Vec<String> {
        let mut names: Vec<_> = self
            .world
            .entities
            .iter()
            .filter_map(|(_, entity)| match entity.kind {
                EntityKind::Player { uuid } => {
                    let mut listed = self.world.players.iter();
                    listed.find(|info| info.uuid == uuid)
                }
                _ => None,
            })
            .map(|info| info.name.clone())
            .filter(|name| *name != play.who.name)
            .collect();
        names.sort_by_cached_key(|name| (name.to_lowercase(), name.clone()));
        names.dedup();
        names.insert(0, play.who.name.clone());
        names
    }

    fn set_replay_view(&mut self, play: &mut Playback, view: View) {
        if view == View::Free && play.view != View::Free {
            let player = &self.sim.player;
            let eye = self.camera.eye().to_array();
            play.camera.put(eye, player.yaw, player.pitch);
        }
        play.watched = self.replay_find(play, &play.watching);
        if view == View::Follow && play.view != View::Follow {
            play.orbiting = false;
            let motion = play.watched.and_then(|id| self.animator.get(id));
            if let Some(motion) = motion {
                play.orbit[0] = motion.look(1.0).0;
            }
        }
        play.view = view;
        self.wear_eyes(play);
    }

    /// Escolhe o jogador que está no meio da tela.
    fn watch_aimed(&mut self, play: &mut Playback) {
        let eye = self.camera.eye();
        let end = eye + self.camera.forward().as_dvec3() * AIM_REACH;
        let mut best: Option<(f64, String)> = None;
        for (&id, entity) in self.world.entities.iter() {
            let mine = id == play.who.entity_id;
            if play.eyes() == Some(id) || entity.is_invisible() && !mine {
                continue;
            }
            let (Some(name), Some(motion)) = (self.name_of(id), self.animator.get(id)) else {
                continue;
            };
            let feet = motion.sample(play.partial() as f32).exact;
            let half = 0.3 + AIM_ROOM;
            let from = feet - DVec3::new(half, AIM_ROOM, half);
            let to = feet + DVec3::new(half, 1.8 + AIM_ROOM, half);
            let Some(near) = ray_box(eye, end, from, to) else {
                continue;
            };
            if best.as_ref().is_none_or(|(before, _)| near < *before) {
                best = Some((near, name.to_owned()));
            }
        }
        let Some((_, name)) = best else { return };
        play.watching = name;
        let view = match play.view {
            View::Free => View::Follow,
            other => other,
        };
        self.set_replay_view(play, view);
    }

    // ---- controles

    /// O que a tela do replay recebe; `true` = não é mais de ninguém.
    pub(super) fn playback_event(&mut self, event: &WindowEvent) -> bool {
        let Some(gfx) = &self.gfx else { return false };
        let (width, height) = gfx.renderer.size();
        let Some(mut play) = self.playback.take() else {
            return false;
        };
        let scale = self.gui_scale(width, height);
        let size = (width as f32 / scale, height as f32 / scale);
        let shown = self.replay_shown(&play);
        let screen = &mut play.screen;
        let mut asked = None;
        let taken = match event {
            WindowEvent::CursorMoved { position, .. } => {
                screen.set_cursor((position.x as f32 / scale, position.y as f32 / scale));
                screen.drag(&shown, size);
                false
            }
            WindowEvent::MouseInput { state, button, .. } => {
                let pressed = *state == ElementState::Pressed;
                if let Some(bind) = Bind::mouse(*button) {
                    screen.hold(bind, pressed);
                }
                asked = if pressed {
                    screen.press(*button, &shown, size)
                } else {
                    screen.release(*button)
                };
                true
            }
            WindowEvent::MouseWheel { delta, .. } => {
                let notches = wheel_notches(*delta);
                asked = (notches != 0).then(|| Do::Scroll(notches.signum()));
                true
            }
            WindowEvent::KeyboardInput { event, .. } => {
                if event.state == ElementState::Pressed
                    && let PhysicalKey::Code(code) = event.physical_key
                {
                    let input = crate::keybinds::input_code(Some(code), None);
                    let controls =
                        self.mod_key_named(mako_mods::REPLAY, "controls_key", input, true);
                    asked = screen.key(code, controls && !event.repeat, event.repeat, &shown);
                }
                true
            }
            WindowEvent::Focused(false) => {
                asked = self.grabbed.then_some(Do::Grab(false));
                false
            }
            _ => false,
        };
        if std::mem::take(&mut play.screen.clicked) {
            self.sounds.ui_click();
        }
        if let Some(asked) = asked {
            self.replay_do(&mut play, &shown.players, asked);
        }
        self.playback = Some(play);
        taken
    }

    fn replay_do(&mut self, play: &mut Playback, players: &[String], asked: Do) {
        match asked {
            Do::Seek(tick) => play.seek(tick),
            Do::Skip(seconds) => play.seek(play.tick + seconds * 20),
            Do::Pause => play.pause(!play.paused),
            Do::Speed(speed) => play.speed = speed,
            Do::View(view) => self.set_replay_view(play, view),
            Do::Hud => play.hud = !play.hud,
            Do::Neighbour(step) => {
                let at = players.iter().position(|name| *name == play.watching);
                let next = at.map_or(0, |at| {
                    (at as i32 + step).rem_euclid(players.len() as i32) as usize
                });
                if let Some(name) = players.get(next) {
                    play.watching.clone_from(name);
                    self.set_replay_view(play, play.view);
                }
            }
            Do::Grab(grab) => self.set_grab(grab),
            Do::Aim => self.watch_aimed(play),
            Do::Scroll(steps) => play.scroll(steps),
            Do::Close => play.closing = true,
        }
    }

    fn replay_shown(&self, play: &Playback) -> Shown {
        let bind = self.mods.config.key(mako_mods::REPLAY, "controls_key");
        Shown {
            name: play.info.name(),
            marks: play.info.marks.clone(),
            start: play.info.start,
            ticks: play.info.ticks,
            tick: play.tick,
            progress: play.progress(),
            paused: play.paused,
            speed: play.speed,
            view: play.view,
            hud: play.hud,
            players: self.replay_players(play),
            watching: play.watching.clone(),
            grabbed: self.grabbed,
            key: (!bind.is_empty())
                .then(|| crate::keybinds::bind_label(bind))
                .unwrap_or_default(),
        }
    }

    /// O que desenhar por cima do mundo; quem desenha é `draw_replay_player`, com a tela já emprestada.
    pub(super) fn replay_view(&self) -> Option<Shown> {
        Some(self.replay_shown(self.playback.as_ref()?))
    }
}

impl Playback {
    pub(super) fn draw(&mut self, ui: &mut mako_render::Ui, shown: &Shown, accent: u32) {
        self.screen.draw(ui, shown, accent);
    }
}

/// A que distância o segmento entra na caixa.
fn ray_box(from: DVec3, to: DVec3, low: DVec3, high: DVec3) -> Option<f64> {
    let step = to - from;
    let (mut near, mut far) = (0.0f64, 1.0f64);
    for axis in 0..3 {
        if step[axis].abs() < 1e-9 {
            if from[axis] < low[axis] || from[axis] > high[axis] {
                return None;
            }
            continue;
        }
        let a = (low[axis] - from[axis]) / step[axis];
        let b = (high[axis] - from[axis]) / step[axis];
        near = near.max(a.min(b));
        far = far.min(a.max(b));
    }
    (near <= far).then_some(near)
}

/// Os mods de tela que ainda fazem sentido num replay: os outros mostram o seu PC de agora, não a partida.
pub(super) const HUDS: [&str; 8] = [
    mako_mods::ARMOR_STATUS,
    mako_mods::BOSS_BAR,
    mako_mods::COORDINATES,
    mako_mods::DIRECTION,
    mako_mods::HELD_ITEM,
    mako_mods::POTION_STATUS,
    mako_mods::SCOREBOARD,
    mako_mods::TITLES,
];

/// O que um jogador do ZETTEN veste; no seu replay, você também é um deles.
pub(super) fn worn_by<'a>(
    playback: &'a Option<Box<Playback>>,
    online: &'a crate::zetten_online::Online,
    uuid: u128,
) -> Option<&'a Arc<locker::Loadout>> {
    playback
        .as_ref()
        .filter(|play| play.who.uuid == uuid)
        .and_then(|play| play.worn.as_ref())
        .or_else(|| online.worn_by(uuid))
}

/// Com `--smoke` e `ZETTEN_FOTO_REPLAY="arquivo.zrp;olhos;30;foto.png"` o jogo abre escondido, vai para os 30 segundos
/// do replay com essa câmera, tira a foto e fecha. Com `;corre` no fim, a foto sai com o replay andando; com `;limpo`, sem os
/// controles; com `;tab`, com a lista de jogadores aberta.
#[cfg(feature = "dev")]
pub(super) struct Photo {
    file: std::path::PathBuf,
    view: View,
    tick: i32,
    out: std::path::PathBuf,
    running: bool,
    clean: bool,
    tab: bool,
    /// Quadros parados no lugar certo: o mundo em volta aparece aos poucos.
    ready: u32,
}

#[cfg(feature = "dev")]
impl Photo {
    pub(super) fn wanted() -> Option<Self> {
        let wanted = std::env::var("ZETTEN_FOTO_REPLAY").ok()?;
        let parts: Vec<_> = wanted.split(';').collect();
        let &[file, view, seconds, out, ..] = &parts[..] else {
            return None;
        };
        Some(Self {
            file: file.into(),
            view: match view {
                "seguir" => View::Follow,
                "livre" => View::Free,
                _ => View::Eyes,
            },
            tick: seconds.parse::<i32>().ok()? * 20,
            out: out.into(),
            running: parts.contains(&"corre"),
            clean: parts.contains(&"limpo"),
            tab: parts.contains(&"tab"),
            ready: 0,
        })
    }
}

#[cfg(feature = "dev")]
impl App {
    pub(super) fn step_photo(&mut self) {
        const WAIT: u32 = 300;
        let Some(mut photo) = self.photo.take() else {
            return;
        };
        match self.playback.take() {
            None if photo.ready == 0 => {
                photo.ready = 1;
                match file::info(&photo.file) {
                    Ok(info) => self.watch_replay(&Entry {
                        path: photo.file.clone(),
                        info,
                        bytes: 0,
                    }),
                    Err(error) => log::error!("a foto não abre o replay: {error}"),
                }
            }
            None => log::error!("o replay da foto fechou"),
            Some(mut play) => {
                if play.first || play.target.is_some() {
                    // Ainda chegando.
                } else if photo.ready == 1 {
                    play.paused = !photo.running;
                    play.seek(play.info.start + photo.tick);
                    photo.ready = 2;
                } else {
                    if photo.ready == 2 {
                        self.set_replay_view(&mut play, photo.view);
                        if photo.clean {
                            play.screen.hide();
                        }
                        self.hud.server_ui.set_tab_down(photo.tab);
                    }
                    photo.ready += 1;
                }
                self.playback = Some(play);
            }
        }
        if photo.ready == WAIT {
            self.options.capture = Some(Capture::new(photo.out.clone()));
            self.capture_requested = true;
            self.request_screenshot();
        }
        self.photo = Some(photo);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::replay::library;

    fn app() -> App {
        let mut app = App::new(Options {
            smoke: true,
            checker: false,
            vsync: false,
            singleplayer: false,
            connect: None,
            name: "Tester".to_string(),
            capture: None,
            session: None,
            benchmark: None,
            backends: mako_render::backend_candidates(),
            record_packets: false,
            modern: false,
        });
        app.game_options = GameOptions::default();
        app.mods = Mods::new(mako_mods::ModConfig::default(), None);
        app
    }

    /// Até o pulo acabar.
    fn arrive(app: &mut App) {
        for _ in 0..4000 {
            app.step_playback(0.0);
            match &app.playback {
                Some(play) if play.target.is_none() && !play.first => return,
                Some(_) => {}
                None => panic!("o replay fechou sozinho"),
            }
        }
        panic!("o pulo não acabou");
    }

    fn play(app: &App) -> &Playback {
        app.playback.as_ref().expect("o replay está aberto")
    }

    /// Replays gravados pelo ZETTEN em Java: `ZETTEN_REPLAYS=pasta`.
    #[test]
    fn zetten_playback_plays_java_replays_from_start_to_end() {
        let Some(folder) = std::env::var_os("ZETTEN_REPLAYS") else {
            return;
        };
        let entries = library::list(std::path::Path::new(&folder));
        assert!(!entries.is_empty());
        for entry in &entries {
            let mut app = app();
            app.watch_replay(entry);
            arrive(&mut app);
            let started = Instant::now();
            assert_eq!(play(&app).tick, entry.info.start.max(1));
            assert_eq!(play(&app).view, View::Eyes);
            assert_eq!(play(&app).errors, 0, "pacotes com erro");
            let own = play(&app).who.entity_id;
            assert!(app.world.entities.get(own).is_some(), "sem corpo");
            assert_eq!(app.replay_hides(), Some(own));
            assert!(app.health.is_some_and(|health| health > 0.0));
            assert!(!app.game_focused());

            // Os olhos ficam exatamente onde a gravação diz.
            let frame = play(&app).frame.expect("você está no mundo");
            let eye = app.camera.eye();
            assert!((eye.x - frame.pos[0]).abs() < 1e-6 && (eye.z - frame.pos[2]).abs() < 1e-6);

            let mut seen = 0;
            let mut held = 0;
            while !play(&app).paused {
                app.playback.as_mut().unwrap().speed = 8.0;
                app.step_playback(0.05);
                seen = seen.max(app.world.entities.iter().count());
                held += usize::from(app.world.inventory.held().is_some());
            }
            assert!(play(&app).tick >= entry.info.ticks - 1);
            assert_eq!(play(&app).errors, 0, "pacotes com erro");
            println!(
                "quadros: {} ticks em {:.1?}, até {seen} no mundo, {held} passos com item na mão",
                play(&app).tick,
                started.elapsed(),
            );

            // Voltar recomeça do zero; as outras câmeras não mexem no relógio.
            let middle = (entry.info.start.max(1) + entry.info.ticks) / 2;
            app.playback.as_mut().unwrap().seek(middle);
            arrive(&mut app);
            assert_eq!(play(&app).tick, middle);
            for view in [View::Follow, View::Free] {
                let mut play = app.playback.take().unwrap();
                app.set_replay_view(&mut play, view);
                app.playback = Some(play);
                app.step_playback(0.05);
                assert!(app.free_fly && app.gamemode == 3);
                assert_eq!(app.replay_hides(), None);
                assert!(!app.replay_hud());
            }
            let players = app.replay_players(play(&app));
            assert_eq!(players[0], play(&app).who.name);

            app.playback.as_mut().unwrap().closing = true;
            app.step_playback(0.0);
            assert!(app.playback.is_none() && !app.in_game && app.net.is_none());
            assert!(app.replays_screen.is_some());
        }
    }

    #[test]
    fn zetten_playback_refuses_a_broken_file() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("a.zrp");
        std::fs::write(&path, b"isto nao e um replay").unwrap();
        let mut app = app();
        app.watch_replay(&Entry {
            path,
            info: Info::default(),
            bytes: 20,
        });
        assert!(app.playback.is_none() && app.notice.is_some());
    }

    #[test]
    fn zetten_playback_aim_finds_the_box_in_front() {
        let (from, to) = (DVec3::ZERO, DVec3::new(0.0, 0.0, 10.0));
        let low = DVec3::new(-1.0, -1.0, 4.0);
        let high = DVec3::new(1.0, 1.0, 5.0);
        assert_eq!(ray_box(from, to, low, high), Some(0.4));
        assert_eq!(ray_box(from, -to, low, high), None);
    }
}
