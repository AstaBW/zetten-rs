//! As asas do ZETTEN: um esqueleto (ombro, cotovelo, pulso e dedos) que dobra e bate em onda, com a ponta atrasada em
//! relação ao ombro. As grandes têm membrana entre os dedos; a de querubim tem penas presas nos ossos.
//!
//! São as mesmas contas de `WingModel.java` e `WingsLayer.java`. O espaço da asa usa pixels do modelo do jogador: asa
//! direita, ombro na origem, x para fora, y para cima e z para trás.

use std::f32::consts::PI;

use glam::{EulerRot, Mat3, Mat4, Quat, Vec2, Vec3};

/// Tamanho da asa em blocos por unidade.
pub(super) const UNIT: f32 = 0.85 / 16.0;
/// Da coluna até o ombro de cada asa.
pub(super) const SPINE_GAP: f32 = 0.05;
pub(super) const ATTACH_Y: f32 = 0.06;
pub(super) const ATTACH_Z: f32 = 0.24;
pub(super) const ATTACH_Z_CHESTPLATE: f32 = 0.30;
/// Quanto as asas inclinam para trás.
pub(super) const LEAN: f32 = 11.0;
/// Um pulo dura uns 12 ticks; só depois disso conta como "no ar".
const AIR_DELAY: f32 = 14.0;
const CHERUB_SPEED: f32 = 1.7;
pub(super) const DEGREES: f32 = PI / 180.0;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WingKind {
    Membrane,
    Cherub,
}

/// As asas prontas para desenhar neste quadro.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Wings {
    pub kind: WingKind,
    pub beat: Beat,
}

/// O momento da batida.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Beat {
    pub(super) phase: f32,
    pub(super) air: f32,
    pub(super) walk: f32,
    pub(super) drag: f32,
}

/// O que o dono das asas está fazendo.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Mover {
    pub flying: bool,
    pub on_ground: bool,
    pub limb_amount: f32,
    pub body_yaw: f32,
    /// Flutuando num emote: abre na hora.
    pub floating: bool,
}

/// O movimento contínuo das asas: nada pula, tudo acelera e desacelera aos poucos.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct WingMotion {
    phase: f32,
    air: f32,
    air_ticks: f32,
    walk: f32,
    drag: f32,
    yaw: f32,
}

impl WingMotion {
    pub fn step(&mut self, ticks: f32, kind: WingKind, mover: Mover) {
        let ticks = if (0.0..=20.0).contains(&ticks) {
            ticks
        } else {
            0.0
        };
        let airborne = mover.flying || !mover.on_ground;
        self.air_ticks = if airborne {
            self.air_ticks + ticks
        } else {
            0.0
        };
        if mover.floating {
            self.air_ticks = AIR_DELAY + 1.0;
        }
        let open = mover.flying || self.air_ticks > AIR_DELAY;
        let ease = |rate: f32| (ticks * rate).min(1.0);
        self.air += (f32::from(open) - self.air) * ease(0.06);
        self.walk += ((mover.limb_amount * 1.4).clamp(0.0, 1.0) - self.walk) * ease(0.08);
        let turn = (mover.body_yaw - self.yaw + 180.0).rem_euclid(360.0) - 180.0;
        self.yaw = mover.body_yaw;
        let rate = if ticks > 0.0 { turn.abs() / ticks } else { 0.0 };
        let drag = (rate * 0.8).min(14.0) + self.walk * 6.0;
        self.drag += (drag - self.drag) * ease(0.15);
        let speed = mix(0.11, 0.3, self.air) + self.walk * (1.0 - self.air) * 0.06;
        let speed = match kind {
            WingKind::Membrane => speed,
            WingKind::Cherub => speed * CHERUB_SPEED,
        };
        self.phase = (self.phase + speed * ticks) % (PI * 2000.0);
    }

    pub fn beat(&self) -> Beat {
        Beat {
            phase: self.phase,
            air: self.air,
            walk: self.walk * (1.0 - self.air),
            drag: self.drag,
        }
    }
}

/// Os ângulos das juntas, em graus.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub(super) struct Joints {
    pub fold: f32,
    pub shoulder: Vec2,
    pub elbow: Vec2,
    pub wrist: Vec2,
    pub billow: f32,
    pub bend: f32,
}

