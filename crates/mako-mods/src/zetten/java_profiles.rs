//! Os perfis do ZETTEN em Java, lidos (nunca escritos) para o ZETTEN em Rust.

use std::path::{Path, PathBuf};

use base64::Engine as _;
use serde_json::{Map, Value, json};

use crate::{CROSSHAIR_GRID, ModConfig};

const MAX_BYTES: u64 = 512 * 1024;
const MAX_FILES: usize = 12;
/// `CrosshairDrawing.PREFIX`.
const DRAWING: &str = "ZMIRA1-";

/// Como o valor do Java vira o do Rust.
#[derive(Clone, Copy)]
enum As {
    Same,
    Not,
    Color,
    /// Só a transparência da cor, em porcentagem do valor de fábrica.
    AlphaOf(f64),
    /// Se a cor aparece.
    Visible,
    Times(f64),
    /// 100 menos o valor.
    Rest,
    /// 100 dividido pelo valor.
    Under,
    Key,
    /// O nome do Java para a posição da lista no Rust.
    Pick(&'static [(&'static str, usize)]),
}

type Link = (&'static str, &'static str, As);

const FORMAT: As = As::Pick(&[
    ("VALUE_LABEL", 0),
    ("LABEL_VALUE", 1),
    ("BRACKETS", 2),
    ("VALUE_ONLY", 3),
]);
const SCALES: As = As::Pick(&[
    ("GAME", 0),
    ("SMALL", 1),
    ("NORMAL", 2),
    ("LARGE", 3),
    ("HUGE", 4),
    ("AUTO", 5),
]);
/// `HudFont`.
const FONTS: As = As::Pick(&[
    ("MINECRAFT", 0),
    ("ARIAL", 1),
    ("SEGOE_UI", 2),
    ("VERDANA", 3),
    ("TAHOMA", 4),
    ("TREBUCHET", 5),
    ("CONSOLAS", 6),
    ("COURIER", 7),
    ("GEORGIA", 8),
    ("TIMES", 9),
    ("COMIC_SANS", 10),
    ("IMPACT", 11),
]);
const HUD: &[Link] = &[
    ("font", "font", FONTS),
    ("background", "background", As::Same),
    ("background_color", "background_color", As::Color),
    ("text_color", "text_color", As::Color),
];

