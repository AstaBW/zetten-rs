//! Os emotes do jogador: qual está tocando, a câmera dele, a prévia da tela de cosméticos e a roda de escolher.
//!
//! Igual ao `EmotesModule` e à `EmoteWheelScreen` do Java. A pose e os efeitos ficam em `mako_render::zetten::emote`.

use std::collections::HashMap;
use std::f32::consts::{PI, TAU};
use std::path::PathBuf;
use std::time::{Duration, Instant};

use mako_client_cosmetics::zetten_locker as locker;
use mako_mods::FreeLook;
use mako_protocol::play::particle::Particle;
use mako_render::Ui;
use mako_render::zetten::emote::{Cue, Emote, Moment};

use crate::particles::ParticleEvent;
use crate::zetten_ui as z;

const FIREWORKS_SPARK: i32 = 3;
/// Um som mais atrasado do que isto não toca mais.
const LATE: f32 = 0.25;
/// Depois disto a música já não bateria com os passos.
const SONG_LATE: f32 = 0.4;
/// Pausa entre uma volta e outra da prévia.
const REST: f32 = 0.6;
/// Soltar ou apertar a tecla de novo só vale depois disto.
const HOLD: Duration = Duration::from_millis(150);
const MAX_FILE: u64 = 4 * 1024 * 1024;

#[derive(Debug, Clone, Copy)]
struct Playing {
    emote: Emote,
    since: Instant,
    /// Até onde os sons já tocaram.
    heard: f32,
    sung: bool,
}

/// O que o jogo tem que tocar agora.
#[derive(Debug, Default)]
pub struct Heard {
    pub cues: Vec<Cue>,
    /// A música deste emote começa.
    pub song: Option<Emote>,
    /// A música que tocava some.
    pub silence: bool,
}

#[derive(Debug, Default)]
pub struct Emotes {
    playing: Option<Playing>,
    preview: Option<(Emote, Instant)>,
    /// A música deste emote está tocando, ou tem que parar.
    singing: bool,
    silence: bool,
    /// A câmera livre do emote, na frente do jogador.
    pub camera: FreeLook,
    pub wheel: Option<Wheel>,
}

impl Emotes {
    /// Começa um emote de quem olha para `player_yaw`.
    pub fn begin(&mut self, emote: Emote, player_yaw: f32, now: Instant) {
        self.hush();
        self.playing = Some(Playing {
            emote,
            since: now,
            heard: -1.0,
            sung: false,
        });
        let side = emote.camera_yaw();
        let front = side == 180.0;
        if !front {
            self.camera.end();
        }
        self.camera
            .begin(player_yaw + side, if front { 12.0 } else { 7.0 });
    }

    fn hush(&mut self) {
        self.silence |= std::mem::take(&mut self.singing);
    }

    pub fn end(&mut self) {
        self.hush();
        self.playing = None;
        self.camera.end();
    }

    /// Fora de um mundo não há emote nem roda.
    pub fn leave(&mut self) {
        self.end();
        self.wheel = None;
    }

    /// O emote que o jogador começou, sem contar a prévia, e quando.
    pub fn current(&self) -> Option<(Emote, Instant)> {
        self.playing.map(|playing| (playing.emote, playing.since))
    }

    /// A música do próprio emote está tocando?
    pub fn is_singing(&self) -> bool {
        self.singing
    }

    /// O corpo vira para onde o jogador olha?
    pub fn faces_forward(&self) -> bool {
        self.playing.is_some_and(|playing| playing.emote.facing())
    }

    /// Encerra o que já acabou e diz o que tocar; com uma tela aberta (`quiet`) os sons passam em silêncio.
    pub fn advance(&mut self, now: Instant, quiet: bool) -> Heard {
        let mut heard = Heard {
            silence: std::mem::take(&mut self.silence),
            ..Heard::default()
        };
        let Some(playing) = &mut self.playing else {
            return heard;
        };
        let at = now.saturating_duration_since(playing.since).as_secs_f32();
        if at > playing.emote.seconds() {
            self.end();
            return heard;
        }
        if !quiet {
            heard.cues = playing.emote.cues(playing.heard.max(at - LATE), at);
        }
        playing.heard = at;
        if !playing.sung {
            playing.sung = true;
            heard.song = Some(playing.emote).filter(|_| at <= SONG_LATE);
            self.singing = heard.song.is_some();
        }
        heard
    }

