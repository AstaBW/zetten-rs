//! As poses dos emotes: Groove, Pose Dramática, Hmph, Rei da Dança e Monstro da Aura.
//!
//! Arquivo gerado a partir do Java por `tools/zetten/java2rs.mjs`: mude lá e rode de novo.

#![allow(
    clippy::all,
    clippy::pedantic,
    clippy::nursery,
    clippy::restriction,
    dead_code,
    unused_assignments,
    unused_labels,
    unused_mut,
    unused_parens,
    unused_variables
)]

pub const HEAD_X: i32 = 0;
pub const HEAD_Y: i32 = 1;
pub const HEAD_Z: i32 = 2;
pub const BODY_X: i32 = 3;
pub const BODY_Y: i32 = 4;
pub const BODY_Z: i32 = 5;
pub const R_ARM_X: i32 = 6;
pub const R_ARM_Y: i32 = 7;
pub const R_ARM_Z: i32 = 8;
pub const L_ARM_X: i32 = 9;
pub const L_ARM_Y: i32 = 10;
pub const L_ARM_Z: i32 = 11;
pub const R_LEG_X: i32 = 12;
pub const R_LEG_Z: i32 = 13;
pub const L_LEG_X: i32 = 14;
pub const L_LEG_Z: i32 = 15;
pub const BOB: i32 = 16;
pub const LEAN: i32 = 17;
pub const BEND: i32 = 18;
pub const R_LEG_Y: i32 = 19;
pub const L_LEG_Y: i32 = 20;
pub const LIFT: i32 = 21;
pub const R_ELBOW_X: i32 = 22;
pub const R_ELBOW_Z: i32 = 23;
pub const L_ELBOW_X: i32 = 24;
pub const L_ELBOW_Z: i32 = 25;
pub const R_KNEE_X: i32 = 26;
pub const R_KNEE_Z: i32 = 27;
pub const L_KNEE_X: i32 = 28;
pub const L_KNEE_Z: i32 = 29;
pub const TILT: i32 = 30;
pub const TURN: i32 = 31;
pub const SHIFT: i32 = 32;
pub const FLIP: i32 = 33;
pub const SIZE: i32 = 34;
pub const POSE_SECONDS: f64 = 7.5;
pub const HMPH_SECONDS: f64 = 6.6;
pub const KING_SECONDS: f64 = 13.4;
pub const AURA_SECONDS: f64 = 16.5;
pub const BEAT: f64 = 0.5;
pub const BEATS: f64 = 16.0;
pub const FADE: f64 = 0.35;
pub const HMPH_AT: &'static [f64] = &[0.0, 2.2, 3.05, 3.6];
pub const KING_AT: &'static [f64] = &[0.0, 1.77, 3.03, 4.23, 5.77, 7.63, 9.8, 11.57];
pub const KING_PULSE: f64 = 0.4;
pub const CROWN_AT: f64 = 3.08;
pub const STAIR_RISE: f64 = 6.0;
pub const STAIR_RUN: f64 = 10.0;
pub const CLIMB_AT: f64 = 0.9;
pub const CLIMB_END: f64 = 15.5;
pub const STEP_TIME: f64 = 0.5;
pub const FIRST_STEP: f64 = 1.2;
pub const LEG: f64 = 12.0;
pub const STRIDE: f64 = 0.4297754313045277;
pub const STRIDE_UP: f64 = 1.0912878853642858;
pub const G_SHOW: i32 = 0;
pub const G_BOB: i32 = 1;
pub const G_HEAD_X: i32 = 2;
pub const G_HEAD_Y: i32 = 3;
pub const G_HEAD_Z: i32 = 4;
pub const G_ARM: i32 = 5;
pub const G_SIZE: i32 = 6;

#[derive(Debug, Clone)]
pub struct Emotes {}

impl Emotes {
    pub fn new() -> Self {
        Self {}
    }

    pub fn groove(mut t: f64, mut out: &mut [f64]) {
        let mut b: f64 = (t / BEAT);
        let mut sec: i32 = i32::min(3, ((b / 4.0) as i32));
        Self::section(sec, b, &mut *out);
        let mut w: f64 = Self::smooth(((b - (f64::from(sec) * 4.0)) / 0.6));
        if ((sec > 0) && (w < 1.0)) {
            let mut prev: Vec<f64> = vec![0.0; (SIZE) as usize];
            Self::section((sec - 1), b, &mut prev);
            for i in (0..SIZE) {
                out[(i) as usize] =
                    (prev[(i) as usize] + ((out[(i) as usize] - prev[(i) as usize]) * w));
            }
        }
    }

