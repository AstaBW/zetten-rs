//! O armário do ZETTEN: a lista de itens, o que está em uso em cada lugar e as fotos da tela de cosméticos.
//!
//! O que está em uso fica no `cosmetics.json` que o launcher e o jogo em Java já usam: cada mudança troca só a
//! chave do lugar mexido e deixa o resto do arquivo como estava. As imagens dos itens não ficam neste projeto,
//! são lidas da pasta `cosmeticos`, ao lado das configurações.

use std::collections::HashSet;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::time::{Duration, Instant, SystemTime};

use mako_assets::Image;
use serde_json::{Map, Value};

const POLL: Duration = Duration::from_secs(2);
const MAX_STORE: u64 = 1024 * 1024;
/// Quantos emotes cabem na roda.
pub const WHEEL_SLOTS: usize = 10;

/// Os lugares do corpo, na ordem da coluna da esquerda.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Slot {
    Cape,
    Wings,
    Head,
    Headband,
    Pet,
    Aura,
    Badge,
    Emote,
}

pub const SLOTS: [Slot; 8] = [
    Slot::Cape,
    Slot::Wings,
    Slot::Head,
    Slot::Headband,
    Slot::Pet,
    Slot::Aura,
    Slot::Badge,
    Slot::Emote,
];

impl Slot {
    pub fn name(self) -> &'static str {
        match self {
            Self::Cape => "Capas",
            Self::Wings => "Asas",
            Self::Head => "Cabeça",
            Self::Headband => "Bandanas",
            Self::Pet => "Pets",
            Self::Aura => "Auras",
            Self::Badge => "Ícone",
            Self::Emote => "Emotes",
        }
    }

    /// A chave do lugar no `cosmetics.json`; a dos emotes guarda uma lista.
    fn key(self) -> &'static str {
        match self {
            Self::Cape => "cape",
            Self::Wings => "wings",
            Self::Head => "head",
            Self::Headband => "headband",
            Self::Pet => "pet",
            Self::Aura => "aura",
            Self::Badge => "badge",
            Self::Emote => "emotes",
        }
    }
}

#[derive(Debug, PartialEq, Eq)]
pub struct Item {
    pub id: &'static str,
    pub slot: Slot,
    pub name: &'static str,
}

const fn item(id: &'static str, slot: Slot, name: &'static str) -> Item {
    Item { id, slot, name }
}

/// Os itens de `CosmeticCatalog.java`, na mesma ordem.
pub static ITEMS: [Item; 50] = [
    item("cape_white_girl", Slot::Cape, "White Girl"),
    item("cape_natsuki", Slot::Cape, "Natsuki"),
    item("cape_clover", Slot::Cape, "Clover"),
    item("cape_neymar", Slot::Cape, "Neymar"),
    item("cape_scorpion_tail", Slot::Cape, "Scorpion tail"),
    item("cape_ghost_face", Slot::Cape, "Ghost Face"),
    item("cape_neon_oni", Slot::Cape, "Neon Oni"),
    item("cape_aoi", Slot::Cape, "Aoi"),
    item("cape_akuma", Slot::Cape, "Quinta Folha"),
    item("cape_sunflower", Slot::Cape, "Girassol 39"),
    item("cape_nap", Slot::Cape, "Soneca"),
    item("cape_red_cloud", Slot::Cape, "Nuvem Vermelha"),
    item("cape_greed", Slot::Cape, "Avareza"),
    item("cape_spain", Slot::Cape, "Espanha"),
    item("cape_mio", Slot::Cape, "Mio chan"),
    item("cape_zetten", Slot::Cape, "Capa 絶天"),
    item("cape_custom", Slot::Cape, "Capa Personalizada"),
    item("wings_black", Slot::Wings, "Asas de Dragão"),
    item("wings_angel", Slot::Wings, "Asas de Anjo"),
    item("wings_demon", Slot::Wings, "Asas Demoníacas"),
    item("wings_cherub", Slot::Wings, "Asas de Querubim"),
    item("wings_wind", Slot::Wings, "Asas do Vento"),
    item("headband_jesus", Slot::Headband, "Bandana 100% Jesus"),
    item("headband_zetten", Slot::Headband, "Bandana 絶天"),
    item("headband_akuma", Slot::Headband, "Bandana Akuma"),
    item("horns_black", Slot::Head, "Chifres"),
    item("halo_gold", Slot::Head, "Auréola Dourada"),
    item("ears_bunny", Slot::Head, "Orelhas de Coelho"),
    item("pet_mini", Slot::Pet, "Mini Você"),
    item("pet_bat", Slot::Pet, "Morcego"),
    item("pet_bell", Slot::Pet, "Bell"),
    item("pet_nix", Slot::Pet, "Liebe"),
    item("aura_wind", Slot::Aura, "Aura de Vento"),
    item("aura_feather", Slot::Aura, "Aura de Pena"),
    item("aura_heart", Slot::Aura, "Aura de Coração"),
    item("aura_sakura", Slot::Aura, "Aura de Sakura"),
    item("aura_shadow", Slot::Aura, "Aura de Sombra"),
    item("badge", Slot::Badge, "Ícone ZETTEN"),
    item("badge_tiktok", Slot::Badge, "Ícone TikTok"),
    item("badge_youtube", Slot::Badge, "Ícone YouTube"),
    item("badge_owner", Slot::Badge, "Ícone Dono"),
    item("emote_groove", Slot::Emote, "Groove ZETTEN"),
    item("emote_pose", Slot::Emote, "Pose Dramática"),
    item("emote_hmph", Slot::Emote, "Hmph"),
    item("emote_king", Slot::Emote, "Rei da Dança"),
    item("emote_aura", Slot::Emote, "Monstro da Aura"),
    item("emote_passinho", Slot::Emote, "Passinho de BH"),
    item("emote_despertar", Slot::Emote, "Despertar Sombrio"),
    item("emote_vento", Slot::Emote, "Coroa dos Ventos"),
    item("emote_treino", Slot::Emote, "Treino 5x30"),
];

