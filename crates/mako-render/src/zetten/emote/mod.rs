//! Os emotes do ZETTEN: a pose do corpo e o que aparece em volta dele a cada instante.
//!
//! As poses e os efeitos são gerados do Java (`tools/zetten/emotes2rs.mjs`); aqui fica o que junta tudo: o tempo do
//! emote, os sons, a coroa, a máscara e a lista de faces que o `EntityMesh` desenha.

mod aura;
mod despertar;
mod despertar_fx;
mod emotes;
pub(crate) mod joint;
mod passinho;
mod treino;
mod treino_fx;
mod vento;
mod vento_fx;

use glam::{Mat4, Vec2, Vec3};

use super::{Mover3, PIXEL, PetModel, Piece, PieceKind, art};
use mako_world::SkinModel;

use crate::player_model::{CapeShape, PartKind, PlayerPose, Skeleton};

const SIZE: usize = emotes::SIZE as usize;

/// Uma lista de vértices coloridos: x, y, z, vermelho, verde, azul e transparência.
#[derive(Debug, Clone, Default)]
struct Mesh(Vec<[f32; 7]>);

impl Mesh {
    fn clear(&mut self) {
        self.0.clear();
    }

    #[allow(clippy::too_many_arguments)]
    fn vertex(&mut self, x: f64, y: f64, z: f64, r: f64, g: f64, b: f64, a: f64) {
        let color = [r.min(1.0), g.min(1.0), b.min(1.0), a.clamp(0.0, 1.0)];
        self.0
            .push([x, y, z, color[0], color[1], color[2], color[3]].map(|v| v as f32));
    }
}