/// O mod do Java, o mesmo mod aqui, e as opções que mudam de nome ou de formato. As de mesmo nome passam sozinhas.
const MODS: &[(&str, &str, &[Link])] = &[
    ("fps", crate::FPS, &[("format", "format", FORMAT)]),
    (
        "cps",
        crate::CPS,
        &[
            ("format", "format", FORMAT),
            ("show_right", "right", As::Same),
        ],
    ),
    ("ping", crate::PING, &[("format", "format", FORMAT)]),
    (
        "keystrokes",
        crate::KEYSTROKES,
        &[
            ("show_mouse", "mouse", As::Same),
            ("show_cps", "mouse_cps", As::Same),
            ("show_space", "space", As::Same),
            ("pressed_color", "pressed_color", As::Color),
            ("pressed_text", "pressed_text", As::Color),
        ],
    ),
    (
        "armor_status",
        crate::ARMOR_STATUS,
        &[
            ("show_hand", "held", As::Same),
            ("color_durability", "durability_color", As::Same),
            (
                "durability",
                "durability",
                As::Pick(&[("VALUE", 0), ("PERCENT", 2), ("NONE", 4)]),
            ),
        ],
    ),
    (
        "potion_effects",
        crate::POTION_STATUS,
        &[("show_icon", "icons", As::Same)],
    ),
    ("direction", crate::DIRECTION, &[]),
    (
        "coordinates",
        crate::COORDINATES,
        &[("show_facing", "facing", As::Same)],
    ),
    (
        "speedometer",
        crate::SPEEDOMETER,
        &[(
            "unit",
            "unit",
            As::Pick(&[("BLOCKS_PER_SECOND", 0), ("KMH", 1)]),
        )],
    ),
    ("reach", super::REACH, &[("format", "format", FORMAT)]),
    ("combo", crate::COMBO, &[("format", "format", FORMAT)]),
    (
        "hit_delay",
        super::HIT_DELAY,
        &[("format", "format", FORMAT)],
    ),
    ("held_item", super::HELD_ITEM, &[]),
    ("height_limit", super::HEIGHT_LIMIT, &[]),
    ("frame_time", super::FRAME_TIME, &[]),
    ("mush_bedwars", super::MUSH_BEDWARS, &[]),
    (
        "mush_overlay",
        super::MUSH_OVERLAY,
        &[
            (
                "show",
                "show",
                As::Pick(&[("HOLD", 0), ("TOGGLE", 1), ("ALWAYS", 2)]),
            ),
            ("key", "key", As::Key),
            (
                "mode",
                "mode",
                As::Pick(&[
                    ("AUTO", 0),
                    ("BEDWARS", 1),
                    ("BED_FIGHT", 2),
                    ("BED_RUSH", 3),
                    ("SOUP_SIMULATOR", 4),
                    ("SOUP", 5),
                    ("SUMO", 6),
                    ("BOXING", 7),
                    ("BRIDGE", 8),
                    ("FIREBALL_FIGHT", 9),
                    ("PEARL_FIGHT", 10),
                    ("UHC", 11),
                    ("COMBO", 12),
                    ("GAPPLE", 13),
                    ("NO_DEBUFF", 14),
                    ("GLADIATOR", 15),
                    ("LAVA", 16),
                ]),
            ),
            (
                "sort",
                "sort",
                As::Pick(&[("RATIO", 0), ("LEVEL", 1), ("WINS", 2), ("WINSTREAK", 3)]),
            ),
        ],
    ),
    (
        "cape_physics",
        super::CAPE_PHYSICS,
        &[("sway", "sway", As::Times(100.0))],
    ),
    ("emotes", super::EMOTES, &[("emote_key", "key", As::Key)]),
    ("clock", crate::CLOCK, &[]),
    (
        "server_address",
        crate::SERVER_ADDRESS,
        &[("show_icon", "show_logo", As::Same)],
    ),
    ("pack_display", crate::PACK_DISPLAY, &[]),
    (
        "scoreboard",
        crate::SCOREBOARD,
        &[
            ("hide_scoreboard", "hide", As::Same),
            ("text_shadow", "shadow", As::Same),
        ],
    ),
    (
        "boss_bars",
        crate::BOSS_BAR,
        &[("hide_server_bar", "hide", As::Same)],
    ),
    (
        "titles",
        crate::TITLES,
        &[
            ("hide_titles", "titles", As::Not),
            ("scale", "scale", As::Times(100.0)),
        ],
    ),
    (
        "toggle_sprint",
        crate::TOGGLE_SPRINT,
        &[("show_text", "status", As::Same)],
    ),
    (
        "toggle_sneak",
        crate::TOGGLE_SNEAK,
        &[("show_text", "status", As::Same)],
    ),
    ("no_hurt_cam", crate::HURT_CAM, &[]),
    ("no_hit_delay", super::NO_HIT_DELAY, &[]),
    (
        "crosshair",
        crate::CUSTOM_CROSSHAIR,
        &[
            ("color", "custom_color", As::Color),
            ("player_highlight", "highlight", As::Same),
            ("player_color", "highlight_color", As::Color),
            ("outline_color", "outline_color", As::Color),
            (
                "style",
                "shape",
                As::Pick(&[("CROSS", 1), ("DOT", 2), ("CIRCLE", 3), ("CROSS_DOT", 5)]),
            ),
        ],
    ),
    (
        "zoom",
        crate::ZOOM,
        &[
            ("factor", "fov_percent", As::Under),
            ("scroll_zoom", "scroll", As::Same),
            ("zoom_key", "key", As::Key),
        ],
    ),
    ("fov_changer", crate::FOV_CHANGER, &[]),
    (
        "perspective",
        crate::FREELOOK,
        &[
            ("mode", "mode", As::Pick(&[("HOLD", 0), ("TOGGLE", 1)])),
            ("perspective_key", "key", As::Key),
        ],
    ),
    (
        "fullbright",
        crate::FULLBRIGHT,
        &[("toggle_key", "key", As::Key)],
    ),
    ("time_changer", super::TIME_CHANGER, &[]),
    (
        "weather_changer",
        super::WEATHER_CHANGER,
        &[(
            "weather",
            "weather",
            As::Pick(&[("CLEAR", 0), ("RAIN", 1), ("THUNDER", 2)]),
        )],
    ),
    (
        "particles",
        crate::PARTICLE_CHANGER,
        &[
            ("multiplier", "crit_multiplier", As::Same),
            ("multiplier", "sharpness_multiplier", As::Same),
            ("always_crit", "always_show", As::Same),
        ],
    ),
    (
        "block_overlay",
        crate::BLOCK_OUTLINE,
        &[
            ("color", "color", As::Color),
            ("width", "thickness", As::Same),
            ("fill_color", "fill_color", As::Color),
        ],
    ),
    (
        "hit_color",
        crate::HIT_COLOUR,
        &[
            ("color", "color", As::Color),
            ("color", "strength", As::AlphaOf(255.0)),
        ],
    ),
    (
        "kill_effects",
        super::KILL_EFFECTS,
        &[(
            "effect",
            "effect",
            As::Pick(&[
                ("LIGHTNING", 0),
                ("FIREWORK", 1),
                ("EXPLOSION", 2),
                ("FLAME", 3),
                ("BLOOD", 4),
                ("RANDOM", 5),
            ]),
        )],
    ),
    (
        "nametags",
        crate::NAMETAG,
        &[
            ("own_nametag", "own", As::Same),
            ("background", "background", As::Color),
            ("shadow", "shadow", As::Same),
        ],
    ),
    ("tnt_timer", crate::TNT_COUNTDOWN, &[]),
    (
        "gui_scale",
        super::GUI_SCALE,
        &[("hud", "hud", SCALES), ("menus", "menus", SCALES)],
    ),
    (
        "waypoints",
        crate::WAYPOINTS,
        &[("beam", "beacon", As::Same)],
    ),
    (
        "hitbox",
        crate::HITBOX,
        &[
            ("color", "players", As::Color),
            ("color", "mobs", As::Color),
            ("color", "other", As::Color),
        ],
    ),
    (
        "item_scale",
        crate::VIEW_MODEL,
        &[("scale", "size", As::Times(100.0))],
    ),
    ("flat_items", crate::ITEM_PHYSICS, &[]),
    ("skin_3d", super::SKIN_3D, &[]),
    ("borderless", super::BORDERLESS, &[]),
    ("nick", crate::NICK_HIDER, &[]),
    (
        "tab",
        crate::TAB_LIST,
        &[("background", "background", As::AlphaOf(128.0))],
    ),
    ("centered_inventory", super::CENTERED_INVENTORY, &[]),
    (
        "minimal_bobbing",
        super::MINIMAL_BOBBING,
        &[(
            "mode",
            "mode",
            As::Pick(&[("HAND_ONLY", 0), ("LESS", 1), ("CUSTOM", 2)]),
        )],
    ),
    (
        "overlay",
        crate::LOW_FIRE,
        &[
            ("fire", "lower", As::Rest),
            ("xp_color", "xp_color", As::Color),
        ],
    ),
    (
        "vignette",
        crate::LOW_HEALTH,
        &[
            ("strength", "edge", As::Same),
            ("color", "edge_color", As::Color),
            ("low_health_at", "hearts", As::Same),
        ],
    ),
    (
        "old_animations",
        crate::OLD_ANIMATIONS,
        &[
            ("blockhit", "block_hit", As::Same),
            ("using_swing", "use_swing", As::Same),
            ("armor_damage", "armour_tint", As::Same),
            ("third_person_block", "third_person_item", As::Same),
        ],
    ),
    ("motion_blur", crate::MOTION_BLUR, &[]),
    ("color_saturation", super::COLOR_SATURATION, &[]),
    (
        "stretched_res",
        super::STRETCHED,
        &[(
            "ratio",
            "ratio",
            As::Pick(&[("R4_3", 0), ("R5_4", 1), ("R3_2", 2), ("R16_10", 3)]),
        )],
    ),
    ("chat_tweaks", crate::CHAT, &[]),
    (
        "chat_hotkeys",
        super::CHAT_HOTKEYS,
        &[
            ("key_1", "key_1", As::Key),
            ("key_2", "key_2", As::Key),
            ("key_3", "key_3", As::Key),
            ("key_4", "key_4", As::Key),
            ("key_5", "key_5", As::Key),
            ("key_6", "key_6", As::Key),
        ],
    ),
    ("screenshots", super::SCREENSHOTS, &[]),
    ("sound_filter", super::SOUND_FILTER, &[]),
    ("no_scroll", super::NO_SCROLL, &[]),
    (
        "music",
        super::MUSIC,
        &[
            ("bar_color", "bar_color", As::Color),
            ("previous_key", "previous_key", As::Key),
            ("play_key", "play_key", As::Key),
            ("next_key", "next_key", As::Key),
        ],
    ),
    (
        "replay",
        super::REPLAY,
        &[
            (
                "record",
                "record",
                As::Pick(&[("MATCHES", 0), ("EVERYTHING", 1)]),
            ),
            ("mark_key", "mark_key", As::Key),
            ("controls_key", "controls_key", As::Key),
        ],
    ),
];