    /// Acompanha o emote que o mouse experimenta na tela de cosméticos.
    pub fn follow_preview(&mut self, now: Instant) {
        let tried = locker::tried().and_then(|item| Emote::of(item.id));
        if tried != self.preview.map(|(emote, _)| emote) {
            self.preview = tried.map(|emote| (emote, now));
        }
        if let Some((emote, since)) = &mut self.preview {
            let at = now.saturating_duration_since(*since).as_secs_f32();
            if at > emote.seconds() + REST {
                *since = now;
            }
            // Como no Java, experimentar um emote encerra o que estava tocando.
            self.end();
        }
    }

    /// O emote que o corpo mostra agora: a prévia, ou o que está tocando.
    pub fn moment(&self, now: Instant) -> Option<Moment> {
        let playing = self.playing.map(|playing| (playing.emote, playing.since));
        let (emote, since) = self.preview.or(playing)?;
        let seconds = now.saturating_duration_since(since).as_secs_f32();
        (seconds <= emote.seconds()).then_some(Moment { emote, seconds })
    }
}

/// Os brilhos que saem da coroa do Rei da Dança.
pub fn sparks([x, y, z]: [f64; 3]) -> Vec<ParticleEvent> {
    (0..16)
        .map(|i| {
            let (sin, cos) = (i as f32 * TAU / 16.0).sin_cos();
            ParticleEvent::Packet(Particle {
                id: FIREWORKS_SPARK,
                long_distance: false,
                position: [
                    x as f32 + cos * 0.35,
                    y as f32 + 2.05,
                    z as f32 + sin * 0.35,
                ],
                // Sem quantidade, o deslocamento é a velocidade.
                offset: [cos * 0.07, 0.06 + (i % 3) as f32 * 0.03, sin * 0.07],
                speed: 1.0,
                count: 0,
                data: [0; 2],
            })
        })
        .collect()
}

/// A música própria de um emote, se ela estiver na pasta dos cosméticos.
pub fn song(emote: Emote) -> Option<Vec<u8>> {
    if emote != Emote::Treino {
        return None;
    }
    read(&format!("sons/{}.ogg", emote.id()))
}

fn read(file: &str) -> Option<Vec<u8>> {
    let path: PathBuf = mako_mods::config_dir()?.join("cosmeticos").join(file);
    if std::fs::metadata(&path).ok()?.len() > MAX_FILE {
        return None;
    }
    std::fs::read(path).ok()
}

/// O desenho branco do emote. É lido uma vez só e fica na memória até o jogo fechar, como os outros ícones.
fn icon_of(id: &str) -> &'static [u8] {
    use std::sync::{Mutex, PoisonError};
    static ICONS: Mutex<Option<HashMap<String, &'static [u8]>>> = Mutex::new(None);
    let mut icons = ICONS.lock().unwrap_or_else(PoisonError::into_inner);
    let icons = icons.get_or_insert_default();
    if let Some(icon) = icons.get(id) {
        return icon;
    }
    let icon = match locker::find(id).and_then(|item| read(&format!("icones/{}.png", item.id))) {
        Some(png) => &*Box::leak(png.into_boxed_slice()),
        None => z::icons::EMOTES,
    };
    icons.insert(id.to_owned(), icon);
    icon
}

/// O que a roda decidiu com uma tecla ou um clique.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Pick {
    Stay,
    Close,
    Choose(Emote),
}

/// A roda: aponte e clique, ou segure a tecla, aponte e solte.
#[derive(Debug, Clone)]
pub struct Wheel {
    emotes: Vec<Emote>,
    opened: Instant,
    cursor: Option<(f32, f32)>,
    /// A tecla que abriu continua apertada.
    holding: bool,
}

impl Wheel {
    pub fn new(now: Instant) -> Self {
        Self {
            emotes: locker::worn()
                .wheel()
                .iter()
                .filter_map(|id| Emote::of(id))
                .collect(),
            opened: now,
            cursor: None,
            holding: true,
        }
    }

    /// O mouse, nas medidas do menu.
    pub fn set_cursor(&mut self, at: (f32, f32)) {
        self.cursor = Some(at);
    }

    fn radius((w, h): (f32, f32)) -> f32 {
        (w.min(h) * 0.3).clamp(64.0, 118.0)
    }

