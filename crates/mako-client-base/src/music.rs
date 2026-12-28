//! A música de agora, como o tocador contou (`NowPlaying` do Java), e o que o painel dela guarda.

use std::sync::Arc;
use std::time::{Duration, Instant};

const MAX_TEXT: usize = 200;
/// O texto que não cabe espera, corre até o fim e recomeça.
pub const SCROLL_GAP: f32 = 24.0;
const SCROLL_WAIT_MS: u64 = 2000;
const SCROLL_SPEED: f32 = 28.0;

/// O que a pessoa pede ao tocador, na ordem dos botões do painel.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Command {
    Previous,
    PlayPause,
    Next,
}

impl Command {
    pub const ALL: [Self; 3] = [Self::Previous, Self::PlayPause, Self::Next];
}

/// Não muda: cada leitura cria outra.
#[derive(Debug, Clone, PartialEq)]
pub struct NowPlaying {
    pub title: String,
    pub artist: String,
    pub album: String,
    /// Quem está tocando ("Spotify.exe", "chrome.exe"...).
    pub app: String,
    pub playing: bool,
    /// Em ms; 0 quando o tocador não disse.
    pub duration: u64,
    /// Onde a música estava, em ms, na hora `read_at`.
    pub position: u64,
    pub read_at: Instant,
}

impl NowPlaying {
    /// Onde a música está agora: o tocador só avisa de vez em quando, o resto é o relógio.
    pub fn position(&self, now: Instant) -> u64 {
        let passed = now.saturating_duration_since(self.read_at).as_millis() as u64;
        let at = self.position + if self.playing { passed } else { 0 };
        if self.duration > 0 {
            at.min(self.duration)
        } else {
            at
        }
    }

    pub fn same_track(&self, other: &Self) -> bool {
        self.title == other.title
            && self.artist == other.artist
            && self.album == other.album
            && self.app == other.app
    }

    /// A mesma música com o tocar/pausar trocado: a tela responde ao clique sem esperar o tocador.
    pub fn toggled(&self, now: Instant) -> Self {
        Self {
            playing: !self.playing,
            position: self.position(now),
            read_at: now,
            ..self.clone()
        }
    }
}

/// Sem código de cor (§) nem caractere de controle: o nome da música vem de fora.
pub fn clean(text: &str) -> String {
    let kept: String = text
        .chars()
        .filter(|&c| c != '§' && c >= ' ' && c != '\u{7f}')
        .take(MAX_TEXT)
        .collect();
    kept.trim().to_owned()
}

/// "3:07" ou "1:02:07".
pub fn time(ms: u64) -> String {
    let seconds = ms / 1000;
    let minutes = seconds / 60;
    if minutes >= 60 {
        format!("{}:{:02}:{:02}", minutes / 60, minutes % 60, seconds % 60)
    } else {
        format!("{minutes}:{:02}", seconds % 60)
    }
}

/// Quanto o texto já correu para a esquerda; no fim da volta a cópia de trás está no lugar da primeira.
pub fn scroll(ms: u64, width: f32, area: f32) -> f32 {
    if width <= area {
        return 0.0;
    }
    let lap = width + SCROLL_GAP;
    let at = ms % (SCROLL_WAIT_MS + (lap * 1000.0 / SCROLL_SPEED) as u64);
    let running = at.saturating_sub(SCROLL_WAIT_MS) as f32;
    (running * SCROLL_SPEED / 1000.0).min(lap)
}

/// O que o painel lê a cada quadro.
#[derive(Debug, Clone, Copy)]
pub struct MusicFrame<'a> {
    pub playing: Option<&'a NowPlaying>,
    /// O lugar da capa na placa de vídeo.
    pub cover: Option<u16>,
    pub title_ms: u64,
    /// O mouse em pixels da janela, só com o chat aberto.
    pub pointer: Option<(f32, f32)>,
    pub now: Instant,
}

#[derive(Debug, Default)]
pub struct MusicState {
    playing: Option<Arc<NowPlaying>>,
    pub cover: Option<u16>,
    pub pointer: Option<(f32, f32)>,
    /// Desde quando o nome na tela é o mesmo.
    since: Option<Instant>,
}

impl MusicState {
    pub fn update(&mut self, playing: Option<Arc<NowPlaying>>, now: Instant) {
        let title = |song: &Option<Arc<NowPlaying>>| song.as_ref().map(|song| song.title.clone());
        if title(&self.playing) != title(&playing) {
            self.since = Some(now);
        }
        self.playing = playing;
    }

    pub fn clear(&mut self) {
        *self = Self::default();
    }

    pub fn frame(&self, now: Instant) -> MusicFrame<'_> {
        let shown = self
            .since
            .map_or(Duration::ZERO, |since| now.saturating_duration_since(since));
        MusicFrame {
            playing: self.playing.as_deref(),
            cover: self.cover,
            title_ms: shown.as_millis() as u64,
            pointer: self.pointer,
            now,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn song(playing: bool) -> NowPlaying {
        NowPlaying {
            title: "Faixa".into(),
            artist: "Alguém".into(),
            album: String::new(),
            app: "Spotify.exe".into(),
            playing,
            duration: 10_000,
            position: 4000,
            read_at: Instant::now(),
        }
    }

    #[test]
    fn zetten_music_position_follows_the_clock_only_while_playing() {
        let on = song(true);
        let later = on.read_at + Duration::from_secs(3);
        assert_eq!(on.position(later), 7000);
        assert_eq!(on.position(on.read_at + Duration::from_secs(60)), 10_000);
        let off = on.toggled(later);
        assert!(!off.playing && off.same_track(&on));
        assert_eq!(off.position(later + Duration::from_secs(9)), 7000);
    }

    #[test]
    fn zetten_music_texts_are_clean() {
        assert_eq!(clean(" §cNome\n da música "), "cNome da música");
        assert_eq!(clean(&"a".repeat(500)).len(), 200);
        assert_eq!(time(187_000), "3:07");
        assert_eq!(time(3_727_000), "1:02:07");
        assert_eq!(time(0), "0:00");
    }

    #[test]
    fn zetten_music_long_names_wait_run_and_start_again() {
        assert_eq!(scroll(9000, 80.0, 100.0), 0.0);
        assert_eq!(scroll(1999, 200.0, 100.0), 0.0);
        assert!((scroll(3000, 200.0, 100.0) - 28.0).abs() < 0.01);
        let lap = 2000 + (224.0_f32 * 1000.0 / 28.0) as u64;
        assert_eq!(scroll(lap + 10, 200.0, 100.0), 0.0);
    }
}