pub fn find(id: &str) -> Option<&'static Item> {
    ITEMS.iter().find(|item| item.id == id)
}

/// Os itens de um lugar.
pub fn of(slot: Slot) -> impl Iterator<Item = &'static Item> {
    ITEMS.iter().filter(move |item| item.slot == slot)
}

const BELL: &str = "pet_bell";
const LIEBE: &str = "pet_nix";

/// O que está em uso. Guarda os ids como vieram do arquivo: um que esta versão não conhece não se perde.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Loadout {
    cape: String,
    wings: String,
    head: String,
    headband: String,
    pet: String,
    pet2: String,
    aura: String,
    badge: String,
    emotes: Vec<String>,
}

impl Loadout {
    /// O id do lugar; vazio quando não há nada. Os emotes ficam em `wheel`.
    pub fn id(&self, slot: Slot) -> &str {
        match slot {
            Slot::Cape => &self.cape,
            Slot::Wings => &self.wings,
            Slot::Head => &self.head,
            Slot::Headband => &self.headband,
            Slot::Pet => &self.pet,
            Slot::Aura => &self.aura,
            Slot::Badge => &self.badge,
            Slot::Emote => "",
        }
    }

    pub fn second_pet(&self) -> &str {
        &self.pet2
    }

    pub fn wheel(&self) -> &[String] {
        &self.emotes
    }

    pub fn wheel_full(&self) -> bool {
        self.emotes.len() >= WHEEL_SLOTS
    }

    pub fn uses(&self, item: &Item) -> bool {
        match item.slot {
            Slot::Emote => self.emotes.iter().any(|id| id == item.id),
            Slot::Pet => self.pet == item.id || self.pet2 == item.id,
            slot => self.id(slot) == item.id,
        }
    }