fn set(v: &mut [f64], x: f64, y: f64, z: f64) {
    v[..3].copy_from_slice(&[x, y, z]);
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Emote {
    Groove,
    Pose,
    Hmph,
    King,
    Aura,
    Passinho,
    Despertar,
    Vento,
    Treino,
}

/// O que acontece num instante do emote.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Cue {
    /// Um som do jogo e o tom dele.
    Sound(&'static str, f32),
    /// O estouro de brilhos quando a coroa aparece.
    Sparks,
}

/// Sons do jogo que acompanham o Despertar Sombrio.
const DARK_SOUNDS: [(f32, &str, f32); 24] = [
    (0.35, "mob.endermen.portal", 0.5),
    (0.85, "random.anvil_land", 0.6),
    (1.2, "note.bd", 0.5),
    (1.38, "note.bd", 0.6),
    (1.95, "note.bd", 0.5),
    (2.12, "note.bd", 0.6),
    (2.6, "note.bd", 0.5),
    (2.75, "note.bd", 0.6),
    (3.1, "note.bd", 0.5),
    (3.24, "note.bd", 0.6),
    (3.5, "note.bd", 0.5),
    (3.62, "note.bd", 0.6),
    (3.85, "note.bd", 0.5),
    (3.96, "note.bd", 0.6),
    (4.5, "fire.ignite", 0.5),
    (4.85, "random.explode", 0.55),
    (4.87, "mob.wither.shoot", 0.6),
    (5.5, "mob.blaze.breathe", 0.6),
    (6.4, "mob.blaze.breathe", 0.7),
    (7.6, "mob.enderdragon.wings", 0.7),
    (7.72, "mob.wither.shoot", 0.8),
    (7.86, "random.explode", 0.6),
    (9.1, "mob.blaze.breathe", 0.5),
    (10.45, "random.fizz", 0.5),
];

/// E os da Coroa dos Ventos.
const WIND_SOUNDS: [(f32, &str, f32); 29] = [
    (0.25, "random.pop", 0.7),
    (0.8, "random.orb", 0.8),
    (1.0, "step.snow", 1.5),
    (1.16, "random.orb", 1.7),
    (1.2, "mob.bat.takeoff", 1.6),
    (1.5, "step.snow", 1.6),
    (1.75, "mob.bat.takeoff", 1.8),
    (2.05, "step.snow", 1.5),
    (2.75, "random.orb", 0.6),
    (2.78, "fireworks.twinkle", 1.3),
    (3.1, "mob.enderdragon.wings", 0.5),
    (3.72, "random.successful_hit", 0.7),
    (4.2, "fireworks.largeBlast", 0.7),
    (4.22, "mob.enderdragon.wings", 0.6),
    (4.45, "random.orb", 1.2),
    (4.59, "random.orb", 1.4),
    (4.73, "random.orb", 1.6),
    (4.87, "random.orb", 1.9),
    (5.1, "mob.enderdragon.wings", 0.8),
    (5.8, "mob.enderdragon.wings", 0.7),
    (6.45, "dig.grass", 0.7),
    (6.6, "mob.bat.takeoff", 0.6),
    (7.12, "fireworks.launch", 1.4),
    (7.46, "random.anvil_land", 1.7),
    (7.88, "mob.enderdragon.wings", 1.5),
    (8.0, "fireworks.blast", 0.9),
    (8.05, "mob.enderdragon.wings", 0.6),
    (9.3, "random.orb", 1.8),
    (10.4, "fireworks.twinkle", 1.1),
];

impl Emote {
    pub const ALL: [Self; 9] = [
        Self::Groove,
        Self::Pose,
        Self::Hmph,
        Self::King,
        Self::Aura,
        Self::Passinho,
        Self::Despertar,
        Self::Vento,
        Self::Treino,
    ];

    /// O nome dele no catálogo.
    pub const fn id(self) -> &'static str {
        match self {
            Self::Groove => "emote_groove",
            Self::Pose => "emote_pose",
            Self::Hmph => "emote_hmph",
            Self::King => "emote_king",
            Self::Aura => "emote_aura",
            Self::Passinho => "emote_passinho",
            Self::Despertar => "emote_despertar",
            Self::Vento => "emote_vento",
            Self::Treino => "emote_treino",
        }
    }

    pub fn of(id: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|emote| emote.id() == id)
    }

    pub fn seconds(self) -> f32 {
        let seconds = match self {
            Self::Groove => emotes::BEATS * emotes::BEAT,
            Self::Pose => emotes::POSE_SECONDS,
            Self::Hmph => emotes::HMPH_SECONDS,
            Self::King => emotes::KING_SECONDS,
            Self::Aura => emotes::AURA_SECONDS,
            Self::Passinho => passinho::SECONDS,
            Self::Despertar => despertar::SECONDS,
            Self::Vento => vento::SECONDS,
            Self::Treino => treino::SECONDS,
        };
        seconds as f32
    }

    /// Para onde a câmera vai, em relação ao jogador: na frente dele, ou de lado na escada.
    pub fn camera_yaw(self) -> f32 {
        if self == Self::Aura { -114.0 } else { 180.0 }
    }

    /// O tamanho do personagem na tela de cosméticos: os que têm coisas em volta ficam menores.
    pub fn preview_zoom(self) -> f32 {
        match self {
            Self::Aura => 0.55,
            Self::Despertar | Self::Vento => 0.6,
            Self::Treino => 0.8,
            _ => 1.0,
        }
    }

    /// O corpo vira para onde o jogador olha?
    pub fn facing(self) -> bool {
        self == Self::Aura || self.effects()
    }

    /// Tem efeito próprio em volta (e a mão ocupada)?
    pub fn effects(self) -> bool {
        matches!(self, Self::Despertar | Self::Vento | Self::Treino)
    }

    /// O que acontece depois de `from` e até `to` segundos.
    pub fn cues(self, from: f32, to: f32) -> Vec<Cue> {
        let now = |at: f32| from < at && at <= to;
        let listed = |list: &[(f32, &'static str, f32)]| {
            list.iter()
                .filter(|(at, ..)| now(*at))
                .map(|&(_, sound, pitch)| Cue::Sound(sound, pitch))
                .collect()
        };
        match self {
            Self::Despertar => listed(&DARK_SOUNDS),
            Self::Vento => listed(&WIND_SOUNDS),
            Self::King if now(emotes::CROWN_AT as f32 + 0.01) => {
                vec![Cue::Sparks, Cue::Sound("random.orb", 1.6)]
            }
            Self::Aura => {
                let mut out = Vec::new();
                for step in 0..64 {
                    let at = emotes::FIRST_STEP + f64::from(step) * emotes::STEP_TIME;
                    if at >= emotes::CLIMB_END {
                        break;
                    }
                    if now(at as f32) {
                        if step == 0 {
                            out.push(Cue::Sound("fireworks.largeBlast", 0.55));
                        }
                        let pitch = if step % 2 == 0 { 0.75 } else { 0.68 };
                        out.push(Cue::Sound("step.stone", pitch));
                    }
                }
                out
            }
            _ => Vec::new(),
        }
    }

    fn pose(self, t: f64, p: &mut [f64]) {
        p.fill(0.0);
        match self {
            Self::Groove => emotes::Emotes::groove(t, p),
            Self::Pose => emotes::Emotes::dramatic(t, p),
            Self::Hmph => emotes::Emotes::hmph(t, p),
            Self::King => emotes::Emotes::king(t, p),
            Self::Aura => emotes::Emotes::aura(t, p),
            Self::Passinho => passinho::Passinho::pose(t, p),
            Self::Despertar => despertar::Despertar::pose(t, p),
            Self::Vento => vento::Vento::pose(t, p),
            Self::Treino => treino::Treino::pose(t, p),
        }
    }
}

