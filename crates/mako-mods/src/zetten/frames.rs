//! Os números do Frame Time Monitor: o gráfico dos últimos quadros, a média e o 1% low.

use std::time::{Duration, Instant};

pub const FRAME_COLUMNS: usize = 110;
const RECENT: usize = 1000;
const REFRESH: Duration = Duration::from_millis(500);

/// Uma coluna do gráfico.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct FrameColumn {
    pub ms: f32,
    /// 0 normal, 1 lento, 2 travadinha.
    pub level: u8,
}

/// O texto do mod, que só muda a cada meio segundo para dar para ler.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct FrameSummary {
    pub ms: f32,
    /// Quantos FPS nos piores 1% dos quadros.
    pub low: u32,
}

#[derive(Debug, Clone)]
pub struct FrameTimes {
    columns: [FrameColumn; FRAME_COLUMNS],
    next: usize,
    average: f32,
    recent: Vec<f32>,
    recent_next: usize,
    since: f32,
    frames: u32,
    shown: FrameSummary,
    refreshed: Option<Instant>,
}

impl Default for FrameTimes {
    fn default() -> Self {
        Self {
            columns: [FrameColumn::default(); FRAME_COLUMNS],
            next: 0,
            average: 0.0,
            recent: Vec::new(),
            recent_next: 0,
            since: 0.0,
            frames: 0,
            shown: FrameSummary::default(),
            refreshed: None,
        }
    }
}

impl FrameTimes {
    pub fn push(&mut self, seconds: f32, now: Instant) {
        if !seconds.is_finite() || seconds < 0.0 {
            return;
        }
        let ms = seconds * 1000.0;
        let level = if ms > 12.0 && ms > self.average * 2.2 {
            2
        } else if ms > 8.0 && ms > self.average * 1.5 {
            1
        } else {
            0
        };
        self.average = if self.average == 0.0 {
            ms
        } else {
            self.average * 0.95 + ms * 0.05
        };
        self.columns[self.next] = FrameColumn { ms, level };
        self.next = (self.next + 1) % FRAME_COLUMNS;
        if self.recent.len() < RECENT {
            self.recent.push(ms);
        } else {
            self.recent[self.recent_next] = ms;
            self.recent_next = (self.recent_next + 1) % RECENT;
        }
        self.since += ms;
        self.frames += 1;
        if self
            .refreshed
            .is_none_or(|at| now.saturating_duration_since(at) >= REFRESH)
        {
            self.refreshed = Some(now);
            self.shown = FrameSummary {
                ms: self.since / self.frames as f32,
                low: self.low(),
            };
            self.since = 0.0;
            self.frames = 0;
        }
    }

    fn low(&self) -> u32 {
        let mut sorted = self.recent.clone();
        sorted.sort_unstable_by(|a, b| b.total_cmp(a));
        let worst = &sorted[..(sorted.len() / 100).max(1).min(sorted.len())];
        let mean = worst.iter().sum::<f32>() / worst.len().max(1) as f32;
        if mean > 0.0 {
            (1000.0 / mean).round() as u32
        } else {
            0
        }
    }

    /// A média que diz o que é normal agora, em milissegundos.
    pub fn average(&self) -> f32 {
        self.average
    }

    pub fn summary(&self) -> FrameSummary {
        self.shown
    }

    /// Do quadro mais antigo ao mais novo.
    pub fn columns(&self) -> impl Iterator<Item = FrameColumn> + '_ {
        (0..FRAME_COLUMNS).map(|i| self.columns[(self.next + i) % FRAME_COLUMNS])
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn zetten_a_long_frame_shows_as_a_hitch() {
        let start = Instant::now();
        let mut times = FrameTimes::default();
        for _ in 0..200 {
            times.push(0.004, start);
        }
        times.push(0.030, start + Duration::from_secs(1));
        let last = times.columns().last();
        assert_eq!(last.map(|column| column.level), Some(2));
        // 201 quadros: os 2 piores são o de 30 ms e um de 4 ms.
        assert_eq!(times.summary().low, 59);
        assert!(times.summary().ms > 4.0 && times.summary().ms < 5.0);
    }

    #[test]
    fn zetten_steady_slow_frames_are_not_hitches() {
        let start = Instant::now();
        let mut times = FrameTimes::default();
        for _ in 0..200 {
            times.push(0.020, start);
        }
        assert!(times.columns().all(|column| column.level == 0));
    }
}