fn argb(value: &Value) -> Option<u32> {
    let text = value.get("argb")?.as_str()?.strip_prefix('#')?;
    (text.len() == 8).then(|| u32::from_str_radix(text, 16).ok())?
}

/// Só passa o que o motor aceita: o resto fica no valor de fábrica.
fn turned(id: &str, key: &str, how: As, value: &Value) -> Option<Value> {
    let number = || value.as_f64().filter(|v| v.is_finite());
    match how {
        As::Same => Some(value.clone()),
        As::Not => Some(Value::Bool(!value.as_bool()?)),
        As::Color => {
            let color = argb(value)?.rotate_left(8);
            Some(Value::from(format!("#{color:08x}")))
        }
        As::AlphaOf(whole) => {
            let percent = f64::from(argb(value)? >> 24) / whole * 100.0;
            Some(json!(percent.round()))
        }
        As::Visible => Some(Value::Bool(argb(value)? >> 24 > 0)),
        As::Times(by) => Some(json!(number()? * by)),
        As::Rest => Some(json!(100.0 - number()?)),
        As::Under => Some(json!(100.0 / number()?.max(1.0))),
        As::Key => {
            let code = value.as_i64()?;
            Some(if code == -1 { json!([]) } else { json!([code]) })
        }
        As::Pick(names) => {
            let name = value.as_str()?;
            let at = names.iter().find(|(java, _)| *java == name)?.1;
            let info = crate::BUILTIN.iter().find(|info| info.id == id)?;
            let def = info.settings.iter().find(|def| def.key == key)?;
            match def.kind {
                crate::catalog::SettingKind::Choice { options, .. } => {
                    options.get(at).map(|name| Value::from(*name))
                }
                _ => None,
            }
        }
    }
}

