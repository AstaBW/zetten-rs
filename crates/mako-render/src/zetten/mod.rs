//! O que os cosméticos do ZETTEN desenham no corpo: asas, itens de cabeça, bandanas, pets e auras no pé.
//!
//! São as mesmas contas do ZETTEN em Java (`WingsLayer`, `HeadbandLayer`, `PetLayer` e `FootAuraLayer`). Aqui sai uma
//! lista de faces no espaço do jogador; quem desenha é `EntityMesh`. As imagens ficam fora do código, na pasta
//! `cosmeticos` das configurações.

mod aura_fx;
mod bat;
mod bell_brain;
pub mod emote;
mod head;
mod nix_brain;
mod pet_brain;
mod pet_model;
mod pets;
mod wind_wing;
mod wings;

use std::sync::Arc;

use glam::{DVec3, Mat4, Vec2, Vec3};

pub use pet_model::PetModel;

use aura_fx::AuraFx;
use emote::{Emote, Moment, Show, Sight};
use wings::{Mover, WingKind, WingMotion, Wings};

use crate::entities::{SHEET_HEIGHT, SHEET_WIDTH};

/// O degrau que o jogo desce ao desenhar outro jogador agachado, em blocos do modelo.
const SNEAK: f32 = 0.125 / 0.9375;
/// A que distância a aura dos outros fica mais simples, e a partir de onde some.
const AURA_SIMPLE: f32 = 14.0;
const AURA_GONE: f32 = 48.0;

pub(super) const PIXEL: f32 = 1.0 / 16.0;
/// Blocos do mundo para pixels do modelo: o jogador é desenhado a 93,75%.
const WORLD: f64 = 16.0 / 0.9375;

/// Onde cada imagem fica na folha dos jogadores: x, y, largura e altura.
pub mod art {
    use crate::entities::{COSMETIC_TOP, ENTITY_ICONS_TOP, GUI_TOP};

    /// As imagens dos menus só usam a metade esquerda da folha: daqui para a direita está livre.
    const SIDE: u32 = mako_assets::GUI_ATLAS_SIZE;
    const LOW: u32 = GUI_TOP + 256;

    pub const WINGS: [u32; 4] = [1024, 512, 256, 256];
    pub const WINGS_ANGEL: [u32; 4] = [SIDE, GUI_TOP, 256, 256];
    pub const WINGS_DEMON: [u32; 4] = [SIDE + 256, GUI_TOP, 256, 256];
    pub const WINGS_CHERUB: [u32; 4] = [SIDE + 512, GUI_TOP, 256, 256];
    pub const WINGS_WIND: [u32; 4] = [SIDE + 768, GUI_TOP, 256, 256];
    pub const BELL_WINGS: [u32; 4] = [1280, 512, 512, 256];
    pub const NIX: [u32; 4] = [1792, 512, 128, 256];
    pub const BAT: [u32; 4] = [1920, 512, 128, 128];
    pub const BAT_WINGS: [u32; 4] = [1920, 640, 128, 128];
    pub const HEADBAND: [u32; 4] = [0, COSMETIC_TOP, 1296, 80];
    /// Estas duas ficam deitadas: a largura da imagem vai para baixo.
    pub const HEADBAND_ZETTEN: [u32; 4] = [SIDE, ENTITY_ICONS_TOP, 80, 1296];
    pub const HEADBAND_AKUMA: [u32; 4] = [SIDE + 96, ENTITY_ICONS_TOP, 64, 1040];
    pub const HORNS: [u32; 4] = [SIDE, LOW, 48, 16];
    pub const HALO: [u32; 4] = [SIDE + 64, LOW, 64, 20];
    pub const EARS: [u32; 4] = [1300, COSMETIC_TOP, 64, 32];
    pub const BELL: [u32; 4] = [1408, COSMETIC_TOP, 128, 128];
    pub const NIX_WINGS: [u32; 4] = [1536, COSMETIC_TOP, 256, 128];
    pub const BADGE: [u32; 4] = [1300, COSMETIC_TOP + 40, 32, 32];
    pub const BADGE_TIKTOK: [u32; 4] = [SIDE + 192, LOW, 32, 32];
    pub const BADGE_YOUTUBE: [u32; 4] = [SIDE + 240, LOW, 32, 32];
    pub const BADGE_OWNER: [u32; 4] = [SIDE + 288, LOW, 32, 32];
    pub const MASK: [u32; 4] = [1792, COSMETIC_TOP, 128, 101];
    pub const CROWN: [u32; 4] = [1920, COSMETIC_TOP, 128, 128];
    pub(super) const ALL: [[u32; 4]; 23] = [
        WINGS,
        WINGS_ANGEL,
        WINGS_DEMON,
        WINGS_CHERUB,
        WINGS_WIND,
        BELL_WINGS,
        NIX,
        BAT,
        BAT_WINGS,
        HEADBAND,
        HEADBAND_ZETTEN,
        HEADBAND_AKUMA,
        HORNS,
        HALO,
        EARS,
        BELL,
        NIX_WINGS,
        BADGE,
        BADGE_TIKTOK,
        BADGE_YOUTUBE,
        BADGE_OWNER,
        MASK,
        CROWN,
    ];

