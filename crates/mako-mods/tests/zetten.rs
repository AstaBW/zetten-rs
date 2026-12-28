//! O que o jogador do ZETTEN encontra: só os mods do ZETTEN, com os padrões do Java.
#![cfg(not(feature = "catalogo-mako"))]
#![allow(clippy::expect_used)]

use std::collections::HashSet;

use mako_mods::{BUILTIN, CPS, ModConfig, SettingKind};

#[test]
fn zetten_ships_its_mods_without_repeats() {
    assert!(!mako_mods::MAKO_EXTRAS);
    let ids: HashSet<_> = BUILTIN.iter().map(|info| info.id).collect();
    let names: HashSet<_> = BUILTIN.iter().map(|info| info.name).collect();
    assert_eq!((ids.len(), names.len()), (BUILTIN.len(), BUILTIN.len()));
    for id in [
        CPS,
        mako_mods::REACH,
        mako_mods::HIT_DELAY,
        mako_mods::NO_SCROLL,
    ] {
        assert!(ids.contains(id), "{id}");
    }
}

#[test]
fn zetten_every_option_starts_inside_its_own_limits() {
    for info in BUILTIN {
        let keys: HashSet<_> = info.settings.iter().map(|setting| setting.key).collect();
        assert_eq!(keys.len(), info.settings.len(), "{}", info.id);
        for setting in info.settings {
            let good = match setting.kind {
                SettingKind::Range {
                    min, max, default, ..
                } => min < max && (min..=max).contains(&default),
                SettingKind::Choice { options, default } => default < options.len(),
                _ => true,
            };
            assert!(good, "{} {}", info.id, setting.key);
        }
    }
}

#[test]
fn zetten_starts_with_the_same_mods_on_as_the_java_one() {
    let config = ModConfig::default();
    let on: Vec<_> = BUILTIN
        .iter()
        .filter(|info| config.enabled(info.id))
        .map(|info| info.name)
        .collect();
    let java = [
        "FPS Counter",
        "CPS Counter",
        "Ping Counter",
        "Toggle Sprint",
        "Centered Inventory",
        "1.7 Animations",
        "No Scroll",
        "Emotes",
        "No Hit Delay Fix",
        "Teclas de mensagem",
        "Botões na print",
        // No Java quem mostra o céu da textura é o OptiFine.
        "Custom Sky",
    ];
    let (on, java): (HashSet<_>, HashSet<_>) = (on.into_iter().collect(), java.into());
    assert_eq!(on, java);
}

#[test]
fn zetten_mako_only_mods_cannot_be_turned_on() {
    let mut config = ModConfig::default();
    config.set_enabled(mako_mods::COOLDOWNS, true);
    assert!(!config.enabled(mako_mods::COOLDOWNS));
}

#[test]
fn zetten_chat_key_texts_are_saved() {
    let mut config = ModConfig::default();
    config.set_chat_text(2, " §c/lobby ");
    let mut loaded = ModConfig::from_json(&config.to_json()).expect("json");
    assert_eq!(loaded.chat_text(2), "c/lobby");
    assert_eq!(loaded.chat_text(0), "");
    loaded.reset(mako_mods::CHAT_HOTKEYS);
    assert_eq!(loaded.chat_text(2), "");
}

#[test]
fn zetten_choice_to_turn_cps_off_is_kept() {
    let mut config = ModConfig::default();
    config.set_enabled(CPS, false);
    let loaded = ModConfig::from_json(&config.to_json()).expect("json");
    assert!(!loaded.enabled(CPS));
}