    /// Os itens em uso num lugar, na ordem da lista.
    pub fn worn(&self, slot: Slot) -> Vec<&'static Item> {
        of(slot).filter(|item| self.uses(item)).collect()
    }

    fn place(&mut self, slot: Slot) -> Option<&mut String> {
        Some(match slot {
            Slot::Cape => &mut self.cape,
            Slot::Wings => &mut self.wings,
            Slot::Head => &mut self.head,
            Slot::Headband => &mut self.headband,
            Slot::Pet => &mut self.pet,
            Slot::Aura => &mut self.aura,
            Slot::Badge => &mut self.badge,
            Slot::Emote => return None,
        })
    }

    /// Só a Bell e o Liebe se usam juntos; com qualquer outro o segundo não vale.
    fn settle_pets(&mut self) {
        if self.pet.is_empty() {
            self.pet = std::mem::take(&mut self.pet2);
        }
        let both = [self.pet.as_str(), self.pet2.as_str()];
        if both.contains(&BELL) && both.contains(&LIEBE) {
            self.pet = BELL.into();
            self.pet2 = LIEBE.into();
        } else {
            self.pet2.clear();
        }
    }

    pub fn equip(&mut self, item: &Item) {
        match item.slot {
            Slot::Emote => {
                if !self.uses(item) && !self.wheel_full() {
                    self.emotes.push(item.id.into());
                }
            }
            Slot::Pet => {
                let mate = match item.id {
                    BELL => LIEBE,
                    LIEBE => BELL,
                    _ => "",
                };
                let paired = !mate.is_empty() && (self.pet == mate || self.pet2 == mate);
                self.pet = item.id.into();
                self.pet2 = if paired { mate.into() } else { String::new() };
                self.settle_pets();
            }
            slot => {
                if let Some(place) = self.place(slot) {
                    *place = item.id.into();
                }
            }
        }
    }

    pub fn unequip(&mut self, item: &Item) {
        match item.slot {
            Slot::Emote => self.emotes.retain(|id| id != item.id),
            Slot::Pet => {
                for pet in [&mut self.pet, &mut self.pet2] {
                    if pet == item.id {
                        pet.clear();
                    }
                }
                self.settle_pets();
            }
            slot => {
                if let Some(place) = self.place(slot) {
                    place.clear();
                }
            }
        }
    }

    /// O que está em uso com mais este item, para experimentar sem gravar nada.
    pub fn with(&self, item: &Item) -> Self {
        let mut tried = self.clone();
        if item.slot == Slot::Pet {
            // Como no Java, o pet experimentado aparece sozinho.
            tried.pet = item.id.into();
            tried.pet2.clear();
        } else if item.slot != Slot::Emote {
            tried.equip(item);
        }
        tried
    }

    fn read(json: &str) -> Option<Self> {
        let value: Value = serde_json::from_str(json).ok()?;
        Some(Self::of_object(value.as_object()?))
    }

    /// O que outro jogador usa, como o serviço respondeu.
    pub fn of_player(object: &Map<String, Value>) -> Self {
        Self {
            emotes: Vec::new(),
            ..Self::of_object(object)
        }
    }

    fn of_object(object: &Map<String, Value>) -> Self {
        let text = |key: &str| match object.get(key) {
            Some(Value::String(id)) => id.clone(),
            _ => String::new(),
        };
        let badge = match object.get("badge") {
            Some(Value::Bool(false)) => String::new(),
            Some(Value::String(id)) => id.clone(),
            _ => "badge".into(),
        };
        let mut loadout = Self {
            cape: text("cape"),
            wings: text("wings"),
            head: text("head"),
            headband: text("headband"),
            pet: text("pet"),
            pet2: text("pet2"),
            aura: text("aura"),
            badge,
            emotes: match object.get("emotes") {
                Some(Value::Array(list)) => list
                    .iter()
                    .filter_map(|id| id.as_str().map(str::to_owned))
                    .collect(),
                _ => of(Slot::Emote).map(|item| item.id.to_owned()).collect(),
            },
        };
        // Até a 2.1.0 a bandana ficava no lugar da cabeça.
        let old_band = find(&loadout.head).is_some_and(|item| item.slot == Slot::Headband);
        if old_band && !object.contains_key("headband") {
            loadout.headband = std::mem::take(&mut loadout.head);
        }
        loadout.settle_pets();
        loadout
    }

    /// Escreve no arquivo só o que mudou desde `before`; `None` quando o arquivo não dá para entender.
    fn write(&self, before: &Self, json: &str) -> Option<String> {
        let mut object = if json.trim().is_empty() {
            let mut fresh = Map::new();
            fresh.insert("version".into(), Value::from(1));
            fresh
        } else {
            match serde_json::from_str(json).ok()? {
                Value::Object(object) => object,
                _ => return None,
            }
        };
        for slot in SLOTS {
            if slot == Slot::Emote {
                if self.emotes != before.emotes {
                    object.insert(slot.key().into(), Value::from(self.emotes.clone()));
                }
            } else if self.id(slot) != before.id(slot) {
                object.insert(slot.key().into(), Value::from(self.id(slot)));
            }
        }
        if self.pet != before.pet || self.pet2 != before.pet2 {
            object.insert("pet".into(), Value::from(self.pet.as_str()));
            object.insert("pet2".into(), Value::from(self.pet2.as_str()));
        }
        serde_json::to_string_pretty(&Value::Object(object)).ok()
    }
}

