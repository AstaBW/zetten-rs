//! A Bell e o Liebe no corpo do dono (`PetLayer` do Java): os dois sentem o que ele faz, vivem e, juntos, brigam.

use glam::{DVec3, Mat4, Vec3};

use super::bell_brain::{self, BellBrain};
use super::emote::{Emote, Guide, Moment};
use super::nix_brain::{self, NixBrain};
use super::pet_brain::{Feud, Owner};
use super::{Light, Models, Mover3, PIXEL, PetModel, Piece, PieceKind, art, on_sheet};

/// Onde o giro e o lugar ficam na pose dos dois.
const ROT: usize = bell_brain::ROT as usize;
const POS: usize = bell_brain::POS as usize;
const LIMBS: [(&str, i32); 7] = [
    ("head", bell_brain::HEAD),
    ("arm_l", bell_brain::ARM_L),
    ("fore_l", bell_brain::FORE_L),
    ("arm_r", bell_brain::ARM_R),
    ("fore_r", bell_brain::FORE_R),
    ("leg_l", bell_brain::LEG_L),
    ("leg_r", bell_brain::LEG_R),
];
const SEED: i32 = 0x5a45;

#[derive(Debug, Clone, Default)]
pub(super) struct Pets {
    bell: Option<BellBrain>,
    nix: Option<NixBrain>,
    feud: Option<Feud>,
    met: bool,
    dance: bool,
    dark: bool,
    guide: Option<Guide>,
}

/// Junta os triângulos que os cérebros soltam e faz as faces.
fn triangles(
    out: &mut Vec<Piece>,
    matrix: Mat4,
    image: [u32; 4],
    light: Light,
    build: impl FnOnce(&mut dyn FnMut(f64, f64, f64, f64, f64)),
) {
    let mut points: Vec<(Vec3, [f32; 2])> = Vec::new();
    build(&mut |x, y, z, u, v| {
        let at = Vec3::new(x as f32, y as f32, z as f32) * PIXEL;
        points.push((matrix.transform_point3(at), [u as f32, v as f32]));
    });
    for corner in points.chunks_exact(3) {
        let [a, b, c] = [corner[0], corner[1], corner[2]];
        out.push(Piece {
            corners: [a.0, b.0, c.0, c.0],
            uv: [a.1, b.1, c.1, c.1].map(|uv| on_sheet(image, uv)),
            light,
            soft: true,
            ..Piece::new(PieceKind::Whole)
        });
    }
}

/// O lugar, o giro e o tamanho do pet.
fn place(pose: &[f64], scale: f64) -> Mat4 {
    let at = DVec3::from_slice(&pose[POS..]).as_vec3() * PIXEL;
    let turn = DVec3::from_slice(&pose[ROT..]).as_vec3();
    Mat4::from_translation(at)
        * Mat4::from_rotation_y(turn.y.to_radians())
        * Mat4::from_rotation_z(turn.z.to_radians())
        * Mat4::from_rotation_x(turn.x.to_radians())
        * Mat4::from_scale(Vec3::splat(scale as f32))
}

fn limbs(model: &mut PetModel, pose: &[f64]) {
    for (name, at) in LIMBS {
        let at = at as usize;
        model.rotate(name, pose[at], pose[at + 1], pose[at + 2]);
    }
    model.rotate("shin_l", pose[bell_brain::SHIN_L as usize], 0.0, 0.0);
    model.rotate("shin_r", pose[bell_brain::SHIN_R as usize], 0.0, 0.0);
}

impl Pets {
    /// O emote do dono: eles dançam junto, têm medo do escuro e a Bell entra na Coroa dos Ventos.
    pub(super) fn feel(&mut self, moment: Option<Moment>, guide: Option<Guide>) {
        self.dance = moment.is_some();
        self.dark = moment.is_some_and(|m| m.emote == Emote::Despertar);
        self.guide = guide;
    }