    pub fn section(mut sec: i32, mut b: f64, mut p: &mut [f64]) {
        p.fill(0.0);
        let mut s: f64 = f64::sin((std::f64::consts::PI * b));
        let mut hit: f64 = f64::abs(s);
        match sec {
            0 => {
                p[(BODY_Y) as usize] = (0.28 * s);
                p[(BODY_Z) as usize] = (0.07 * s);
                p[(HEAD_Y) as usize] = (-0.18 * s);
                p[(HEAD_Z) as usize] = (0.1 * s);
                p[(R_ARM_X) as usize] = -0.25;
                p[(R_ARM_Z) as usize] = 0.8;
                p[(L_ARM_X) as usize] = -0.25;
                p[(L_ARM_Z) as usize] = -0.8;
                p[(R_LEG_Z) as usize] = 0.1;
                p[(L_LEG_Z) as usize] = -0.1;
                p[(R_LEG_X) as usize] = (-0.4 * f64::max(0.0, s));
                p[(L_LEG_X) as usize] = (-0.4 * f64::max(0.0, (-s)));
                p[(BOB) as usize] = (0.8 * hit);
            }
            1 => {
                p[(BODY_Y) as usize] = (0.2 * s);
                p[(HEAD_X) as usize] = (0.15 * hit);
                p[(R_ARM_X) as usize] = (-2.6 + (0.45 * s));
                p[(R_ARM_Z) as usize] = (0.35 + (0.2 * s));
                p[(L_ARM_X) as usize] = (-2.6 - (0.45 * s));
                p[(L_ARM_Z) as usize] = (-0.35 + (0.2 * s));
                p[(R_LEG_X) as usize] = (-0.3 * f64::max(0.0, s));
                p[(L_LEG_X) as usize] = (-0.3 * f64::max(0.0, (-s)));
                p[(BOB) as usize] = (0.9 * hit);
            }
            2 => {
                let mut roll: f64 = ((2.0 * std::f64::consts::PI) * b);
                p[(BODY_X) as usize] = 0.15;
                p[(BODY_Y) as usize] = (0.3 * f64::sin(((std::f64::consts::PI * b) / 2.0)));
                p[(HEAD_X) as usize] = 0.1;
                p[(R_ARM_X) as usize] = (-1.3 + (0.4 * f64::sin(roll)));
                p[(R_ARM_Z) as usize] = -0.35;
                p[(L_ARM_X) as usize] = (-1.3 + (0.4 * f64::sin((roll + std::f64::consts::PI))));
                p[(L_ARM_Z) as usize] = 0.35;
                p[(R_LEG_Z) as usize] = 0.08;
                p[(L_LEG_Z) as usize] = -0.08;
                p[(BOB) as usize] = (1.0 * hit);
            }
            _ => {
                p[(HEAD_X) as usize] = -0.4;
                p[(HEAD_Z) as usize] = -0.08;
                p[(BODY_Z) as usize] = -0.08;
                p[(R_ARM_X) as usize] =
                    (-2.8 - ((0.2 * hit) * (if (b < 15.0) { 1.0 } else { 0.0 })));
                p[(R_ARM_Z) as usize] = 0.3;
                p[(L_ARM_X) as usize] = -0.25;
                p[(L_ARM_Z) as usize] = -0.8;
                p[(L_LEG_X) as usize] = -0.3;
                p[(R_LEG_Z) as usize] = 0.14;
                p[(BOB) as usize] = (if (b < 15.0) { (0.6 * hit) } else { 0.0 });
            }
        }
    }

    pub fn dramatic(mut t: f64, mut p: &mut [f64]) {
        let mut a: Vec<f64> = vec![0.0; (SIZE) as usize];
        let mut b: Vec<f64> = vec![0.0; (SIZE) as usize];
        let mut i: i32 = i32::min(2, ((t / 2.5) as i32));
        let mut local: f64 = (t - (f64::from(i) * 2.5));
        Self::dramatic_pose(i, t, &mut b);
        if (i == 0) {
            a.fill(0.0);
        } else {
            Self::dramatic_pose((i - 1), t, &mut a);
        }
        let mut w: f64 = Self::smooth((local / 0.35));
        for k in (0..SIZE) {
            p[(k) as usize] = (a[(k) as usize] + ((b[(k) as usize] - a[(k) as usize]) * w));
        }
        if (i == 0) {
            for i in 0..(SIZE) as usize {
                p[i] = b[i];
            }
        }
    }

