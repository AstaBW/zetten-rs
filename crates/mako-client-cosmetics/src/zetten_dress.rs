//! Veste nos jogadores os itens do armário: carrega as imagens fora do quadro e anima asas, pets e auras.
//!
//! As imagens são uma vez só para todo mundo; o movimento é de cada jogador.

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::mpsc::{Receiver, channel};

use mako_assets::Image;
use mako_render::badge::Badge;
use mako_render::zetten::emote::Emote;
use mako_render::zetten::{Dress, Models, Mover3, Outfit, PetModel, Worn, art};

use crate::zetten_capes::shrink;
use crate::zetten_locker::{self, Loadout, Slot};

const MAX_FILE: u64 = 8 * 1024 * 1024;
const MAX_EDGE: u32 = 4096;
/// A bandana animada: quadros de 1040x64 em uma coluna.
const FRAME: (u32, u32) = (1040, 64);
const FRAMES_PER_SECOND: f64 = 20.0;
/// Um jogador que não aparece há este tempo é esquecido, em segundos.
const FORGET: f64 = 5.0;

/// Os ícones que vão ao lado do nome.
pub const BADGES: [&str; 4] = ["badge", "badge_tiktok", "badge_youtube", "badge_owner"];

/// Uma imagem da folha dos jogadores: o item que a pede, o arquivo e o lugar.
struct Picture {
    item: &'static str,
    file: &'static str,
    at: [u32; 4],
}

const fn of(item: &'static str, file: &'static str, at: [u32; 4]) -> Picture {
    Picture { item, file, at }
}

const PICTURES: [Picture; 23] = [
    of("wings_black", "wing_black", art::WINGS),
    of("wings_angel", "wing_angel", art::WINGS_ANGEL),
    of("wings_demon", "wing_demon", art::WINGS_DEMON),
    of("wings_cherub", "wing_cherub", art::WINGS_CHERUB),
    of("wings_wind", "wing_wind", art::WINGS_WIND),
    of("headband_jesus", "headband_jesus", art::HEADBAND),
    of("headband_zetten", "headband_zetten", art::HEADBAND_ZETTEN),
    of("headband_akuma", "headband_akuma", art::HEADBAND_AKUMA),
    of("horns_black", "horns_black", art::HORNS),
    of("halo_gold", "halo_gold", art::HALO),
    of("ears_bunny", "ears_bunny", art::EARS),
    of("pet_bat", "pet_bat", art::BAT),
    of("pet_bat", "wing_black", art::BAT_WINGS),
    of("pet_bell", "pet_bell", art::BELL),
    of("pet_bell", "pet_bell_wings", art::BELL_WINGS),
    of("pet_nix", "pet_nix", art::NIX),
    of("pet_nix", "pet_nix_wings", art::NIX_WINGS),
    of("badge", "badge", art::BADGE),
    of("badge_tiktok", "badge_tiktok", art::BADGE_TIKTOK),
    of("badge_youtube", "badge_youtube", art::BADGE_YOUTUBE),
    of("badge_owner", "badge_owner", art::BADGE_OWNER),
    of("emote_king", "emote_crown", art::CROWN),
    of("emote_treino", "emote_mask", art::MASK),
];

/// Quais imagens (um bit para cada) este item pede.
fn pictures_of(item: &str) -> u32 {
    let asks = |(at, picture): (usize, &Picture)| u32::from(picture.item == item) << at;
    PICTURES.iter().enumerate().map(asks).sum()
}

/// As imagens de tudo que se vê no corpo.
fn body_pictures(worn: &Loadout) -> u32 {
    [
        worn.id(Slot::Wings),
        worn.id(Slot::Headband),
        worn.id(Slot::Head),
        worn.id(Slot::Pet),
        worn.second_pet(),
    ]
    .iter()
    .fold(0, |all, id| all | pictures_of(id))
}

/// O que o próprio jogador precisa: o que usa, os emotes da roda dele e o que está experimentando.
fn own_pictures() -> u32 {
    let shown = zetten_locker::shown();
    let wheel = shown.wheel().iter();
    let tried = zetten_locker::tried().map_or(0, |item| pictures_of(item.id));
    wheel.fold(body_pictures(&shown) | tried, |all, id| {
        all | pictures_of(id)
    })
}

