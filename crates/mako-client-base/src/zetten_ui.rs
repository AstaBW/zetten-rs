//! O visual dos menus do ZETTEN, passado do Java (`Theme`, `Render2D`, `Button`, `Toggle`...).
//!
//! As medidas são as do Java. As cores são `0xAARRGGBB`, como lá.

use std::cell::RefCell;
use std::collections::HashMap;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Instant;

use mako_render::{Color, Ui, rgba};

use crate::widgets::Rect;

/// Falso só quando o catálogo do Mako entra para os testes do motor.
pub const ON: bool = !mako_mods::MAKO_EXTRAS;

pub const BG: u32 = 0xff0a_0a0a;
pub const PANEL: u32 = 0xf00f_0f0f;
pub const SURFACE: u32 = 0xff16_1616;
pub const SURFACE_HOVER: u32 = 0xff1e_1e1e;
pub const SURFACE_ACTIVE: u32 = 0xff26_2626;
pub const BORDER: u32 = 0xff2a_2a2a;
pub const TEXT: u32 = 0xfff2_f2f2;
pub const TEXT_MUTED: u32 = 0xff9a_9a9a;
pub const TEXT_FAINT: u32 = 0xff5e_5e5e;
pub const DANGER: u32 = 0xffff_5a6a;
pub const RADIUS_LG: f32 = 12.0;
pub const RADIUS: f32 = 7.0;
pub const RADIUS_SM: f32 = 5.0;
/// `Theme.FAST_MS`, `NORMAL_MS` e `SLOW_MS`.
pub const FAST: f32 = 0.14;
pub const NORMAL: f32 = 0.24;
pub const SLOW: f32 = 0.42;
/// O aperto de um botão.
pub const PRESS: f32 = 0.09;

/// O texto do ZETTEN, ou o do motor nos testes dele.
pub const fn either(zetten: &'static str, engine: &'static str) -> &'static str {
    if ON { zetten } else { engine }
}

macro_rules! icons {
    ($($name:ident => $file:literal,)*) => {
        /// Os ícones brancos do ZETTEN, pintados na hora.
        pub mod icons {
            $(pub const $name: &[u8] =
                include_bytes!(concat!("../assets/zetten/icons/", $file, ".png"));)*
        }
    };
}