fn drawing(code: &str) -> Option<Vec<u16>> {
    let code = code.strip_prefix(DRAWING)?;
    let bits = base64::engine::general_purpose::URL_SAFE_NO_PAD
        .decode(code)
        .ok()?;
    let mut rows = vec![0_u16; CROSSHAIR_GRID];
    for at in 0..CROSSHAIR_GRID * CROSSHAIR_GRID {
        if bits.get(at >> 3)? >> (at & 7) & 1 != 0 {
            rows[at / CROSSHAIR_GRID] |= 1 << (at % CROSSHAIR_GRID);
        }
    }
    Some(rows)
}

/// O que não é só trocar o nome da opção.
fn special(java: &str, from: &Map<String, Value>, to: &mut Map<String, Value>) {
    let flag = |key: &str| from.get(key).and_then(Value::as_bool);
    let number = |key: &str| from.get(key).and_then(Value::as_f64);
    let fade = |to: &mut Map<String, Value>, key: &str, percent: f64| {
        if let Some(Value::String(color)) = to.get_mut(key)
            && color.len() == 9
        {
            let alpha = (percent.clamp(0.0, 100.0) * 2.55).round() as u8;
            color.truncate(7);
            color.push_str(&format!("{alpha:02x}"));
        }
    };
    match java {
        "scoreboard" if flag("background") == Some(false) => {
            to.insert("background".into(), json!(0.0));
        }
        "scoreboard" => {
            to.remove("background");
        }
        "crosshair" if number("gap") == Some(0.0) => {
            if from.get("style").and_then(Value::as_str) == Some("CROSS") {
                to.insert("shape".into(), Value::from("Cruz"));
            }
        }
        "block_overlay" => {
            if let Some(percent) = number("opacity") {
                fade(to, "color", percent);
            }
            if flag("outline") == Some(false) {
                fade(to, "color", 0.0);
            }
            if let Some(percent) = number("fill_opacity") {
                fade(to, "fill_color", percent);
            }
        }
        "clock" => {
            let name = if flag("h24") == Some(false) {
                "12 horas"
            } else {
                "24 horas"
            };
            to.insert("format".into(), Value::from(name));
        }
        "chat_tweaks" if flag("no_background") == Some(true) => {
            to.insert("background".into(), json!(0.0));
        }
        _ => {}
    }
}