    /// A imagem deste lugar é guardada deitada?
    pub fn lies(place: [u32; 4]) -> bool {
        place == HEADBAND_ZETTEN || place == HEADBAND_AKUMA
    }

    pub fn wings(id: &str) -> [u32; 4] {
        match id {
            "wings_angel" => WINGS_ANGEL,
            "wings_demon" => WINGS_DEMON,
            "wings_cherub" => WINGS_CHERUB,
            "wings_wind" => WINGS_WIND,
            _ => WINGS,
        }
    }
}

/// Cabe numa das áreas dos cosméticos?
pub(crate) fn fits(at: [u32; 4]) -> bool {
    let [x, y, w, h] = at;
    w > 0
        && h > 0
        && art::ALL
            .iter()
            .any(|&[ax, ay, aw, ah]| x == ax && y == ay && w <= aw && h <= ah)
}

/// De 0 a 1 na imagem para de 0 a 1 na folha.
pub(crate) fn on_sheet([x, y, w, h]: [u32; 4], [u, v]: [f32; 2]) -> [f32; 2] {
    [
        (x as f32 + u * w as f32) / SHEET_WIDTH as f32,
        (y as f32 + v * h as f32) / SHEET_HEIGHT as f32,
    ]
}

/// A que parte do jogador a face está presa.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PieceKind {
    Head,
    /// As costas: inclinam quando ele agacha.
    Back,
    /// O corpo inteiro, sem inclinar.
    Whole,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Light {
    /// Luz do lugar e sombra pelo lado da face.
    Shaded,
    /// Só a luz do lugar.
    Flat,
    /// Acesa até no escuro.
    Bright,
}

/// Uma face, em blocos no espaço da parte (y para baixo).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Piece {
    pub kind: PieceKind,
    pub corners: [Vec3; 4],
    pub normal: Vec3,
    pub uv: [[f32; 2]; 4],
    /// A cor de cada ponto, para as faces sem imagem.
    pub colors: [[f32; 4]; 4],
    pub light: Light,
    /// Transparente: não tapa o que está atrás.
    pub soft: bool,
    pub textured: bool,
}

impl Piece {
    fn new(kind: PieceKind) -> Self {
        Self {
            kind,
            corners: [Vec3::ZERO; 4],
            normal: Vec3::ZERO,
            uv: [[0.0; 2]; 4],
            colors: [[1.0; 4]; 4],
            light: Light::Shaded,
            soft: false,
            textured: true,
        }
    }
}

/// O mini do dono, sentado no ombro.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Mini {
    pub(crate) age: f32,
    pub(crate) look: Vec2,
    pub(crate) kick: f32,
    pub(crate) offset: Vec3,
}

/// O tamanho do mini em relação ao jogador.
pub(crate) const MINI_SCALE: f32 = 0.3;

/// Tudo que está no corpo neste quadro.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Outfit {
    pub pieces: Vec<Piece>,
    pub mini: Option<Mini>,
    pub emote: Option<Show>,
}