/// Os ícones aparecem no TAB inteiro: vêm sempre.
fn badge_pictures() -> u32 {
    BADGES.iter().fold(0, |all, id| all | pictures_of(id))
}

/// Uma imagem da lista: se já foi pedida, se já está na folha e os quadros, se ela se mexe.
#[derive(Debug, Default)]
struct Shelf {
    asked: bool,
    ready: bool,
    frames: Option<Frames>,
}

#[derive(Debug)]
struct Frames {
    /// Os quadros um depois do outro, já deitados.
    rgba: Vec<u8>,
    now: usize,
}

impl Frames {
    const BYTES: usize = (FRAME.0 * FRAME.1 * 4) as usize;

    fn get(&self, frame: usize) -> Option<&[u8]> {
        self.rgba.get(frame * Self::BYTES..)?.get(..Self::BYTES)
    }

    fn count(&self) -> usize {
        self.rgba.len() / Self::BYTES
    }
}

fn read(path: &Path) -> Option<Vec<u8>> {
    if std::fs::metadata(path).ok()?.len() > MAX_FILE {
        return None;
    }
    std::fs::read(path).ok()
}

/// A imagem deitada: a largura vai para baixo.
fn lay(image: &[u8], width: usize, height: usize) -> Vec<u8> {
    let mut out = Vec::with_capacity(image.len());
    for x in 0..width {
        for y in 0..height {
            let at = (y * width + x) * 4;
            out.extend_from_slice(image.get(at..at + 4).unwrap_or(&[0; 4]));
        }
    }
    out
}

fn moves(image: &Image) -> bool {
    image.width == FRAME.0 && image.height > FRAME.1
}

/// Lê a imagem e já a deixa no formato do lugar dela.
fn picture(dir: &Path, wanted: &Picture) -> Option<Image> {
    let bytes = read(&dir.join(format!("{}.png", wanted.file)))?;
    let image = mako_assets::decode_png_limited(&bytes, MAX_EDGE)
        .map_err(|error| log::warn!("o cosmético {} não abriu: {error}", wanted.file))
        .ok()?;
    if !art::lies(wanted.at) {
        return Some(image);
    }
    let tall = if moves(&image) { FRAME.1 } else { image.height };
    let frame = (image.width * tall * 4) as usize;
    let rgba = image
        .rgba
        .chunks_exact(frame)
        .flat_map(|frame| lay(frame, image.width as usize, tall as usize))
        .collect();
    // Animada, ela continua com o tamanho de antes: quem envia separa os quadros.
    let (width, height) = if moves(&image) {
        (image.width, image.height)
    } else {
        (image.height, image.width)
    };
    Some(Image {
        width,
        height,
        rgba,
    })
}

fn models(dir: &Path) -> Models {
    let model = |name: &str| {
        let bytes = read(&dir.join("modelos").join(format!("{name}.json")))?;
        PetModel::read(std::str::from_utf8(&bytes).ok()?)
    };
    Models {
        halo: model("halo_gold"),
        ears: model("ears_bunny"),
        bat: model("pet_bat"),
        bell: model("pet_bell"),
        nix: model("pet_nix"),
        crown: model("emote_crown"),
        mask: model("emote_mask"),
    }
}

/// Põe a imagem no tamanho do lugar dela e envia.
fn place(image: &Image, at: [u32; 4], upload: &mut dyn FnMut([u32; 4], &[u8]) -> bool) -> bool {
    let whole = (image.width, image.height);
    let [x, y, width, height] = at;
    if whole.0 <= width && whole.1 <= height {
        return upload([x, y, whole.0, whole.1], &image.rgba);
    }
    let small = shrink(image, (0, 0, whole.0, whole.1), (width, height));
    upload(at, &small)
}

type Loaded = (usize, Option<Image>);

/// Outro jogador do ZETTEN que está por perto.
struct Neighbour {
    dress: Dress,
    outfit: Arc<Outfit>,
    /// Quando ele foi animado pela última vez.
    seen: f64,
}