    pub fn dramatic_pose(mut i: i32, mut t: f64, mut p: &mut [f64]) {
        p.fill(0.0);
        let mut breath: f64 = (f64::sin((t * 2.4)) * 0.03);
        match i {
            0 => {
                p[(LEAN) as usize] = 16.0;
                p[(BODY_Y) as usize] = -0.3;
                p[(HEAD_Z) as usize] = 0.25;
                p[(HEAD_X) as usize] = (0.15 + breath);
                p[(HEAD_Y) as usize] = 0.2;
                p[(R_ARM_X) as usize] = -2.45;
                p[(R_ARM_Y) as usize] = -0.55;
                p[(R_ARM_Z) as usize] = -0.25;
                p[(L_ARM_X) as usize] = -0.35;
                p[(L_ARM_Z) as usize] = -0.55;
                p[(R_LEG_X) as usize] = -0.35;
                p[(R_LEG_Z) as usize] = 0.3;
                p[(L_LEG_X) as usize] = 0.15;
                p[(L_LEG_Z) as usize] = -0.32;
                p[(BOB) as usize] = (0.8 + (breath * 4.0));
            }
            1 => {
                p[(LEAN) as usize] = -12.0;
                p[(BODY_Y) as usize] = 0.3;
                p[(HEAD_Z) as usize] = -0.15;
                p[(HEAD_X) as usize] = (-0.2 + breath);
                p[(HEAD_Y) as usize] = -0.15;
                p[(R_ARM_X) as usize] = -2.85;
                p[(R_ARM_Z) as usize] = 0.45;
                p[(L_ARM_X) as usize] = 0.25;
                p[(L_ARM_Z) as usize] = -0.5;
                p[(R_LEG_X) as usize] = -0.2;
                p[(R_LEG_Z) as usize] = 0.38;
                p[(L_LEG_X) as usize] = -0.45;
                p[(L_LEG_Z) as usize] = -0.3;
                p[(BOB) as usize] = (1.4 + (breath * 4.0));
            }
            _ => {
                let mut over: f64 =
                    (f64::sin((f64::min(1.0, ((t - 5.0) / 0.6)) * std::f64::consts::PI)) * 0.2);
                p[(LEAN) as usize] = 5.0;
                p[(BODY_Y) as usize] = -0.38;
                p[(BODY_Z) as usize] = 0.05;
                p[(HEAD_Y) as usize] = 0.3;
                p[(HEAD_X) as usize] = (0.18 + breath);
                p[(R_ARM_X) as usize] = (-1.55 - over);
                p[(R_ARM_Y) as usize] = 0.12;
                p[(L_ARM_X) as usize] = -2.55;
                p[(L_ARM_Y) as usize] = 0.35;
                p[(L_ARM_Z) as usize] = 0.5;
                p[(R_LEG_X) as usize] = -0.28;
                p[(R_LEG_Z) as usize] = 0.12;
                p[(L_LEG_X) as usize] = 0.22;
                p[(L_LEG_Z) as usize] = -0.16;
                p[(BOB) as usize] = (0.5 + (breath * 4.0));
            }
        }
    }

    pub fn hmph(mut t: f64, mut p: &mut [f64]) {
        let mut i: i32 = ((HMPH_AT.len() as i32) - 1);
        while ((i > 0) && (t < HMPH_AT[(i) as usize])) {
            i -= 1;
        }
        let mut b: Vec<f64> = vec![0.0; (SIZE) as usize];
        Self::hmph_pose(i, t, &mut b);
        if (i == 0) {
            for i in 0..(SIZE) as usize {
                p[i] = b[i];
            }
            return;
        }
        let mut a: Vec<f64> = vec![0.0; (SIZE) as usize];
        Self::hmph_pose((i - 1), t, &mut a);
        let mut blend: f64 = (if (i == 2) { 0.18 } else { 0.4 });
        let mut w: f64 = Self::smooth(((t - HMPH_AT[(i) as usize]) / blend));
        for k in (0..SIZE) {
            p[(k) as usize] = (a[(k) as usize] + ((b[(k) as usize] - a[(k) as usize]) * w));
        }
    }

    pub fn crossed(mut p: &mut [f64]) {
        p[(R_ARM_X) as usize] = -1.05;
        p[(R_ARM_Y) as usize] = -0.95;
        p[(R_ARM_Z) as usize] = -0.1;
        p[(L_ARM_X) as usize] = -0.88;
        p[(L_ARM_Y) as usize] = 0.95;
        p[(L_ARM_Z) as usize] = 0.1;
    }

