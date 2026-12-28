//! Os itens de um pacote de textura, para a prévia que aparece com o mouse em cima dele.

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::mpsc::{Receiver, TryRecvError, channel};
use std::time::Instant;

use mako_assets::{Image, ResourcePack, resized};

use crate::zetten_ui as z;

/// Quantos itens por linha.
pub const ACROSS: usize = 9;
const SPLASH: &str = "potion_bottle_splash";

#[derive(Clone, Copy)]
enum Thing {
    Item(&'static str),
    /// O desenho dos lados e o de cima.
    Block(&'static str, &'static str),
}

use Thing::{Block, Item};

const LIST: [Thing; 18] = [
    Item("diamond_sword"),
    Block("wool_colored_blue", "wool_colored_blue"),
    Block("wool_colored_red", "wool_colored_red"),
    Block("log_oak", "log_oak_top"),
    Block("end_stone", "end_stone"),
    Item("bow_standby"),
    Item("fishing_rod_uncast"),
    Item("diamond_pickaxe"),
    Item("diamond_axe"),
    Item("shears"),
    Item("apple_golden"),
    Item("ender_pearl"),
    Item("fireball"),
    Item(SPLASH),
    Item("diamond_helmet"),
    Item("diamond_chestplate"),
    Item("diamond_leggings"),
    Item("diamond_boots"),
];
pub const ITEMS: usize = LIST.len();
/// A cor da poção de cura.
const HEALING: [u8; 3] = [0xf8, 0x24, 0x23];
/// O maior tamanho guardado de cada item.
const KEPT: u32 = 64;

type Items = Arc<Vec<Image>>;

struct Shown {
    path: PathBuf,
    count: usize,
    side: u32,
}

#[derive(Default)]
pub struct Preview {
    known: HashMap<PathBuf, Items>,
    reading: Option<(PathBuf, Receiver<Items>)>,
    shown: Option<Shown>,
    since: Option<Instant>,
}

impl Preview {
    /// Os itens que precisam ir para a placa de vídeo, em ordem, quando o pacote ou o tamanho deles muda.
    pub fn prepare(&mut self, pack: Option<&Path>, side: u32) -> Vec<Image> {
        self.receive();
        let Some(pack) = pack else {
            self.shown = None;
            self.since = None;
            return Vec::new();
        };
        if let Some(shown) = &self.shown
            && shown.path == pack
            && shown.side == side
        {
            return Vec::new();
        }
        let Some(items) = self.known.get(pack).cloned() else {
            self.shown = None;
            self.read(pack);
            return Vec::new();
        };
        self.shown = Some(Shown {
            path: pack.to_path_buf(),
            count: items.len(),
            side,
        });
        self.since.get_or_insert_with(Instant::now);
        items.iter().map(|item| resized(item, side, side)).collect()
    }

    /// Quantos itens a prévia tem, o tamanho deles em pixels e o quanto ela já apareceu.
    pub fn shown(&self) -> Option<(usize, u32, f32)> {
        let shown = self.shown.as_ref()?;
        let passed = self
            .since
            .map_or(0.0, |since| since.elapsed().as_secs_f32());
        let t = if z::is_moving() {
            z::ease(passed / z::FAST)
        } else {
            1.0
        };
        Some((shown.count, shown.side, t))
    }

    pub fn forget_photos(&mut self) {
        self.shown = None;
    }

    fn receive(&mut self) {
        let Some((pack, items)) = &self.reading else {
            return;
        };
        match items.try_recv() {
            Ok(items) => {
                self.known.insert(pack.clone(), items);
                self.reading = None;
            }
            Err(TryRecvError::Disconnected) => {
                self.known.insert(pack.clone(), Items::default());
                self.reading = None;
            }
            Err(TryRecvError::Empty) => {}
        }
    }