/// O que o jogador está usando, pelos ids do catálogo.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Worn<'a> {
    pub wings: &'a str,
    pub head: &'a str,
    pub headband: &'a str,
    pub pet: &'a str,
    pub second_pet: &'a str,
    pub aura: &'a str,
}

/// O que o dono está fazendo neste quadro.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Mover3 {
    /// Os pés, em blocos no mundo.
    pub position: DVec3,
    /// Quanto andou neste tick, em blocos.
    pub velocity: DVec3,
    pub body_yaw: f32,
    /// Para onde a cabeça olha, em relação ao corpo.
    pub head_yaw: f32,
    pub head_pitch: f32,
    pub limb_amount: f32,
    /// O golpe, de 0 a 1.
    pub swing: f32,
    pub flying: bool,
    pub on_ground: bool,
    pub riding: bool,
    pub sneaking: bool,
    pub helmet: bool,
    pub chestplate: bool,
    pub hurt: bool,
    pub low: bool,
    /// Uma tela está aberta: o pet se mostra mais.
    pub eager: bool,
    pub slim: bool,
    /// Dormindo ou morrendo: a aura some.
    pub still: bool,
    /// O emote que ele está fazendo.
    pub emote: Option<Moment>,
    /// De onde ele é visto.
    pub sight: Sight,
    /// Outro jogador, a esta distância em blocos; `None` no próprio.
    pub other: Option<f32>,
    /// Quantos pixels os olhos da skin ficam abaixo dos do Steve.
    pub eyes_down: i32,
}

impl Mover3 {
    /// O movimento no espaço do corpo, em pixels por tick: para o lado e para a frente.
    fn flow(&self) -> (f64, f64) {
        let (sin, cos) = f64::from(self.body_yaw).to_radians().sin_cos();
        let (dx, dz) = (self.velocity.x * 16.0, self.velocity.z * 16.0);
        (cos * dx + sin * dz, -sin * dx + cos * dz)
    }
}

/// O menor giro de um ângulo a outro, em graus.
fn wrapped(degrees: f32) -> f32 {
    (degrees + 180.0).rem_euclid(360.0) - 180.0
}

/// Os modelos de caixas, lidos uma vez.
#[derive(Debug, Clone, Default)]
pub struct Models {
    pub halo: Option<PetModel>,
    pub ears: Option<PetModel>,
    pub bat: Option<PetModel>,
    pub bell: Option<PetModel>,
    pub nix: Option<PetModel>,
    pub crown: Option<PetModel>,
    pub mask: Option<PetModel>,
}

/// O guarda-roupa em movimento de um jogador: guarda a batida das asas, a vida dos pets e a aura.
#[derive(Debug, Clone)]
pub struct Dress {
    models: Models,
    /// Relógio em ticks.
    age: f64,
    yaw: f32,
    turn: f32,
    wings: WingMotion,
    ears: head::Ears,
    bat: bat::Bat,
    pets: pets::Pets,
    aura: Option<AuraFx>,
    aura_seed: i32,
    theatre: emote::Theatre,
}

impl Dress {
    pub fn new(models: Models) -> Self {
        Self {
            models,
            age: 0.0,
            yaw: 0.0,
            turn: 0.0,
            wings: WingMotion::default(),
            ears: head::Ears::default(),
            bat: bat::Bat::default(),
            pets: pets::Pets::default(),
            aura: None,
            aura_seed: 7,
            theatre: emote::Theatre::default(),
        }
    }

    /// Cada jogador sorteia a aura de um jeito, para duas não andarem iguais.
    pub fn seeded(mut self, seed: i32) -> Self {
        self.aura_seed = seed;
        self
    }

    /// Acertou alguém: a aura reage.
    pub fn hit(&mut self) {
        if let Some(aura) = &mut self.aura {
            aura.hit();
        }
    }

    pub fn kill(&mut self) {
        if let Some(aura) = &mut self.aura {
            aura.kill();
        }
    }