    pub fn hmph_pose(mut i: i32, mut t: f64, mut p: &mut [f64]) {
        p.fill(0.0);
        match i {
            0 => {
                Self::crossed(&mut *p);
                let mut toss: f64 =
                    (f64::sin((f64::min(1.0, (t / 0.5)) * std::f64::consts::PI)) * 0.25);
                let mut shrug: f64 = f64::sin((f64::min(1.0, (t / 0.45)) * std::f64::consts::PI));
                let mut shake: f64 =
                    ((f64::sin((t * 6.0)) * 0.05) * Self::smooth(((t - 0.6) / 0.4)));
                p[(HEAD_Y) as usize] = ((0.7 + toss) + shake);
                p[(HEAD_X) as usize] = (-0.3 - (toss * 0.4));
                p[(HEAD_Z) as usize] = 0.12;
                p[(BODY_Y) as usize] = -0.3;
                p[(BODY_X) as usize] = -0.05;
                p[(BOB) as usize] = (0.6 * shrug);
                let mut tap: f64 = (if (t > 0.6) {
                    f64::max(0.0, f64::sin(((t - 0.6) * 10.0)))
                } else {
                    0.0
                });
                p[(L_LEG_X) as usize] = (-0.25 * tap);
                p[(R_LEG_Z) as usize] = 0.06;
                p[(L_LEG_Z) as usize] = -0.06;
                p[(LEAN) as usize] = -3.0;
            }
            1 => {
                Self::crossed(&mut *p);
                let mut peek: f64 = Self::smooth(((t - 2.2) / 0.7));
                p[(HEAD_Y) as usize] = (0.7 - (0.5 * peek));
                p[(HEAD_X) as usize] = (-0.3 + (0.35 * peek));
                p[(HEAD_Z) as usize] = (-0.3 * peek);
                p[(BODY_Y) as usize] = (-0.3 + (0.15 * peek));
                p[(BODY_X) as usize] = (0.08 * peek);
                p[(LEAN) as usize] = (-3.0 + (6.0 * peek));
                p[(R_LEG_Z) as usize] = 0.06;
                p[(L_LEG_Z) as usize] = -0.06;
            }
            2 => {
                Self::crossed(&mut *p);
                p[(HEAD_Y) as usize] = 0.85;
                p[(HEAD_X) as usize] = -0.15;
                p[(HEAD_Z) as usize] = 0.1;
                p[(BODY_Y) as usize] = -0.35;
                p[(LEAN) as usize] = -2.0;
                p[(R_LEG_Z) as usize] = 0.06;
                p[(L_LEG_Z) as usize] = -0.06;
            }
            _ => {
                let mut u: f64 = (t - 3.6);
                let mut sway: f64 = f64::sin((u * 3.4));
                let mut hop: f64 = f64::abs(f64::sin((u * 6.8)));
                p[(R_ARM_Y) as usize] = 0.3;
                p[(R_ARM_Z) as usize] = 0.85;
                p[(R_ELBOW_Z) as usize] = -1.42;
                p[(L_ARM_Y) as usize] = -0.3;
                p[(L_ARM_Z) as usize] = -0.85;
                p[(L_ELBOW_Z) as usize] = 1.42;
                p[(BODY_X) as usize] = -0.1;
                p[(HEAD_X) as usize] = -0.18;
                p[(HEAD_Y) as usize] = (0.08 * sway);
                p[(HEAD_Z) as usize] = (0.16 * sway);
                p[(BODY_Y) as usize] = (0.06 * sway);
                p[(R_LEG_Z) as usize] = 0.09;
                p[(L_LEG_Z) as usize] = -0.09;
                p[(BOB) as usize] = ((0.45 * hop) * Self::smooth((u / 0.4)));
                p[(LEAN) as usize] = (2.5 * sway);
            }
        }
    }

    pub fn king(mut t: f64, mut p: &mut [f64]) {
        let mut i: i32 = ((KING_AT.len() as i32) - 1);
        while ((i > 0) && (t < KING_AT[(i) as usize])) {
            i -= 1;
        }
        Self::king_pose(i, t, &mut *p);
        if (i == 0) {
            return;
        }
        let mut w: f64 = Self::smooth(((t - KING_AT[(i) as usize]) / 0.28));
        if (w >= 1.0) {
            return;
        }
        let mut a: Vec<f64> = vec![0.0; (SIZE) as usize];
        Self::king_pose((i - 1), t, &mut a);
        for k in (0..SIZE) {
            p[(k) as usize] = (a[(k) as usize] + ((p[(k) as usize] - a[(k) as usize]) * w));
        }
    }

    pub fn sin(mut x: f64) -> f64 {
        return f64::sin(x);
    }