    fn read(&mut self, pack: &Path) {
        if self.reading.is_some() {
            return;
        }
        let (send, items) = channel();
        let path = pack.to_path_buf();
        let started = std::thread::Builder::new()
            .name("zetten-itens".into())
            .spawn(move || {
                let _ = send.send(Arc::new(items_of(&path)));
            });
        match started {
            Ok(_) => self.reading = Some((pack.to_path_buf(), items)),
            Err(error) => log::warn!("os itens do pacote não foram lidos: {error}"),
        }
    }
}

fn items_of(path: &Path) -> Vec<Image> {
    let Ok(pack) = ResourcePack::open(path) else {
        return Vec::new();
    };
    LIST.iter()
        .filter_map(|&thing| {
            let item = match thing {
                Item(name) => {
                    let item = pack.texture(&format!("items/{name}"))?;
                    match pack.texture("items/potion_overlay") {
                        Some(liquid) if name == SPLASH => filled(&item, &liquid),
                        _ => item,
                    }
                }
                Block(side, top) => {
                    let side = pack.texture(&format!("blocks/{side}"))?;
                    let top = pack
                        .texture(&format!("blocks/{top}"))
                        .or_else(|| plain_block(top));
                    cube(&side, top.as_ref().unwrap_or(&side))
                }
            };
            Some(if item.width > KEPT {
                resized(&item, KEPT, KEPT)
            } else {
                item
            })
        })
        .collect()
}

/// O bloco do Minecraft sem pacote, para o lado que o pacote não muda.
fn plain_block(name: &str) -> Option<Image> {
    let mut jar = crate::app::version(Vec::new()).ok()?;
    let path = format!("assets/minecraft/textures/blocks/{name}.png");
    mako_assets::decode_png(&jar.read(&path).ok()?).ok()
}

/// O bloco como ele aparece no inventário: o lado de cima e os dois da frente, com a mesma forma e as mesmas sombras.
fn cube(side: &Image, top: &Image) -> Image {
    /// Desenha no dobro do tamanho e reduz, para as bordas ficarem lisas.
    const DRAWN: u32 = KEPT * 2;
    // Em dezesseis avos do quadrado: metade da largura, metade da altura do losango de cima e a altura dos lados.
    const HALF: f32 = 7.071;
    const SLOPE: f32 = 3.536;
    const TALL: f32 = 8.66;
    const ROOF: f32 = 8.0 - SLOPE - TALL / 2.0;
    const LEFT: f32 = 0.64;
    const RIGHT: f32 = 0.44;
    let inside = |value: f32| (0.0..1.0).contains(&value);
    let sample = |from: &Image, (u, v): (f32, f32), light: f32| -> Option<[u8; 4]> {
        let x = (u * from.width as f32) as usize;
        let y = (v * from.height as f32) as usize;
        let at = (y * from.width as usize + x) * 4;
        let &[r, g, b, a] = from.rgba.get(at..at + 4)? else {
            return None;
        };
        let lit = |part: u8| (f32::from(part) * light).round() as u8;
        Some([lit(r), lit(g), lit(b), a])
    };
    let mut rgba = Vec::with_capacity((DRAWN * DRAWN * 4) as usize);
    for row in 0..DRAWN {
        for column in 0..DRAWN {
            let unit = |pixel: u32| (pixel as f32 + 0.5) * 16.0 / DRAWN as f32;
            let across = (unit(column) - 8.0) / HALF;
            let down = unit(row) - ROOF;
            let roof = ((down / SLOPE + across) / 2.0, (down / SLOPE - across) / 2.0);
            let wall = (down - SLOPE * (2.0 - across.abs())) / TALL;
            let pixel = if inside(roof.0) && inside(roof.1) {
                sample(top, roof, 1.0)
            } else if !inside(wall) {
                None
            } else if inside(across + 1.0) {
                sample(side, (across + 1.0, wall), LEFT)
            } else if inside(across) {
                sample(side, (across, wall), RIGHT)
            } else {
                None
            };
            rgba.extend(pixel.unwrap_or_default());
        }
    }
    let drawn = Image {
        width: DRAWN,
        height: DRAWN,
        rgba,
    };
    resized(&drawn, KEPT, KEPT)
}

/// A garrafa por cima do líquido pintado, como o jogo a desenha.
fn filled(bottle: &Image, liquid: &Image) -> Image {
    let mut out = resized(liquid, bottle.width, bottle.height);
    let pixels = out.rgba.as_chunks_mut::<4>().0.iter_mut();
    for (under, over) in pixels.zip(bottle.rgba.as_chunks::<4>().0) {
        for (part, tint) in under.iter_mut().zip(HEALING) {
            *part = (u16::from(*part) * u16::from(tint) / 255) as u8;
        }
        let top = f32::from(over[3]) / 255.0;
        let below = f32::from(under[3]) / 255.0 * (1.0 - top);
        let alpha = top + below;
        if alpha > 0.0 {
            for (part, over) in under.iter_mut().zip(&over[..3]) {
                let mixed = f32::from(*over) * top + f32::from(*part) * below;
                *part = (mixed / alpha).round() as u8;
            }
        }
        under[3] = (alpha * 255.0).round() as u8;
    }
    out
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;

    #[test]
    fn zetten_the_potion_is_the_bottle_over_the_red_liquid() {
        let image = |pixels: &[[u8; 4]]| Image {
            width: 2,
            height: 1,
            rgba: pixels.concat(),
        };
        let bottle = image(&[[10, 20, 30, 255], [0, 0, 0, 0]]);
        let liquid = image(&[[255; 4], [255; 4]]);
        let potion = filled(&bottle, &liquid);
        assert_eq!(potion.rgba, [10, 20, 30, 255, 0xf8, 0x24, 0x23, 255]);
    }

    #[test]
    fn zetten_a_block_shows_its_top_and_two_sides() {
        let solid = |color: [u8; 4]| Image {
            width: 16,
            height: 16,
            rgba: color.repeat(256),
        };
        let block = cube(&solid([200, 100, 0, 255]), &solid([0, 100, 200, 255]));
        let pixel = |x: u32, y: u32| {
            let at = ((y * KEPT + x) * 4) as usize;
            block.rgba[at..at + 4].to_vec()
        };
        assert_eq!(pixel(32, 12), [0, 100, 200, 255]);
        assert_eq!(pixel(18, 40), [128, 64, 0, 255]);
        assert_eq!(pixel(46, 40), [88, 44, 0, 255]);
        for corner in [(0, 0), (63, 0), (0, 63), (63, 63)] {
            assert_eq!(pixel(corner.0, corner.1)[3], 0);
        }
    }

    #[test]
    fn zetten_the_preview_waits_for_the_pack_and_leaves_with_the_mouse() {
        let mut preview = Preview::default();
        let pack = Path::new("um pacote");
        let item = Image {
            width: 1,
            height: 1,
            rgba: vec![255; 4],
        };
        preview
            .known
            .insert(pack.into(), Arc::new(vec![item.clone(), item]));
        assert_eq!(preview.prepare(Some(pack), 4).len(), 2);
        assert_eq!(preview.shown().unwrap().0, 2);
        assert!(preview.prepare(Some(pack), 4).is_empty(), "já está lá");
        assert_eq!(preview.prepare(Some(pack), 8).len(), 2);
        assert!(preview.prepare(None, 8).is_empty());
        assert!(preview.shown().is_none());
        // Um que não abre fica sem itens.
        let missing = Path::new("nao existe.zip");
        assert!(preview.prepare(Some(missing), 8).is_empty());
        while preview.shown().is_none() {
            std::thread::yield_now();
            preview.prepare(Some(missing), 8);
        }
        assert_eq!(preview.shown().unwrap().0, 0);
    }
}