/// Desce um pouco mais rápido e forte do que sobe.
fn stroke(phase: f32) -> f32 {
    phase.sin() + 0.15 * (2.0 * phase + 0.5).sin()
}

fn mix(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}

impl Beat {
    /// Cada junta é (giro para trás, giro para cima).
    fn joints(self, kind: WingKind) -> Joints {
        let Self {
            phase, air, walk, ..
        } = self;
        if kind == WingKind::Cherub {
            let amp = mix(10.0, 18.0, air) + walk * 3.0;
            return Joints {
                fold: 0.0,
                shoulder: Vec2::new(
                    mix(20.0, 10.0, air) + phase.sin() * amp,
                    mix(2.0, 4.0, air) + (phase - 0.5).sin() * mix(4.0, 8.0, air),
                ),
                elbow: Vec2::new((phase - 0.7).sin() * amp * 0.45, (phase - 0.9).sin() * 2.0),
                wrist: Vec2::new((phase - 1.4).sin() * amp * 0.6, (phase - 1.6).sin() * 3.0),
                billow: 0.0,
                bend: 3.0 + (phase - 1.0).cos() * mix(3.0, 6.0, air),
            };
        }
        let amp = mix(10.0, 25.0, air) + walk * 5.0;
        let half = (phase * 0.5).sin() * (1.0 - air);
        let fold = mix(0.16, 0.0, air) + half * 0.03 + 0.08 * air * phase.cos().max(0.0);
        Joints {
            fold,
            shoulder: Vec2::new(
                mix(26.0, 12.0, air) + stroke(phase) * amp + self.drag,
                mix(24.0, 16.0, air) + (phase - 0.35).sin() * mix(4.0, 10.0, air) - fold * 6.0
                    + half * 2.0,
            ),
            elbow: Vec2::new(
                stroke(phase - 1.0) * amp * 0.55 + self.drag * 0.35,
                -fold * 62.0 + (phase - 1.1).sin() * mix(2.0, 6.0, air),
            ),
            wrist: Vec2::new(
                stroke(phase - 2.0) * amp * 0.75,
                -fold * 38.0 + (phase - 1.9).sin() * mix(3.0, 9.0, air),
            ),
            billow: 0.35 + 0.6 * air * (phase - 0.9).cos() + 0.15 * walk,
            bend: 5.0 + (phase - 1.6).cos() * mix(6.0, 20.0, air),
        }
    }

    pub(super) fn bob(self) -> f32 {
        (self.phase + 0.4).sin() * mix(0.006, 0.03, self.air)
    }
}

/// Uma face: quatro pontos no espaço da asa e o lugar deles na textura, de 0 a 1.
pub(super) type Face = ([Vec3; 4], [Vec2; 4]);

struct Builder {
    faces: Vec<Face>,
}

const MEMBRANE_ARM: [Vec2; 3] = [Vec2::ZERO, Vec2::new(6.5, 2.5), Vec2::new(13.0, 4.5)];
const MEMBRANE_BASE: Vec2 = Vec2::new(0.5, -6.5);
const MEMBRANE_THUMB: Vec2 = Vec2::new(14.6, 7.2);
const MEMBRANE_FINGERS: [Vec2; 4] = [
    Vec2::new(21.5, 3.0),
    Vec2::new(19.5, -5.5),
    Vec2::new(15.0, -10.5),
    Vec2::new(9.0, -12.0),
];
const CHERUB_ARM: [Vec2; 4] = [
    Vec2::ZERO,
    Vec2::new(2.6, 0.7),
    Vec2::new(4.8, 0.9),
    Vec2::new(6.4, 0.3),
];

fn turn(joint: Vec2) -> Mat4 {
    let quat = Quat::from_euler(EulerRot::YZX, -joint.x * DEGREES, joint.y * DEGREES, 0.0);
    Mat4::from_quat(quat)
}

/// O ombro, o cotovelo e o pulso.
fn frames([start, elbow, wrist]: [Vec2; 3], joints: Joints) -> [Mat4; 3] {
    let shoulder = turn(joints.shoulder);
    let to_elbow = Mat4::from_translation((elbow - start).extend(0.0));
    let to_wrist = Mat4::from_translation((wrist - elbow).extend(0.0));
    let forearm = shoulder * to_elbow * turn(joints.elbow);
    let hand = forearm * to_wrist * turn(joints.wrist);
    [shoulder, forearm, hand]
}