    pub fn king_pose(mut i: i32, mut t: f64, mut p: &mut [f64]) {
        p.fill(0.0);
        let mut u: f64 = (t / KING_PULSE);
        let mut s: f64 = Self::sin((std::f64::consts::PI * u));
        let mut hit: f64 = f64::abs(s);
        match i {
            0 => {
                p[(R_ARM_X) as usize] = (-0.95 - (0.42 * s));
                p[(L_ARM_X) as usize] = (-0.95 + (0.42 * s));
                p[(R_ARM_Y) as usize] = -0.3;
                p[(L_ARM_Y) as usize] = 0.3;
                p[(R_ARM_Z) as usize] = 0.12;
                p[(L_ARM_Z) as usize] = -0.12;
                p[(BODY_Y) as usize] = (0.2 * s);
                p[(HEAD_X) as usize] = ((0.1 * hit) - 0.05);
                p[(HEAD_Y) as usize] = (-0.12 * s);
                p[(HEAD_Z) as usize] = (0.06 * s);
                p[(R_LEG_X) as usize] = (-0.18 * f64::max(0.0, s));
                p[(L_LEG_X) as usize] = (-0.18 * f64::max(0.0, (-s)));
                p[(BOB) as usize] = (0.75 * hit);
                p[(LEAN) as usize] = (2.0 * s);
            }
            1 => {
                p[(BODY_Y) as usize] = (0.24 * s);
                p[(BODY_Z) as usize] = (0.06 * s);
                p[(BODY_X) as usize] = (-0.08 * hit);
                p[(R_ARM_X) as usize] = (-0.35 - (0.3 * f64::max(0.0, s)));
                p[(L_ARM_X) as usize] = (-0.35 - (0.3 * f64::max(0.0, (-s))));
                p[(R_ARM_Z) as usize] = (0.38 + (0.1 * hit));
                p[(L_ARM_Z) as usize] = (-0.38 - (0.1 * hit));
                p[(HEAD_X) as usize] = -0.08;
                p[(HEAD_Y) as usize] = (-0.1 * s);
                p[(HEAD_Z) as usize] = (0.04 * s);
                p[(R_LEG_Z) as usize] = 0.08;
                p[(L_LEG_Z) as usize] = -0.08;
                p[(BOB) as usize] = (0.5 * hit);
            }
            2 => {
                let mut r: f64 = (((2.0 * std::f64::consts::PI) * t) / 0.8);
                p[(HEAD_X) as usize] = -0.75;
                p[(HEAD_Y) as usize] = (0.1 * Self::sin((t * 2.6)));
                p[(HEAD_Z) as usize] = 0.12;
                p[(R_ARM_X) as usize] = (-1.3 + (0.2 * Self::sin(r)));
                p[(L_ARM_X) as usize] = (-1.3 + (0.2 * Self::sin((r + std::f64::consts::PI))));
                p[(R_ARM_Y) as usize] = (-0.55 + (0.08 * f64::cos(r)));
                p[(L_ARM_Y) as usize] = (0.55 - (0.08 * f64::cos(r)));
                p[(BODY_X) as usize] = -0.04;
                p[(BODY_Y) as usize] = (0.08 * s);
                p[(BEND) as usize] = -0.1;
                p[(BOB) as usize] = (0.35 * hit);
                p[(LEAN) as usize] = (2.5 * Self::sin((t * 2.6)));
            }
            3 => {
                p[(HEAD_X) as usize] = (-0.62 + (0.05 * hit));
                p[(HEAD_Z) as usize] = (0.14 * s);
                p[(R_ARM_X) as usize] = (-1.72 + (0.14 * s));
                p[(R_ARM_Y) as usize] = -0.85;
                p[(R_ARM_Z) as usize] = -0.05;
                p[(L_ARM_X) as usize] = (-1.52 - (0.14 * s));
                p[(L_ARM_Y) as usize] = 0.85;
                p[(L_ARM_Z) as usize] = 0.05;
                p[(BODY_Y) as usize] = (0.16 * s);
                p[(BEND) as usize] = -0.12;
                p[(LEAN) as usize] = (4.0 * Self::sin(((std::f64::consts::PI * u) / 2.0)));
                p[(R_LEG_Z) as usize] = 0.06;
                p[(L_LEG_Z) as usize] = -0.06;
                p[(BOB) as usize] = (0.4 * hit);
            }
            4 => {
                let mut l: f64 = (t - KING_AT[4]);
                let mut up: f64 = Self::smooth(((l - 1.15) / 0.5));
                let mut sw: f64 = (Self::sin(((std::f64::consts::PI * l) / 0.62)) * (1.0 - up));
                let mut laugh: f64 = (Self::sin((t * 23.0)) * 0.05);
                p[(BEND) as usize] = ((0.5 * (1.0 - up)) - (0.12 * up));
                p[(HEAD_X) as usize] = (((0.3 * (1.0 - up)) - (0.55 * up)) + laugh);
                p[(HEAD_Y) as usize] = (0.15 * sw);
                p[(R_ARM_X) as usize] = ((-p[(BEND) as usize]) - 0.28);
                p[(L_ARM_X) as usize] = ((-p[(BEND) as usize]) - 0.28);
                p[(R_ARM_Z) as usize] = ((0.55 * sw) + (0.25 * up));
                p[(L_ARM_Z) as usize] = ((0.55 * sw) - (0.25 * up));
                p[(BODY_Y) as usize] = (0.22 * sw);
                p[(LEAN) as usize] = (3.0 * sw);
                p[(R_LEG_Z) as usize] = 0.1;
                p[(L_LEG_Z) as usize] = -0.1;
                p[(BOB) as usize] = (0.5 * f64::abs(Self::sin((t * 11.5))));
            }
            5 => {
                let mut l: f64 = (t - KING_AT[5]);
                let mut back: f64 = Self::smooth(((l - 0.35) / 0.6));
                p[(BEND) as usize] = ((0.28 * (1.0 - back)) - (0.38 * back));
                p[(HEAD_X) as usize] =
                    (((0.25 * (1.0 - back)) - (0.6 * back)) + (0.07 * Self::sin((t * 21.0))));
                p[(HEAD_Z) as usize] = (0.1 * Self::sin((t * 3.0)));
                p[(R_ARM_X) as usize] = (((-p[(BEND) as usize]) - 0.45) + (0.4 * s));
                p[(L_ARM_X) as usize] = (((-p[(BEND) as usize]) - 0.45) - (0.4 * s));
                p[(R_ARM_Z) as usize] = 0.12;
                p[(L_ARM_Z) as usize] = -0.12;
                p[(BODY_Y) as usize] = (0.18 * s);
                p[(R_LEG_X) as usize] = (-0.12 * f64::max(0.0, s));
                p[(L_LEG_X) as usize] = (-0.12 * f64::max(0.0, (-s)));
                p[(LEAN) as usize] = (4.0 * Self::sin(((std::f64::consts::PI * l) / 1.1)));
                p[(BOB) as usize] = (0.45 * f64::abs(Self::sin((t * 10.5))));
            }
            6 => {
                let mut l: f64 = (t - KING_AT[6]);
                let mut raise: f64 = Self::smooth((l / 0.55));
                let mut point: f64 = Self::smooth(((l - 1.15) / 0.28));
                let mut wave: f64 =
                    (Self::sin((((2.0 * std::f64::consts::PI) * l) / 0.85)) * (1.0 - point));
                let mut over: f64 = (Self::sin(
                    (f64::min(1.0, f64::max(0.0, ((l - 1.15) / 0.5))) * std::f64::consts::PI),
                ) * 0.18);
                let mut wag: f64 = (if (l > 1.45) {
                    (Self::sin(((l - 1.45) * 13.0)) * 0.08)
                } else {
                    0.0
                });
                let mut up_x: f64 = (-0.2 - (2.5 * raise));
                p[(R_ARM_X) as usize] = ((up_x * (1.0 - point)) + (((-1.5 - over) + wag) * point));
                p[(R_ARM_Y) as usize] = (-0.18 * point);
                p[(R_ARM_Z) as usize] = ((0.28 + (0.24 * wave)) * (1.0 - point));
                p[(L_ARM_X) as usize] = -0.2;
                p[(L_ARM_Z) as usize] = -0.12;
                p[(HEAD_X) as usize] = ((-0.55 * (1.0 - point)) + (0.02 * point));
                p[(HEAD_Y) as usize] = (-0.12 * (1.0 - point));
                p[(HEAD_Z) as usize] = ((-0.1 * wave) + (0.08 * point));
                p[(BODY_Z) as usize] = (0.05 * wave);
                p[(LEAN) as usize] = (3.0 * wave);
                p[(BEND) as usize] = ((-0.06 * (1.0 - point)) + (0.08 * point));
                p[(BOB) as usize] = (0.3 * hit);
            }
            _ => {
                let mut l: f64 = (t - KING_AT[7]);
                let mut down: f64 = Self::smooth((l / 1.5));
                let mut push: f64 = ((Self::sin((((2.0 * std::f64::consts::PI) * l) / 0.5))
                    * 0.16)
                    * (1.0 - Self::smooth(((l - 1.4) / 0.3))));
                let mut shrug: f64 = Self::smooth(((l - 1.35) / 0.35));
                p[(R_ARM_X) as usize] = ((-2.2 + (1.45 * down)) + push);
                p[(R_ARM_Y) as usize] = ((-0.4 * (1.0 - down)) - 0.1);
                p[(R_ARM_Z) as usize] = (0.1 + (0.3 * shrug));
                p[(L_ARM_X) as usize] = (-0.25 - (0.15 * shrug));
                p[(L_ARM_Z) as usize] = (-0.15 - (0.3 * shrug));
                p[(HEAD_X) as usize] = ((-0.45 * (1.0 - down)) + (0.12 * down));
                p[(HEAD_Y) as usize] = (-0.1 * down);
                p[(HEAD_Z) as usize] = (0.15 * down);
                p[(BEND) as usize] = (0.1 * down);
                p[(R_LEG_Z) as usize] = 0.08;
                p[(L_LEG_Z) as usize] = -0.08;
                p[(BOB) as usize] = (((0.25 * hit) * (1.0 - down)) + (1.1 * down));
            }
        }
    }

