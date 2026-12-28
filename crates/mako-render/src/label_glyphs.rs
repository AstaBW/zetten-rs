//! As letras dos nomes em cima dos jogadores e dos hologramas que não estão na folha `ascii.png`.
//!
//! Cada símbolo das páginas unicode ganha um lugar na folha das entidades na primeira vez que aparece. A
//! lista fica aqui e quem desenha manda para a placa de vídeo só o que ainda não foi.

use std::collections::HashMap;
use std::sync::{Mutex, MutexGuard, OnceLock, PoisonError};

use mako_assets::{GLYPH_CELL, GLYPH_CELL_BYTES};

/// Uma letra de um nome: até 255 é a posição na folha `ascii.png`; acima disso, um símbolo guardado aqui.
pub type LabelCode = u32;

/// Letra que não desenha nada.
pub const NO_LABEL_GLYPH: LabelCode = 255;
const PAGE_BIT: u32 = 1 << 31;
pub(crate) const COLUMNS: u32 = 96;
pub(crate) const ROWS: u32 = 16;
const SLOTS: u32 = COLUMNS * ROWS;

type Pixels = Box<[u8; GLYPH_CELL_BYTES]>;

#[derive(Default)]
struct Store {
    font: u32,
    /// Muda quando a fonte troca e os lugares recomeçam.
    round: u64,
    slots: HashMap<u16, Option<u32>>,
    pixels: Vec<Pixels>,
}

fn store() -> MutexGuard<'static, Store> {
    static STORE: OnceLock<Mutex<Store>> = OnceLock::new();
    STORE
        .get_or_init(Mutex::default)
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
}

/// O código do símbolo `point`: `start` e `ink` são onde o desenho começa e a largura dele na célula.
pub fn page_code(
    font: u32,
    point: u16,
    (start, ink): (u32, u32),
    pixels: impl FnOnce() -> Option<[u8; GLYPH_CELL_BYTES]>,
) -> LabelCode {
    let mut store = store();
    if store.font != font {
        store.font = font;
        store.round += 1;
        store.slots.clear();
        store.pixels.clear();
    }
    let known = store.slots.get(&point).copied();
    let slot = known.unwrap_or_else(|| {
        let next = store.pixels.len() as u32;
        let slot = (next < SLOTS).then(pixels).flatten().map(|pixels| {
            store.pixels.push(Box::new(pixels));
            next
        });
        store.slots.insert(point, slot);
        slot
    });
    slot.map_or(NO_LABEL_GLYPH, |slot| {
        PAGE_BIT | slot << 10 | (start.min(15) << 5) | ink.min(16)
    })
}

/// Onde o símbolo está: `(x, y)` na área dele, começo e largura do desenho.
pub(crate) fn page_place(code: LabelCode) -> Option<((u32, u32), f32, f32)> {
    (code & PAGE_BIT != 0).then(|| {
        let slot = (code & !PAGE_BIT) >> 10;
        let at = (slot % COLUMNS * GLYPH_CELL, slot / COLUMNS * GLYPH_CELL);
        (at, (code >> 5 & 31) as f32, (code & 31) as f32)
    })
}

/// O que já foi para a placa de vídeo.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub(crate) struct Sent {
    round: u64,
    count: usize,
}

/// Entrega a `write` os símbolos que faltam mandar.
pub(crate) fn send_new(sent: &mut Sent, mut write: impl FnMut((u32, u32), &[u8])) {
    let store = store();
    if sent.round != store.round {
        *sent = Sent {
            round: store.round,
            count: 0,
        };
    }
    for (slot, pixels) in store.pixels.iter().enumerate().skip(sent.count) {
        let slot = slot as u32;
        write(
            (slot % COLUMNS * GLYPH_CELL, slot / COLUMNS * GLYPH_CELL),
            pixels.as_slice(),
        );
    }
    sent.count = store.pixels.len();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn zetten_a_symbol_gets_one_place_and_is_sent_once() {
        let cell = || Some([255; GLYPH_CELL_BYTES]);
        let star = page_code(7, 0x2605, (2, 11), cell);
        let heart = page_code(7, 0x2764, (0, 16), cell);
        assert_eq!(
            page_code(7, 0x2605, (2, 11), || panic!("já estava guardado")),
            star
        );
        let (at, start, ink) = page_place(star).unwrap();
        assert_eq!((at.1, start, ink), (0, 2.0, 11.0));
        assert_eq!(page_place(heart).unwrap().0.0, at.0 + GLYPH_CELL);
        assert_eq!(page_code(7, 0x1234, (0, 1), || None), NO_LABEL_GLYPH);
        assert!(page_place(u32::from(b'A')).is_none() && page_place(NO_LABEL_GLYPH).is_none());
        let mut sent = Sent::default();
        let mut places = Vec::new();
        send_new(&mut sent, |place, _| places.push(place));
        assert_eq!(places.len(), 2);
        send_new(&mut sent, |_, _| panic!("não manda duas vezes"));
        // Outra fonte (pacote de textura): começa de novo.
        page_code(8, 0x2605, (2, 11), cell);
        let mut again = 0;
        send_new(&mut sent, |_, _| again += 1);
        assert_eq!(again, 1);
    }
}