    /// Anda `seconds` no tempo e devolve o que aparece no corpo.
    pub fn step(&mut self, seconds: f64, worn: Worn<'_>, mover: &Mover3) -> Arc<Outfit> {
        let ticks = (seconds * 20.0).clamp(0.0, 20.0);
        self.age += ticks;
        if ticks > 0.0 {
            self.turn = wrapped(mover.body_yaw - self.yaw) / ticks as f32;
            self.yaw = mover.body_yaw;
        }
        let mut out = Outfit::default();
        self.draw_wings(&mut out.pieces, ticks, worn.wings, mover);
        let crowned = mover.emote.is_some_and(Moment::crowned);
        if !mover.helmet && !crowned {
            head::headband(&mut out.pieces, worn.headband);
            self.ears.step(ticks, self.age, mover);
            match worn.head {
                "horns_black" => head::horns(&mut out.pieces),
                "halo_gold" => head::halo(&mut out.pieces, self.models.halo.as_mut(), self.age),
                "ears_bunny" => {
                    self.ears
                        .draw(&mut out.pieces, self.models.ears.as_mut(), self.age);
                }
                _ => {}
            }
        }
        self.draw_pets(&mut out, ticks, worn, mover);
        self.draw_aura(&mut out.pieces, seconds, worn.aura, mover);
        if let Some(moment) = mover.emote {
            let fairy = worn.pet == "pet_bell" || worn.second_pet == "pet_bell";
            out.emote = Some(self.theatre.show(moment, mover, fairy));
            let (crown, mask) = (self.models.crown.as_mut(), self.models.mask.as_mut());
            emote::crown(&mut out.pieces, crown, moment, mover.helmet);
            emote::mask(&mut out.pieces, mask, moment, mover.helmet);
        }
        Arc::new(out)
    }

    fn draw_wings(&mut self, out: &mut Vec<Piece>, ticks: f64, wings: &str, mover: &Mover3) {
        if wings.is_empty() {
            return;
        }
        let kind = if wings == "wings_cherub" {
            WingKind::Cherub
        } else {
            WingKind::Membrane
        };
        self.wings.step(
            ticks as f32,
            kind,
            Mover {
                flying: mover.flying,
                on_ground: mover.on_ground || mover.riding,
                limb_amount: mover.limb_amount,
                body_yaw: mover.body_yaw,
                // Na Coroa dos Ventos ele flutua: as asas abrem.
                floating: mover
                    .emote
                    .is_some_and(|m| m.emote == Emote::Vento && m.seconds > 4.1 && m.seconds < 8.6),
            },
        );
        let beat = self.wings.beat();
        if wings == "wings_wind" {
            self.draw_wind(out, beat, mover.chestplate);
            return;
        }
        for (corners, normal, uv) in (Wings { kind, beat }).faces(mover.chestplate) {
            out.push(Piece {
                corners,
                normal,
                uv: uv.map(|uv| on_sheet(art::wings(wings), uv.to_array())),
                ..Piece::new(PieceKind::Back)
            });
        }
    }

    fn draw_wind(&self, out: &mut Vec<Piece>, beat: wings::Beat, chestplate: bool) {
        let faces = wind_wing::build(wind_wing::Gust {
            phase: f64::from(beat.phase),
            air: f64::from(beat.air),
            walk: f64::from(beat.walk),
            drag: f64::from(beat.drag),
            clock: self.age / 20.0,
        });
        let back = if chestplate {
            wings::ATTACH_Z_CHESTPLATE
        } else {
            wings::ATTACH_Z
        };
        let place = Mat4::from_translation(Vec3::new(0.0, wings::ATTACH_Y + beat.bob(), back))
            * Mat4::from_rotation_x(-wings::LEAN * wings::DEGREES);
        for side in [1.0, -1.0] {
            for face in &faces {
                let corners = face.corners.map(|corner| {
                    let p = corner.as_vec3() * wings::UNIT;
                    place.transform_point3(Vec3::new(side * (wings::SPINE_GAP + p.x), -p.y, p.z))
                });
                out.push(Piece {
                    corners,
                    uv: face
                        .uv
                        .map(|[u, v]| on_sheet(art::WINGS_WIND, [u as f32, v as f32])),
                    colors: [[1.0, 1.0, 1.0, face.alpha as f32]; 4],
                    light: Light::Bright,
                    soft: face.soft,
                    ..Piece::new(PieceKind::Back)
                });
            }
        }
    }

