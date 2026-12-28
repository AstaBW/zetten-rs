//! O CPS do ZETTEN, passado do Java (`ClickCounter`, `CpsModule` e `TextHudModule`).

use std::time::{Duration, Instant};

const WINDOW: Duration = Duration::from_secs(1);
const CAPACITY: usize = 64;

/// Na ordem de `TextHudModule.Format`.
pub const CPS_FORMATS: &[&str] = &["12 | 4 CPS", "CPS: 12 | 4", "[12 | 4 CPS]", "12 | 4"];

/// Conta os cliques do último segundo num buffer circular, sem alocar memória por clique.
#[derive(Debug, Clone)]
pub struct ClickCounter {
    stamps: [Option<Instant>; CAPACITY],
    head: usize,
    size: usize,
}

impl Default for ClickCounter {
    fn default() -> Self {
        Self {
            stamps: [None; CAPACITY],
            head: 0,
            size: 0,
        }
    }
}

impl ClickCounter {
    pub fn click(&mut self, now: Instant) {
        self.stamps[self.head] = Some(now);
        self.head = (self.head + 1) % CAPACITY;
        self.size = (self.size + 1).min(CAPACITY);
    }

    pub fn rate(&mut self, now: Instant) -> usize {
        // Do clique mais novo para o mais antigo: o primeiro vencido encerra a conta.
        let count = (0..self.size)
            .take_while(|i| {
                self.stamps[(self.head + CAPACITY - 1 - i) % CAPACITY]
                    .is_some_and(|at| now.saturating_duration_since(at) < WINDOW)
            })
            .count();
        self.size = count;
        count
    }

    pub fn clear(&mut self) {
        *self = Self::default();
    }
}

/// O texto na tela; `format` é a posição em [`CPS_FORMATS`].
pub fn cps_text(left: usize, right: Option<usize>, format: usize) -> String {
    let value = match right {
        Some(right) => format!("{left} | {right}"),
        None => left.to_string(),
    };
    hud_line(&value, "CPS", format)
}

/// Uma linha da HUD nos quatro formatos de `TextHudModule`.
pub fn hud_line(value: &str, label: &str, format: usize) -> String {
    match format {
        1 => format!("{label}: {value}"),
        2 => format!("[{value} {label}]"),
        3 => value.to_owned(),
        _ => format!("{value} {label}"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn zetten_counts_only_the_last_second() {
        let start = Instant::now();
        let mut counter = ClickCounter::default();
        for i in 0..10 {
            counter.click(start + Duration::from_millis(i * 90));
        }
        assert_eq!(counter.rate(start + Duration::from_millis(900)), 10);
        assert_eq!(counter.rate(start + Duration::from_millis(1000)), 9);
        assert_eq!(counter.rate(start + Duration::from_secs(5)), 0);
    }

    #[test]
    fn zetten_counter_wraps_around_and_clears() {
        let now = Instant::now();
        let mut counter = ClickCounter::default();
        for _ in 0..500 {
            counter.click(now);
        }
        assert_eq!(counter.rate(now), CAPACITY);
        counter.clear();
        assert_eq!(counter.rate(now), 0);
    }

    #[test]
    fn zetten_text_matches_the_java_formats() {
        for (format, example) in CPS_FORMATS.iter().enumerate() {
            assert_eq!(cps_text(12, Some(4), format), *example);
        }
        assert_eq!(cps_text(7, None, 0), "7 CPS");
    }
}