/// Um perfil do Java como as opções daqui; `None` se o arquivo não for um perfil.
pub fn from_java(text: &str) -> Option<ModConfig> {
    let root: Value = serde_json::from_str(text).ok()?;
    let modules = root.get("modules")?.as_object()?;
    let mut mods = Map::new();
    for (java, id, links) in MODS {
        let Some(entry) = modules.get(*java).and_then(Value::as_object) else {
            continue;
        };
        let empty = Map::new();
        let from = entry
            .get("settings")
            .and_then(Value::as_object)
            .unwrap_or(&empty);
        let mut settings = from.clone();
        for (key, own, how) in HUD.iter().chain(links.iter()) {
            settings.remove(*own);
            if let Some(value) = from.get(*key).and_then(|v| turned(id, own, *how, v)) {
                settings.insert((*own).to_string(), value);
            }
        }
        special(java, from, &mut settings);
        let mut state = Map::new();
        let on = entry.get("enabled").and_then(Value::as_bool);
        state.insert("enabled".into(), Value::Bool(on.unwrap_or(false)));
        if let Some(place) = entry.get("position") {
            let scale = from.get("scale").cloned().unwrap_or(json!(1.0));
            let hud = json!({"x": place.get("x"), "y": place.get("y"), "scale": scale});
            state.insert("hud".into(), hud);
        }
        if *java == "crosshair"
            && from.get("style").and_then(Value::as_str) == Some("CUSTOM")
            && let Some(rows) = entry
                .get("drawing")
                .and_then(Value::as_str)
                .and_then(drawing)
        {
            state.insert("pixels".into(), json!(rows));
        }
        if *java == "nick" {
            let nick = from.get("nick").cloned().unwrap_or_default();
            state.insert("text".into(), nick);
        }
        if *java == "chat_hotkeys" {
            let texts: Vec<_> = (1..=crate::CHAT_KEYS)
                .map(|n| from.get(&format!("text_{n}")).cloned().unwrap_or_default())
                .collect();
            state.insert("texts".into(), Value::Array(texts));
        }
        state.insert("settings".into(), Value::Object(settings));
        mods.insert((*id).to_string(), Value::Object(state));
    }
    ModConfig::from_json(&json!({ "mods": mods }).to_string()).ok()
}

/// A pasta dos perfis do ZETTEN em Java, onde o launcher guarda.
pub fn java_profiles_dir() -> Option<PathBuf> {
    // Uma pasta de configurações de teste não mistura os perfis de verdade.
    if std::env::var_os("ZETTEN_SEM_PERFIS_JAVA").is_some() {
        return None;
    }
    let home = if cfg!(windows) {
        std::env::var_os("APPDATA")
    } else {
        std::env::var_os("HOME")
    };
    Some(PathBuf::from(home?).join(".zetten/instances/1.8.9/config/zetten/profiles"))
}

