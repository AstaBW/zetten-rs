//! As capas do ZETTEN.
//!
//! As imagens não ficam neste projeto: elas são lidas da pasta `cosmeticos`, ao lado das configurações, e a
//! capa em uso vem do armário (`zetten_locker`).

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::sync::mpsc::{Receiver, channel};
use std::time::Duration;

use mako_assets::Image;

use crate::cosmetics::{CapeArt, CapeChoice, Catalog, HdArt, ItemMeta, apply_catalog, set};

const MAX_EDGE: u32 = 8192;
const MAX_FILE: u64 = 32 * 1024 * 1024;
const STILL: Duration = Duration::from_millis(125);
/// A capa comum do jogo: 64x32, com 10x16 em cada face.
const SMALL: (u32, u32) = (64, 32);

/// Uma imagem de capa como o Java guarda: `[costas][frente espelhada][bordas]`, um ou mais quadros em grade.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Layout {
    id: &'static str,
    frame: (u32, u32),
    face: u32,
    frames: u32,
    columns: u32,
    fps: u32,
    /// Depois do último quadro toca de trás para a frente.
    swing: bool,
}

const fn still(id: &'static str, w: u32, h: u32, face: u32) -> Layout {
    moving(id, (w, h, face), (1, 1, 0), false)
}

const fn moving(
    id: &'static str,
    (w, h, face): (u32, u32, u32),
    (frames, columns, fps): (u32, u32, u32),
    swing: bool,
) -> Layout {
    Layout {
        id,
        frame: (w, h),
        face,
        frames,
        columns,
        fps,
        swing,
    }
}

/// Os mesmos números de `CosmeticCatalog.java`.
const LAYOUTS: [Layout; 17] = [
    still("cape_white_girl", 1488, 1178, 736),
    still("cape_natsuki", 1902, 1509, 943),
    still("cape_clover", 2176, 1728, 1080),
    still("cape_neymar", 1488, 1178, 736),
    still("cape_scorpion_tail", 1316, 1040, 650),
    moving("cape_ghost_face", (272, 205, 128), (64, 8, 12), false),
    moving("cape_neon_oni", (272, 205, 128), (60, 8, 12), false),
    moving("cape_aoi", (400, 307, 192), (40, 8, 10), false),
    moving("cape_akuma", (400, 307, 192), (48, 8, 20), false),
    still("cape_sunflower", 1196, 944, 590),
    still("cape_nap", 1488, 1178, 736),
    still("cape_red_cloud", 1488, 1178, 736),
    moving("cape_greed", (656, 512, 320), (20, 5, 30), true),
    still("cape_spain", 1488, 1178, 736),
    still("cape_mio", 1488, 1178, 736),
    moving("cape_zetten", (656, 512, 320), (30, 6, 20), false),
    still("cape_custom", 656, 512, 320),
];

impl Layout {
    fn origin(&self, frame: u32) -> (u32, u32) {
        (
            frame % self.columns * self.frame.0,
            frame / self.columns * self.frame.1,
        )
    }

    /// A ordem em que os quadros aparecem.
    fn order(&self) -> Vec<u32> {
        let back = (1..self.frames.saturating_sub(1))
            .rev()
            .filter(|_| self.swing);
        (0..self.frames).chain(back).collect()
    }
}

/// Reduz um pedaço da imagem pela média dos pixels, com o transparente pesando menos.
pub(crate) fn shrink(
    image: &Image,
    (x, y, w, h): (u32, u32, u32, u32),
    (tw, th): (u32, u32),
) -> Vec<u8> {
    let mut out = Vec::with_capacity((tw * th * 4) as usize);
    let span = |at: u32, from: u32, side: u32, count: u32| {
        let start = from + at * side / count;
        let end = from + ((at + 1) * side).div_ceil(count);
        start..end.max(start + 1)
    };
    for ty in 0..th {
        for tx in 0..tw {
            let mut sum = [0u64; 4];
            let mut pixels = 0;
            for sy in span(ty, y, h, th) {
                for sx in span(tx, x, w, tw) {
                    let at = ((sy * image.width + sx) * 4) as usize;
                    let Some(&[r, g, b, a]) = image.rgba.get(at..at + 4) else {
                        continue;
                    };
                    let alpha = u64::from(a);
                    for (sum, channel) in sum.iter_mut().zip([r, g, b]) {
                        *sum += u64::from(channel) * alpha;
                    }
                    sum[3] += alpha;
                    pixels += 1;
                }
            }
            let [r, g, b, a] = sum;
            let color = |channel: u64| (channel / a.max(1)) as u8;
            out.extend([color(r), color(g), color(b), (a / pixels.max(1)) as u8]);
        }
    }
    out
}