icons! {
    ACCOUNTS => "accounts",
    ALL => "all",
    ARMOR_STATUS => "armor_status",
    ARROW_DOWN => "arrow_down",
    ARROW_UP => "arrow_up",
    BACK => "back",
    BLOCK_OVERLAY => "block_overlay",
    BOSS_BARS => "boss_bars",
    CENTERED_INVENTORY => "centered_inventory",
    CHAT => "chat",
    CHECK => "check",
    CLOCK => "clock",
    CLOSE => "close",
    COMBO => "combo",
    COORDINATES => "coordinates",
    COSMETICS => "cosmetics",
    CPS => "cps",
    CROSSHAIR => "crosshair",
    DIRECTION => "direction",
    EDIT => "edit",
    EMOTES => "emotes",
    EYE => "eye",
    EYE_OFF => "eye_off",
    FLAT_ITEMS => "flat_items",
    FPS => "fps",
    FOLDER => "folder",
    FRIENDS => "friends",
    IMAGE => "image",
    FULLBRIGHT => "fullbright",
    HEART => "heart",
    HEART_FILL => "heart_fill",
    HIT_COLOR => "hit_color",
    HIT_DELAY => "hit_delay",
    HUD => "hud",
    KEYSTROKES => "keystrokes",
    LAYOUT => "layout",
    MISC => "misc",
    MODS => "mods",
    MOTION_BLUR => "motion_blur",
    MULTIPLAYER => "multiplayer",
    NAMETAGS => "nametags",
    NO_HURT_CAM => "no_hurt_cam",
    NO_SCROLL => "no_scroll",
    HELD_ITEM => "held_item",
    HEIGHT_LIMIT => "height_limit",
    MUSH_BEDWARS => "mush_bedwars",
    MUSIC => "music",
    MUSIC_NEXT => "music_next",
    MUSIC_PAUSE => "music_pause",
    MUSIC_PLAY => "music_play",
    MUSIC_PREVIOUS => "music_previous",
    CAPE_PHYSICS => "cape_physics",
    FRAME_TIME => "frame_time",
    SKIN_3D => "skin_3d",
    SLOT_AURA => "slot_aura",
    SLOT_BADGE => "slot_badge",
    SLOT_CAPE => "slot_cape",
    SLOT_HEAD => "slot_head",
    SLOT_HEADBAND => "slot_headband",
    SLOT_PET => "slot_pet",
    SLOT_WINGS => "slot_wings",
    KILL_EFFECTS => "kill_effects",
    NO_HIT_DELAY => "no_hit_delay",
    MINIMAL_BOBBING => "minimal_bobbing",
    COLOR_SATURATION => "color_saturation",
    OLD_ANIMATIONS => "old_animations",
    OVERLAY => "overlay",
    PACK_DISPLAY => "pack_display",
    PACKS => "packs",
    PARTICLES => "particles",
    PERFORMANCE => "performance",
    PERSPECTIVE => "perspective",
    PIN => "pin",
    PIN_FILL => "pin_fill",
    PING => "ping",
    PLUS => "plus",
    POTION_EFFECTS => "potion_effects",
    PROFILES => "profiles",
    PVP => "pvp",
    QUIT => "quit",
    REACH => "reach",
    REPLAY => "replay",
    REPLAY_BACK => "replay_back",
    REPLAY_CAMERA => "replay_camera",
    REPLAY_FORWARD => "replay_forward",
    RESET => "reset",
    SCOREBOARD => "scoreboard",
    SEARCH => "search",
    SERVER_ADDRESS => "server_address",
    SETTINGS => "settings",
    SINGLEPLAYER => "singleplayer",
    SITE => "site",
    SOUND_FILTER => "sound_filter",
    SPEEDOMETER => "speedometer",
    STATS => "stats",
    TAB => "tab",
    TIME_CHANGER => "time_changer",
    TOGGLE_SNEAK => "toggle_sneak",
    TOGGLE_SPRINT => "toggle_sprint",
    TRASH => "trash",
    TROPHY => "trophy",
    VIGNETTE => "vignette",
    VISUAL => "visual",
    WEATHER_CHANGER => "weather_changer",
    ZOOM => "zoom",
}

const MARK: &[u8] = include_bytes!("../assets/zetten/mark.png");
/// O sombreado da katana, em preto por cima da marca.
const MARK_SHADE: &[u8] = include_bytes!("../assets/zetten/mark_shade.png");

/// O panorama está atrás das telas? O app avisa a cada quadro.
static SEE_THROUGH: AtomicBool = AtomicBool::new(false);

pub fn set_see_through(on: bool) {
    SEE_THROUGH.store(on, Ordering::Relaxed);
}

/// Se o fundo das telas deixa ver o panorama.
pub fn see_through() -> bool {
    SEE_THROUGH.load(Ordering::Relaxed)
}

pub fn argb(color: u32) -> Color {
    rgba(color & 0xff_ffff, (color >> 24) as f32 / 255.0)
}

pub fn with_alpha(color: u32, alpha: u32) -> u32 {
    (color & 0xff_ffff) | alpha.min(255) << 24
}

pub fn lerp(from: u32, to: u32, amount: f32) -> u32 {
    let amount = amount.clamp(0.0, 1.0);
    [24, 16, 8, 0].into_iter().fold(0, |out, shift| {
        let (a, b) = ((from >> shift) & 0xff, (to >> shift) & 0xff);
        let value = a as f32 + (b as f32 - a as f32) * amount;
        out | (value.round() as u32) << shift
    })
}

/// O destaque com alfa cheio, a partir do `0xRRGGBB` das configurações.
pub fn accent(rgb: u32) -> u32 {
    with_alpha(rgb, 0xff)
}

/// Cor do texto em cima do destaque.
pub fn on_accent(accent: u32) -> u32 {
    let part = |shift: u32| ((accent >> shift) & 0xff) as f32;
    if part(16) * 0.299 + part(8) * 0.587 + part(0) * 0.114 > 140.0 {
        BG
    } else {
        0xffff_ffff
    }
}