    pub fn crown_at() -> f64 {
        return CROWN_AT;
    }

    pub fn back_out(mut x: f64) -> f64 {
        if (x <= 0.0) {
            return 0.0;
        }
        if (x >= 1.0) {
            return 1.0;
        }
        let mut c1: f64 = 1.70158;
        let mut c3: f64 = (c1 + 1.0);
        let mut y: f64 = (x - 1.0);
        return ((1.0 + (((c3 * y) * y) * y)) + ((c1 * y) * y));
    }

    pub fn steps(mut t: f64) -> f64 {
        return ((t - FIRST_STEP) / STEP_TIME);
    }

    pub fn climbed(mut t: f64) -> f64 {
        return (10.0 * Self::smooth(((t - FIRST_STEP) / 1.3)));
    }

    pub fn aura(mut t: f64, mut p: &mut [f64]) {
        let mut in_: f64 = Self::smooth(((t - CLIMB_AT) / 0.3));
        let mut out: f64 = Self::smooth(((t - CLIMB_END) / 0.4));
        let mut w: f64 = (in_ * (1.0 - out));
        Self::standing(t, &mut *p);
        if (w <= 0.0) {
            return;
        }
        let mut c: Vec<f64> = vec![0.0; (SIZE) as usize];
        Self::climbing(t, &mut c);
        for k in (0..SIZE) {
            p[(k) as usize] += ((c[(k) as usize] - p[(k) as usize]) * w);
        }
    }