    fn draw_pets(&mut self, out: &mut Outfit, ticks: f64, worn: Worn<'_>, mover: &Mover3) {
        let shoulder = (
            if mover.slim { 6.8 } else { 7.0 },
            if mover.chestplate { -1.0 } else { 0.0 },
        );
        let has = |pet: &str| worn.pet == pet || worn.second_pet == pet;
        match worn.pet {
            "pet_mini" => {
                let age = self.age as f32;
                out.mini = Some(Mini {
                    age,
                    look: Vec2::new(
                        mover.head_yaw * 0.8 + (age * 0.035).sin() * 14.0,
                        mover.head_pitch * 0.8 + (age * 0.05 + 1.3).sin() * 4.0,
                    ),
                    kick: (age * 0.11).sin() * 0.16,
                    offset: Vec3::new(shoulder.0, shoulder.1 - 14.0 * MINI_SCALE, 0.6) * PIXEL,
                });
            }
            "pet_bat" => {
                let model = self.models.bat.as_mut();
                self.bat.step(ticks as f32, self.turn, mover);
                self.bat
                    .draw(&mut out.pieces, model, shoulder, self.age as f32, mover);
            }
            "pet_bell" | "pet_nix" => {
                let (bell, nix) = (has("pet_bell"), has("pet_nix"));
                let guide = mover
                    .emote
                    .filter(|_| bell)
                    .and_then(|moment| self.theatre.guide(moment));
                self.pets.feel(mover.emote, guide);
                self.pets
                    .step((bell, nix), ticks, self.age, self.turn, shoulder, mover);
                self.pets.draw(&mut out.pieces, &mut self.models, self.age);
            }
            _ => {}
        }
    }

    fn draw_aura(&mut self, out: &mut Vec<Piece>, seconds: f64, aura: &str, mover: &Mover3) {
        let kind = match aura {
            "aura_wind" => aura_fx::WIND,
            "aura_feather" => aura_fx::FEATHER,
            "aura_heart" => aura_fx::HEART,
            "aura_sakura" => aura_fx::SAKURA,
            "aura_shadow" => aura_fx::SHADOW,
            _ => {
                self.aura = None;
                return;
            }
        };
        let distance = mover.other.unwrap_or(0.0);
        if distance > AURA_GONE {
            return;
        }
        if self.aura.as_ref().is_none_or(|aura| aura.kind != kind) {
            self.aura = Some(AuraFx::new(kind, self.aura_seed));
        }
        let Some(fx) = &mut self.aura else { return };
        let at = mover.position * WORLD;
        fx.step(
            seconds,
            -at.x,
            -at.y,
            at.z,
            f64::from(mover.body_yaw - 180.0).to_radians(),
            mover.on_ground && !mover.riding,
            !mover.still && !mover.emote.is_some_and(|m| m.emote.effects()),
        );
        fx.build(distance > AURA_SIMPLE);
        // Outro jogador agachado é desenhado um degrau mais baixo: a aura sobe isso e fica no chão.
        let rise = if mover.sneaking && mover.other.is_some() {
            Vec3::NEG_Y * SNEAK
        } else {
            Vec3::ZERO
        };
        for (pass, mesh) in fx.mesh.iter().enumerate() {
            for quad in mesh.chunks_exact(4 * aura_fx::VERTEX as usize) {
                let point = |i: usize| &quad[i * aura_fx::VERTEX as usize..];
                let corner = |i: usize| {
                    let p = point(i);
                    Vec3::new(p[0] as f32, p[1] as f32, p[2] as f32) * PIXEL + rise
                };
                let color = |i: usize| {
                    let p = point(i);
                    [p[3] as f32, p[4] as f32, p[5] as f32, p[6] as f32]
                };
                out.push(Piece {
                    corners: std::array::from_fn(corner),
                    colors: std::array::from_fn(color),
                    light: Light::Bright,
                    soft: pass == aura_fx::SOFT as usize,
                    textured: false,
                    ..Piece::new(PieceKind::Whole)
                });
            }
        }
    }
}

