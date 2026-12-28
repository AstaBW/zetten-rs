//! Os números dos pacotes que o servidor manda na 1.8 e o que o replay faz com cada um (`Packets` do Java).

pub const JOIN: u8 = 0x01;
pub const RESPAWN: u8 = 0x07;
pub const GAME_STATE: u8 = 0x2B;
pub const HEADER_FOOTER: u8 = 0x47;

/// Não entram na gravação: ou só fazem sentido com o servidor do outro lado (ping da conexão, teleporte, janelas de
/// baú, completar com TAB), ou o jogo já nos conta melhor (vida, inventário), ou são conversa particular entre o
/// servidor e os mods (0x3F).
const DROP: [u8; 20] = [
    0x00, 0x06, 0x08, 0x09, 0x1F, 0x2D, 0x2E, 0x2F, 0x30, 0x31, 0x32, 0x36, 0x37, 0x39, 0x3A, 0x3F,
    0x40, 0x43, 0x46, 0x48,
];

/// Só fazem efeito na hora (sons, partículas, mensagens, animações): ao pular para outro ponto da gravação não precisam
/// acontecer.
const MOMENT: [u8; 11] = [
    0x02, 0x0B, 0x0D, 0x1A, 0x25, 0x27, 0x28, 0x29, 0x2A, 0x2C, 0x45,
];

/// O número do pacote. Na 1.8 cabe sempre num byte só.
pub fn id(raw: &[u8]) -> Option<u8> {
    raw.first().copied().filter(|id| id & 0x80 == 0)
}

pub fn dropped(id: u8) -> bool {
    DROP.contains(&id)
}

pub fn moment(id: u8) -> bool {
    MOMENT.contains(&id)
}
