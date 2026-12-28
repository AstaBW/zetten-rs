//! O morcego (`PetLayer.renderBat` do Java): voa ao lado da cabeça preso numa mola, plana, pisca e mexe as orelhas.

use std::f32::consts::PI;

use glam::{Mat4, Vec2, Vec3};

use super::wings::{self, Joints, WingKind};
use super::{Dice, Mover3, PIXEL, PetModel, Piece, PieceKind, art, on_sheet};

const SCALE: f32 = 0.15;
const WING_UNIT: f32 = 2.2;
const WING_TILT: f32 = 70.0;
const SHOULDER: Vec3 = Vec3::new(5.0, 0.0, 1.0);

#[derive(Debug, Clone, Default)]
pub(super) struct Bat {
    dice: Dice,
    born: bool,
    age: f32,
    phase: f32,
    at: Vec3,
    speed: Vec3,
    next_blink: f32,
    blink_until: f32,
    next_twitch: f32,
    twitch_at: f32,
    twitch_left: bool,
    next_glide: f32,
    glide_at: f32,
    glide: f32,
}

impl Bat {
    pub(super) fn step(&mut self, ticks: f32, turn: f32, mover: &Mover3) {
        self.age += ticks;
        let age = self.age;
        if !self.born {
            self.born = true;
            self.next_blink = age + 40.0;
            self.next_twitch = age + 70.0;
            self.twitch_at = age - 100.0;
            self.next_glide = age + 220.0;
            self.glide_at = age - 1000.0;
        }
        let (side, forward) = mover.flow();
        let (side, forward) = (side as f32, forward as f32);
        let up = mover.velocity.y as f32 * 16.0;
        let swing = (mover.swing * PI).sin();
        // A cada 8 a 15 s, um segundo e meio de asas abertas descendo um pouco.
        if age >= self.next_glide {
            self.glide_at = age;
            self.next_glide = age + 160.0 + self.dice.roll() * 140.0;
        }
        let since = (age - self.glide_at) / 30.0;
        self.glide = if (0.0..1.0).contains(&since) {
            (since * PI).sin()
        } else {
            0.0
        };
        let wanted = Vec3::new(
            (-side * 0.9).clamp(-6.0, 6.0),
            (up * 0.8).clamp(-4.0, 5.0) + self.glide * 1.4,
            (forward * 0.9 + turn * 0.18).clamp(-6.0, 7.0) - swing * 3.0,
        );
        let mut left = ticks;
        while left > 0.0 {
            let h = left.min(1.0);
            self.speed += ((wanted - self.at) * 0.09 - self.speed * 0.5) * h;
            self.at += self.speed * h;
            left -= 1.0;
        }
        let fast = (self.speed.length() * 0.6).min(0.4);
        let beat = (0.46 + fast) * (1.0 - self.glide * 0.7) * ticks;
        self.phase = (self.phase + beat) % (PI * 2000.0);
        if age >= self.next_blink {
            self.blink_until = age + 2.5;
            self.next_blink = age + 60.0 + self.dice.roll() * 100.0;
        }
        if age >= self.next_twitch {
            self.twitch_at = age;
            self.twitch_left = self.dice.roll() >= 0.5;
            self.next_twitch = age + 40.0 + self.dice.roll() * 80.0;
        }
    }

    pub(super) fn draw(
        &self,
        out: &mut Vec<Piece>,
        model: Option<&mut PetModel>,
        shoulder: (f32, f32),
        age: f32,
        mover: &Mover3,
    ) {
        let Some(model) = model else { return };
        let since = (self.age - self.twitch_at) / 6.0;
        let twitch = if (0.0..1.0).contains(&since) {
            (since * PI).sin() * 24.0
        } else {
            0.0
        };
        let (left, right) = if self.twitch_left {
            (twitch, 0.0)
        } else {
            (0.0, -twitch)
        };
        let glide = self.glide;
        model.reset();
        model.show("eyes", self.age >= self.blink_until);
        let mut turn = |name: &str, x: f32, y: f32, z: f32| {
            model.rotate(name, f64::from(x), f64::from(y), f64::from(z));
        };
        turn(
            "head",
            mover.head_pitch * 0.45 + (age * 0.05 + 1.0).sin() * 4.0,
            mover.head_yaw * 0.5 + (age * 0.031).sin() * 14.0,
            (age * 0.021).sin() * 9.0,
        );
        let ears = -(self.speed.length() * 30.0).clamp(0.0, 28.0);
        turn("ear_l", ears, 0.0, left);
        turn("ear_r", ears, 0.0, right);
        let feet = (self.phase * 0.5).sin() * 6.0 + (self.speed.z * 40.0).clamp(-25.0, 25.0);
        turn("feet", feet, 0.0, 0.0);

        let bob = (self.phase - 1.2).sin() * 0.45 * (1.0 - glide);
        let place = Vec3::new(
            shoulder.0 + 10.0 + self.at.x,
            shoulder.1 - 8.5 + self.at.y + bob,
            2.0 + self.at.z,
        );
        let lean = 16.0 + (-self.speed.z * 40.0).clamp(-10.0, 25.0) - glide * 8.0;
        let matrix = Mat4::from_translation(place * PIXEL)
            * Mat4::from_rotation_y((mover.head_yaw * 0.25 - 8.0).to_radians())
            * Mat4::from_rotation_z((self.speed.x * 45.0).clamp(-30.0, 30.0).to_radians())
            * Mat4::from_rotation_x(lean.to_radians())
            * Mat4::from_scale(Vec3::splat(SCALE * PIXEL));
        model.draw(out, PieceKind::Whole, matrix, art::BAT);
        self.wings(out, matrix);
    }

    /// As duas asas de membrana, presas nos ombros e deitadas para trás.
    fn wings(&self, out: &mut Vec<Piece>, matrix: Mat4) {
        let (phase, glide) = (self.phase, self.glide);
        let amp = 38.0 * (1.0 - glide * 0.85);
        let fold = 0.24 * phase.cos().max(0.0).powf(1.5) * (1.0 - glide);
        let faces = wings::shape(
            WingKind::Membrane,
            Joints {
                fold,
                shoulder: Vec2::new(4.0 + phase.sin() * amp, 8.0 + (phase - 0.4).sin() * 6.0),
                elbow: Vec2::new((phase - 0.7).sin() * amp * 0.45, -fold * 62.0),
                wrist: Vec2::new((phase - 1.4).sin() * amp * 0.6, -fold * 38.0),
                billow: 0.3 + 0.7 * (-phase.cos()).max(0.0),
                bend: 5.0 + (phase - 0.9).cos() * 12.0,
            },
        );
        let (sin, cos) = WING_TILT.to_radians().sin_cos();
        for side in [1.0, -1.0] {
            for (corners, uv) in &faces {
                let corners = corners.map(|p| {
                    let (x, y, z) = (
                        side * (SHOULDER.x + p.x * WING_UNIT),
                        -p.y * WING_UNIT,
                        p.z * WING_UNIT,
                    );
                    let p = Vec3::new(
                        x,
                        y * cos - z * sin + SHOULDER.y,
                        y * sin + z * cos + SHOULDER.z,
                    );
                    matrix.transform_point3(p)
                });
                let normal = (corners[1] - corners[0]).cross(corners[2] - corners[0]);
                out.push(Piece {
                    corners,
                    normal: normal.normalize_or_zero() * side,
                    uv: uv.map(|uv| on_sheet(art::BAT_WINGS, uv.to_array())),
                    ..Piece::new(PieceKind::Whole)
                });
            }
        }
    }
}