pub struct ZettenDress {
    folder: PathBuf,
    models: Models,
    dress: Dress,
    others: HashMap<u128, Neighbour>,
    /// O que os outros usam agora.
    others_use: u32,
    shelves: [Shelf; PICTURES.len()],
    loading: Option<Receiver<Loaded>>,
    outfit: Arc<Outfit>,
    clock: f64,
    /// As imagens dos ícones, para o TAB.
    icons: [Option<Image>; BADGES.len()],
}

impl ZettenDress {
    pub fn new(folder: PathBuf) -> Self {
        let models = models(&folder);
        Self {
            dress: Dress::new(models.clone()),
            models,
            others: HashMap::new(),
            others_use: 0,
            folder,
            shelves: std::array::from_fn(|_| Shelf::default()),
            loading: None,
            outfit: Arc::default(),
            clock: 0.0,
            icons: std::array::from_fn(|_| None),
        }
    }

    /// Alguma imagem ainda está carregando?
    pub fn is_loading(&self) -> bool {
        self.loading.is_some()
    }

    /// Diz o que os outros jogadores por perto usam, para as imagens deles virem também.
    pub fn others_wear<'a>(&mut self, worn: impl Iterator<Item = (&'a Loadout, Option<Emote>)>) {
        self.others_use = worn.fold(0, |all, (worn, emote)| {
            let emote = emote.map_or(0, |emote| pictures_of(emote.id()));
            all | body_pictures(worn) | emote
        });
    }

    fn put(&mut self, at: usize, image: Image, upload: &mut dyn FnMut([u32; 4], &[u8]) -> bool) {
        let shelf = &mut self.shelves[at];
        let wanted = &PICTURES[at];
        if moves(&image) {
            let frames = Frames {
                rgba: image.rgba,
                now: 0,
            };
            shelf.ready = frames.get(0).is_some_and(|rgba| upload(wanted.at, rgba));
            shelf.frames = Some(frames);
            return;
        }
        shelf.ready = place(&image, wanted.at, upload);
        if let Some(icon) = BADGES.iter().position(|id| *id == wanted.item) {
            self.icons[icon] = Some(image).filter(|_| shelf.ready);
        }
    }

    /// Traz as imagens que faltam para o que está em uso. Uma que já veio fica até o jogo fechar.
    pub fn load(&mut self, upload: &mut dyn FnMut([u32; 4], &[u8]) -> bool) {
        if let Some(wait) = self.loading.take() {
            loop {
                match wait.try_recv() {
                    Ok((at, Some(image))) => self.put(at, image, upload),
                    Ok((_, None)) => {}
                    Err(std::sync::mpsc::TryRecvError::Empty) => {
                        self.loading = Some(wait);
                        return;
                    }
                    Err(std::sync::mpsc::TryRecvError::Disconnected) => break,
                }
            }
        }
        let wanted = own_pictures() | badge_pictures() | self.others_use;
        let missing: Vec<usize> = (0..PICTURES.len())
            .filter(|at| wanted >> at & 1 == 1 && !self.shelves[*at].asked)
            .collect();
        if missing.is_empty() {
            return;
        }
        for at in &missing {
            self.shelves[*at].asked = true;
        }
        let (send, wait) = channel();
        let folder = self.folder.clone();
        let started = std::thread::Builder::new()
            .name("zetten-cosmeticos".into())
            .spawn(move || {
                for at in missing {
                    let _ = send.send((at, picture(&folder, &PICTURES[at])));
                }
            });
        match started {
            Ok(_) => self.loading = Some(wait),
            Err(error) => log::warn!("não deu para carregar os cosméticos: {error}"),
        }
    }

    /// Todas as imagens deste item já estão na folha?
    fn ready(&self, item: &str) -> bool {
        let mut own = PICTURES.iter().zip(&self.shelves);
        own.all(|(picture, shelf)| picture.item != item || shelf.ready)
    }

    /// O que dá para mostrar agora: um item só aparece com a imagem dele pronta.
    fn dressed<'a>(&self, worn: &'a Loadout) -> Worn<'a> {
        let when = |id: &'a str| if self.ready(id) { id } else { "" };
        let (first, second) = (when(worn.id(Slot::Pet)), when(worn.second_pet()));
        let (first, second) = if first.is_empty() {
            (second, first)
        } else {
            (first, second)
        };
        Worn {
            wings: when(worn.id(Slot::Wings)),
            headband: when(worn.id(Slot::Headband)),
            head: when(worn.id(Slot::Head)),
            pet: first,
            second_pet: second,
            aura: worn.id(Slot::Aura),
        }
    }

    /// Passa os quadros das imagens que se mexem e estão em algum corpo.
    pub fn animate(&mut self, seconds: f64, upload: &mut dyn FnMut([u32; 4], &[u8]) -> bool) {
        self.clock += seconds;
        let used = own_pictures() | self.others_use;
        for (at, shelf) in self.shelves.iter_mut().enumerate() {
            let Some(frames) = shelf.frames.as_mut().filter(|_| used >> at & 1 == 1) else {
                continue;
            };
            let count = frames.count().max(1);
            let frame = (self.clock * FRAMES_PER_SECOND) as usize % count;
            if frame != frames.now
                && let Some(rgba) = frames.get(frame)
            {
                upload(PICTURES[at].at, rgba);
                frames.now = frame;
            }
        }
        let clock = self.clock;
        self.others.retain(|_, other| clock - other.seen < FORGET);
    }

    /// Anda `seconds` no tempo; o resultado fica em `outfit`.
    pub fn step(&mut self, seconds: f64, mover: &Mover3) {
        let shown = zetten_locker::shown();
        let worn = self.dressed(&shown);
        self.outfit = self.dress.step(seconds, worn, mover);
    }

    /// O mesmo para outro jogador.
    pub fn step_other(&mut self, who: u128, worn: &Loadout, mover: &Mover3) {
        let ready = self.dressed(worn);
        let clock = self.clock;
        let other = self.others.entry(who).or_insert_with(|| Neighbour {
            dress: Dress::new(self.models.clone()).seeded((who as i32).wrapping_mul(31) + 7),
            outfit: Arc::default(),
            seen: clock,
        });
        other.outfit = other.dress.step(clock - other.seen, ready, mover);
        other.seen = clock;
    }

    /// O que está no corpo agora.
    pub fn outfit(&self) -> Arc<Outfit> {
        Arc::clone(&self.outfit)
    }

    /// O que outro jogador tem no corpo, se ele foi animado neste quadro.
    pub fn outfit_of(&self, who: u128) -> Option<Arc<Outfit>> {
        let other = self.others.get(&who)?;
        (other.seen >= self.clock).then(|| Arc::clone(&other.outfit))
    }

    /// O ícone que vai ao lado do próprio nome.
    pub fn badge(&self) -> Badge {
        self.badge_of(zetten_locker::shown().id(Slot::Badge))
    }

    /// Um ícone pelo id do catálogo.
    pub fn badge_of(&self, id: &str) -> Badge {
        let known = PICTURES.iter().zip(&self.shelves);
        let mut ready = known.filter(|(picture, shelf)| picture.item == id && shelf.ready);
        match ready.next() {
            Some((picture, _)) if BADGES.contains(&id) => Badge::Picture(picture.at),
            _ => Badge::None,
        }
    }

    /// Quais ícones já podem aparecer, na ordem de `BADGES`.
    pub fn icons_ready(&self) -> [bool; BADGES.len()] {
        std::array::from_fn(|at| self.icons[at].is_some())
    }

    /// O ícone com `side` pixels de lado, ampliado sem suavizar até `cell`: desenhado com `side` pixels na tela, cada
    /// um sai exato.
    pub fn icon_picture(&self, icon: usize, side: u32, cell: u32) -> Option<Image> {
        let image = self.icons.get(icon)?.as_ref()?;
        let side = side.clamp(1, cell);
        let small = shrink(image, (0, 0, image.width, image.height), (side, side));
        let mut rgba = Vec::with_capacity((cell * cell * 4) as usize);
        for y in 0..cell {
            for x in 0..cell {
                let at = ((y * side / cell * side + x * side / cell) * 4) as usize;
                rgba.extend_from_slice(small.get(at..at + 4)?);
            }
        }
        Some(Image {
            width: cell,
            height: cell,
            rgba,
        })
    }

    /// Outro jogador acertou ou derrotou alguém.
    pub fn other_hit(&mut self, who: u128, killed: bool) {
        if let Some(other) = self.others.get_mut(&who) {
            if killed {
                other.dress.kill();
            } else {
                other.dress.hit();
            }
        }
    }

    /// Acertou alguém.
    pub fn hit(&mut self) {
        self.dress.hit();
    }

    pub fn kill(&mut self) {
        self.dress.kill();
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;

    #[test]
    fn zetten_every_worn_item_has_a_picture_and_a_place() {
        for item in &zetten_locker::ITEMS {
            let asks = matches!(
                item.slot,
                Slot::Wings | Slot::Head | Slot::Headband | Slot::Badge
            ) || (item.slot == Slot::Pet && item.id != "pet_mini")
                || matches!(item.id, "emote_king" | "emote_treino");
            assert_eq!(pictures_of(item.id) != 0, asks, "{}", item.id);
        }
        for picture in &PICTURES {
            assert!(zetten_locker::find(picture.item).is_some());
        }
    }

    #[test]
    fn zetten_a_body_asks_for_everything_it_shows() {
        let mut worn = Loadout::default();
        assert_eq!(body_pictures(&worn), 0);
        for id in ["wings_angel", "pet_bell", "pet_nix", "headband_akuma"] {
            worn.equip(zetten_locker::find(id).unwrap());
        }
        assert_eq!(body_pictures(&worn).count_ones(), 6);
    }

    #[test]
    fn zetten_big_pictures_shrink_to_their_place() {
        let image = Image {
            width: 512,
            height: 512,
            rgba: vec![255; 512 * 512 * 4],
        };
        let mut sent = Vec::new();
        let done = place(&image, art::WINGS, &mut |at, rgba| {
            sent.push((at, rgba.len()));
            true
        });
        assert!(done);
        assert_eq!(sent, [(art::WINGS, 256 * 256 * 4)]);
    }

    #[test]
    fn zetten_a_lying_picture_trades_width_for_height() {
        let rgba: Vec<u8> = (0..6u8).flat_map(|n| [n; 4]).collect();
        let laid = lay(&rgba, 3, 2);
        let first: Vec<u8> = laid.chunks(4).map(|pixel| pixel[0]).collect();
        assert_eq!(first, [0, 3, 1, 4, 2, 5]);
    }

    #[test]
    fn zetten_two_players_wear_different_things() {
        let mut dress = ZettenDress::new(PathBuf::from("nao-existe"));
        for shelf in &mut dress.shelves {
            shelf.ready = true;
        }
        let worn = |id| {
            let mut worn = Loadout::default();
            worn.equip(zetten_locker::find(id).unwrap());
            worn
        };
        let mover = Mover3 {
            other: Some(4.0),
            on_ground: true,
            ..Mover3::default()
        };
        dress.animate(0.05, &mut |_, _| true);
        dress.step_other(1, &worn("wings_angel"), &mover);
        dress.step_other(2, &worn("wings_demon"), &mover);
        let (a, b) = (dress.outfit_of(1).unwrap(), dress.outfit_of(2).unwrap());
        assert!(!a.pieces.is_empty() && !b.pieces.is_empty());
        assert_ne!(a.pieces[0].uv, b.pieces[0].uv);
        assert!(dress.outfit_of(3).is_none());
        // Sumiu de vista: um quadro sem ele e ele não é mais desenhado; depois é esquecido.
        dress.animate(0.05, &mut |_, _| true);
        assert!(dress.outfit_of(1).is_none());
        dress.animate(FORGET + 0.1, &mut |_, _| true);
        assert!(dress.others.is_empty());
    }

    #[test]
    fn zetten_an_item_waits_for_its_picture() {
        let mut dress = ZettenDress::new(PathBuf::from("nao-existe"));
        let mut worn = Loadout::default();
        worn.equip(zetten_locker::find("wings_demon").unwrap());
        assert_eq!(dress.dressed(&worn).wings, "");
        dress.shelves[2].ready = true;
        assert_eq!(dress.dressed(&worn).wings, "wings_demon");
        assert_eq!(dress.badge_of("badge"), Badge::None);
        dress.shelves[17].ready = true;
        assert_eq!(dress.badge_of("badge"), Badge::Picture(art::BADGE));
        assert_eq!(dress.badge_of("wings_demon"), Badge::None);
    }
}