/// Em que ponto do emote o jogador está.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Moment {
    pub emote: Emote,
    pub seconds: f32,
}

impl Moment {
    pub fn weight(self) -> f32 {
        let left = self.seconds.min(self.emote.seconds() - self.seconds);
        emotes::Emotes::smooth(f64::from(left) / emotes::FADE) as f32
    }

    /// O vento que ele faz na capa, de 0 a 1.
    pub fn wind(self) -> f32 {
        if self.emote == Emote::Vento {
            vento::Vento::wind(f64::from(self.seconds)) as f32 * self.weight()
        } else {
            0.0
        }
    }

    /// Tamanho da coroa, quanto entortou (graus) e quanto escorregou (pixels).
    fn crown(self) -> [f32; 3] {
        if self.emote != Emote::King {
            return [0.0; 3];
        }
        let t = f64::from(self.seconds);
        let size = emotes::Emotes::back_out((t - emotes::CROWN_AT) / 0.38) as f32 * self.weight();
        let slip = emotes::Emotes::smooth((t - 11.75) / 0.6) as f32;
        [size.max(0.0), 22.0 * slip, 1.6 * slip]
    }

    /// A coroa está na cabeça: o item de cabeça sai enquanto isso.
    pub(super) fn crowned(self) -> bool {
        self.crown()[0] > 0.01
    }

    fn mask(self) -> [f32; 2] {
        if self.emote != Emote::Treino {
            return [0.0; 2];
        }
        let mut m = [0.0; 2];
        treino::Treino::mask(f64::from(self.seconds), &mut m);
        [m[0] as f32 * self.weight(), m[1] as f32]
    }
}

/// De onde o emote é visto.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Sight {
    /// Para que lado fica quem olha, no chão do modelo (frente do jogador = y negativo).
    pub toward: Vec2,
    /// A câmera do emote está ligada: os degraus que a tampariam ficam transparentes.
    pub free: bool,
}

impl Default for Sight {
    fn default() -> Self {
        Self {
            toward: Vec2::NEG_Y,
            free: false,
        }
    }
}

impl Sight {
    /// A câmera olha para `camera_yaw` e o corpo está virado para `body_yaw` (graus).
    pub fn new(camera_yaw: f32, body_yaw: f32, free: bool) -> Self {
        let (sin, cos) = camera_yaw.to_radians().sin_cos();
        let toward = glam::Mat3::from_rotation_y((body_yaw - 180.0).to_radians())
            * Vec3::new(sin, 0.0, -cos);
        Self {
            toward: Vec2::new(-toward.x, toward.z),
            free,
        }
    }