    pub fn standing(mut t: f64, mut p: &mut [f64]) {
        p.fill(0.0);
        let mut up: f64 = Self::smooth(((t - 0.55) / 0.35));
        p[(BEND) as usize] = (0.16 * (1.0 - up));
        p[(HEAD_X) as usize] = ((0.42 * (1.0 - up)) - (0.2 * up));
        p[(HEAD_Y) as usize] = (0.3 * up);
        p[(L_ARM_X) as usize] = ((-p[(BEND) as usize]) + 0.05);
        p[(R_ARM_X) as usize] = p[(L_ARM_X) as usize];
        p[(R_ARM_Z) as usize] = 0.09;
        p[(L_ARM_Z) as usize] = -0.09;
        p[(R_LEG_Z) as usize] = 0.04;
        p[(L_LEG_Z) as usize] = -0.04;
    }

    pub fn climbing(mut t: f64, mut p: &mut [f64]) {
        p.fill(0.0);
        let mut u: f64 = Self::steps(t);
        let mut n: i32 = ((f64::floor(u)) as i32);
        let mut q: f64 = (u - f64::from(n));
        let mut push: f64 = Self::smooth((q / 0.7));
        p[(LIFT) as usize] =
            (((Self::climbed(t) - (STAIR_RISE / 2.0)) - STRIDE_UP) + (STAIR_RISE * (push - q)));
        let mut hold: f64 = f64::asin((((0.5 - q) * STAIR_RUN) / LEG));
        let mut hold_up: f64 =
            (((STAIR_RISE + STRIDE_UP) - (STAIR_RISE * push)) - (LEG * (1.0 - f64::cos(hold))));
        let mut arc: f64 =
            (Self::sin((std::f64::consts::PI * q)) * Self::sin((std::f64::consts::PI * q)));
        let mut swing: f64 = (((-STRIDE) + ((2.0 * STRIDE) * Self::smooth(q))) + (0.62 * arc));
        let mut swing_up: f64 = ((STAIR_RISE * Self::smooth((q / 0.62))) + (0.8 * arc));
        let mut right: bool = ((n & 1) == 0);
        p[(if right { R_LEG_X } else { L_LEG_X }) as usize] = (-hold);
        p[(if right { R_LEG_Y } else { L_LEG_Y }) as usize] = (-hold_up);
        p[(if right { L_LEG_X } else { R_LEG_X }) as usize] = (-swing);
        p[(if right { L_LEG_Y } else { R_LEG_Y }) as usize] = (-swing_up);
        p[(R_LEG_Z) as usize] = 0.03;
        p[(L_LEG_Z) as usize] = -0.03;
        let mut k: f64 = Self::snap(Self::sin((std::f64::consts::PI * (u - 0.08))));
        p[(R_ARM_X) as usize] = (-0.5 - (1.08 * k));
        p[(L_ARM_X) as usize] = (-0.5 + (1.08 * k));
        p[(R_ARM_Y) as usize] = (-0.22 * f64::max(0.0, k));
        p[(L_ARM_Y) as usize] = (0.22 * f64::max(0.0, (-k)));
        p[(R_ARM_Z) as usize] = (0.1 + (0.2 * f64::max(0.0, (-k))));
        p[(L_ARM_Z) as usize] = (-0.1 - (0.2 * f64::max(0.0, k)));
        p[(BODY_Y) as usize] = (-0.26 * k);
        p[(HEAD_Y) as usize] = (0.3 + (0.22 * k));
        p[(BEND) as usize] = (0.2 + (0.06 * Self::sin((std::f64::consts::PI * q))));
        p[(HEAD_X) as usize] = (-0.34 + (0.06 * Self::sin((std::f64::consts::PI * q))));
        p[(HEAD_Z) as usize] = (0.05 * k);
        p[(LEAN) as usize] = (1.8 * k);
    }