#[derive(Default)]
struct State {
    worn: Arc<Loadout>,
    /// O que está no arquivo; diferente de `worn` quando falta gravar.
    saved: Arc<Loadout>,
    tried: Option<&'static Item>,
    /// O que o serviço diz que a conta tem. Vazio até ele responder, como no Java.
    owned: HashSet<&'static str>,
    /// Sobe quando `owned` muda.
    version: u32,
}

/// O ícone que todo mundo tem.
const PLAIN_BADGE: &str = "badge";

impl State {
    fn owns(&self, id: &str) -> bool {
        id == PLAIN_BADGE || self.owned.contains(id)
    }

    /// O que está em uso, sem o que a conta não tem.
    fn allowed(&self) -> Arc<Loadout> {
        let worn = &self.worn;
        let places = [
            &worn.cape,
            &worn.wings,
            &worn.head,
            &worn.headband,
            &worn.pet,
            &worn.pet2,
            &worn.aura,
            &worn.badge,
        ];
        let mut ids = places.into_iter().chain(&worn.emotes);
        if ids.all(|id| id.is_empty() || self.owns(id)) {
            return worn.clone();
        }
        let mut look = Loadout::clone(worn);
        for id in [
            &mut look.cape,
            &mut look.wings,
            &mut look.head,
            &mut look.headband,
            &mut look.pet,
            &mut look.pet2,
            &mut look.aura,
        ] {
            if !self.owns(id) {
                id.clear();
            }
        }
        look.settle_pets();
        if !look.badge.is_empty() && !self.owns(&look.badge) {
            look.badge = PLAIN_BADGE.into();
        }
        look.emotes.retain(|id| self.owns(id));
        Arc::new(look)
    }
}

static STATE: Mutex<Option<State>> = Mutex::new(None);

fn with_state<T>(work: impl FnOnce(&mut State) -> T) -> T {
    let mut guard: MutexGuard<'static, Option<State>> =
        STATE.lock().unwrap_or_else(PoisonError::into_inner);
    work(guard.get_or_insert_default())
}

/// O que está em uso, só com o que a conta tem.
pub fn worn() -> Arc<Loadout> {
    with_state(|state| state.allowed())
}

/// O que a pessoa escolheu, tendo o item ou não. Para mandar ao serviço, que confere sozinho.
pub fn chosen() -> Arc<Loadout> {
    with_state(|state| state.worn.clone())
}

/// Guarda o que a conta tem.
pub fn own<'a>(ids: impl IntoIterator<Item = &'a str>) {
    let owned = ids
        .into_iter()
        .filter_map(find)
        .map(|item| item.id)
        .collect();
    with_state(|state| {
        if state.owned != owned {
            state.owned = owned;
            state.version += 1;
        }
    });
}

/// Os itens deste lugar que a conta tem.
pub fn owned_of(slot: Slot) -> Vec<&'static Item> {
    with_state(|state| of(slot).filter(|item| state.owns(item.id)).collect())
}

/// Muda quando a lista do que a conta tem muda.
pub fn version() -> u32 {
    with_state(|state| state.version)
}

/// O que aparece no corpo: o que está em uso, com o item que o mouse está experimentando.
pub fn shown() -> Arc<Loadout> {
    with_state(|state| match state.tried {
        Some(item) => Arc::new(state.allowed().with(item)),
        None => state.allowed(),
    })
}

/// O item que o mouse está experimentando.
pub fn tried() -> Option<&'static Item> {
    with_state(|state| state.tried)
}

pub fn try_on(item: Option<&'static Item>) {
    with_state(|state| state.tried = item);
}

/// Muda o que está em uso na hora; o arquivo é escrito depois, fora do quadro do jogo.
pub fn change(edit: impl FnOnce(&mut Loadout)) {
    with_state(|state| edit(Arc::make_mut(&mut state.worn)));
}

