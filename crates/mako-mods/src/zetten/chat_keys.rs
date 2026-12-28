//! As Teclas de mensagem: seis textos, cada um numa tecla.

use std::time::{Duration, Instant};

pub const CHAT_KEYS: usize = 6;
pub const MAX_CHAT_KEY_CHARS: usize = 100;
/// As opções de tecla do mod, na ordem dos textos.
pub const CHAT_KEY_NAMES: [&str; CHAT_KEYS] =
    ["key_1", "key_2", "key_3", "key_4", "key_5", "key_6"];
const WAIT: Duration = Duration::from_secs(1);

/// O texto como o servidor aceita: sem `§` nem caracteres de controle.
pub fn clean_chat_text(text: &str) -> String {
    let kept: String = text
        .chars()
        .filter(|c| *c != '§' && !c.is_control())
        .take(MAX_CHAT_KEY_CHARS)
        .collect();
    kept.trim().to_owned()
}

/// Segura uma mensagem por segundo, para uma tecla presa não virar spam.
#[derive(Debug, Default)]
pub struct ChatKeyGate(Option<Instant>);

impl ChatKeyGate {
    pub fn take(&mut self, now: Instant) -> bool {
        let open = self
            .0
            .is_none_or(|last| now.saturating_duration_since(last) >= WAIT);
        if open {
            self.0 = Some(now);
        }
        open
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn zetten_chat_text_drops_what_the_server_refuses() {
        assert_eq!(clean_chat_text("  /lobby \n"), "/lobby");
        assert_eq!(clean_chat_text("§cgg\u{7}"), "cgg");
        assert_eq!(clean_chat_text(&"x".repeat(300)).len(), MAX_CHAT_KEY_CHARS);
    }

    #[test]
    fn zetten_one_message_a_second() {
        let start = Instant::now();
        let mut gate = ChatKeyGate::default();
        assert!(gate.take(start));
        assert!(!gate.take(start + Duration::from_millis(500)));
        assert!(gate.take(start + Duration::from_millis(1000)));
    }
}