pub(crate) fn blit(target: &mut Image, (x, y): (u32, u32), (w, h): (u32, u32), rgba: &[u8]) {
    let row = (w * 4) as usize;
    for (line, source) in rgba.chunks_exact(row).take(h as usize).enumerate() {
        let at = (((y + line as u32) * target.width + x) * 4) as usize;
        if let Some(place) = target.rgba.get_mut(at..at + row) {
            place.copy_from_slice(source);
        }
    }
}

pub(crate) fn blank((width, height): (u32, u32)) -> Image {
    Image {
        width,
        height,
        rgba: vec![0; (width * height * 4) as usize],
    }
}

/// A capa no formato do motor: a de 64x32 e os quadros em alta das costas.
fn convert(layout: &Layout, image: &Image) -> Option<CapeArt> {
    let rows = layout.frames.div_ceil(layout.columns);
    let columns = layout.columns.min(layout.frames);
    let whole = (layout.frame.0 * columns, layout.frame.1 * rows);
    if (image.width, image.height) != whole {
        return None;
    }
    let height = layout.frame.1;
    let mut small = blank(SMALL);
    let faces = [
        ((1, 1), (10, 16), (0, 0, layout.face, height)),
        ((12, 1), (10, 16), (layout.face, 0, layout.face, height)),
    ];
    for (at, size, from) in faces {
        blit(&mut small, at, size, &shrink(image, from, size));
    }
    // As bordas: uma faixa de cor no fim da imagem.
    let strip = layout.face * 2 + 2;
    let width = layout.frame.0.saturating_sub(strip + 2).max(1);
    for (at, size) in [
        ((0, 1), (1, 16)),
        ((11, 1), (1, 16)),
        ((1, 0), (10, 1)),
        ((11, 0), (10, 1)),
    ] {
        blit(
            &mut small,
            at,
            size,
            &shrink(image, (strip, 0, width, height), size),
        );
    }
    let front = mako_render::HD_CAPE_FRONT;
    let order = layout.order();
    let grid = 8.min(order.len() as u32);
    let mut frames = blank((
        front.0 * grid,
        front.1 * (order.len() as u32).div_ceil(grid),
    ));
    for (at, frame) in order.iter().enumerate() {
        let (x, y) = layout.origin(*frame);
        let place = (at as u32 % grid * front.0, at as u32 / grid * front.1);
        let picture = shrink(image, (x, y, layout.face, height), front);
        blit(&mut frames, place, front, &picture);
    }
    let frame = match layout.fps {
        0 => STILL,
        fps => Duration::from_secs(1) / fps,
    };
    Some(CapeArt {
        label: layout.id.into(),
        hint: "".into(),
        locked: "".into(),
        about: "".into(),
        order: 0,
        key: format!("zetten-{}", layout.id).into(),
        png: mako_assets::encode_png(&small).ok()?.into(),
        hd: Some(HdArt {
            frames: mako_assets::encode_png(&frames).ok()?.into(),
            frame,
        }),
        meta: ItemMeta::default(),
    })
}

fn known(id: &str) -> bool {
    LAYOUTS.iter().any(|layout| layout.id == id)
}

fn load(dir: &Path, id: &str) -> Option<CapeArt> {
    let layout = LAYOUTS.iter().find(|layout| layout.id == id)?;
    let path = dir.join(format!("{id}.png"));
    if std::fs::metadata(&path).ok()?.len() > MAX_FILE {
        return None;
    }
    let bytes = std::fs::read(&path).ok()?;
    let image = mako_assets::decode_png_limited(&bytes, MAX_EDGE)
        .map_err(|error| log::warn!("a capa {id} não abriu: {error}"))
        .ok()?;
    convert(layout, &image)
}

/// Traz as capas que o próprio jogador e os outros usam, carregando as imagens fora do quadro.
pub struct ZettenCapes {
    art: PathBuf,
    worn: Option<String>,
    loading: Option<Receiver<(String, Option<CapeArt>)>>,
    arts: BTreeMap<String, CapeArt>,
    /// As que já foram pedidas: uma que não abriu não é pedida de novo.
    asked: BTreeSet<String>,
}

impl ZettenCapes {
    pub fn new(art: PathBuf) -> Self {
        Self {
            art,
            worn: None,
            loading: None,
            arts: BTreeMap::new(),
            asked: BTreeSet::new(),
        }
    }

    /// A capa que falta aparecer ainda está carregando?
    pub fn is_loading(&self) -> bool {
        self.loading.is_some()
    }

