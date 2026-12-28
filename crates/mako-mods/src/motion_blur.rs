use crate::{MOTION_BLUR, ModConfig, SettingValue};

pub(crate) const MIN_STRENGTH: f32 = 1.0;
pub(crate) const MAX_STRENGTH: f32 = 10.0;
pub(crate) const DEFAULT_STRENGTH: f32 = 5.0;
const WEAKEST_KEEP: f32 = 0.2;
const STRONGEST_KEEP: f32 = 0.9;
/// Um quadro do ZETTEN em Java numa partida: 250 FPS.
const JAVA_FRAME_SECONDS: f32 = 0.004;
const REFERENCE_FPS: f32 = 60.0;
const MIN_FRAME_SECONDS: f32 = 0.0005;
const MAX_FRAME_SECONDS: f32 = 0.1;

pub fn strength(config: &ModConfig, active: bool) -> Option<f32> {
    if !active {
        return None;
    }
    let value = match config.value(MOTION_BLUR, "strength") {
        Some(SettingValue::Number(value)) if value.is_finite() => value,
        _ => DEFAULT_STRENGTH,
    };
    Some(value.clamp(MIN_STRENGTH, MAX_STRENGTH))
}

/// Quanto do quadro anterior fica na tela, com a mesma conta do Java (`MotionBlurModule`).
pub fn blend_weight(strength: f32, frame_seconds: f32) -> f32 {
    if crate::MAKO_EXTRAS {
        engine_weight(strength, frame_seconds)
    } else {
        zetten_weight(strength, frame_seconds)
    }
}

fn zetten_weight(strength: f32, frame_seconds: f32) -> f32 {
    if frame_seconds.is_nan() || frame_seconds <= 0.0 {
        return 0.0;
    }
    let strength = if strength.is_finite() {
        strength.clamp(MIN_STRENGTH, MAX_STRENGTH)
    } else {
        DEFAULT_STRENGTH
    };
    let trail = 0.10 * strength / MAX_STRENGTH * 0.05;
    if frame_seconds >= JAVA_FRAME_SECONDS {
        return (-frame_seconds / trail).exp().min(0.97);
    }
    // Com mais quadros do que o Java alcança, a conta dele empilha tantos que a imagem de agora quase some. Aqui o rastro
    // fica do tamanho que o Java mostra a 250 FPS (o atraso médio dos quadros misturados é o mesmo).
    let java = (-JAVA_FRAME_SECONDS / trail).exp();
    let lag = JAVA_FRAME_SECONDS * java / (1.0 - java);
    lag / (lag + frame_seconds)
}

fn engine_weight(strength: f32, frame_seconds: f32) -> f32 {
    let strength = if strength.is_finite() {
        strength.clamp(MIN_STRENGTH, MAX_STRENGTH)
    } else {
        DEFAULT_STRENGTH
    };
    let seconds = if frame_seconds.is_finite() {
        frame_seconds.clamp(MIN_FRAME_SECONDS, MAX_FRAME_SECONDS)
    } else {
        1.0 / REFERENCE_FPS
    };
    let t = (strength - MIN_STRENGTH) / (MAX_STRENGTH - MIN_STRENGTH);
    let keep = WEAKEST_KEEP + t * (STRONGEST_KEEP - WEAKEST_KEEP);
    keep.powf(seconds * REFERENCE_FPS)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stronger_blur_keeps_more_of_the_previous_frame() {
        let mut last = 0.0;
        for s in 1..=10 {
            let w = engine_weight(s as f32, 1.0 / 60.0);
            assert!(w > last, "{s}");
            last = w;
        }
        assert!((engine_weight(1.0, 1.0 / 60.0) - 0.2).abs() < 1e-5);
        assert!((engine_weight(10.0, 1.0 / 60.0) - 0.9).abs() < 1e-5);
    }

    #[test]
    fn the_trail_is_as_short_as_in_the_java_client() {
        let near = |a: f32, b: f32| assert!((a - b).abs() < 1e-3, "{a} {b}");
        // Força 5: o rastro some em 2,5 ms.
        near(zetten_weight(5.0, 1.0 / 240.0), 0.189);
        near(zetten_weight(10.0, 1.0 / 240.0), 0.435);
        near(zetten_weight(1.0, 1.0 / 60.0), 0.0);
        near(zetten_weight(5.0, 0.0), 0.0);
        // Com mais FPS o rastro não cresce: o atraso médio é sempre o do Java a 250 FPS.
        let lag = |s: f32, dt: f32| {
            let keep = zetten_weight(s, dt);
            dt * keep / (1.0 - keep)
        };
        for s in [3.0, 5.0, 10.0] {
            let java = lag(s, JAVA_FRAME_SECONDS);
            for fps in [400.0, 900.0, 2000.0, 4000.0] {
                assert!((lag(s, 1.0 / fps) - java).abs() < 2e-5, "{s} {fps}");
            }
        }
        assert!(zetten_weight(5.0, 1.0 / 900.0) < 0.5);
        let mut last = 0.0;
        for s in 1..=10 {
            let w = zetten_weight(s as f32, 1.0 / 500.0);
            assert!(w > last, "{s}");
            last = w;
        }
    }

    #[test]
    fn faster_frames_keep_less_so_the_trail_lasts_the_same_time() {
        let slow = engine_weight(5.0, 1.0 / 30.0);
        let fast = engine_weight(5.0, 1.0 / 60.0);
        assert!(fast > slow);
        assert!((fast * fast - slow).abs() < 1e-4);
        assert!(engine_weight(5.0, 1.0 / 240.0) > fast);
    }

    #[test]
    fn weights_stay_below_one_for_any_input() {
        for s in [f32::NAN, f32::INFINITY, -4.0, 0.0, 99.0] {
            for dt in [f32::NAN, f32::INFINITY, -1.0, 0.0, 10.0] {
                for w in [zetten_weight(s, dt), engine_weight(s, dt)] {
                    assert!((0.0..1.0).contains(&w), "{s} {dt} {w}");
                }
            }
        }
    }

    #[test]
    fn strength_is_none_when_off_and_clamped_when_on() {
        let mut config = ModConfig::default();
        assert_eq!(strength(&config, false), None);
        assert_eq!(strength(&config, true), Some(DEFAULT_STRENGTH));
        config.set_value(MOTION_BLUR, "strength", SettingValue::Number(8.0));
        assert_eq!(strength(&config, true), Some(8.0));
        assert_eq!(strength(&config, false), None);
    }

    #[test]
    fn the_mod_is_off_by_default() {
        assert!(!ModConfig::default().enabled(MOTION_BLUR));
    }
}
