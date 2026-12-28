//! Reach Display e Hit Delay Display, passados do Java (`ReachModule` e `HitDelayModule`).

use std::time::{Duration, Instant};

use crate::{ModConfig, SettingValue};

/// Um intervalo maior que este começa uma sequência nova.
const MAX_INTERVAL: Duration = Duration::from_secs(2);
const RESET_AFTER: f32 = 3.0;

/// O que a tela mostra agora; `None` vira "--".
#[derive(Debug, Default, Clone, Copy, PartialEq)]
pub struct HitView {
    pub reach: Option<f64>,
    pub delay: Option<u64>,
}

#[derive(Debug, Default, Clone, Copy)]
pub struct HitStats {
    reach: Option<(f64, Instant)>,
    last: Option<Instant>,
    interval: Option<Duration>,
}

impl HitStats {
    pub fn attack(&mut self, reach: f64, living: bool, now: Instant) {
        self.reach = Some((reach, now));
        if !living {
            return;
        }
        if let Some(last) = self.last {
            let interval = now.saturating_duration_since(last);
            self.interval = (interval <= MAX_INTERVAL).then_some(interval);
        }
        self.last = Some(now);
    }

    pub fn view(&self, config: &ModConfig, now: Instant) -> HitView {
        let fresh = |id: &str, at: Instant| {
            let seconds = match config.value(id, "reset_after") {
                Some(SettingValue::Number(seconds)) if seconds > 0.0 => seconds,
                _ => RESET_AFTER,
            };
            now.saturating_duration_since(at) <= Duration::from_secs_f32(seconds)
        };
        HitView {
            reach: self
                .reach
                .and_then(|(reach, at)| fresh(super::REACH, at).then_some(reach)),
            delay: self.interval.zip(self.last).and_then(|(interval, at)| {
                fresh(super::HIT_DELAY, at).then_some(interval.as_millis() as u64)
            }),
        }
    }

    pub fn clear(&mut self) {
        *self = Self::default();
    }
}

/// Distância de um ponto até a caixa; 0 quando ele está dentro.
pub fn distance_to_box(point: [f64; 3], min: [f64; 3], max: [f64; 3]) -> f64 {
    (0..3)
        .map(|i| point[i] - point[i].clamp(min[i], max[i]))
        .map(|d| d * d)
        .sum::<f64>()
        .sqrt()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn zetten_reach_goes_to_the_nearest_side_of_the_box() {
        let (min, max) = ([-0.3, 0.0, 2.7], [0.3, 1.8, 3.3]);
        assert!((distance_to_box([0.0, 1.62, 0.0], min, max) - 2.7).abs() < 1e-9);
        assert_eq!(distance_to_box([0.0, 1.0, 3.0], min, max), 0.0);
    }

    #[test]
    fn zetten_hit_delay_measures_the_last_two_hits_and_expires() {
        let config = ModConfig::default();
        let start = Instant::now();
        let at = |ms: u64| start + Duration::from_millis(ms);
        let mut hits = HitStats::default();
        assert_eq!(hits.view(&config, start), HitView::default());
        hits.attack(2.5, true, at(0));
        assert_eq!(hits.view(&config, at(10)).delay, None);
        hits.attack(2.87, true, at(312));
        // Bater num quadro ou barco conta para o reach, não para o ritmo.
        hits.attack(1.0, false, at(400));
        let view = hits.view(&config, at(500));
        assert_eq!((view.reach, view.delay), (Some(1.0), Some(312)));
        assert_eq!(hits.view(&config, at(9000)), HitView::default());
        hits.attack(3.0, true, at(9000));
        assert_eq!(hits.view(&config, at(9000)).delay, None);
        hits.clear();
        assert_eq!(hits.view(&config, at(9000)), HitView::default());
    }
}