    pub fn snap(mut s: f64) -> f64 {
        return (s * (1.5 - ((0.5 * s) * s)));
    }

    pub fn stairs_at(mut t: f64, mut s: &mut [f64]) {
        s[0] = (Self::steps(t) - 0.5);
        s[1] = Self::climbed(t);
        s[2] = (Self::smooth(((t - 0.6) / 0.5)) * (1.0 - Self::smooth(((t - CLIMB_END) / 0.45))));
    }

    pub fn flash_at(mut t: f64) -> f64 {
        if ((t < FIRST_STEP) || (t > (CLIMB_END + 0.2))) {
            return 0.0;
        }
        let mut x: f64 = ((t - FIRST_STEP) % 2.0);
        let mut first: f64 = (if (x < 0.03) {
            (x / 0.03)
        } else {
            (1.0 - Self::smooth(((x - 0.03) / 0.12)))
        });
        let mut second: f64 = (if (x < 0.2) {
            0.0
        } else {
            (if (x < 0.23) {
                ((x - 0.2) / 0.03)
            } else {
                (1.0 - Self::smooth(((x - 0.23) / 0.45)))
            })
        });
        return f64::max((first * 0.75), second);
    }

    pub fn giant_at(mut t: f64, mut g: &mut [f64]) {
        let mut u: f64 = (Self::steps(t) - 0.2);
        let mut going: f64 = (Self::smooth(((t - FIRST_STEP) / 0.5))
            * (1.0 - Self::smooth(((t - CLIMB_END) / 0.4))));
        let mut since: f64 = ((t - FIRST_STEP) % 2.0);
        let mut before: f64 = (f64::max(
            Self::smooth(((since - 1.15) / 0.3)),
            (if (t > (FIRST_STEP + 2.0)) {
                (1.0 - Self::smooth((since / 0.3)))
            } else {
                0.0
            }),
        ) * going);
        g[(G_SHOW) as usize] =
            (Self::smooth(((t - 0.35) / 0.9)) * (1.0 - Self::smooth(((t - CLIMB_END) / 0.6))));
        g[(G_BOB) as usize] = (((((1.3 * Self::sin((std::f64::consts::PI * u)))
            * Self::sin((std::f64::consts::PI * u)))
            * going)
            + (0.6 * Self::sin((t * 1.7))))
            + ((0.35 * Self::sin((t * 24.0))) * before));
        g[(G_HEAD_X) as usize] = (((0.05 + (0.03 * Self::sin((t * 1.3))))
            + ((0.03 * Self::sin((t * 24.0))) * before))
            - (0.08 * before));
        g[(G_HEAD_Y) as usize] = (0.1 * Self::sin((t * 0.9)));
        g[(G_HEAD_Z) as usize] = ((0.07 * Self::sin((t * 1.15)))
            + ((0.05 * Self::sin((std::f64::consts::PI * u))) * going));
        g[(G_ARM) as usize] = ((0.07 * Self::sin((std::f64::consts::PI * u))) * going);
    }

    pub fn smooth(mut x: f64) -> f64 {
        if (x <= 0.0) {
            return 0.0;
        }
        if (x >= 1.0) {
            return 1.0;
        }
        return ((x * x) * (3.0 - (2.0 * x)));
    }
}
