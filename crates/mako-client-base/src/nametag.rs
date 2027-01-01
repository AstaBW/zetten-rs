use mako_mods::{ModConfig, NAMETAG, SettingValue};
use mako_render::{Color, LabelStyle};

const MIN_SCALE: f32 = 0.5;
const MAX_SCALE: f32 = 2.0;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Nametag {
    pub style: LabelStyle,
    pub face: Option<crate::font::Face>,
}

impl Nametag {
    pub fn from_config(config: &ModConfig) -> Self {
        let scale = match config.value(NAMETAG, "scale") {
            Some(SettingValue::Number(scale)) if scale.is_finite() => {
                scale.clamp(MIN_SCALE, MAX_SCALE)
            }
            _ => 1.0,
        };
        let plain = LabelStyle::default();
        // No ZETTEN é a cor do fundo; sem cor nenhuma, o nome fica sem fundo.
        let back = match config.value(NAMETAG, "background") {
            Some(SettingValue::Color(color)) => rgba_color(color),
            _ => plain.back,
        };
        Self {
            face: crate::ui_style::face_of(config, NAMETAG),
            style: LabelStyle {
                background: match config.value(NAMETAG, "background") {
                    Some(SettingValue::Bool(shown)) => shown,
                    _ => back[3] > 0.0,
                },
                back,
                shadow: config.flag(NAMETAG, "shadow"),
                scale,
                ..plain
            },
        }
    }
}

fn rgba_color(color: u32) -> Color {
    color.to_be_bytes().map(|part| f32::from(part) / 255.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn defaults_keep_the_vanilla_look() {
        let tag = Nametag::from_config(&ModConfig::default());
        let plain = LabelStyle::default();
        assert_eq!(
            tag.style,
            LabelStyle {
                back: tag.style.back,
                ..plain
            }
        );
        for (ours, game) in tag.style.back.iter().zip(plain.back) {
            assert!((ours - game).abs() < 0.002, "{:?}", tag.style.back);
        }
    }

    #[test]
    fn the_background_colour_reaches_the_style() {
        if mako_mods::MAKO_EXTRAS {
            return;
        }
        let mut config = ModConfig::default();
        assert!(config.set_value(NAMETAG, "background", SettingValue::Color(0xff00_0080)));
        assert!(config.set_value(NAMETAG, "shadow", SettingValue::Bool(true)));
        let style = Nametag::from_config(&config).style;
        assert_eq!(style.back, [1.0, 0.0, 0.0, 128.0 / 255.0]);
        assert!(style.background && style.shadow);
        assert!(config.set_value(NAMETAG, "background", SettingValue::Color(0xff00_0000)));
        assert!(!Nametag::from_config(&config).style.background);
    }

    #[test]
    fn settings_reach_the_style() {
        if !mako_mods::MAKO_EXTRAS {
            return;
        }
        let mut config = ModConfig::default();
        assert!(config.set_value(NAMETAG, "background", SettingValue::Bool(false)));
        assert!(config.set_value(NAMETAG, "shadow", SettingValue::Bool(true)));
        assert!(config.set_value(NAMETAG, "scale", SettingValue::Number(1.5)));
        let tag = Nametag::from_config(&config);
        assert!(!tag.style.background);
        assert!(tag.style.shadow);
        assert_eq!(tag.style.scale, 1.5);
    }
}