/// Os perfis da pasta, em ordem de nome.
pub fn read_java_profiles(dir: &Path) -> Vec<(String, ModConfig)> {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return Vec::new();
    };
    let mut files: Vec<_> = entries
        .flatten()
        .map(|entry| entry.path())
        .filter(|path| path.extension().is_some_and(|kind| kind == "json"))
        .filter(|path| std::fs::metadata(path).is_ok_and(|m| m.len() <= MAX_BYTES))
        .collect();
    files.sort();
    files.truncate(MAX_FILES);
    files
        .into_iter()
        .filter_map(|path| {
            let name = path.file_stem()?.to_str()?.to_owned();
            Some((name, from_java(&std::fs::read_to_string(&path).ok()?)?))
        })
        .collect()
}

#[cfg(all(test, not(feature = "catalogo-mako")))]
mod tests {
    use super::*;
    use crate::SettingValue;

    #[test]
    fn zetten_every_java_link_points_at_a_real_option() {
        for (java, id, links) in MODS {
            let info = crate::BUILTIN.iter().find(|info| info.id == *id);
            let info = info.unwrap_or_else(|| panic!("{java}: {id}"));
            for (_, own, _) in *links {
                assert!(
                    info.settings.iter().any(|def| def.key == *own),
                    "{java}: {own}"
                );
            }
        }
    }

    /// Lê os perfis de verdade deste computador, só quando pedido.
    #[test]
    #[ignore = "usa os perfis de quem está rodando"]
    fn zetten_real_java_profiles_open() {
        let found = read_java_profiles(&java_profiles_dir().unwrap());
        for (name, config) in &found {
            let on: Vec<_> = crate::BUILTIN
                .iter()
                .filter(|info| config.enabled(info.id))
                .map(|info| info.id)
                .collect();
            println!("{name}: {} ligados {on:?}", on.len());
        }
        assert!(!found.is_empty());
    }

    #[test]
    fn zetten_a_java_profile_keeps_mods_options_and_places() {
        let text = r##"{"formatVersion":1,"modules":{
            "fps":{"enabled":true,"settings":{"scale":1.5,"background":false,
                "text_color":{"argb":"#FF102030","chroma":false},"format":"VALUE_ONLY"},
                "position":{"x":0.5,"y":0.25}},
            "cps":{"enabled":false,"settings":{}},
            "perspective":{"enabled":true,"settings":{"mode":"TOGGLE","perspective_key":-97}},
            "zoom":{"enabled":true,"settings":{"factor":4,"zoom_key":19}},
            "block_overlay":{"enabled":true,"settings":{"color":{"argb":"#CCFFFFFF"},"opacity":100,"width":4}},
            "crosshair":{"enabled":true,"settings":{"style":"CUSTOM"},
                "drawing":"ZMIRA1-AAAAAAAAEAAIAAQAAHAcAABAACAAEAAAAAAAAAA"},
            "unknown":{"enabled":true}}}"##;
        let config = from_java(text).unwrap();
        assert!(config.enabled(crate::FPS) && !config.enabled(crate::CPS));
        assert!(!config.flag(crate::FPS, "background"));
        assert_eq!(config.choice(crate::FPS, "format"), 3);
        assert_eq!(config.color(crate::FPS, "text_color"), 0x1020_30ff);
        let place = config.placement(crate::FPS).unwrap();
        assert_eq!((place.x, place.y, place.scale), (0.5, 0.25, 1.5));
        assert_eq!(config.choice(crate::FREELOOK, "mode"), 1);
        assert_eq!(
            config.value(crate::ZOOM, "fov_percent"),
            Some(SettingValue::Number(25.0))
        );
        assert_eq!(config.color(crate::BLOCK_OUTLINE, "color"), 0xffff_ffff);
        assert!(config.crosshair_pixels().is_some());
        assert!(from_java("{}").is_none() && from_java("oi").is_none());
    }
}