/// Usa este visual sem arquivo nenhum, com todos os itens liberados, para as fotos de teste.
pub fn wear(items: &[&str]) {
    own(ITEMS.iter().map(|item| item.id));
    with_state(|state| {
        let mut loadout = Loadout::default();
        for item in items.iter().filter_map(|id| find(id)) {
            loadout.equip(item);
        }
        state.worn = Arc::new(loadout);
        state.saved = state.worn.clone();
    });
}

/// O arquivo do que está em uso, lido de tempos em tempos.
pub struct Store {
    path: PathBuf,
    seen: Option<(SystemTime, u64)>,
    checked: Option<Instant>,
}

impl Store {
    pub fn new(path: PathBuf) -> Self {
        Self {
            path,
            seen: None,
            checked: None,
        }
    }

    pub fn update(&mut self, now: Instant) {
        self.save();
        let due = self
            .checked
            .is_none_or(|at| now.saturating_duration_since(at) >= POLL);
        if !due {
            return;
        }
        self.checked = Some(now);
        let Ok(meta) = std::fs::metadata(&self.path) else {
            return;
        };
        let stamp = meta.modified().ok().map(|at| (at, meta.len()));
        if stamp.is_none() || stamp == self.seen || meta.len() > MAX_STORE {
            return;
        }
        self.seen = stamp;
        let read = std::fs::read_to_string(&self.path).ok();
        let Some(loadout) = read.as_deref().and_then(Loadout::read) else {
            return;
        };
        with_state(|state| {
            state.saved = Arc::new(loadout);
            state.worn = state.saved.clone();
        });
    }

    fn save(&mut self) {
        let Some((worn, before)) = with_state(|state| {
            let changed = state.worn != state.saved;
            let pair = changed.then(|| (state.worn.clone(), state.saved.clone()));
            state.saved = state.worn.clone();
            pair
        }) else {
            return;
        };
        let old = match std::fs::read_to_string(&self.path) {
            Ok(old) => old,
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => String::new(),
            Err(error) => {
                log::warn!("não deu para ler os cosméticos: {error}");
                return;
            }
        };
        // Um arquivo que não dá para entender não é trocado.
        let Some(text) = worn.write(&before, &old) else {
            log::warn!("o cosmetics.json está estragado; a escolha não foi gravada");
            return;
        };
        let part = self.path.with_extension("json.part");
        let written = std::fs::write(&part, text).and_then(|()| std::fs::rename(&part, &self.path));
        if let Err(error) = written {
            log::warn!("não deu para gravar os cosméticos: {error}");
        }
    }
}

/// A folha com todas as fotos da tela, para a placa de vídeo usar uma imagem só.
pub mod sheet {
    use super::*;

    pub const WIDTH: u32 = 2048;
    pub const HEIGHT: u32 = LIGHTS + 512;
    const CELL: u32 = 256;
    const COLUMNS: u32 = WIDTH / CELL;
    /// Onde começam as luzes e as fotos pequenas: embaixo da última linha de fotos.
    const LIGHTS: u32 = (ITEMS.len() as u32).div_ceil(COLUMNS) * CELL;
    const SMALL: u32 = 64;
    const SMALL_X: u32 = 1152;
    const SMALL_COLUMNS: u32 = (WIDTH - SMALL_X) / SMALL;

    /// Um pedaço da folha: canto e lados, em pixels.
    pub type Part = [u32; 4];

    pub const DISC: Part = [0, LIGHTS, 512, 512];
    pub const RING: Part = [512, LIGHTS, 512, 512];
    pub const BEAM: Part = [1024, LIGHTS, 128, 256];
    pub const GLOW: Part = [1024, LIGHTS + 256, 128, 128];

    /// A foto do item na folha; a pequena é para quando ela aparece bem reduzida.
    pub fn picture(item: &Item, small: bool) -> Option<Part> {
        let at = ITEMS.iter().position(|known| known.id == item.id)? as u32;
        Some(if small {
            [
                SMALL_X + at % SMALL_COLUMNS * SMALL,
                LIGHTS + at / SMALL_COLUMNS * SMALL,
                SMALL,
                SMALL,
            ]
        } else {
            [at % COLUMNS * CELL, at / COLUMNS * CELL, CELL, CELL]
        })
    }