    /// Qual emote o mouse aponta, pela direção a partir do meio.
    fn hovered(&self, size: (f32, f32), r: f32) -> Option<usize> {
        let (x, y) = self.cursor?;
        let (dx, dy) = (x - size.0 / 2.0, y - size.1 / 2.0);
        let far = dx.hypot(dy);
        if self.emotes.is_empty() || far < r * 0.3 || far > r + 60.0 {
            return None;
        }
        let step = TAU / self.emotes.len() as f32;
        let turn = dy.atan2(dx) + PI / 2.0;
        let sector = ((turn + step / 2.0) / step).floor() as i32;
        Some(sector.rem_euclid(self.emotes.len() as i32) as usize)
    }

    fn chosen(&self, size: (f32, f32)) -> Option<Pick> {
        let at = self.hovered(size, Self::radius(size))?;
        Some(Pick::Choose(self.emotes[at]))
    }

    /// Clique com o botão esquerdo; fora dos emotes fecha.
    pub fn click(&self, size: (f32, f32)) -> Pick {
        self.chosen(size).unwrap_or(Pick::Close)
    }

    /// A tecla da roda, apertada de novo ou solta.
    pub fn key(&mut self, pressed: bool, size: (f32, f32), now: Instant) -> Pick {
        let late = now.saturating_duration_since(self.opened) > HOLD;
        if pressed {
            return if late { Pick::Close } else { Pick::Stay };
        }
        let held = std::mem::take(&mut self.holding);
        self.chosen(size)
            .filter(|_| held && late)
            .unwrap_or(Pick::Stay)
    }

    pub fn draw(&self, ui: &mut Ui, now: Instant) {
        let size = ui.size();
        let (cx, cy) = (size.0 / 2.0, size.1 / 2.0);
        let t = if z::is_moving() {
            let at = now.saturating_duration_since(self.opened).as_secs_f32();
            z::Curve::Quart.at((at / z::SLOW).min(1.0))
        } else {
            1.0
        };
        let dim = z::with_alpha(0x05_0507, (110.0 * t).round() as u32);
        ui.rect(0.0, 0.0, size.0, size.1, z::argb(dim), 0.0);
        let start = ui.vertex_count();
        let r = Self::radius(size) * (0.85 + 0.15 * t);
        disc(ui, (cx, cy), r + 26.0, 0xe00e_0e11);
        ring(ui, (cx, cy), r + 26.0, 0x30ff_ffff);
        disc(ui, (cx, cy), r * 0.42, 0xff15_1518);
        ring(ui, (cx, cy), r * 0.42, 0x1cff_ffff);
        if self.emotes.is_empty() {
            z::text_centered(ui, cx, cy - 10.0, "Roda vazia", z::TEXT);
            let hint = z::ellipsize(ui, "Equipe emotes em Cosméticos", (r * 1.6).round());
            z::text_centered(ui, cx, cy + 2.0, &hint, z::TEXT_FAINT);
            ui.fade_since(start, t);
            return;
        }
        let hovered = self.hovered(size, r);
        let count = self.emotes.len() as f32;
        // Com muitos emotes as bolinhas encolhem para não encostar.
        let most = (PI * r * 0.74 / count - 1.5).min(21.0);
        for (i, emote) in self.emotes.iter().enumerate() {
            let (sin, cos) = (i as f32 * TAU / count - PI / 2.0).sin_cos();
            let at = (cx + cos * r * 0.74, cy + sin * r * 0.74);
            let hot = hovered == Some(i);
            let br = most * if hot { 1.19 } else { 1.0 } * (0.8 + 0.2 * t);
            if hot {
                disc(ui, at, br + 4.0, 0x30ff_ffff);
                disc(ui, at, br, 0xfff2_f2f5);
            } else {
                disc(ui, at, br, 0xff1d_1d22);
                ring(ui, at, br, 0x22ff_ffff);
            }
            let side = br * 1.15;
            let color = if hot { 0xff11_1114 } else { 0xffe6_e6ea };
            let corner = (at.0 - side / 2.0, at.1 - side / 2.0);
            z::icon(ui, icon_of(emote.id()), corner.0, corner.1, side, color);
        }
        let inside = (r * 0.8).round();
        if let Some(emote) = hovered.map(|i| self.emotes[i]) {
            let name = locker::find(emote.id()).map_or(emote.id(), |item| item.name);
            let name = z::ellipsize(ui, name, inside);
            z::text_centered(ui, cx, cy - 4.0, &name, z::TEXT);
        } else {
            z::text_centered(ui, cx, cy - 9.0, "Emotes", z::TEXT);
            let hint = z::ellipsize(ui, "Aponte e clique", inside);
            z::text_centered(ui, cx, cy + 3.0, &hint, z::TEXT_FAINT);
        }
        ui.fade_since(start, t);
    }
}