pub fn ease(value: f32) -> f32 {
    1.0 - (1.0 - value.clamp(0.0, 1.0)).powi(3)
}

/// `Easing` do Java: como a animação anda entre o começo e o fim.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Curve {
    Cubic,
    Quart,
    /// Passa um pouco do fim e volta.
    Back,
}

impl Curve {
    pub fn at(self, value: f32) -> f32 {
        let left = 1.0 - value.clamp(0.0, 1.0);
        match self {
            Self::Cubic => 1.0 - left.powi(3),
            Self::Quart => 1.0 - left.powi(4),
            Self::Back => 1.0 - 2.70158 * left.powi(3) + 1.70158 * left.powi(2),
        }
    }
}

/// `Animation` do Java: anda pelo relógio, e trocar o alvo no meio parte de onde ela está.
#[derive(Debug, Clone, Copy)]
pub struct Glide {
    from: f32,
    to: f32,
    since: Option<Instant>,
}

/// Desligado, todo valor vai direto ao alvo (`Animation.setEnabled`): é assim nas fotos.
static MOVING: AtomicBool = AtomicBool::new(true);

pub fn set_moving(moving: bool) {
    MOVING.store(moving, Ordering::Relaxed);
}

pub fn is_moving() -> bool {
    MOVING.load(Ordering::Relaxed)
}

impl Glide {
    pub const fn new(value: f32) -> Self {
        Self {
            from: value,
            to: value,
            since: None,
        }
    }

    pub fn at(&self, now: Instant, seconds: f32, curve: Curve) -> f32 {
        let Some(since) = self.since.filter(|_| is_moving()) else {
            return self.to;
        };
        let t = now.saturating_duration_since(since).as_secs_f32() / seconds;
        if t >= 1.0 {
            self.to
        } else {
            self.from + (self.to - self.from) * curve.at(t)
        }
    }

    pub fn toward(&mut self, to: f32, now: Instant, seconds: f32, curve: Curve) -> f32 {
        if to != self.to {
            self.from = self.at(now, seconds, curve);
            self.to = to;
            self.since = Some(now);
        }
        self.at(now, seconds, curve)
    }
}

/// A entrada de uma tela: recomeça quando a tela muda. O tempo conta do primeiro quadro dela, para
/// um quadro demorado ao abrir não comer a animação.
#[derive(Debug, Clone, Copy, Default)]
pub struct Entrance {
    key: Option<u64>,
    since: Option<Instant>,
    /// Não havia nada aberto antes desta tela.
    fresh: bool,
}

impl Entrance {
    /// De 0 a 1 (já com a curva); `key` diz qual tela é.
    pub fn shown(&mut self, key: u64, now: Instant, seconds: f32, curve: Curve) -> f32 {
        if self.key != Some(key) {
            self.fresh = self.key.is_none();
            self.key = Some(key);
            self.since = Some(now);
        }
        let Some(since) = self.since.filter(|_| is_moving()) else {
            return 1.0;
        };
        let t = now.saturating_duration_since(since).as_secs_f32() / seconds;
        if t >= 1.0 {
            self.since = None;
        }
        curve.at(t)
    }

    /// Uma tela inteira que entra subindo um pouco e clareando; `start` é o começo do desenho dela.
    pub fn play(&mut self, ui: &mut Ui, start: usize, key: u64) {
        let t = self.shown(key, Instant::now(), NORMAL, Curve::Cubic);
        if t < 1.0 {
            ui.enter_since(start, (1.0 - t) * 8.0, t, self.fresh);
        }
    }

    /// A tela fechou: a próxima entra de novo.
    pub fn clear(&mut self) {
        *self = Self::default();
    }
}

thread_local! {
    /// O "mouse em cima" dos botões que não guardam estado, pela posição deles.
    static GLOWS: RefCell<HashMap<[u32; 3], Glide>> = RefCell::default();
    static HELD: RefCell<HashMap<u32, Glide>> = RefCell::default();
}