    /// Uma vez por quadro, com as capas que os outros jogadores por perto usam.
    pub fn update<'a>(&mut self, others: impl IntoIterator<Item = &'a str>) {
        if let Some((id, art)) = self.loading.as_ref().and_then(|wait| wait.try_recv().ok()) {
            self.loading = None;
            if let Some(art) = art {
                self.arts.insert(id.clone(), art);
                apply(self.arts.clone());
            }
            if self.worn.as_deref() == Some(id.as_str()) {
                self.wear(&id);
            }
        }
        let shown = crate::zetten_locker::shown();
        let cape = shown.id(crate::zetten_locker::Slot::Cape);
        if self.worn.as_deref() != Some(cape) {
            self.worn = Some(cape.to_owned());
            // Enquanto a imagem não chega, a capa antiga sai.
            self.wear(cape);
        }
        if self.loading.is_some() {
            return;
        }
        let missing = |cape: &str| known(cape) && !self.asked.contains(cape);
        let next = if missing(cape) {
            Some(cape.to_owned())
        } else {
            others
                .into_iter()
                .find(|cape| missing(cape))
                .map(str::to_owned)
        };
        let Some(cape) = next else { return };
        self.asked.insert(cape.clone());
        let (send, wait) = channel();
        let dir = self.art.clone();
        let started = std::thread::Builder::new()
            .name("zetten-capa".into())
            .spawn(move || {
                let art = load(&dir, &cape);
                let _ = send.send((cape, art));
            });
        match started {
            Ok(_) => self.loading = Some(wait),
            Err(error) => log::warn!("não deu para carregar a capa: {error}"),
        }
    }

    fn wear(&self, id: &str) {
        let known = self.arts.contains_key(id);
        set(CapeChoice::from_item(id)
            .filter(|_| known)
            .unwrap_or(CapeChoice::NONE));
    }
}

fn apply(arts: BTreeMap<String, CapeArt>) {
    apply_catalog(Catalog {
        capes: arts.into_iter().collect(),
        ..Catalog::default()
    });
}

/// Veste na hora a capa do arquivo `<id>.png`, para as fotos de teste.
pub fn wear_file(path: &Path) -> Option<CapeChoice> {
    let id = path.file_stem()?.to_str()?;
    let art = load(path.parent()?, id)?;
    apply(BTreeMap::from([(id.to_owned(), art)]));
    let choice = CapeChoice::from_item(id)?;
    set(choice);
    Some(choice)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn painted(layout: &Layout) -> Image {
        let rows = layout.frames.div_ceil(layout.columns);
        let mut image = blank((
            layout.frame.0 * layout.columns.min(layout.frames),
            layout.frame.1 * rows,
        ));
        for frame in 0..layout.frames {
            let (x, y) = layout.origin(frame);
            let color = [frame as u8 * 10, 200, 40, 255];
            let size = (layout.face, layout.frame.1);
            let rgba = color.repeat((size.0 * size.1) as usize);
            blit(&mut image, (x, y), size, &rgba);
        }
        image
    }

    #[test]
    fn zetten_a_swinging_cape_goes_back_and_forth() {
        let layout = moving("teste", (24, 16, 10), (4, 2, 10), true);
        assert_eq!(layout.order(), [0, 1, 2, 3, 2, 1]);
        let art = convert(&layout, &painted(&layout)).unwrap();
        let hd = art.hd.unwrap();
        assert_eq!(hd.frame, Duration::from_millis(100));
        let frames = mako_assets::decode_png(&hd.frames).unwrap();
        let (w, h) = mako_render::HD_CAPE_FRONT;
        assert_eq!((frames.width, frames.height), (w * 6, h));
        let red = |frame: u32| frames.rgba[((frame * w + 5) * 4) as usize];
        assert_eq!([0, 1, 2, 3, 4, 5].map(red), [0, 10, 20, 30, 20, 10]);
    }

    #[test]
    fn zetten_the_small_cape_has_the_back_in_the_game_place() {
        let layout = still("teste", 24, 16, 10);
        let art = convert(&layout, &painted(&layout)).unwrap();
        let small = mako_assets::decode_png(&art.png).unwrap();
        assert_eq!((small.width, small.height), SMALL);
        let pixel = |x: usize, y: usize| small.rgba[(y * 64 + x) * 4 + 1];
        assert_eq!((pixel(1, 1), pixel(10, 16), pixel(40, 20)), (200, 200, 0));
    }

    #[test]
    fn zetten_a_cape_is_asked_for_only_once() {
        let mut capes = ZettenCapes::new(PathBuf::from("nao-existe"));
        let others = ["cape_custom:0123", "cape_nap"];
        for _ in 0..200 {
            capes.update(others);
            if !capes.is_loading() && capes.asked.contains("cape_nap") {
                break;
            }
            std::thread::sleep(Duration::from_millis(5));
        }
        capes.update(others);
        assert!(!capes.is_loading());
        assert!(!capes.asked.contains("cape_custom:0123"));
    }

    #[test]
    fn zetten_an_image_of_another_size_is_refused() {
        assert!(convert(&LAYOUTS[0], &blank((64, 32))).is_none());
    }

    #[test]
    fn zetten_every_cape_of_the_locker_has_a_layout() {
        use crate::zetten_locker::{Slot, of};
        assert_eq!(of(Slot::Cape).count(), LAYOUTS.len());
        for item in of(Slot::Cape) {
            assert!(
                LAYOUTS.iter().any(|layout| layout.id == item.id),
                "{}",
                item.id
            );
        }
    }
}
