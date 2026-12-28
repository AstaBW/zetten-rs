//! O painel da música: capa, nome que corre, botões e tempo, nas medidas do Java (`MusicModule`).

use mako_mods::{MUSIC, ModConfig};
use mako_render::{Color, rgb, rgba};

use super::{HudFrame, Painter, style};
use crate::music::{Command, NowPlaying, SCROLL_GAP, scroll, time};
use crate::widgets::Rect;
use crate::zetten_ui::{self, icons as art};

const PAD: f32 = 5.0;
const TEXT_W: f32 = 100.0;
const BUTTON: f32 = 15.0;
const BUTTON_GAP: f32 = 2.0;
const BUTTONS_W: f32 = BUTTON * 3.0 + BUTTON_GAP * 2.0;
const ICON: f32 = 9.0;
const SOFT: f32 = 0.62;

struct Places {
    size: (f32, f32),
    text_x: f32,
    cover: Option<f32>,
    buttons: bool,
    progress: bool,
}

impl Places {
    fn new(config: &ModConfig) -> Self {
        let progress = config.flag(MUSIC, "show_progress");
        let buttons = config.flag(MUSIC, "show_buttons");
        let height = if progress { 48.0 } else { 30.0 };
        let cover = config
            .flag(MUSIC, "show_cover")
            .then_some(height - PAD * 2.0);
        let text_x = cover.map_or(PAD + 1.0, |side| PAD + side + 6.0);
        let right = if buttons { 6.0 + BUTTONS_W } else { 0.0 };
        Self {
            size: (text_x + TEXT_W + right + PAD, height),
            text_x,
            cover,
            buttons,
            progress,
        }
    }

    fn button(&self, index: usize) -> Rect {
        let x = self.size.0 - PAD - BUTTONS_W + index as f32 * (BUTTON + BUTTON_GAP);
        let y = if self.progress {
            PAD + 1.0
        } else {
            ((self.size.1 - BUTTON) / 2.0).floor()
        };
        Rect::new(x, y, BUTTON, BUTTON)
    }

    fn button_at(&self, point: (f32, f32)) -> Option<usize> {
        (0..Command::ALL.len()).find(|&i| self.buttons && self.button(i).contains(point))
    }
}

/// O botão neste ponto do painel, sem escala.
pub fn music_button_at(config: &ModConfig, point: (f32, f32)) -> Option<Command> {
    Places::new(config)
        .button_at(point)
        .map(|index| Command::ALL[index])
}

impl Painter<'_, '_> {
    fn art(&mut self, png: &'static [u8], x: f32, y: f32, size: f32, color: Color) {
        if let Some(ui) = self.ui.as_deref_mut() {
            ui.picture_icon(png, self.origin.0 + x, self.origin.1 + y, size, color);
        }
    }

    /// Uma linha que corre quando não cabe.
    fn running(&mut self, (x, y): (f32, f32), text: &str, ms: u64, color: Color) {
        let width = self.font.width(text);
        if width <= TEXT_W {
            self.inked(x, y, text, color);
            return;
        }
        let Some(ui) = self.ui.as_deref_mut() else {
            return;
        };
        let pixel = ui.scale().max(1.0);
        let offset = (scroll(ms, width, TEXT_W) * pixel).round() / pixel;
        let (x, y) = (self.origin.0 + x, self.origin.1 + y);
        let old = ui.narrow_clip((x, y - 1.0, TEXT_W, 11.0));
        self.font.draw(ui, x - offset, y, text, color);
        if offset > 0.0 {
            let behind = x - offset + width + SCROLL_GAP;
            self.font.draw(ui, behind, y, text, color);
        }
        ui.restore_clip(old);
    }
}

