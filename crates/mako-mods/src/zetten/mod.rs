//! Os mods do ZETTEN. No jogo só existe o que está em [`BUILTIN`].
//!
//! O catálogo original do Mako fica fora do jogo. Ele só entra com o recurso `catalogo-mako`, usado
//! para rodar os testes do motor.

#[cfg(not(feature = "catalogo-mako"))]
mod catalog;
mod chat_keys;
mod cps;
mod frames;
mod height;
mod hits;
mod java_profiles;
mod sounds;

#[cfg(not(feature = "catalogo-mako"))]
pub use catalog::BUILTIN;
pub use chat_keys::{CHAT_KEY_NAMES, CHAT_KEYS, ChatKeyGate, MAX_CHAT_KEY_CHARS, clean_chat_text};
pub use cps::{CPS_FORMATS, ClickCounter, cps_text, hud_line};
pub use frames::{FRAME_COLUMNS, FrameColumn, FrameSummary, FrameTimes};
pub use height::{blocks_left, height_limit_in};
pub use hits::{HitStats, HitView, distance_to_box};
pub use java_profiles::{from_java, java_profiles_dir, read_java_profiles, small_config, to_java};
pub use sounds::SoundFilter;

pub const REACH: &str = "reach";
pub const HIT_DELAY: &str = "hit_delay";
pub const TIME_CHANGER: &str = "time_changer";
pub const WEATHER_CHANGER: &str = "weather_changer";
pub const CENTERED_INVENTORY: &str = "centered_inventory";
pub const SOUND_FILTER: &str = "sound_filter";
pub const NO_SCROLL: &str = "no_scroll";
pub const HELD_ITEM: &str = "held_item";
pub const HEIGHT_LIMIT: &str = "height_limit";
pub const FRAME_TIME: &str = "frame_time";
pub const GUI_SCALE: &str = "gui_scale";
pub const BORDERLESS: &str = "borderless";
pub const MINIMAL_BOBBING: &str = "minimal_bobbing";
pub const STRETCHED: &str = "stretched_res";
pub const CHAT_HOTKEYS: &str = "chat_hotkeys";
pub const SCREENSHOTS: &str = "screenshots";
pub const COLOR_SATURATION: &str = "color_saturation";
pub const KILL_EFFECTS: &str = "kill_effects";
pub const NO_HIT_DELAY: &str = "no_hit_delay";
pub const SKIN_3D: &str = "skin_3d";
pub const MUSH_OVERLAY: &str = "mush_overlay";
pub const MUSH_BEDWARS: &str = "mush_bedwars";
pub const CAPE_PHYSICS: &str = "cape_physics";
pub const EMOTES: &str = "emotes";
pub const MUSIC: &str = "music";
pub const REPLAY: &str = "replay";

/// Mods que já vêm ligados, como no ZETTEN em Java.
#[cfg(not(feature = "catalogo-mako"))]
pub(crate) const ON_BY_DEFAULT: &[&str] = &[
    crate::FPS,
    crate::CPS,
    crate::PING,
    crate::TOGGLE_SPRINT,
    crate::OLD_ANIMATIONS,
    crate::CUSTOM_SKY,
    EMOTES,
    CENTERED_INVENTORY,
    NO_SCROLL,
    NO_HIT_DELAY,
    CHAT_HOTKEYS,
    SCREENSHOTS,
];
#[cfg(feature = "catalogo-mako")]
pub(crate) const ON_BY_DEFAULT: &[&str] = &[];