    /// O pedaço em frações da folha, meio pixel para dentro para o vizinho não vazar.
    pub fn region([x, y, w, h]: Part) -> [f32; 4] {
        let (width, height) = (WIDTH as f32, HEIGHT as f32);
        [
            (x as f32 + 0.5) / width,
            (y as f32 + 0.5) / height,
            ((x + w) as f32 - 0.5) / width,
            ((y + h) as f32 - 0.5) / height,
        ]
    }

    static STARTED: AtomicBool = AtomicBool::new(false);
    static READY: Mutex<Option<Arc<Image>>> = Mutex::new(None);

    fn put(sheet: &mut Image, [x, y, w, h]: Part, image: &Image) {
        let whole = (0, 0, image.width, image.height);
        let rgba = crate::zetten_capes::shrink(image, whole, (w, h));
        crate::zetten_capes::blit(sheet, (x, y), (w, h), &rgba);
    }

    fn paint(folder: &Path) -> Image {
        let mut sheet = crate::zetten_capes::blank((WIDTH, HEIGHT));
        let lights: [(Part, &[u8]); 4] = [
            (DISC, include_bytes!("../assets/zetten/disc.png")),
            (RING, include_bytes!("../assets/zetten/ring.png")),
            (BEAM, include_bytes!("../assets/zetten/beam.png")),
            (GLOW, include_bytes!("../assets/zetten/glow.png")),
        ];
        for (part, png) in lights {
            if let Ok(image) = mako_assets::decode_png(png) {
                put(&mut sheet, part, &image);
            }
            // As luzes são brancas: a cor também vale onde são transparentes, para a borda não escurecer.
            let [x, y, w, h] = part;
            for line in y..y + h {
                let start = ((line * WIDTH + x) * 4) as usize;
                for pixel in sheet.rgba[start..start + (w * 4) as usize].chunks_exact_mut(4) {
                    pixel[..3].fill(255);
                }
            }
        }
        for item in &ITEMS {
            let path = folder.join(format!("{}.png", item.id));
            let image = std::fs::read(&path)
                .ok()
                .and_then(|png| mako_assets::decode_png_limited(&png, 1024).ok());
            let Some(image) = image else {
                log::warn!("falta a foto {}", path.display());
                continue;
            };
            for small in [false, true] {
                if let Some(part) = picture(item, small) {
                    put(&mut sheet, part, &image);
                }
            }
        }
        sheet
    }

    /// A folha pronta, ou nada enquanto ela é montada. A primeira chamada começa a montar.
    pub fn get(folder: &Path) -> Option<Arc<Image>> {
        if !STARTED.swap(true, Ordering::Relaxed) {
            let folder = folder.to_owned();
            let started = std::thread::Builder::new()
                .name("zetten-fotos".into())
                .spawn(move || {
                    let image = Arc::new(paint(&folder));
                    *READY.lock().unwrap_or_else(PoisonError::into_inner) = Some(image);
                });
            if let Err(error) = started {
                log::warn!("não deu para montar as fotos: {error}");
            }
        }
        READY.lock().unwrap_or_else(PoisonError::into_inner).clone()
    }

    /// Espera a folha ficar pronta, para as fotos de teste.
    pub fn wait(folder: &Path) -> Option<Arc<Image>> {
        for _ in 0..200 {
            if let Some(image) = get(folder) {
                return Some(image);
            }
            std::thread::sleep(Duration::from_millis(50));
        }
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn get(id: &str) -> &'static Item {
        find(id).unwrap()
    }

