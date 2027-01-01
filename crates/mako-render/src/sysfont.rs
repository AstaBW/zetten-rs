//! As fontes do Windows que os mods do ZETTEN podem usar no texto, com as medidas do Java (`SystemFont`).
//!
//! São lidas do computador na primeira vez que alguém escolhe; nenhuma vai junto com o jogo.

use std::sync::OnceLock;

/// O tamanho da letra em unidades de texto (a do jogo tem maiúsculas de 7 de altura).
pub const EM: f32 = 9.5;
/// Onde a linha de base fica, a partir do topo da linha.
pub const BASELINE: f32 = 7.0;
/// Quanto a sombra anda para baixo e para o lado.
pub const SHADOW: f32 = 0.75;
/// O tamanho em que as larguras são medidas, iguais em qualquer escala.
const RULER: f32 = 48.0;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Face {
    Arial,
    SegoeUi,
    Verdana,
    Tahoma,
    Trebuchet,
    Consolas,
    Courier,
    Georgia,
    Times,
    ComicSans,
    Impact,
}

const FACES: [(Face, &str); 11] = [
    (Face::Arial, "arial.ttf"),
    (Face::SegoeUi, "segoeui.ttf"),
    (Face::Verdana, "verdana.ttf"),
    (Face::Tahoma, "tahoma.ttf"),
    (Face::Trebuchet, "trebuc.ttf"),
    (Face::Consolas, "consola.ttf"),
    (Face::Courier, "cour.ttf"),
    (Face::Georgia, "georgia.ttf"),
    (Face::Times, "times.ttf"),
    (Face::ComicSans, "comic.ttf"),
    (Face::Impact, "impact.ttf"),
];

pub(crate) struct SystemFont {
    pub(crate) font: fontdue::Font,
    /// Quanto cada letra anda; `NaN` quando a fonte não tem a letra.
    advances: [f32; 256],
}

impl SystemFont {
    fn load(file: &str) -> Option<Self> {
        let folder = std::env::var_os("WINDIR")?;
        let path = std::path::Path::new(&folder).join("Fonts").join(file);
        let bytes = std::fs::read(path).ok()?;
        let font = fontdue::Font::from_bytes(bytes, fontdue::FontSettings::default()).ok()?;
        let advances = std::array::from_fn(|code| {
            let ch = char::from(code as u8);
            if code < 32 || (127..160).contains(&code) || !font.has_glyph(ch) {
                return f32::NAN;
            }
            font.metrics(ch, RULER).advance_width * EM / RULER
        });
        Some(Self { font, advances })
    }
}

impl Face {
    /// A fonte na posição `choice` da opção "Fonte"; a primeira é a do jogo.
    pub fn from_choice(choice: usize) -> Option<Self> {
        FACES.get(choice.checked_sub(1)?).map(|(face, _)| *face)
    }

    /// De 1 a 11, na ordem da opção.
    pub fn number(self) -> u8 {
        self as u8 + 1
    }

    pub(crate) fn font(self) -> Option<&'static SystemFont> {
        static LOADED: [OnceLock<Option<Box<SystemFont>>>; FACES.len()] =
            [const { OnceLock::new() }; FACES.len()];
        LOADED[self as usize]
            .get_or_init(|| SystemFont::load(FACES[self as usize].1).map(Box::new))
            .as_deref()
    }

    /// O computador tem a fonte.
    pub fn installed(self) -> bool {
        self.font().is_some()
    }

    /// Quanto a letra anda, em unidades de texto; `None` para o que sai na fonte do jogo.
    pub fn advance(self, ch: char) -> Option<f32> {
        let code = u8::try_from(u32::from(ch)).ok()?;
        let advance = self.font()?.advances[usize::from(code)];
        (!advance.is_nan()).then_some(advance)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn zetten_the_faces_follow_the_order_of_the_option() {
        assert_eq!(Face::from_choice(0), None);
        assert_eq!(Face::from_choice(FACES.len() + 1), None);
        for (at, (face, _)) in FACES.iter().enumerate() {
            assert_eq!(*face as usize, at);
            assert_eq!(Face::from_choice(at + 1), Some(*face));
            assert_eq!(usize::from(face.number()), at + 1);
        }
    }

    #[test]
    fn zetten_an_installed_face_measures_latin_letters_only() {
        let Some(face) = FACES.iter().map(|f| f.0).find(|face| face.installed()) else {
            return;
        };
        let wide = face.advance('W').unwrap();
        assert!(wide > face.advance('i').unwrap() && wide < 12.0);
        assert!(face.advance('ç').is_some());
        assert!(face.advance('★').is_none() && face.advance('\u{7f}').is_none());
    }
}
