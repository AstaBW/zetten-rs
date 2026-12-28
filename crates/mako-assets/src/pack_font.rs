//! A fonte que uma textura traz (`font/ascii.png`), no tamanho dela e com as larguras do `ascii.properties`, com as
//! mesmas contas do OptiFine (`FontRenderer.readFontTexture` e `FontUtils`).

use crate::{Image, Result, VersionJar, decode_png};

const FONT: &str = "assets/minecraft/textures/font/ascii";
/// O lugar das fontes HD antigas, que vale antes do normal.
const HD_FONT: &str = "assets/minecraft/mcpatcher/font/ascii";
const COLUMNS: u32 = 16;
const CODES: usize = 256;
const SPACE: usize = b' ' as usize;
/// Mais clara do que isto, a coluna não conta para a largura.
const INK_ALPHA: u8 = 16;
const MAX_SIDE: u32 = 4096;
/// À, Á, Â… até ȇ: antes da 1.7 estes lugares da fonte tinham símbolos (☺ ♥ ♦ ♀).
const LEAD_LETTERS: usize = crate::SHEET_LEAD.len();

#[derive(Debug, Clone, PartialEq)]
pub struct PackFont {
    pub image: Image,
    /// Quanto cada letra anda, já com o espaço até a próxima.
    pub advance: [f32; CODES],
    /// A distância entre as duas cópias de uma letra em negrito.
    pub bold: f32,
}

fn cell(image: &Image, code: usize) -> (u32, u32, u32, u32) {
    let (w, h) = (image.width / COLUMNS, image.height / COLUMNS);
    let code = code as u32;
    (code % COLUMNS * w, code / COLUMNS * h, w, h)
}

fn alpha(image: &Image, x: u32, y: u32) -> u8 {
    image.rgba[((y * image.width + x) * 4 + 3) as usize]
}

/// A última coluna usada da letra, ou -1 quando ela é vazia.
fn last_column(image: &Image, code: usize) -> i32 {
    let (left, top, w, h) = cell(image, code);
    (0..w)
        .rev()
        .find(|x| (0..h).any(|y| alpha(image, left + x, top + y) > INK_ALPHA))
        .map_or(-1, |x| x as i32)
}

fn measure(image: &Image) -> [f32; CODES] {
    let side = image.width / COLUMNS;
    let detail = image.width as f32 / 128.0;
    std::array::from_fn(|code| {
        let last = if code == SPACE {
            let share = if side <= 8 { 2.0 } else { 1.5 };
            (share * detail) as i32
        } else {
            last_column(image, code)
        };
        (last + 1) as f32 / detail + 1.0
    })
}

/// Troca os símbolos das fontes antigas pelas letras acentuadas do jogo: sem isso "VOCÊ" vira "VOC♦".
fn bring_letters(image: &mut Image, game: &Image) -> bool {
    if last_column(image, 0) >= 0 || last_column(game, 0) < 0 {
        return false;
    }
    for code in 0..LEAD_LETTERS {
        let (left, top, w, h) = cell(image, code);
        let (from_left, from_top, from_w, from_h) = cell(game, code);
        for y in 0..h {
            for x in 0..w {
                let from = ((from_top + y * from_h / h) * game.width + from_left + x * from_w / w)
                    as usize
                    * 4;
                let to = ((top + y) * image.width + left + x) as usize * 4;
                image.rgba[to..to + 4].copy_from_slice(&game.rgba[from..from + 4]);
            }
        }
    }
    true
}

fn usable(image: &Image) -> bool {
    image.width >= COLUMNS
        && image.height >= COLUMNS
        && image.width.is_multiple_of(COLUMNS)
        && image.height.is_multiple_of(COLUMNS)
        && image.width <= MAX_SIDE
        && image.height <= MAX_SIDE
        && image.rgba.len() == (image.width * image.height * 4) as usize
}

impl PackFont {
    fn build(mut image: Image, properties: &str, game: Option<&Image>) -> Option<Self> {
        if !usable(&image) {
            return None;
        }
        let letters = game
            .filter(|game| usable(game))
            .is_some_and(|game| bring_letters(&mut image, game));
        let mut advance = measure(&image);
        let mut bold = 1.0 / (image.width as f32 / 128.0).clamp(1.0, 2.0);
        for line in properties.lines() {
            let Some((key, value)) = line.split_once('=') else {
                continue;
            };
            let Ok(value) = value.trim().parse::<f32>() else {
                continue;
            };
            if !(0.0..=64.0).contains(&value) {
                continue;
            }
            let key = key.trim();
            if key == "offsetBold" {
                bold = value;
            } else if let Some(code) = key.strip_prefix("width.")
                && let Ok(code) = code.parse::<usize>()
                && code < CODES
                && !(letters && code < LEAD_LETTERS)
            {
                advance[code] = value;
            }
        }
        Some(Self {
            image,
            advance,
            bold,
        })
    }
}