fn angle(v: Vec2) -> f32 {
    v.y.atan2(v.x) / DEGREES
}

/// A textura da membrana é a própria asa em repouso.
fn membrane_uv(rest: Vec2) -> Vec2 {
    Vec2::new((rest.x + 1.0) / 24.0, (9.0 - rest.y) / 24.0)
}

const MEMBRANE_BONE: [Vec2; 4] = [
    Vec2::new(0.9, 0.01),
    Vec2::new(0.98, 0.01),
    Vec2::new(0.98, 0.07),
    Vec2::new(0.9, 0.07),
];

/// A textura das penas tem quatro desenhos lado a lado; o último é o osso.
fn feather_uv(sprite: f32, across: f32, along: f32) -> Vec2 {
    Vec2::new((sprite + 0.06 + across * 0.88) / 4.0, 0.98 - along * 0.96)
}

impl Builder {
    fn face(&mut self, corners: [Vec3; 4], uv: [Vec2; 4]) {
        self.faces.push((corners, uv));
    }

    /// Um osso: quatro lados que afinam de `from` até `to`.
    fn bone(
        &mut self,
        (from, to): (Vec3, Vec3),
        (r0, r1): (f32, f32),
        normal: Vec3,
        uv: [Vec2; 4],
    ) {
        let along = (to - from).normalize_or_zero();
        let side = along.cross(normal).normalize_or_zero();
        let up = side.cross(along);
        let ring = |at: Vec3, r: f32| [at + side * r, at + up * r, at - side * r, at - up * r];
        let (a, b) = (ring(from, r0), ring(to, r1));
        for i in 0..4 {
            let k = (i + 1) % 4;
            self.face([a[i], a[k], b[k], b[i]], uv);
        }
    }

    /// Um pedaço de membrana, em leque a partir do meio, que enche de ar para trás.
    fn panel(&mut self, points: &[(Vec3, Vec2)], normal: Vec3, billow: f32) {
        let count = points.len() as f32;
        let sum = points
            .iter()
            .fold((Vec3::ZERO, Vec2::ZERO), |(p, r), &(q, s)| (p + q, r + s));
        let middle = sum.0 / count + normal * billow * (count / 4.0).min(1.0);
        let middle_uv = membrane_uv(sum.1 / count);
        for (i, &(a, rest_a)) in points.iter().enumerate() {
            let (b, rest_b) = points[(i + 1) % points.len()];
            let (ua, ub) = (membrane_uv(rest_a), membrane_uv(rest_b));
            self.face([middle, a, b, b], [middle_uv, ua, ub, ub]);
        }
    }

    fn membrane(&mut self, joints: Joints) {
        let [shoulder, forearm, hand] = frames(MEMBRANE_ARM, joints);
        let wrist_rest = MEMBRANE_ARM[2];
        let straight = angle(MEMBRANE_FINGERS[0] - wrist_rest);
        let tips: [Vec3; 4] = std::array::from_fn(|i| {
            let rest = MEMBRANE_FINGERS[i] - wrist_rest;
            let spread = i as f32;
            let close = (straight - spread * 5.0 - angle(rest)) * joints.fold * 0.92;
            let flex = spread * 0.9 * ((joints.bend - 5.0) / 16.0 * PI * 0.5).sin();
            let finger =
                Mat4::from_rotation_z(close * DEGREES) * Mat4::from_rotation_y(-flex * DEGREES);
            (hand * finger).transform_point3(rest.extend(0.0))
        });
        let origin = |m: Mat4| m.transform_point3(Vec3::ZERO);
        let (s, e, w) = (origin(shoulder), origin(forearm), origin(hand));
        let base = Mat4::from_rotation_y(-joints.shoulder.x * 0.55 * DEGREES)
            .transform_point3(MEMBRANE_BASE.extend(0.0));
        let thumb = hand.transform_point3((MEMBRANE_THUMB - wrist_rest).extend(0.0));
        let normal = hand.transform_vector3(Vec3::Z);
        let [rs, re, rw] = MEMBRANE_ARM;
        self.panel(
            &[
                (s, rs),
                (e, re),
                (w, rw),
                (tips[3], MEMBRANE_FINGERS[3]),
                (base, MEMBRANE_BASE),
            ],
            normal,
            joints.billow,
        );
        for i in 0..3 {
            self.panel(
                &[
                    (w, rw),
                    (tips[i], MEMBRANE_FINGERS[i]),
                    (tips[i + 1], MEMBRANE_FINGERS[i + 1]),
                ],
                normal,
                joints.billow,
            );
        }
        let bone = MEMBRANE_BONE;
        self.bone((s, e), (0.62, 0.5), normal, bone);
        self.bone((e, w), (0.5, 0.42), normal, bone);
        for (i, tip) in tips.into_iter().enumerate() {
            self.bone((w, tip), (0.36 - i as f32 * 0.03, 0.08), normal, bone);
        }
        self.bone((w, thumb), (0.3, 0.04), normal, bone);
        self.bone((base, s), (0.28, 0.4), normal, bone);
    }