    #[test]
    fn zetten_only_the_changed_place_is_written() {
        let json = r#"{"version": 1, "cape": "cape_custom:0123456789abcdef", "wings": "wings_demon",
            "badge": true, "novo": 7, "emotes": ["emote_king"]}"#;
        let before = Loadout::read(json).unwrap();
        assert_eq!(before.id(Slot::Badge), "badge");
        let mut after = before.clone();
        after.equip(get("wings_angel"));
        let text = after.write(&before, json).unwrap();
        let new: Value = serde_json::from_str(&text).unwrap();
        assert_eq!(new["wings"], "wings_angel");
        assert_eq!(new["cape"], "cape_custom:0123456789abcdef");
        assert_eq!((&new["badge"], &new["novo"]), (&true.into(), &7.into()));
        assert_eq!(new["emotes"][0], "emote_king");
        assert!(after.write(&before, "estragado").is_none());
        assert!(after.write(&before, "").is_some());
    }

    #[test]
    fn zetten_only_owned_items_are_worn() {
        let mut look = Loadout::default();
        for id in ["cape_natsuki", "pet_bell", "pet_nix", "badge_owner"] {
            look.equip(get(id));
        }
        let mut state = State {
            worn: Arc::new(look),
            ..State::default()
        };
        let none = state.allowed();
        assert_eq!((none.id(Slot::Cape), none.id(Slot::Pet)), ("", ""));
        assert_eq!(none.id(Slot::Badge), PLAIN_BADGE);
        state.owned = HashSet::from(["pet_nix", "badge_owner"]);
        let some = state.allowed();
        assert_eq!((some.id(Slot::Pet), some.second_pet()), ("pet_nix", ""));
        assert_eq!(some.id(Slot::Badge), "badge_owner");
        // A escolha continua guardada: volta quando a conta tiver o item.
        assert_eq!(state.worn.id(Slot::Cape), "cape_natsuki");
    }

    #[test]
    fn zetten_only_bell_and_liebe_are_worn_together() {
        let mut look = Loadout::default();
        look.equip(get("pet_nix"));
        look.equip(get("pet_bell"));
        assert_eq!(
            (look.id(Slot::Pet), look.second_pet()),
            ("pet_bell", "pet_nix")
        );
        assert_eq!(look.worn(Slot::Pet).len(), 2);
        look.unequip(get("pet_bell"));
        assert_eq!((look.id(Slot::Pet), look.second_pet()), ("pet_nix", ""));
        look.equip(get("pet_bat"));
        assert_eq!((look.id(Slot::Pet), look.second_pet()), ("pet_bat", ""));
    }

    #[test]
    fn zetten_the_wheel_stops_at_its_size() {
        let mut look = Loadout::default();
        look.emotes = (0..WHEEL_SLOTS).map(|n| n.to_string()).collect();
        look.equip(get("emote_king"));
        assert!(look.wheel_full() && !look.uses(get("emote_king")));
    }

    #[test]
    fn zetten_another_player_is_read_from_the_service() {
        let read = |json: Value| Loadout::of_player(json.as_object().unwrap());
        let look = read(serde_json::json!({
            "cape": "cape_aoi", "pet": "pet_nix", "pet2": "pet_bell", "wings": 5, "novo": "x"
        }));
        assert_eq!(
            (look.id(Slot::Cape), look.id(Slot::Wings)),
            ("cape_aoi", "")
        );
        assert_eq!((look.id(Slot::Pet), look.second_pet()), (BELL, LIEBE));
        assert_eq!(look.id(Slot::Badge), "badge");
        assert!(look.wheel().is_empty());
        assert_eq!(read(serde_json::json!({ "badge": "" })).id(Slot::Badge), "");
    }

    #[test]
    fn zetten_the_old_headband_place_still_works() {
        let look = Loadout::read(r#"{"head": "headband_jesus"}"#).unwrap();
        assert_eq!(look.id(Slot::Headband), "headband_jesus");
        assert_eq!(look.id(Slot::Head), "");
    }

    #[test]
    fn zetten_the_pictures_do_not_overlap() {
        let mut parts = vec![sheet::DISC, sheet::RING, sheet::BEAM, sheet::GLOW];
        for item in &ITEMS {
            parts.extend(sheet::picture(item, false));
            parts.extend(sheet::picture(item, true));
        }
        assert_eq!(parts.len(), 4 + ITEMS.len() * 2);
        for (n, a) in parts.iter().enumerate() {
            assert!(a[0] + a[2] <= sheet::WIDTH && a[1] + a[3] <= sheet::HEIGHT);
            for b in &parts[n + 1..] {
                let apart = a[0] + a[2] <= b[0]
                    || b[0] + b[2] <= a[0]
                    || a[1] + a[3] <= b[1]
                    || b[1] + b[3] <= a[1];
                assert!(apart, "{a:?} {b:?}");
            }
        }
    }
}