/// Um sorteio simples para as manias dos pets.
#[derive(Debug, Clone, Copy)]
struct Dice(u32);

impl Default for Dice {
    fn default() -> Self {
        Self(0x9E37_79B9)
    }
}

impl Dice {
    fn roll(&mut self) -> f32 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 17;
        self.0 ^= self.0 << 5;
        (self.0 >> 8) as f32 / 16_777_216.0
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;

    fn standing() -> Mover3 {
        Mover3 {
            on_ground: true,
            ..Mover3::default()
        }
    }

    #[test]
    fn zetten_the_art_areas_stay_free_of_the_rest_of_the_sheet() {
        for (i, a) in art::ALL.iter().enumerate() {
            assert!(a[0] + a[2] <= SHEET_WIDTH && a[1] + a[3] <= SHEET_HEIGHT);
            for b in &art::ALL[i + 1..] {
                let apart = a[0] + a[2] <= b[0]
                    || b[0] + b[2] <= a[0]
                    || a[1] + a[3] <= b[1]
                    || b[1] + b[3] <= a[1];
                assert!(apart, "{a:?} e {b:?}");
            }
        }
    }

    #[test]
    fn zetten_each_wing_and_headband_uses_its_own_picture() {
        let touched = |worn: Worn<'_>| {
            let outfit = Dress::new(Models::default()).step(0.05, worn, &standing());
            let inside = |[u, v]: [f32; 2], [x, y, w, h]: [u32; 4]| {
                let (px, py) = (u * SHEET_WIDTH as f32, v * SHEET_HEIGHT as f32);
                (x as f32 - 0.01..=(x + w) as f32 + 0.01).contains(&px)
                    && (y as f32 - 0.01..=(y + h) as f32 + 0.01).contains(&py)
            };
            let all = art::ALL.iter().filter(|place| {
                !outfit.pieces.is_empty()
                    && outfit
                        .pieces
                        .iter()
                        .all(|piece| piece.uv.iter().all(|uv| inside(*uv, **place)))
            });
            all.copied().collect::<Vec<_>>()
        };
        for id in ["black", "angel", "demon", "cherub", "wind"] {
            let id = format!("wings_{id}");
            let wings = Worn {
                wings: &id,
                ..Worn::default()
            };
            assert_eq!(touched(wings), [art::wings(&id)], "{id}");
        }
        for (id, place) in [
            ("headband_jesus", art::HEADBAND),
            ("headband_zetten", art::HEADBAND_ZETTEN),
            ("headband_akuma", art::HEADBAND_AKUMA),
        ] {
            let band = Worn {
                headband: id,
                ..Worn::default()
            };
            assert_eq!(touched(band), [place], "{id}");
        }
    }

    #[test]
    fn zetten_a_far_aura_is_gone_and_a_sneaking_one_stays_on_the_ground() {
        let worn = Worn {
            aura: "aura_heart",
            ..Worn::default()
        };
        let lowest = |mover: Mover3| {
            let mut dress = Dress::new(Models::default());
            for _ in 0..60 {
                dress.step(1.0 / 60.0, worn, &mover);
            }
            let outfit = dress.step(1.0 / 60.0, worn, &mover);
            let ys = outfit.pieces.iter().flat_map(|p| p.corners).map(|c| c.y);
            ys.reduce(f32::max)
        };
        let other = Mover3 {
            other: Some(5.0),
            ..standing()
        };
        let up = lowest(other).unwrap();
        let sneaking = Mover3 {
            sneaking: true,
            ..other
        };
        assert!((up - SNEAK - lowest(sneaking).unwrap()).abs() < 0.02);
        let far = Mover3 {
            other: Some(60.0),
            ..standing()
        };
        assert_eq!(lowest(far), None);
    }

    #[test]
    fn zetten_everything_worn_moves_and_stays_finite() {
        for (worn, least) in [
            (
                Worn {
                    wings: "wings_angel",
                    ..Worn::default()
                },
                80,
            ),
            (
                Worn {
                    wings: "wings_wind",
                    ..Worn::default()
                },
                200,
            ),
            (
                Worn {
                    aura: "aura_wind",
                    ..Worn::default()
                },
                100,
            ),
            (
                Worn {
                    aura: "aura_heart",
                    ..Worn::default()
                },
                100,
            ),
            (
                Worn {
                    headband: "headband_jesus",
                    head: "horns_black",
                    ..Worn::default()
                },
                100,
            ),
        ] {
            let mut dress = Dress::new(Models::default());
            let mut last = Arc::new(Outfit::default());
            let mut changed = false;
            for step in 0..200 {
                let mut mover = standing();
                mover.position.x = f64::from(step) * 0.1;
                mover.velocity.x = 0.2;
                let outfit = dress.step(1.0 / 60.0, worn, &mover);
                for piece in &outfit.pieces {
                    let far = piece.corners.iter().map(|c| c.length()).fold(0.0, f32::max);
                    assert!(
                        piece.corners.iter().all(|c| c.is_finite()) && far < 20.0,
                        "{worn:?} {step}: {far} {piece:?}"
                    );
                }
                changed |= outfit != last;
                last = outfit;
            }
            assert!(changed);
            assert!(
                last.pieces.len() >= least,
                "{worn:?}: {}",
                last.pieces.len()
            );
        }
    }

    #[test]
    fn zetten_a_helmet_hides_what_is_on_the_head() {
        let worn = Worn {
            headband: "headband_jesus",
            head: "horns_black",
            ..Worn::default()
        };
        let mover = Mover3 {
            helmet: true,
            ..standing()
        };
        let outfit = Dress::new(Models::default()).step(0.05, worn, &mover);
        assert!(outfit.pieces.is_empty());
    }

    /// Depois de muito tempo de jogo, um golpe não pode fazer a aura girar feito louca.
    #[test]
    fn zetten_an_old_aura_spins_as_calmly_as_a_new_one() {
        // O quanto um ponto do Vento e da Pena anda no pior quadro depois de um golpe.
        let worst = |kind: i32, minutes: i32| {
            let mut fx = AuraFx::new(kind, 7);
            for _ in 0..minutes * 600 {
                fx.step(0.1, 0.0, 0.0, 0.0, 0.0, true, true);
            }
            fx.hit();
            let (mut worst, mut last) = (0.0_f64, Vec::<f64>::new());
            for _ in 0..240 {
                fx.step(1.0 / 240.0, 0.0, 0.0, 0.0, 0.0, true, true);
                fx.build(false);
                let now = fx.mesh[aura_fx::SOFT as usize].clone();
                let size = aura_fx::VERTEX as usize;
                if now.len() == last.len() {
                    for (a, b) in now.chunks(size).zip(last.chunks(size)) {
                        let away = (a[0] - b[0]).hypot(a[2] - b[2]);
                        worst = worst.max(away * a[6].min(b[6]));
                    }
                }
                last = now;
            }
            worst
        };
        for kind in [
            aura_fx::WIND,
            aura_fx::FEATHER,
            aura_fx::SAKURA,
            aura_fx::SHADOW,
        ] {
            let (young, old) = (worst(kind, 1), worst(kind, 40));
            assert!(old < young * 1.5 + 0.05, "{kind}: {young} {old}");
        }
    }

    /// Os dois pets vivem dez minutos sem sair de perto do dono nem quebrar uma conta.
    #[test]
    fn zetten_the_pets_live_on_near_the_player() {
        let mut pets = pets::Pets::default();
        for step in 0..12_000 {
            let mut mover = standing();
            mover.eager = step > 6_000;
            mover.hurt = step % 900 < 10;
            let age = f64::from(step);
            pets.step((true, true), 1.0, age, 0.0, (7.0, 0.0), &mover);
            for at in pets.places() {
                assert!(at.is_finite() && at.length() < 90.0, "{step}: {at}");
            }
        }
        assert!(pets.met());
    }
}