impl VersionJar {
    /// A fonte da textura em uso, ou `None` quando vale a do jogo.
    pub fn pack_font(&mut self) -> Option<PackFont> {
        let base = [HD_FONT, FONT]
            .into_iter()
            .find(|base| self.packs_have(&format!("{base}.png")))?;
        let path = format!("{base}.png");
        let read = |bytes: Result<Vec<u8>>| bytes.and_then(|bytes| decode_png(&bytes));
        let image = read(self.read(&path))
            .map_err(|error| log::warn!("the font of the resource pack is not used: {error}"))
            .ok()?;
        let properties = self
            .read(&format!("{base}.properties"))
            .map(|bytes| String::from_utf8_lossy(&bytes).into_owned())
            .unwrap_or_default();
        let game = read(self.read_base(&format!("{FONT}.png"))).ok();
        PackFont::build(image, &properties, game.as_ref())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Uma fonte de `side` pixels em que cada letra pedida ocupa as primeiras `wide` colunas.
    fn sheet(side: u32, letters: &[(u8, u32)]) -> Image {
        let mut image = Image {
            width: side,
            height: side,
            rgba: vec![0; (side * side * 4) as usize],
        };
        for &(code, wide) in letters {
            let (left, top, _, h) = cell(&image, usize::from(code));
            for y in 0..h {
                for x in 0..wide {
                    let at = ((top + y) * side + left + x) as usize * 4;
                    image.rgba[at..at + 4].copy_from_slice(&[255; 4]);
                }
            }
        }
        image
    }

    #[test]
    fn a_plain_font_measures_like_the_game() {
        let font = PackFont::build(sheet(128, &[(b'i', 1), (b'W', 5)]), "", None).unwrap();
        assert_eq!(font.advance[usize::from(b'i')], 2.0);
        assert_eq!(font.advance[usize::from(b'W')], 6.0);
        assert_eq!(font.advance[SPACE], 4.0);
        assert_eq!(font.advance[usize::from(b'z')], 1.0);
        assert_eq!(font.bold, 1.0);
    }

    #[test]
    fn a_double_size_font_has_half_pixels() {
        let font = PackFont::build(sheet(256, &[(b'A', 11)]), "", None).unwrap();
        assert_eq!(font.advance[usize::from(b'A')], 6.5);
        assert_eq!(font.advance[SPACE], 3.0);
        assert_eq!(font.bold, 0.5);
    }

    #[test]
    fn the_properties_file_wins_over_the_picture() {
        let text = "width.65=6\r\nwidth.32 = 4.5\nwidth.999=3\nwidth.66=-1\noffsetBold=0.75\n#x\nblend=true";
        let font = PackFont::build(sheet(256, &[(b'A', 16), (b'B', 4)]), text, None).unwrap();
        assert_eq!(font.advance[usize::from(b'A')], 6.0);
        assert_eq!(font.advance[usize::from(b'B')], 3.0);
        assert_eq!(font.advance[SPACE], 4.5);
        assert_eq!(font.bold, 0.75);
    }

    #[test]
    fn old_symbols_give_way_to_the_accented_letters() {
        let game = sheet(128, &[(0, 5), (4, 5)]);
        let old = sheet(256, &[(4, 16)]);
        let font = PackFont::build(old, "width.4=8", Some(&game)).unwrap();
        // O Ê fica com a largura da letra do jogo, não com a do ♦.
        assert_eq!(font.advance[4], 6.0);
        assert_eq!(font.advance[0], 6.0);
        // Quem já tem as letras fica como está.
        let new = sheet(256, &[(0, 14), (4, 16)]);
        let font = PackFont::build(new.clone(), "", Some(&game)).unwrap();
        assert_eq!(font.image, new);
    }

    #[test]
    fn odd_pictures_are_turned_down() {
        assert!(PackFont::build(sheet(120, &[]), "", None).is_none());
        let mut torn = sheet(128, &[]);
        torn.rgba.pop();
        assert!(PackFont::build(torn, "", None).is_none());
    }
}
