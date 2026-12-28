//! Sound Filter, passado do Java (`SoundFilterModule`).

use super::SOUND_FILTER;
use crate::ModConfig;

/// Opção do mod e o pedaço do nome do som que ela cala.
const RULES: [(&str, &str); 6] = [
    ("rain", "weather.rain"),
    ("thunder", "thunder"),
    ("explosions", "explode"),
    ("fireworks", "firework"),
    ("portals", "portal"),
    ("villagers", "villager"),
];

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct SoundFilter([bool; RULES.len()]);

impl SoundFilter {
    pub fn read(config: &ModConfig, active: bool) -> Self {
        Self(RULES.map(|(key, _)| active && config.flag(SOUND_FILTER, key)))
    }

    pub fn blocks(&self, sound: &str) -> bool {
        RULES
            .iter()
            .zip(self.0)
            .any(|((_, part), on)| on && sound.contains(part))
    }
}

#[cfg(all(test, not(feature = "catalogo-mako")))]
mod tests {
    use super::*;

    #[test]
    fn zetten_filter_silences_only_what_is_on() {
        let config = ModConfig::default();
        let filter = SoundFilter::read(&config, true);
        assert!(filter.blocks("ambient.weather.rain"));
        assert!(filter.blocks("ambient.weather.thunder"));
        assert!(!filter.blocks("random.explode"));
        assert!(!filter.blocks("game.player.hurt"));
        let off = SoundFilter::read(&config, false);
        assert!(!off.blocks("ambient.weather.rain"));
    }
}