/// Quanto uma tecla da tela já acendeu, em 90 ms como no Java.
pub fn held(key: u32, down: bool) -> f32 {
    let target = if down { 1.0 } else { 0.0 };
    HELD.with_borrow_mut(|held| {
        held.entry(key).or_insert(Glide::new(target)).toward(
            target,
            Instant::now(),
            PRESS,
            Curve::Cubic,
        )
    })
}

/// Quanto o mouse já acendeu o botão que está em `r`.
pub fn glow(r: Rect, hover: bool) -> f32 {
    const MAX: usize = 512;
    let target = if hover { 1.0 } else { 0.0 };
    let key = [r.x.to_bits(), r.y.to_bits(), r.w.to_bits()];
    GLOWS.with_borrow_mut(|glows| {
        if glows.len() > MAX {
            glows.clear();
        }
        glows.entry(key).or_insert(Glide::new(target)).toward(
            target,
            Instant::now(),
            FAST,
            Curve::Cubic,
        )
    })
}

pub fn area(x: f32, y: f32, w: f32, h: f32) -> Rect {
    Rect { x, y, w, h }
}

pub fn rounded(ui: &mut Ui, r: Rect, radius: f32, color: u32) {
    ui.rect(r.x, r.y, r.w, r.h, argb(color), radius);
}

pub fn outline(ui: &mut Ui, r: Rect, radius: f32, width: f32, color: u32) {
    ui.stroke(r.x, r.y, r.w, r.h, argb(color), radius, width);
}

pub fn shadow(ui: &mut Ui, r: Rect, radius: f32, size: f32, color: u32) {
    let color = with_alpha(color, (color >> 24) * 7 / 10);
    ui.soft_rect(r.x, r.y + 1.0, r.w, r.h, argb(color), radius, size);
}

pub fn text(ui: &mut Ui, x: f32, y: f32, text: &str, color: u32) -> f32 {
    ui.label((x, y), text, 1.0, 0.0, argb(color))
}

pub fn text_scaled(ui: &mut Ui, (x, y): (f32, f32), text: &str, scale: f32, color: u32) -> f32 {
    ui.label((x, y), text, scale, 0.0, argb(color))
}

pub fn width(ui: &mut Ui, text: &str) -> f32 {
    ui.label_width(text, 1.0, 0.0)
}

pub fn text_centered(ui: &mut Ui, cx: f32, y: f32, s: &str, color: u32) {
    let w = width(ui, s);
    text(ui, cx - w / 2.0, y, s, color);
}

pub fn text_right(ui: &mut Ui, right: f32, y: f32, s: &str, color: u32) {
    let w = width(ui, s);
    text(ui, right - w, y, s, color);
}

/// Corta com "..." o que passa de `max`.
pub fn ellipsize(ui: &mut Ui, text: &str, max: f32) -> String {
    if width(ui, text) <= max {
        return text.to_string();
    }
    let mut kept = text.to_string();
    while !kept.is_empty() {
        kept.pop();
        let cut = format!("{}...", kept.trim_end());
        if width(ui, &cut) <= max {
            return cut;
        }
    }
    String::new()
}

/// Quebra o texto em linhas de até `max`.
pub fn wrap(ui: &mut Ui, text: &str, max: f32) -> Vec<String> {
    let mut lines: Vec<String> = Vec::new();
    for word in text.split_whitespace() {
        if let Some(line) = lines.last_mut() {
            let joined = format!("{line} {word}");
            if width(ui, &joined) <= max {
                *line = joined;
                continue;
            }
        }
        lines.push(word.to_string());
    }
    lines
}

pub fn icon(ui: &mut Ui, png: &'static [u8], x: f32, y: f32, size: f32, color: u32) {
    ui.picture_icon(png, x, y, size, argb(color));
}

/// A katana do ZETTEN, com o lado inteiro da figura em `size`.
pub fn mark(ui: &mut Ui, x: f32, y: f32, size: f32) {
    ui.picture_icon(MARK, x, y, size, argb(0xfff1_f1f3));
    ui.picture_icon(MARK_SHADE, x, y, size, argb(0xff00_0000));
}

/// O logo quadrado: a katana numa placa escura.
pub fn logo(ui: &mut Ui, x: f32, y: f32, size: f32) {
    rounded(ui, area(x, y, size, size), size * 0.22, 0xff10_1012);
    mark(ui, x, y, size);
}

