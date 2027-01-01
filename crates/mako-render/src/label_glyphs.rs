//! As letras dos nomes em cima dos jogadores e dos hologramas que não estão na folha `ascii.png`.
//!
//! Cada símbolo das páginas unicode ganha um lugar na folha das entidades na primeira vez que aparece. A
//! lista fica aqui e quem desenha manda para a placa de vídeo só o que ainda não foi.

use std::collections::HashMap;
use std::sync::{Mutex, MutexGuard, OnceLock, PoisonError};

use mako_assets::{GLYPH_CELL, GLYPH_CELL_BYTES};

use crate::sysfont::{BASELINE, EM, Face};

/// Uma letra de um nome: até 255 é a posição na folha `ascii.png`; acima disso, um símbolo guardado aqui.
pub type LabelCode = u32;

/// Letra que não desenha nada.
pub const NO_LABEL_GLYPH: LabelCode = 255;
const PAGE_BIT: u32 = 1 << 31;
pub(crate) const COLUMNS: u32 = 96;
pub(crate) const ROWS: u32 = 16;
/// A metade de baixo guarda as letras da fonte do Windows escolhida nos nomes.
const SLOTS: u32 = COLUMNS * ROWS / 2;
const SMOOTH_BIT: u32 = 1 << 30;
pub(crate) const SMOOTH_CELL: u32 = 32;
/// Pixels da folha em cada unidade de texto.
pub(crate) const SMOOTH_DENSITY: f32 = 3.0;
/// O espaço vazio em volta da letra: à esquerda e acima da linha.
pub(crate) const SMOOTH_PAD: (f32, f32) = (2.0, 3.0);
const SMOOTH_COLUMNS: u32 = COLUMNS * GLYPH_CELL / SMOOTH_CELL;
const SMOOTH_TOP: u32 = ROWS * GLYPH_CELL / 2;
/// As letras de `' '` a `'~'` e de `'\u{a0}'` a `'ÿ'`.
const SMOOTH_LETTERS: u32 = 95 + 96;
const _: () =
    assert!(SMOOTH_LETTERS <= SMOOTH_COLUMNS * (ROWS * GLYPH_CELL - SMOOTH_TOP) / SMOOTH_CELL);

type Pixels = Box<[u8; GLYPH_CELL_BYTES]>;

#[derive(Default)]
struct Store {
    font: u32,
    /// Muda quando a fonte troca e os lugares recomeçam.
    round: u64,
    slots: HashMap<u16, Option<u32>>,
    pixels: Vec<Pixels>,
    face: Option<Face>,
    /// Muda quando a fonte lisa troca.
    smooth_round: u64,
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

/// O lugar da letra na área das lisas; zero para as que não desenham nada.
fn smooth_code_place(ch: char) -> u32 {
    match u32::from(ch) {
        code @ 33..127 => code - 32,
        code @ 161..256 => code - 160 + 95,
        _ => 0,
    }
}

/// O código de uma letra da fonte do Windows `face`. A folha guarda uma fonte por vez: a dos nomes.
pub fn smooth_code(face: Face, ch: char) -> LabelCode {
    let place = smooth_code_place(ch);
    if place == 0 {
        return NO_LABEL_GLYPH;
    }
    let mut store = store();
    if store.face != Some(face) {
        store.face = Some(face);
        store.smooth_round += 1;
    }
    SMOOTH_BIT | place
}

fn smooth_origin(place: u32) -> (u32, u32) {
    (
        place % SMOOTH_COLUMNS * SMOOTH_CELL,
        SMOOTH_TOP + place / SMOOTH_COLUMNS * SMOOTH_CELL,
    )
}

/// Onde a letra lisa está na área dos símbolos.
pub(crate) fn smooth_place(code: LabelCode) -> Option<(u32, u32)> {
    (code & PAGE_BIT == 0 && code & SMOOTH_BIT != 0).then(|| smooth_origin(code & !SMOOTH_BIT))
}

fn smooth_cell(font: &fontdue::Font, ch: char) -> Vec<u8> {
    let side = SMOOTH_CELL as i32;
    let mut cell = [255, 255, 255, 0].repeat((side * side) as usize);
    let (metrics, ink) = font.rasterize(ch, EM * SMOOTH_DENSITY);
    let left = SMOOTH_PAD.0 as i32 + metrics.xmin;
    let base = SMOOTH_PAD.1 as i32 + (BASELINE * SMOOTH_DENSITY) as i32;
    let top = base - metrics.height as i32 - metrics.ymin;
    for (at, &alpha) in ink.iter().enumerate() {
        let x = left + (at % metrics.width) as i32;
        let y = top + (at / metrics.width) as i32;
        // A beirada fica vazia para uma letra não vazar na outra.
        if (1..side - 1).contains(&x) && (1..side - 1).contains(&y) {
            cell[((y * side + x) * 4 + 3) as usize] = alpha;
        }
    }
    cell
}

/// Entrega a `write` as letras da fonte lisa, quando ela trocou.
pub(crate) fn send_smooth(sent: &mut Sent, mut write: impl FnMut((u32, u32), &[u8])) {
    let (face, round) = {
        let store = store();
        (store.face, store.smooth_round)
    };
    if sent.smooth == round {
        return;
    }
    sent.smooth = round;
    let Some(font) = face.and_then(Face::font) else {
        return;
    };
    for ch in ('!'..='~').chain('\u{a1}'..='ÿ') {
        let place = smooth_code_place(ch);
        write(smooth_origin(place), &smooth_cell(&font.font, ch));
    }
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
    smooth: u64,
}

/// Entrega a `write` os símbolos que faltam mandar.
pub(crate) fn send_new(sent: &mut Sent, mut write: impl FnMut((u32, u32), &[u8])) {
    let store = store();
    if sent.round != store.round {
        *sent = Sent {
            round: store.round,
            count: 0,
            ..*sent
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
    fn zetten_a_windows_font_goes_to_the_sheet_when_it_changes() {
        let Some(face) = (1..=11)
            .filter_map(Face::from_choice)
            .find(|face| face.installed())
        else {
            return;
        };
        let code = smooth_code(face, 'A');
        assert!(page_place(code).is_none());
        let at = smooth_place(code).unwrap();
        assert!(at.1 >= SMOOTH_TOP && at.1 + SMOOTH_CELL <= ROWS * GLYPH_CELL);
        assert_eq!(smooth_code(face, ' '), NO_LABEL_GLYPH);
        assert!(smooth_place(u32::from(b'A')).is_none());
        let mut sent = Sent::default();
        let mut inked = None;
        send_smooth(&mut sent, |place, pixels| {
            if place == at {
                inked = Some(pixels.chunks(4).filter(|p| p[3] > 128).count());
            }
        });
        assert!(inked.unwrap() > 40);
        send_smooth(&mut sent, |_, _| panic!("não manda duas vezes"));
    }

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