    /// 1 com a câmera bem na frente dele, 0 de lado.
    fn front(self) -> f64 {
        if !self.free {
            return 0.0;
        }
        emotes::Emotes::smooth(
            (f64::from(-self.toward.y / self.toward.length().max(1e-3)) - 0.55) / 0.3,
        )
    }
}

/// Como uma face do emote é desenhada. Os cantos vêm na ordem do jogo: cima, baixo, baixo, cima, vista de fora.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Way {
    /// Pintura na pele: só vista de fora.
    Skin,
    /// Sólida, dos dois lados.
    Solid,
    /// Borda acesa: só a parte de dentro, que sobra em volta da forma.
    Rim,
    /// O brilho em volta: como a borda, mas não tampa nada.
    Halo,
    /// Luz: dos dois lados e não tampa nada.
    Soft,
    /// Some para baixo: vista de fora e não tampa nada.
    Fading,
    /// Somada ao que está atrás.
    Add,
}

/// Uma face do emote, em blocos.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Paint {
    pub way: Way,
    /// Presa no chão em vez de girar com o corpo.
    pub still: bool,
    pub corners: [Vec3; 4],
    pub colors: [[f32; 4]; 4],
    /// Em pixels da skin do jogador; sem isso é só cor.
    pub uv: Option<[[f32; 2]; 4]>,
}

/// O "stand" da Pose Dramática.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct Stand {
    pub seconds: f32,
    pub alpha: f32,
}

impl Stand {
    /// Ao lado do ombro esquerdo, acima e um pouco atrás; maior que o jogador.
    pub(crate) fn place(self) -> Mat4 {
        let bob = (self.seconds * 1.8).sin() * 1.2;
        let rise = (1.0 - self.alpha) * 5.0;
        let slide = (1.0 - self.alpha) * -6.0;
        Mat4::from_translation(Vec3::new(12.0 + slide, -9.0 + bob + rise, 5.0) * PIXEL)
            * Mat4::from_scale(Vec3::splat(1.15))
    }

    pub(crate) fn skeleton(self, model: SkinModel) -> Skeleton {
        let t = self.seconds;
        let mut s = PlayerPose::default().skeleton(model);
        s.joint_mut(PartKind::Head).angles = Vec3::new(-0.12, -0.25, 0.0);
        let (right, left) = if t > 5.2 {
            // Rajada de socos: braços alternando bem rápido para a frente.
            let r = (t * 34.0).sin();
            s.joint_mut(PartKind::Body).angles.y = 0.12 * r;
            ([-1.57 + 0.35 * r, -0.15], [-1.57 - 0.35 * r, 0.15])
        } else {
            ([-1.6, -0.4], [-1.15, 0.45])
        };
        s.joint_mut(PartKind::RightArm).angles = Vec3::new(right[0], right[1], 0.0);
        s.joint_mut(PartKind::LeftArm).angles = Vec3::new(left[0], left[1], 0.0);
        let drift = (t * 2.2).sin() * 0.05;
        s.joint_mut(PartKind::RightLeg).angles.x = 0.12 + drift;
        s.joint_mut(PartKind::LeftLeg).angles.x = 0.05 - drift;
        s
    }
}

/// Tudo o que o emote muda no jogador neste quadro.
#[derive(Debug, Clone, PartialEq)]
pub struct Show {
    pub moment: Moment,
    weight: f32,
    pose: [f32; SIZE],
    pub paints: Vec<Paint>,
    /// A força do contorno verde do Monstro da Aura.
    pub(crate) outline: f32,
    pub(crate) stand: Option<Stand>,
}

const HIP: f32 = 12.0;

fn mix(a: f32, b: f32, w: f32) -> f32 {
    a + (b - a) * w
}

impl Show {
    fn at(&self, index: i32) -> f32 {
        self.pose[index as usize]
    }