    fn cherub(&mut self, joints: Joints) {
        let [a, b, c, tip] = CHERUB_ARM;
        let frames = frames([a, b, c], joints);
        let normal = frames[2].transform_vector3(Vec3::Z);
        for (count, start, spread, length, wave, grow, width, layer, sprite) in [
            (7, 0.0, 92.0, 3.4, 1.6, 0.8, 2.6, 0.04, 1.0),
            (6, 0.5, 80.0, 2.4, 1.0, 0.0, 2.4, 0.16, 2.0),
            (5, 0.3, 66.0, 1.5, 0.5, 0.0, 2.2, 0.28, 2.0),
        ] {
            for k in 0..count {
                let u = if start == 0.0 {
                    k as f32 / 6.0
                } else {
                    (k as f32 + start) / count as f32
                };
                let from = match count {
                    7 => -100.0,
                    6 => -95.0,
                    _ => -88.0,
                };
                let (bone, along) = if u < 0.33 {
                    (0, u / 0.33)
                } else if u < 0.7 {
                    (1, (u - 0.33) / 0.37)
                } else {
                    (2, (u - 0.7) / 0.3)
                };
                let reach = CHERUB_ARM[bone + 1] - CHERUB_ARM[bone];
                let depth = if count == 7 { layer - u * 0.02 } else { layer };
                self.feather(
                    frames[bone],
                    reach * along.min(1.0),
                    (from + u * spread) * DEGREES,
                    (length + (u * PI).sin() * wave + u * grow, width / 2.0),
                    depth + 0.02,
                    joints.bend * 0.6 * (0.4 + along.min(1.0) * 0.6) * DEGREES,
                    sprite,
                );
            }
        }
        let origin = |m: Mat4| m.transform_point3(Vec3::ZERO);
        let [s, e, w] = frames.map(origin);
        let hand = frames[2].transform_point3((tip - c).extend(0.0));
        let bone = [(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)]
            .map(|(across, along)| feather_uv(3.0, across, along));
        self.bone((s, e), (0.7, 0.6), normal, bone);
        self.bone((e, w), (0.6, 0.5), normal, bone);
        self.bone((w, hand), (0.5, 0.2), normal, bone);
    }

    #[allow(clippy::too_many_arguments)]
    fn feather(
        &mut self,
        frame: Mat4,
        root: Vec2,
        direction: f32,
        (length, half): (f32, f32),
        depth: f32,
        flex: f32,
        sprite: f32,
    ) {
        let along = Vec2::from_angle(direction);
        let side = along.perp();
        let middle = root + along * length * 0.5;
        let tip = middle + along * length * 0.5 * flex.cos();
        let tip_depth = depth + length * 0.5 * flex.sin();
        let taper = if sprite == 2.0 { 1.0 } else { 0.92 };
        let at = |p: Vec2, z: f32| frame.transform_point3(p.extend(z));
        let uv = |across: f32, along: f32| feather_uv(sprite, across, along);
        let low = [
            at(root - side * half * 0.7, depth),
            at(root + side * half * 0.7, depth),
        ];
        let mid = [
            at(middle - side * half, depth),
            at(middle + side * half, depth),
        ];
        let top = [
            at(tip - side * half * taper, tip_depth),
            at(tip + side * half * taper, tip_depth),
        ];
        self.face(
            [low[0], low[1], mid[1], mid[0]],
            [uv(0.0, 0.0), uv(1.0, 0.0), uv(1.0, 0.5), uv(0.0, 0.5)],
        );
        self.face(
            [mid[0], mid[1], top[1], top[0]],
            [uv(0.0, 0.5), uv(1.0, 0.5), uv(1.0, 1.0), uv(0.0, 1.0)],
        );
    }
}