fn round((x, y): (f32, f32), r: f32) -> mako_client_base::widgets::Rect {
    z::area(x - r, y - r, r * 2.0, r * 2.0)
}

fn disc(ui: &mut Ui, at: (f32, f32), r: f32, color: u32) {
    z::rounded(ui, round(at, r), r, color);
}

/// O traço da imagem do anel tem 1,5 de 512 pixels.
fn ring(ui: &mut Ui, at: (f32, f32), r: f32, color: u32) {
    z::outline(ui, round(at, r), r, r * 0.006, color);
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;

    const SIZE: (f32, f32) = (640.0, 360.0);

    fn wheel(emotes: &[Emote], now: Instant) -> Wheel {
        Wheel {
            emotes: emotes.to_vec(),
            opened: now,
            cursor: None,
            holding: true,
        }
    }

    #[test]
    fn zetten_the_wheel_picks_by_direction() {
        let now = Instant::now();
        let mut wheel = wheel(&Emote::ALL[..4], now);
        assert_eq!(wheel.click(SIZE), Pick::Close);
        for (at, wanted) in [
            ((320.0, 100.0), Pick::Choose(Emote::ALL[0])),
            ((400.0, 180.0), Pick::Choose(Emote::ALL[1])),
            ((320.0, 260.0), Pick::Choose(Emote::ALL[2])),
            ((240.0, 180.0), Pick::Choose(Emote::ALL[3])),
            ((325.0, 185.0), Pick::Close),
            ((630.0, 180.0), Pick::Close),
        ] {
            wheel.set_cursor(at);
            assert_eq!(wheel.click(SIZE), wanted, "{at:?}");
        }
    }

    #[test]
    fn zetten_holding_the_key_pointing_and_letting_go_chooses() {
        let now = Instant::now();
        let later = now + Duration::from_millis(400);
        let mut quick = wheel(&Emote::ALL, now);
        quick.set_cursor((320.0, 100.0));
        assert_eq!(quick.key(false, SIZE, now), Pick::Stay);
        // Foi só um toque: soltar de novo não escolhe, apertar fecha.
        assert_eq!(quick.key(false, SIZE, later), Pick::Stay);
        assert_eq!(quick.key(true, SIZE, later), Pick::Close);
        let mut held = wheel(&Emote::ALL, now);
        held.set_cursor((320.0, 100.0));
        assert_eq!(held.key(true, SIZE, now), Pick::Stay);
        assert_eq!(held.key(false, SIZE, later), Pick::Choose(Emote::Groove));
    }

    #[test]
    fn zetten_an_emote_turns_the_camera_and_ends_by_itself() {
        let now = Instant::now();
        let mut emotes = Emotes::default();
        emotes.begin(Emote::Pose, 30.0, now);
        assert_eq!(emotes.camera.angles(), Some((210.0, 12.0)));
        emotes.begin(Emote::Aura, 30.0, now);
        assert_eq!(emotes.camera.angles(), Some((-84.0, 7.0)));
        assert!(emotes.moment(now).is_some());
        let end = now + Duration::from_secs_f32(Emote::Aura.seconds() + 0.1);
        emotes.advance(end, false);
        assert!(!emotes.camera.is_active());
        assert_eq!(emotes.moment(end), None);
    }

    #[test]
    fn zetten_sounds_play_once_and_not_behind_a_screen() {
        let now = Instant::now();
        let play = |quiet: bool| {
            let mut emotes = Emotes::default();
            emotes.begin(Emote::Vento, 0.0, now);
            let (mut sounds, mut songs) = (0, 0);
            for frame in 0..720 {
                let heard = emotes.advance(now + Duration::from_millis(frame * 16), quiet);
                sounds += heard.cues.len();
                songs += usize::from(heard.song.is_some());
            }
            (sounds, songs)
        };
        let all = Emote::Vento.cues(-1.0, Emote::Vento.seconds()).len();
        assert_eq!(play(false), (all, 1));
        assert_eq!(play(true), (0, 1));
        assert_eq!(sparks([0.0; 3]).len(), 16);
    }
}