    /// O giro, a altura e o deitar do corpo inteiro, no espaço do modelo.
    pub(crate) fn body(&self) -> Mat4 {
        let w = self.weight;
        let of = |index| self.at(index) * w;
        // O modelo está de ponta-cabeça: x e giro ao contrário.
        let game =
            Mat4::from_translation(Vec3::new(-of(emotes::SHIFT), of(emotes::LIFT), 0.0) * PIXEL)
                * Mat4::from_rotation_y(-of(emotes::TURN))
                * Mat4::from_translation(Vec3::Y * 0.7105)
                * Mat4::from_rotation_x(-of(emotes::FLIP))
                * Mat4::from_translation(Vec3::Y * -0.7105)
                * Mat4::from_rotation_z(of(emotes::LEAN).to_radians());
        let model = Mat4::from_scale(Vec3::new(-0.9375, -0.9375, 0.9375))
            * Mat4::from_translation(Vec3::new(0.0, -1.5078, 0.0));
        model.inverse() * game * model
    }

    /// Mistura a pose do emote com a que o corpo já tinha.
    pub(crate) fn apply(&self, s: &mut Skeleton) {
        use emotes as e;
        let w = self.weight;
        let p = |index: i32| self.at(index);
        let part = |kind: PartKind| kind as usize;
        let blend = |angles: &mut Vec3, x: f32, y: f32, z: f32| {
            *angles = Vec3::new(
                mix(angles.x, x, w),
                mix(angles.y, y, w),
                mix(angles.z, z, w),
            );
        };
        let body_y = mix(s.joints[part(PartKind::Body)].angles.y, p(e::BODY_Y), w);
        let head = &mut s.joints[part(PartKind::Head)];
        blend(
            &mut head.angles,
            p(e::HEAD_X),
            p(e::HEAD_Y) + p(e::BODY_Y),
            p(e::HEAD_Z),
        );
        let bob = p(e::BOB) * w;
        head.pivot = Vec3::new(0.0, head.pivot.y + bob, 0.0);
        let body = &mut s.joints[part(PartKind::Body)];
        blend(&mut body.angles, p(e::BODY_X), p(e::BODY_Y), p(e::BODY_Z));
        body.pivot = Vec3::new(0.0, bob, 0.0);
        // Os braços acompanham o giro do corpo, como no golpe do jogo.
        let (sin, cos) = body_y.sin_cos();
        for (kind, side, at) in [
            (PartKind::RightArm, -1.0, e::R_ARM_X),
            (PartKind::LeftArm, 1.0, e::L_ARM_X),
        ] {
            let arm = &mut s.joints[part(kind)];
            arm.pivot = Vec3::new(side * cos * 5.0, 2.0 + bob, -side * sin * 5.0);
            blend(&mut arm.angles, p(at), p(at + 1) + body_y, p(at + 2));
        }
        for (kind, x, z, up) in [
            (PartKind::RightLeg, e::R_LEG_X, e::R_LEG_Z, e::R_LEG_Y),
            (PartKind::LeftLeg, e::L_LEG_X, e::L_LEG_Z, e::L_LEG_Y),
        ] {
            let leg = &mut s.joints[part(kind)];
            leg.angles.x = mix(leg.angles.x, p(x), w);
            leg.angles.z = mix(leg.angles.z, p(z), w);
            leg.pivot.y += p(up) * w;
        }
        let (bend, tilt) = (p(e::BEND) * w, p(e::TILT) * w);
        if bend != 0.0 || tilt != 0.0 {
            for kind in [
                PartKind::Head,
                PartKind::Body,
                PartKind::RightArm,
                PartKind::LeftArm,
            ] {
                fold(&mut s.joints[part(kind)], bend, tilt);
            }
        }
    }

    /// Quanto o cotovelo ou o joelho desta peça dobra, em X e em Z.
    pub(crate) fn bend(&self, part: PartKind) -> Option<[f32; 2]> {
        let at = match part {
            PartKind::Head | PartKind::Body => return None,
            PartKind::RightArm => emotes::R_ELBOW_X,
            PartKind::LeftArm => emotes::L_ELBOW_X,
            PartKind::RightLeg => emotes::R_KNEE_X,
            PartKind::LeftLeg => emotes::L_KNEE_X,
        };
        let bend = [self.at(at), self.at(at + 1)].map(|v| {
            let v = v * self.weight;
            if v.abs() < 0.01 { 0.0 } else { v }
        });
        (bend != [0.0; 2]).then_some(bend)
    }