/// O fundo dos menus por cima do panorama.
pub fn menu_background(ui: &mut Ui) {
    let (w, h) = ui.size();
    ui.rect(0.0, 0.0, w, h, argb(0x2600_0000), 0.0);
}

/// O escurecido das bordas da tela inicial.
pub fn title_shades(ui: &mut Ui) {
    let (w, h) = ui.size();
    let clear = argb(0);
    ui.gradient_rect((0.0, 0.0, w, h * 0.3), (argb(0x8000_0000), clear), 0.0);
    ui.gradient_rect(
        (0.0, h * 0.55, w, h * 0.45),
        (clear, argb(0xb300_0000)),
        0.0,
    );
    // Os lados em faixas: o degradê do motor só vai de cima para baixo.
    const STRIPS: usize = 32;
    let step = w * 0.25 / STRIPS as f32;
    for i in 0..STRIPS {
        let dark = 1.0 - (i as f32 + 0.5) / STRIPS as f32;
        let color = rgba(0, 0.4 * dark);
        let x = step * i as f32;
        ui.gradient_rect((x, 0.0, step, h), (color, color), 0.0);
        ui.gradient_rect((w - x - step, 0.0, step, h), (color, color), 0.0);
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Style {
    Primary,
    Secondary,
    Ghost,
    Danger,
}

pub struct Button<'a> {
    pub label: &'a str,
    pub icon: Option<&'static [u8]>,
    pub style: Style,
    pub active: bool,
    pub accent: u32,
}

/// `Button` do Java: ícone e texto no meio, `hover` de 0 a 1.
pub fn button(ui: &mut Ui, r: Rect, button: &Button<'_>, hover: f32) {
    let accent = button.accent;
    let (bg, fg) = match button.style {
        Style::Primary => (lerp(accent, 0xffff_ffff, hover * 0.15), on_accent(accent)),
        Style::Danger => (lerp(0x33ff_5a6a, 0x55ff_5a6a, hover), DANGER),
        Style::Ghost if button.active => (with_alpha(accent, 0x22), accent),
        Style::Ghost => (
            with_alpha(0xff_ffff, (hover * 14.0) as u32),
            lerp(TEXT_MUTED, TEXT, hover),
        ),
        Style::Secondary => (
            lerp(SURFACE, SURFACE_HOVER, hover),
            lerp(TEXT_MUTED, TEXT, if button.active { 1.0 } else { hover }),
        ),
    };
    rounded(ui, r, RADIUS, bg);
    if button.style == Style::Secondary {
        outline(ui, r, RADIUS, 0.5, lerp(BORDER, accent, hover * 0.6));
    }
    let size = (r.h - 6.0).min(10.0);
    let gap = match (button.icon, button.label.is_empty()) {
        (Some(_), false) => size + 5.0,
        (Some(_), true) => size,
        _ => 0.0,
    };
    let label = ellipsize(ui, button.label, (r.w - gap - 8.0).max(0.0));
    let mut x = r.x + (r.w - gap - width(ui, &label)) / 2.0;
    let middle = r.y + r.h / 2.0;
    if let Some(png) = button.icon {
        icon(ui, png, x, middle - size / 2.0, size, fg);
        x += size + 5.0;
    }
    text(ui, x, middle - 4.0, &label, fg);
}

/// O botão de vidro escuro das telas por cima do jogo; sem texto, só o ícone. `bright` é o claro, o principal da tela.
pub fn glass(
    ui: &mut Ui,
    r: Rect,
    label: &str,
    png: Option<&'static [u8]>,
    hover: f32,
    bright: bool,
) {
    let radius = (r.h / 2.6).min(7.0);
    let dark = with_alpha(0, (90.0 + hover * 50.0).round() as u32);
    shadow(ui, Rect { y: r.y + 1.0, ..r }, radius, 6.0, dark);
    let ink = if bright {
        rounded(ui, r, radius, lerp(0xf2f2_f2f2, 0xffff_ffff, hover));
        0xff0c_0c0c
    } else {
        rounded(ui, r, radius, lerp(0xa60e_0e10, 0xcc1c_1c20, hover));
        let sheen = with_alpha(0xff_ffff, (6.0 + hover * 8.0).round() as u32);
        let top = area(r.x + 1.0, r.y + 0.5, r.w - 2.0, (r.h * 0.45).max(1.0));
        rounded(ui, top, radius - 0.5, sheen);
        let edge = lerp(0x26ff_ffff, 0x8cff_ffff, hover);
        outline(ui, r, radius, 0.5, edge);
        lerp(0xffe6_e6e6, 0xffff_ffff, hover)
    };
    let bare = label.is_empty();
    let side = (r.h - 8.0).min(if bare { 12.0 } else { 10.0 });
    let words = if bare { 0.0 } else { width(ui, label) };
    let picture = match png {
        Some(_) if bare => side,
        Some(_) => side + 6.0,
        None => 0.0,
    };
    let mut x = r.x + (r.w - words - picture) / 2.0;
    let middle = r.y + r.h / 2.0;
    if let Some(png) = png {
        icon(ui, png, x, middle - side / 2.0, side, ink);
        x += picture;
    }
    if !bare {
        text(ui, x.round(), (middle - 4.0).round(), label, ink);
    }
}

/// O número no canto de um botão: pedidos e mensagens esperando.
pub fn badge(ui: &mut Ui, r: Rect, count: u32, accent: u32) {
    if count == 0 {
        return;
    }
    let text = if count > 99 {
        "99+".to_owned()
    } else {
        count.to_string()
    };
    let w = (width(ui, &text) + 6.0).max(11.0);
    let pill = area(r.x + r.w - w + 4.0, r.y - 4.0, w, 11.0);
    rounded(ui, pill, 5.5, accent);
    text_centered(ui, pill.x + w / 2.0, pill.y + 2.0, &text, on_accent(accent));
}

pub const TOGGLE_W: f32 = 20.0;
pub const TOGGLE_H: f32 = 11.0;

/// A chave de ligar; `t` vai de 0 (desligada) a 1.
pub fn toggle(ui: &mut Ui, x: f32, y: f32, t: f32, hover: f32, accent: u32) {
    let track = lerp(lerp(0xff2c_2c2c, 0xff36_3636, hover), accent, t);
    rounded(ui, area(x, y, TOGGLE_W, TOGGLE_H), TOGGLE_H / 2.0, track);
    let knob = area(x + 2.0 + (TOGGLE_W - 11.0) * t, y + 2.0, 7.0, 7.0);
    rounded(ui, knob, 3.5, lerp(0xffbd_bdbd, on_accent(accent), t));
}

/// Fundo dos botões do Minecraft (`VanillaStyle`): escuro; branco com o mouse em cima (`hover` 1).
pub fn vanilla_box(ui: &mut Ui, r: Rect, enabled: bool, hover: f32) {
    let bg = if enabled {
        lerp(0xd916_1616, 0xf2ff_ffff, hover)
    } else {
        0xa010_1010
    };
    rounded(ui, r, 4.0, bg);
    if enabled && hover < 1.0 {
        outline(ui, r, 4.0, 1.0, 0x1fff_ffff);
    }
}

pub fn vanilla_ink(enabled: bool, hover: f32) -> u32 {
    if enabled {
        lerp(TEXT, BG, hover)
    } else {
        TEXT_FAINT
    }
}

/// Cartão atrás de um item das listas (servidores, mundos, idiomas).
pub fn list_card(ui: &mut Ui, r: Rect, selected: bool, hover: bool) {
    let bg = match (selected, hover) {
        (true, _) => 0xe626_2626,
        (false, true) => 0xd91c_1c1c,
        (false, false) => 0xc712_1212,
    };
    rounded(ui, r, 5.0, bg);
    if selected {
        outline(ui, r, 5.0, 1.0, 0xb3ff_ffff);
    }
}

/// As animações de "mouse em cima", "ligado" e barras: cada chave anda sozinha até o alvo.
#[derive(Default)]
pub struct Fades {
    values: HashMap<u64, Glide>,
    now: Option<Instant>,
}

impl Fades {
    /// Uma vez por quadro, antes dos `get`.
    pub fn tick(&mut self, now: Instant) {
        self.now = Some(now);
    }

    /// Esquece as chaves que `keep` recusa: a próxima leitura já nasce no alvo.
    pub fn retain(&mut self, keep: impl Fn(u64) -> bool) {
        self.values.retain(|&key, _| keep(key));
    }

    pub fn get(&mut self, key: u64, on: bool) -> f32 {
        self.to(key, if on { 1.0 } else { 0.0 }, FAST, Curve::Cubic)
    }

    pub fn to(&mut self, key: u64, target: f32, seconds: f32, curve: Curve) -> f32 {
        let now = self.now.unwrap_or_else(Instant::now);
        self.values
            .entry(key)
            .or_insert(Glide::new(target))
            .toward(target, now, seconds, curve)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn zetten_colors_mix_with_alpha() {
        assert_eq!(lerp(0x0000_0000, 0xffff_ffff, 0.0), 0);
        assert_eq!(lerp(0x0000_0000, 0xffff_ffff, 1.0), 0xffff_ffff);
        assert_eq!(lerp(0xff00_0000, 0xffff_ffff, 0.5), 0xff80_8080);
        assert_eq!(on_accent(0xffff_ffff), BG);
        assert_eq!(on_accent(0xff20_2040), 0xffff_ffff);
    }

    #[test]
    fn zetten_text_is_cut_to_the_room() {
        let mut ui = Ui::new();
        ui.begin(1280, 720, 2.0);
        assert_eq!(ellipsize(&mut ui, "Cosméticos", 200.0), "Cosméticos");
        let cut = ellipsize(&mut ui, "Um nome de mod bem comprido", 60.0);
        assert!(cut.ends_with("..."));
        assert!(width(&mut ui, &cut) <= 60.0);
        for line in wrap(&mut ui, "uma frase com várias palavras curtas", 70.0) {
            assert!(width(&mut ui, &line) <= 70.0);
        }
    }

    #[test]
    fn zetten_icons_are_square_pictures() {
        for png in [
            icons::MODS,
            icons::HEART_FILL,
            icons::SITE,
            MARK,
            MARK_SHADE,
        ] {
            let image = mako_assets::decode_png(png).ok();
            assert!(image.is_some_and(|image| image.width == image.height));
        }
    }

    #[test]
    fn zetten_fades_reach_the_end() {
        let start = Instant::now();
        let mut fades = Fades::default();
        fades.tick(start);
        assert_eq!(fades.get(1, false), 0.0);
        assert_eq!(fades.get(1, true), 0.0);
        fades.tick(start + std::time::Duration::from_millis(70));
        let half = fades.get(1, true);
        assert!(half > 0.0 && half < 1.0);
        // Voltar no meio parte de onde está, sem pulo.
        assert_eq!(fades.get(1, false), half);
        fades.tick(start + std::time::Duration::from_millis(400));
        assert_eq!(fades.get(1, false), 0.0);
    }

    #[test]
    fn zetten_entrance_starts_again_on_another_screen() {
        let start = Instant::now();
        let after = |ms| start + std::time::Duration::from_millis(ms);
        let mut entrance = Entrance::default();
        assert_eq!(entrance.shown(1, start, SLOW, Curve::Quart), 0.0);
        let half = entrance.shown(1, after(100), SLOW, Curve::Quart);
        assert!(half > 0.0 && half < 1.0);
        assert_eq!(entrance.shown(1, after(500), SLOW, Curve::Quart), 1.0);
        assert_eq!(entrance.shown(2, after(600), SLOW, Curve::Quart), 0.0);
        assert!(!entrance.fresh);
        entrance.clear();
        assert_eq!(entrance.shown(2, after(700), SLOW, Curve::Quart), 0.0);
        assert!(entrance.fresh);
    }

    #[test]
    fn zetten_curves_start_at_zero_and_end_at_one() {
        for curve in [Curve::Cubic, Curve::Quart, Curve::Back] {
            assert!(curve.at(0.0).abs() < 1e-4);
            assert!((curve.at(1.0) - 1.0).abs() < 1e-4);
        }
        assert!(Curve::Back.at(0.7) > 1.0);
    }
}
