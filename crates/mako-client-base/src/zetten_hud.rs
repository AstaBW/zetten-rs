//! O que os mods de tela do ZETTEN leem a cada quadro e o jogo guarda entre um quadro e outro.

use std::time::Instant;

use mako_mods::FrameTimes;

/// A parte do `HudFrame` que só os mods do ZETTEN usam.
#[derive(Debug, Clone, Copy, Default)]
pub struct ZettenFrame<'a> {
    /// Há quantos segundos o item da mão é o mesmo.
    pub held_age: Option<f32>,
    /// O limite de altura que o servidor já avisou neste mapa.
    pub height_limit: Option<i32>,
    pub frames: Option<&'a FrameTimes>,
    pub mush: Option<&'a crate::mush::Mush>,
    pub music: Option<crate::music::MusicFrame<'a>>,
}

/// Percebe a troca do item da mão.
#[derive(Debug, Default)]
pub struct HeldTracker {
    seen: Option<(usize, u16)>,
    since: Option<Instant>,
}

impl HeldTracker {
    pub fn update(&mut self, slot: usize, item: Option<u16>, now: Instant) {
        let held = item.map(|item| (slot, item));
        if held != self.seen {
            self.seen = held;
            self.since = held.map(|_| now);
        }
    }

    pub fn age(&self, now: Instant) -> Option<f32> {
        self.since
            .map(|since| now.saturating_duration_since(since).as_secs_f32())
    }
}

/// O que os mods do ZETTEN guardam enquanto o jogo roda.
#[derive(Debug, Default)]
pub struct ZettenState {
    pub frames: FrameTimes,
    pub held: HeldTracker,
    pub height_limit: Option<i32>,
    pub chat_gate: mako_mods::ChatKeyGate,
    /// Se a tela cheia sem bordas do ZETTEN já está valendo.
    pub borderless: bool,
    pub mush: crate::mush::Mush,
    pub music: crate::music::MusicState,
}

impl ZettenState {
    pub fn frame(&self, now: Instant) -> ZettenFrame<'_> {
        ZettenFrame {
            held_age: self.held.age(now),
            height_limit: self.height_limit,
            frames: Some(&self.frames),
            mush: Some(&self.mush),
            music: Some(self.music.frame(now)),
        }
    }
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use super::*;

    #[test]
    fn zetten_held_item_time_starts_again_on_a_swap() {
        let start = Instant::now();
        let later = start + Duration::from_secs(2);
        let mut held = HeldTracker::default();
        assert_eq!(held.age(start), None);
        held.update(0, Some(276), start);
        held.update(0, Some(276), later);
        assert_eq!(held.age(later), Some(2.0));
        held.update(1, Some(276), later);
        assert_eq!(held.age(later), Some(0.0));
        held.update(1, None, later);
        assert_eq!(held.age(later), None);
    }
}