    /// Desfaz a inclinação: gira de volta nos pés.
    pub(crate) fn upright(&self) -> Mat4 {
        const FEET: f32 = 1.5078;
        let lean = self.at(emotes::LEAN) * self.weight;
        Mat4::from_translation(Vec3::Y * FEET)
            * Mat4::from_rotation_z(-lean.to_radians())
            * Mat4::from_translation(Vec3::Y * -FEET)
    }

    /// A capa no vento do emote: voando e tremendo.
    pub(crate) fn blow(&self, mut shape: CapeShape) -> CapeShape {
        let wind = self.moment.wind();
        if wind > 0.0 {
            let t = self.moment.seconds;
            let up = wind * (52.0 + 8.0 * (t * 8.5).sin() + 5.0 * (t * 13.7).sin());
            for swing in &mut shape {
                swing.lift = (swing.lift + up).min(110.0);
            }
        }
        shape
    }

    /// O item de verdade some da mão.
    pub(crate) fn hides_item(&self) -> bool {
        self.moment.emote.effects()
    }
}

/// O tronco dobra na cintura (para a frente e para o lado); as pernas ficam.
fn fold(joint: &mut crate::player_model::Joint, a: f32, side: f32) {
    let (sa, ca) = a.sin_cos();
    let (ss, cs) = side.sin_cos();
    let (dx, dy, dz) = (joint.pivot.x, joint.pivot.y - HIP, joint.pivot.z);
    let up = dy * ca - dz * sa;
    joint.pivot = Vec3::new(
        dx * cs - up * ss,
        HIP + dx * ss + up * cs,
        dy * sa + dz * ca,
    );
    let (sx, cx) = joint.angles.x.sin_cos();
    let (sy, cy) = joint.angles.y.sin_cos();
    let (sz, cz) = joint.angles.z.sin_cos();
    let (m00, m10) = (cz * cy, sz * cy);
    let (m11, m12) = (sz * sy * sx + cz * cx, sz * sy * cx - cz * sx);
    let (m20, m21, m22) = (-sy, cy * sx, cy * cx);
    let n10 = ca * m10 - sa * m20;
    let (n20, n21, n22) = (
        sa * m10 + ca * m20,
        sa * m11 + ca * m21,
        sa * m12 + ca * m22,
    );
    joint.angles = Vec3::new(
        n21.atan2(n22),
        (-n20).clamp(-1.0, 1.0).asin(),
        n10.atan2(m00) + side,
    );
}

/// Onde a Bell entra na cena da Coroa dos Ventos.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct Guide {
    pub seconds: f64,
    pub weight: f64,
    pub book: [f64; 3],
    pub ride: [f64; 3],
    pub palm: [f64; 3],
}

/// Os efeitos em andamento: guardam as listas de um quadro para o outro.
#[derive(Debug, Clone, Default)]
pub(super) struct Theatre {
    dark: Option<Box<despertar_fx::DespertarFx>>,
    wind: Option<Box<vento_fx::VentoFx>>,
    gym: Option<Box<treino_fx::TreinoFx>>,
}

/// As passadas dos efeitos, na ordem das listas.
const PASSES: [Way; 5] = [Way::Skin, Way::Solid, Way::Rim, Way::Halo, Way::Soft];

fn collect(out: &mut Vec<Paint>, passes: &[Mesh]) {
    for (mesh, way) in passes.iter().zip(PASSES) {
        out.extend(mesh.0.chunks_exact(4).map(|quad| Paint {
            way,
            still: false,
            corners: std::array::from_fn(|i| Vec3::from_slice(&quad[i]) * PIXEL),
            colors: std::array::from_fn(|i| [quad[i][3], quad[i][4], quad[i][5], quad[i][6]]),
            uv: None,
        }));
    }
}