    pub(super) fn step(
        &mut self,
        (bell, nix): (bool, bool),
        ticks: f64,
        age: f64,
        turn: f32,
        shoulder: (f32, f32),
        mover: &Mover3,
    ) {
        if self.bell.is_some() != bell || self.nix.is_some() != nix {
            self.bell = bell.then(|| self.bell.take().unwrap_or_else(|| BellBrain::new(SEED)));
            self.nix = nix.then(|| self.nix.take().unwrap_or_else(|| NixBrain::new(SEED)));
            self.feud = (bell && nix).then(|| Feud::new(SEED));
            if let Some(bell) = &mut self.bell {
                bell.senses.alone();
            }
            if let Some(nix) = &mut self.nix {
                nix.senses.alone();
            }
        }
        let (side, forward) = mover.flow();
        let owner = Owner {
            age,
            side,
            up: mover.velocity.y * 16.0,
            fwd: forward,
            turn: f64::from(turn),
            swing: f64::from((mover.swing * std::f32::consts::PI).sin()),
            look_yaw: f64::from(mover.head_yaw),
            look_pitch: f64::from(mover.head_pitch),
            hurt: mover.hurt,
            low: mover.low,
            sneak: mover.sneaking,
            eager: mover.eager,
            dance: self.dance,
            shoulder: (
                f64::from(shoulder.0 - 7.0),
                f64::from(shoulder.1) + if mover.sneaking { 3.0 } else { 0.0 },
            ),
        };
        if let (Some(feud), Some(bell), Some(nix)) = (&mut self.feud, &mut self.bell, &mut self.nix)
        {
            let free = bell.free() && nix.free();
            feud.step(ticks, &owner, bell.sitting || nix.sitting, free);
            feud.tell(&mut bell.senses);
            feud.tell(&mut nix.senses);
            self.met |= feud.scene != 0;
        }
        if let Some(bell) = &mut self.bell {
            bell.senses.feel(&owner, false);
            (bell.senses.dance, bell.senses.dark) = (self.dance, self.dark);
            bell.senses.gale = 0.0;
            if let Some(guide) = self.guide {
                bell.senses.gale = guide.seconds;
                bell.senses.gale_w = guide.weight;
                bell.senses.book = guide.book;
                bell.senses.ride = guide.ride;
                bell.senses.palm = guide.palm;
            }
            let senses = bell.senses;
            bell.step(ticks, &senses);
        }
        if let Some(nix) = &mut self.nix {
            // Ele mora no ombro direito: sente tudo no espelho.
            nix.senses.feel(&owner, true);
            (nix.senses.dance, nix.senses.dark) = (self.dance, self.dark);
            let senses = nix.senses;
            nix.step(ticks, &senses);
        }
    }

    pub(super) fn draw(&mut self, out: &mut Vec<Piece>, models: &mut Models, age: f64) {
        if let (Some(bell), Some(model)) = (&mut self.bell, &mut models.bell) {
            draw_bell(out, bell, model, age);
        }
        if let (Some(nix), Some(model)) = (&mut self.nix, &mut models.nix) {
            draw_nix(out, nix, model, age);
        }
    }

    #[cfg(test)]
    pub(super) fn places(&self) -> Vec<DVec3> {
        let bell = self.bell.iter().map(|bell| &bell.pose);
        let nix = self.nix.iter().map(|nix| &nix.pose);
        bell.chain(nix)
            .map(|pose| DVec3::from_slice(&pose[POS..]))
            .collect()
    }

    /// Os dois já brigaram?
    #[cfg(test)]
    pub(super) fn met(&self) -> bool {
        self.met
    }
}