/// A asa direita com as juntas nestes ângulos.
pub(super) fn shape(kind: WingKind, joints: Joints) -> Vec<Face> {
    let mut builder = Builder { faces: Vec::new() };
    match kind {
        WingKind::Membrane => builder.membrane(joints),
        WingKind::Cherub => builder.cherub(joints),
    }
    builder.faces
}

impl Wings {
    /// As faces das duas asas no espaço do corpo (blocos, y para baixo, origem no pescoço): os pontos, a normal e o
    /// lugar na textura.
    pub(crate) fn faces(&self, chestplate: bool) -> Vec<([Vec3; 4], Vec3, [Vec2; 4])> {
        let faces = shape(self.kind, self.beat.joints(self.kind));
        let back = if chestplate {
            ATTACH_Z_CHESTPLATE
        } else {
            ATTACH_Z
        };
        let lean = Mat3::from_rotation_x(-LEAN * DEGREES);
        let attach = Vec3::new(0.0, ATTACH_Y + self.beat.bob(), back);
        let mut out = Vec::with_capacity(faces.len() * 2);
        for side in [1.0, -1.0] {
            for (corners, uv) in &faces {
                let place = |p: Vec3| {
                    let p = Vec3::new(side * (SPINE_GAP + p.x * UNIT), -p.y * UNIT, p.z * UNIT);
                    attach + lean * p
                };
                let corners = corners.map(place);
                // O espelho inverte a ordem dos pontos; as duas asas recebem a mesma luz.
                let normal = (corners[1] - corners[0]).cross(corners[2] - corners[0]);
                let normal = normal.normalize_or_zero() * side;
                if normal != Vec3::ZERO {
                    out.push((corners, normal, *uv));
                }
            }
        }
        out
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;

    fn standing() -> Mover {
        Mover {
            on_ground: true,
            ..Mover::default()
        }
    }

    fn wings(kind: WingKind, motion: WingMotion) -> Wings {
        Wings {
            kind,
            beat: motion.beat(),
        }
    }

    #[test]
    fn zetten_both_wings_mirror_each_other_behind_the_back() {
        for kind in [WingKind::Membrane, WingKind::Cherub] {
            let faces = wings(kind, WingMotion::default()).faces(false);
            assert!(faces.len() > 40, "{kind:?}: {}", faces.len());
            let (left, right) = faces.split_at(faces.len() / 2);
            for (a, b) in left.iter().zip(right) {
                for (p, q) in a.0.iter().zip(b.0) {
                    let mirrored = Vec3::new(-q.x, q.y, q.z);
                    assert!((*p - mirrored).length() < 1e-4);
                }
            }
            let depth =
                |f: &([Vec3; 4], Vec3, [Vec2; 4])| f.0.iter().map(|p| p.z).sum::<f32>() / 4.0;
            let mean = faces.iter().map(depth).sum::<f32>() / faces.len() as f32;
            assert!(mean > 0.2, "{kind:?}: {mean}");
            for (_, _, uv) in &faces {
                assert!(
                    uv.iter()
                        .all(|p| (0.0..=1.0).contains(&p.x) && (0.0..=1.0).contains(&p.y))
                );
            }
        }
    }

    #[test]
    fn zetten_the_wings_open_in_the_air_but_not_on_a_jump() {
        let air = Mover::default();
        let mut motion = WingMotion::default();
        for _ in 0..12 {
            motion.step(1.0, WingKind::Membrane, air);
        }
        assert_eq!(motion.beat().air, 0.0);
        for _ in 0..60 {
            motion.step(1.0, WingKind::Membrane, air);
        }
        assert!(motion.beat().air > 0.9);
        for _ in 0..80 {
            motion.step(1.0, WingKind::Membrane, standing());
        }
        assert!(motion.beat().air < 0.1);
    }

    #[test]
    fn zetten_the_beat_does_not_depend_on_the_frame_rate() {
        let run = |steps: u32| {
            let mut motion = WingMotion::default();
            for _ in 0..steps {
                motion.step(40.0 / steps as f32, WingKind::Membrane, standing());
            }
            motion.beat().phase
        };
        assert!((run(40) - run(400)).abs() < 1e-2);
    }
}