impl Theatre {
    /// Para a Bell: onde estão agora o livro, a luz que voa (é ela) e a palma.
    pub(super) fn guide(&mut self, moment: Moment) -> Option<Guide> {
        if moment.emote != Emote::Vento {
            return None;
        }
        let t = f64::from(moment.seconds);
        let mut pose = [0.0; SIZE];
        moment.emote.pose(t, &mut pose);
        let fx = self
            .wind
            .get_or_insert_with(|| Box::new(vento_fx::VentoFx::new()));
        let [mut book, mut ride, mut palm] = [[0.0; 3]; 3];
        fx.guide(t, &pose, &mut book, &mut ride, &mut palm);
        Some(Guide {
            seconds: t.max(0.001),
            weight: f64::from(moment.weight()),
            book,
            ride,
            palm,
        })
    }

    /// Monta o emote deste instante; `fairy` = a Bell faz a luz que voa.
    pub(super) fn show(&mut self, moment: Moment, mover: &Mover3, fairy: bool) -> Show {
        let (t, w) = (f64::from(moment.seconds), f64::from(moment.weight()));
        let mut pose = [0.0; SIZE];
        moment.emote.pose(t, &mut pose);
        let (slim, chest, helmet) = (mover.slim, mover.chestplate, mover.helmet);
        let eyes = f64::from(mover.eyes_down);
        let mut paints = Vec::new();
        let mut outline = 0.0;
        match moment.emote {
            Emote::Despertar => {
                let fx = self
                    .dark
                    .get_or_insert_with(|| Box::new(despertar_fx::DespertarFx::new()));
                fx.eye_down = eyes;
                fx.build(t, w, &pose, slim, chest, helmet, false);
                collect(&mut paints, &fx.mesh);
            }
            Emote::Vento => {
                let fx = self
                    .wind
                    .get_or_insert_with(|| Box::new(vento_fx::VentoFx::new()));
                fx.eye_down = eyes;
                fx.fairy = fairy;
                fx.build(t, w, &pose, slim, chest, helmet, false);
                collect(&mut paints, &fx.mesh);
            }
            Emote::Treino => {
                let fx = self
                    .gym
                    .get_or_insert_with(|| Box::new(treino_fx::TreinoFx::new()));
                let toward = mover.sight.toward.normalize_or(Vec2::NEG_Y);
                fx.eye_x = f64::from(toward.x);
                fx.eye_z = f64::from(toward.y);
                fx.build(t, w, &pose, slim, chest, helmet, false);
                collect(&mut paints, &fx.mesh);
            }
            Emote::Aura => {
                outline = aura::build(&mut paints, t, w, mover.slim, mover.sight.front());
            }
            _ => {}
        }
        let appear = ((moment.seconds - 0.45) / 0.6).clamp(0.0, 1.0) * moment.weight();
        Show {
            moment,
            weight: moment.weight(),
            pose: pose.map(|v| v as f32),
            paints,
            outline,
            stand: (moment.emote == Emote::Pose && appear > 0.01).then_some(Stand {
                seconds: moment.seconds,
                alpha: appear,
            }),
        }
    }
}

/// Os modelos usam meio pixel por unidade.
fn half_size() -> Mat4 {
    Mat4::from_scale(Vec3::splat(0.5 * PIXEL))
}

/// A coroa do Rei da Dança.
pub(super) fn crown(
    out: &mut Vec<Piece>,
    model: Option<&mut PetModel>,
    moment: Moment,
    helmet: bool,
) {
    let [size, turn, slip] = moment.crown();
    let Some(model) = model.filter(|_| size > 0.01) else {
        return;
    };
    let spin = (1.0 - (moment.seconds - emotes::CROWN_AT as f32) / 0.5).max(0.0);
    let over = if helmet { -1.2 } else { 0.0 };
    let matrix = Mat4::from_translation(Vec3::new(slip * 0.75, over + slip - 8.0, 0.0) * PIXEL)
        * Mat4::from_rotation_z(turn.to_radians())
        * Mat4::from_scale(Vec3::splat(size))
        * Mat4::from_rotation_y((spin * spin * 300.0).to_radians())
        * Mat4::from_translation(Vec3::Y * 8.0 * PIXEL)
        * half_size();
    model.reset();
    model.draw(out, PieceKind::Head, matrix, art::CROWN);
}