pub(super) fn content(config: &ModConfig, frame: &HudFrame, p: &mut Painter) -> Option<()> {
    let music = frame.zetten.music;
    let live = music.and_then(|music| music.playing);
    let now = music.map_or_else(std::time::Instant::now, |music| music.now);
    let sample;
    let song = match live {
        // Com o chat aberto o painel volta, senão não daria para despausar no botão.
        Some(song)
            if song.playing
                || frame.sample
                || !config.flag(MUSIC, "hide_paused")
                || music.is_some_and(|music| music.pointer.is_some()) =>
        {
            song
        }
        None if frame.sample => {
            sample = NowPlaying {
                title: "Nome da música".into(),
                artist: "Artista".into(),
                album: String::new(),
                app: String::new(),
                playing: true,
                duration: 280_000,
                position: 68_000,
                read_at: now,
            };
            &sample
        }
        _ => return None,
    };
    let places = Places::new(config);
    let (w, h) = places.size;
    p.grow(w, h);
    let [r, g, b, a] = rgb(p.ink);
    let (ink, soft) = ([r, g, b, a], [r, g, b, a * SOFT]);
    if let Some(back) = style(MUSIC, config).background {
        p.rect(Rect::new(0.0, 0.0, w, h), back, 5.0);
    }
    if let Some(side) = places.cover {
        match live.and(music).and_then(|music| music.cover) {
            Some(slot) => {
                p.server_icon(PAD, PAD, side, slot);
            }
            None => {
                p.rect(Rect::new(PAD, PAD, side, side), rgba(0xff_ffff, 0.15), 3.5);
                let icon = side * 0.55;
                let at = PAD + (side - icon) / 2.0;
                p.art(art::MUSIC, at, at, icon, rgba(0xff_ffff, 0.7));
            }
        }
    }
    let x = places.text_x;
    let y = if places.progress { PAD + 1.0 } else { PAD };
    let ms = music.map_or(0, |music| music.title_ms);
    p.running((x, y), &song.title, ms, ink);
    p.running((x, y + 11.0), &song.artist, ms, soft);
    if places.buttons {
        let point = music.and_then(|music| music.pointer).and_then(|(px, py)| {
            let scale = p.ui.as_deref()?.scale();
            Some((px / scale - p.origin.0, py / scale - p.origin.1))
        });
        let hover = point.and_then(|point| places.button_at(point));
        let middle = if song.playing {
            art::MUSIC_PAUSE
        } else {
            art::MUSIC_PLAY
        };
        for (i, png) in [art::MUSIC_PREVIOUS, middle, art::MUSIC_NEXT]
            .into_iter()
            .enumerate()
        {
            let place = places.button(i);
            let back = match i {
                _ if hover == Some(i) => 0x4d,
                1 => 0x1f,
                _ => 0,
            };
            if back > 0 {
                p.rect(place, zetten_ui::argb(back << 24 | 0xff_ffff), 3.0);
            }
            let inside = (BUTTON - ICON) / 2.0;
            p.art(png, place.x + inside, place.y + inside, ICON, ink);
        }
    }
    if places.progress {
        progress(config, song, now, (x, w - PAD - x), soft, p);
    }
    Some(())
}

fn progress(
    config: &ModConfig,
    song: &NowPlaying,
    now: std::time::Instant,
    (x, w): (f32, f32),
    soft: Color,
    p: &mut Painter,
) {
    let position = song.position(now);
    let y = PAD + 24.0;
    p.rect(Rect::new(x, y, w, 3.0), rgba(0xff_ffff, 0.2), 1.5);
    if song.duration > 0 {
        let done = (w * position as f32 / song.duration as f32).max(3.0);
        let color = super::rgba_color(config.color(MUSIC, "bar_color"));
        p.rect(Rect::new(x, y, done, 3.0), color, 1.5);
    }
    if song.duration == 0 && position == 0 {
        // O tocador não conta o tempo (uma rádio, por exemplo).
        return;
    }
    p.inked(x, y + 6.0, &time(position), soft);
    if song.duration > 0 {
        let total = time(song.duration);
        let left = x + w - p.font.width(&total);
        p.inked(left, y + 6.0, &total, soft);
    }
}