fn draw_bell(out: &mut Vec<Piece>, bell: &mut BellBrain, model: &mut PetModel, age: f64) {
    let pose = bell.pose.clone();
    let of = |at: i32| pose[at as usize];
    model.reset();
    model.show("eyes", of(bell_brain::SHUT) == 0.0);
    model.show("mouth", of(bell_brain::MOUTH) != 0.0);
    model.show("brow", of(bell_brain::BROW) != 0.0);
    let crown = of(bell_brain::CROWN);
    model.show("crown", crown >= 0.05);
    model.rotate(
        "crown",
        crown * 40.0 - 40.0,
        (age * 0.07).sin() * 7.0,
        -8.0 - (1.0 - crown) * 50.0,
    );
    limbs(model, &pose);
    let (hx, hz) = (of(bell_brain::HAIR), of(bell_brain::HAIR + 1));
    let open = hx.abs() * 0.25;
    model.rotate("hair", hx, 0.0, hz);
    model.rotate("lock_l", hx * 0.6, 0.0, hz * 0.7 - open);
    model.rotate("lock_r", hx * 0.6, 0.0, hz * 0.7 + open);
    let (cx, cz) = (of(bell_brain::CURL), of(bell_brain::CURL + 1));
    model.rotate("curl1", cx * 0.5 - 16.0, 0.0, cz * 0.5 + 10.0);
    model.rotate("curl2", cx * 0.4 + 52.0, 0.0, cz * 0.4);
    model.rotate("curl3", cx * 0.3 + 68.0, 0.0, 0.0);
    for petal in 0..bell_brain::PETALS {
        let open = bell.petal(petal, age);
        model.rotate(&format!("petal{petal}"), open, f64::from(petal) * 45.0, 0.0);
    }
    let grow = of(bell_brain::GROW);
    if grow > 0.02 {
        let matrix = place(&pose, bell_brain::SCALE * grow);
        let unit = matrix * Mat4::from_scale(Vec3::splat(PIXEL));
        model.draw(out, PieceKind::Whole, unit, art::BELL);
        triangles(out, matrix, art::BELL_WINGS, Light::Flat, |put| {
            bell.wings(age, put);
        });
    }
    // O pó fica para trás quando o dono anda: é desenhado no espaço dele.
    triangles(out, Mat4::IDENTITY, art::BELL_WINGS, Light::Bright, |put| {
        bell.dust(age, put)
    });
}

fn draw_nix(out: &mut Vec<Piece>, nix: &mut NixBrain, model: &mut PetModel, age: f64) {
    let pose = nix.pose.clone();
    let of = |at: i32| pose[at as usize];
    model.reset();
    for eye in 0..nix_brain::EYES_COUNT {
        model.show(&format!("eye{eye}"), eye == of(nix_brain::EYES) as i32);
    }
    for mouth in 0..nix_brain::MOUTHS_COUNT {
        let shown = mouth == of(nix_brain::MOUTH) as i32;
        model.show(&format!("mouth{mouth}"), shown);
    }
    limbs(model, &pose);
    let (left, right) = (of(nix_brain::EARS), of(nix_brain::EARS + 1));
    model.rotate("ear_l", 0.0, -left, left * 0.3);
    model.rotate("ear_r", 0.0, right, -right * 0.3);
    model.rotate("bang", nix.bang(), 0.0, of(nix_brain::HAIR + 1) * 0.5);
    for tuft in 0..nix_brain::TUFTS {
        let (x, z) = (nix.tuft_x(tuft, age), nix.tuft_z(tuft, age));
        model.rotate(&format!("tuft{tuft}"), x, 0.0, z);
    }
    for tail in 0..nix_brain::TAILS {
        let at = nix_brain::TAIL + tail * 2;
        model.rotate(&format!("tail{tail}"), of(at), of(at + 1), 0.0);
    }
    let mirror = Mat4::from_scale(Vec3::new(-1.0, 1.0, 1.0));
    let matrix = mirror * place(&pose, nix_brain::SCALE);
    let unit = matrix * Mat4::from_scale(Vec3::splat(PIXEL));
    model.draw(out, PieceKind::Whole, unit, art::NIX);
    triangles(out, matrix, art::NIX_WINGS, Light::Flat, |put| {
        nix.wings(age, put);
    });
    if nix.burning() {
        triangles(out, matrix, art::NIX_WINGS, Light::Bright, |put| {
            nix.fire(age, put);
        });
    }
    triangles(out, mirror, art::NIX_WINGS, Light::Bright, |put| {
        nix.dust(age, put);
    });
}