/// A máscara do Treino 5x30.
pub(super) fn mask(
    out: &mut Vec<Piece>,
    model: Option<&mut PetModel>,
    moment: Moment,
    helmet: bool,
) {
    let [size, away] = moment.mask();
    let Some(model) = model.filter(|_| size > 0.01) else {
        return;
    };
    let size = size * if helmet { 1.13 } else { 1.0 };
    let matrix = Mat4::from_translation(Vec3::new(0.0, -4.0, -away) * PIXEL)
        * Mat4::from_scale(Vec3::splat(size))
        * Mat4::from_translation(Vec3::Y * 4.0 * PIXEL)
        * half_size();
    model.reset();
    model.draw(out, PieceKind::Head, matrix, art::MASK);
}

/// Quantos pixels os olhos da skin ficam abaixo dos do Steve. `pixel` devolve vermelho, verde, azul e transparência.
///
/// O Steve tem os olhos na linha 4 do rosto, mas a maioria das skins de anime tem 1 ou 2 pixels mais embaixo.
pub fn eyes_down(pixel: impl Fn(u32, u32) -> [u8; 4]) -> i32 {
    let mut face = [[0.0f64; 3]; 64];
    for (i, spot) in face.iter_mut().enumerate() {
        let (x, y) = (i as u32 % 8, i as u32 / 8);
        let over = pixel(40 + x, 8 + y);
        let shown = if over[3] > 128 {
            over
        } else {
            pixel(8 + x, 8 + y)
        };
        *spot = [shown[0], shown[1], shown[2]].map(f64::from);
    }
    let (mut row, mut best) = (4, 0.0);
    for y in 3..7 {
        let mut score = 0.0f64;
        for x in 1..=2 {
            let same = dist(face[y * 8 + x], face[y * 8 + 7 - x]) < 26.0;
            let even = if same { 1.0 } else { 0.55 };
            score = score.max((iris(&face, x, y) + iris(&face, 7 - x, y)) * even);
        }
        if y == 3 {
            score *= 0.7; // tão alto quase sempre é chapéu ou óculos
        }
        if score > best * 0.8 {
            best = score.max(best);
            row = y;
        }
    }
    if best < 0.7 { 0 } else { row as i32 - 4 }
}

/// Quanto o pixel parece a cor de um olho.
fn iris(face: &[[f64; 3]; 64], x: usize, y: usize) -> f64 {
    let (p, below) = (face[y * 8 + x], face[y * 8 + 8 + x]);
    let diff = dist(p, below);
    if diff < 20.0 {
        return 0.0;
    }
    let mut white = 0.0f64;
    for w in [face[y * 8 + x - 1], face[y * 8 + x + 1]] {
        if sat(w) < 45.0 && lum(w) > 150.0 && lum(w) - lum(p) > 45.0 {
            white = white.max((lum(w) - 120.0) / 135.0);
        }
    }
    let same = face[16..].iter().filter(|&&q| dist(q, p) < 16.0).count();
    let rare = if same <= 6 {
        1.0
    } else if white > 0.0 {
        0.8
    } else {
        0.25
    };
    (diff / 60.0).min(1.0)
        * rare
        * (0.45 + 0.9 * white + 0.35 * (sat(p) / 90.0).min(1.0))
        * if lum(below) > lum(p) { 1.0 } else { 0.7 }
}

/// Como no Java, a conta da luz e da distância.
fn lum([r, g, b]: [f64; 3]) -> f64 {
    0.3 * r + 0.59 * g + 0.11 * b
}

fn sat([r, g, b]: [f64; 3]) -> f64 {
    r.max(g).max(b) - r.min(g).min(b)
}

fn dist(p: [f64; 3], q: [f64; 3]) -> f64 {
    let d = |i: usize| (p[i] - q[i]).abs();
    0.3 * d(0) + 0.59 * d(1) + 0.11 * d(2) + 0.5 * (p[0] - p[2] - q[0] + q[2]).abs()
}
