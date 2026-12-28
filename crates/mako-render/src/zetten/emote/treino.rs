//! As poses do Treino 5x30.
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

use super::{despertar, emotes, passinho};

pub const SECONDS: f64 = 12.4;
pub const BEAT: f64 = 0.5594;
pub const FIRST: f64 = 0.055;
pub const PLANK: f64 = 0.8;
pub const KNEES: f64 = 7.05;
pub const KNEEL: f64 = 12.9;
pub const RISE: f64 = 19.75;
pub const FINAL: f64 = 20.6;
pub const END: f64 = 21.6;
pub const SCALE: f64 = 0.9375;
pub const LIE: &'static [&'static [f64]] = &[&[0.2, 0.0], &[0.8, 1.0], &[6.8, 1.0], &[7.4, 0.0]];
pub const LEAN: &'static [&'static [f64]] =
    &[&[6.8, 0.0], &[7.4, 1.0], &[12.55, 1.0], &[13.15, 0.0]];
pub const KNEE: &'static [&'static [f64]] =
    &[&[6.8, 0.0], &[7.4, 1.0], &[19.75, 1.0], &[20.3, 0.0]];
pub const PLANT: &'static [&'static [f64]] =
    &[&[0.1, 0.0], &[0.5, 1.0], &[12.45, 1.0], &[12.75, 0.0]];
pub const DROP: &'static [&'static [f64]] = &[
    &[-0.1, 0.3],
    &[0.35, 4.0],
    &[0.8, 0.0],
    &[19.75, 0.0],
    &[20.1, 4.0],
    &[20.6, 0.8],
    &[22.1, 0.8],
];
pub const TORSO: &'static [&'static [f64]] = &[
    &[-0.1, 0.05],
    &[0.35, 0.8],
    &[0.8, 0.0],
    &[12.9, 0.0],
    &[13.2, -0.05],
    &[19.6, -0.05],
    &[20.1, 0.35],
    &[20.6, -0.1],
    &[22.1, -0.1],
];
pub const SIDE: &'static [&'static [f64]] = &[
    &[-0.1, 0.0],
    &[0.8, -1.4],
    &[6.8, -0.95],
    &[10.0, 0.0],
    &[12.6, 1.05],
    &[13.6, 1.25],
    &[17.2, 0.1],
    &[19.7, -0.3],
    &[20.6, 0.0],
    &[22.1, 0.0],
];
pub const LOOK: &'static [&'static [f64]] = &[
    &[-0.1, 0.1, 0.0, 0.0],
    &[0.35, -0.3, 0.0, 0.0],
    &[0.8, -0.72, 0.0, 0.0],
    &[6.8, -0.72, 0.0, 0.0],
    &[7.4, -0.8, 0.0, 0.0],
    &[12.5, -0.8, 0.0, 0.0],
    &[13.15, 0.05, 0.0, 0.0],
    &[19.6, 0.05, 0.0, 0.0],
    &[20.1, -0.2, 0.0, 0.0],
    &[20.6, 0.0, 0.3, 0.06],
    &[21.2, 0.0, 0.3, 0.06],
    &[21.45, 0.0, -0.3, -0.06],
    &[22.1, 0.0, -0.3, -0.06],
];
pub const HAND: &'static [&'static [f64]] = &[
    &[-0.1, 6.2, 11.5, -0.4, 0.4, 0.0, 1.0],
    &[0.4, 4.6, 11.0, -4.6, 0.8, 0.0, 0.6],
    &[12.4, 5.4, 9.0, -4.6, 0.9, 0.0, 0.5],
    &[13.05, 5.7, 9.4, -1.7, 1.0, 0.0, 0.4],
    &[19.8, 5.7, 9.4, -1.7, 1.0, 0.0, 0.4],
    &[20.2, 10.4, 4.0, -3.4, 0.9, 0.3, 0.3],
    &[20.6, 10.2, -4.4, -0.8, 1.0, 0.6, 0.0],
    &[20.8, 10.2, -4.4, -0.8, 1.0, 0.6, 0.0],
    &[20.95, 9.1, -4.9, -1.8, 1.0, 0.55, 0.0],
    &[21.25, 10.2, -4.4, -0.8, 1.0, 0.6, 0.0],
    &[21.45, 9.1, -4.9, -1.8, 1.0, 0.55, 0.0],
    &[21.75, 10.2, -4.4, -0.8, 1.0, 0.6, 0.0],
    &[22.1, 10.2, -4.4, -0.8, 1.0, 0.6, 0.0],
];
pub const UPPER: f64 = 4.0;
pub const FORE: f64 = 6.0;
pub const HALF_LEG: f64 = 6.0;

#[derive(Debug, Clone)]
pub struct Treino {}

impl Treino {
    pub fn new() -> Self {
        Self {}
    }

    pub fn beat(mut t: f64) -> f64 {
        return ((t - FIRST) / BEAT);
    }

    pub fn pose(mut t: f64, mut p: &mut [f64]) {
        p.fill(0.0);
        let mut b: f64 = Self::beat(t);
        let mut breath: f64 = f64::sin((t * 2.4));
        let mut late: f64 = (b - 0.06);
        let mut press: f64 = Self::press(b);
        let mut lie: f64 = Self::track(LIE, b);
        let mut knees: f64 = Self::track(LEAN, b);
        let mut folded: f64 = Self::track(KNEE, b);
        let mut upright: f64 =
            ((folded * (1.0 - knees)) * emotes::Emotes::smooth(((b - 12.9) / 0.3)));
        let mut flex: f64 = emotes::Emotes::smooth(((b - 20.6) / 0.2));
        let mut crunch: f64 = (upright * press);
        let mut twist: f64 = f64::sin((std::f64::consts::PI * b));
        let mut drop: f64 = Self::track(DROP, b);
        let mut f: f64 = ((lie * Self::lying((9.6 - (2.2 * press))))
            + (knees * Self::kneeling((9.0 - (3.0 * press)))));
        p[(emotes::BEND) as usize] = ((Self::track(TORSO, b) + (0.36 * crunch))
            + ((0.016 * breath) * ((1.0 - lie) - knees)));
        p[(emotes::TURN) as usize] = Self::track(SIDE, b);
        p[(emotes::FLIP) as usize] = f;
        p[(emotes::BODY_Y) as usize] = ((0.42 * upright) * twist);
        p[(emotes::HEAD_X) as usize] = ((despertar::Despertar::track(LOOK, late, 1)
            + ((0.1 * (lie + knees)) * press))
            + (0.12 * crunch));
        p[(emotes::HEAD_Y) as usize] =
            (despertar::Despertar::track(LOOK, late, 2) - ((0.2 * upright) * twist));
        p[(emotes::HEAD_Z) as usize] = despertar::Despertar::track(LOOK, late, 3);
        for i in ((-1)..=1).step_by(2) {
            let mut leg: i32 = (if (i < 0) {
                emotes::R_LEG_X
            } else {
                emotes::L_LEG_X
            });
            let mut leg_z: i32 = (if (i < 0) {
                emotes::R_LEG_Z
            } else {
                emotes::L_LEG_Z
            });
            let mut knee: i32 = (if (i < 0) {
                emotes::R_KNEE_X
            } else {
                emotes::L_KNEE_X
            });
            passinho::Passinho::leg(
                &mut *p,
                i,
                (f64::from(i)
                    * ((2.6 + (1.2 * lie)) + (1.2 * emotes::Emotes::smooth(((b - 19.8) / 0.5))))),
                0.0,
                0.0,
                ((12.0 - drop) + (2.0 * lie)),
                (0.3 + (0.5 * emotes::Emotes::smooth((drop / 4.4)))),
            );
            p[(leg) as usize] *= (1.0 - folded);
            p[(leg_z) as usize] += (((f64::from((-i)) * 0.12) - p[(leg_z) as usize]) * folded);
            p[(knee) as usize] +=
                ((((std::f64::consts::PI / 2.0) - f) - p[(knee) as usize]) * folded);
            p[(knee + 1) as usize] *= (1.0 - folded);
        }
        let mut low: f64 = f64::max(
            Self::leg_below(&*p, emotes::R_LEG_X, emotes::R_LEG_Z, emotes::R_KNEE_X, f),
            Self::leg_below(&*p, emotes::L_LEG_X, emotes::L_LEG_Z, emotes::L_KNEE_X, f),
        );
        p[(emotes::LIFT) as usize] = ((low - 12.0) * SCALE);
        p[(emotes::SHIFT) as usize] =
            ((((5.4 * lie) + (3.2 * knees)) * f64::sin(p[(emotes::TURN) as usize])) * SCALE);
        let mut lean: f64 = (f + p[(emotes::BEND) as usize]);
        let mut cl: f64 = f64::cos(lean);
        let mut sl: f64 = f64::sin(lean);
        let mut plant: f64 = Self::track(PLANT, b);
        let mut cb: f64 = f64::cos(p[(emotes::BODY_Y) as usize]);
        let mut sb: f64 = f64::sin(p[(emotes::BODY_Y) as usize]);
        let mut high: f64 = (low + (10.0 * cl));
        let mut ahead: f64 = (4.6 - (3.0 * knees));
        let mut down = [0.0, cl, (-sl)];
        let mut to: Vec<f64> = vec![0.0; (3) as usize];
        let mut pole: Vec<f64> = vec![0.0; (3) as usize];
        for i in ((-1)..=1).step_by(2) {
            let mut at: f64 = (b - (if (i > 0) { 0.03 } else { 0.0 }));
            let mut out: f64 =
                ((f64::from(i) * despertar::Despertar::track(HAND, at, 1)) - (f64::from(i) * 5.0));
            let mut back: f64 = despertar::Despertar::track(HAND, at, 3);
            to[0] = Self::mix(
                ((out * cb) + (back * sb)),
                (f64::from(i) * (-1.4 + (knees * (4.4 + (0.8 * press))))),
                plant,
            );
            to[1] = Self::mix(
                (despertar::Despertar::track(HAND, at, 2) - 2.0),
                ((cl * high) - (ahead * sl)),
                plant,
            );
            to[2] = Self::mix(
                (((-out) * sb) + (back * cb)),
                (((-sl) * high) - (ahead * cl)),
                plant,
            );
            pole[0] = Self::mix(
                (f64::from(i) * despertar::Despertar::track(HAND, at, 4)),
                (f64::from(i) * (0.3 + (0.6 * knees))),
                plant,
            );
            pole[1] = Self::mix(
                despertar::Despertar::track(HAND, at, 5),
                ((1.0 - (0.4 * knees)) * sl),
                plant,
            );
            pole[2] = Self::mix(
                despertar::Despertar::track(HAND, at, 6),
                ((1.0 - (0.4 * knees)) * cl),
                plant,
            );
            Self::reach(&mut *p, i, &to, &pole, &down, plant);
        }
        p[(emotes::BEND) as usize] -=
            ((0.03 * flex) * Self::square(f64::sin((std::f64::consts::PI * b))));
    }

    pub fn lying(mut h: f64) -> f64 {
        return (0.09066 + f64::acos(Self::one((h / 22.0907))));
    }

    pub fn kneeling(mut h: f64) -> f64 {
        return f64::acos(Self::one(((h - 2.0) / 16.0)));
    }

    pub fn press(mut b: f64) -> f64 {
        let mut f: f64 = (b - f64::floor(b));
        return emotes::Emotes::smooth(((0.9 - (2.0 * f64::abs((f - 0.5)))) / 0.8));
    }

    pub fn mask(mut t: f64, mut m: &mut [f64]) {
        let mut b: f64 = Self::beat(t);
        m[0] = f64::max(
            0.0,
            (emotes::Emotes::back_out(((b - 0.05) / 0.4))
                * (1.0 - emotes::Emotes::smooth(((b - END) / 0.35)))),
        );
        m[1] = (3.2 * (1.0 - emotes::Emotes::smooth(((b - 0.1) / 0.4))));
    }

    pub fn stage(mut p: &[f64], mut x: f64, mut y: f64, mut z: f64, mut o: &mut [f64]) {
        let mut cf: f64 = f64::cos(p[(emotes::FLIP) as usize]);
        let mut sf: f64 = f64::sin(p[(emotes::FLIP) as usize]);
        let mut ct: f64 = f64::cos(p[(emotes::TURN) as usize]);
        let mut st: f64 = f64::sin(p[(emotes::TURN) as usize]);
        let mut h: f64 = (((y - 12.0) * cf) - (z * sf));
        let mut d: f64 = (((y - 12.0) * sf) + (z * cf));
        {
            let a0_1 = (((x * ct) + (d * st)) + (p[(emotes::SHIFT) as usize] / SCALE));
            let a0_2 = ((12.0 + h) - (p[(emotes::LIFT) as usize] / SCALE));
            super::set(&mut *o, a0_1, a0_2, (((-x) * st) + (d * ct)))
        };
    }

    pub fn unstage(
        mut p: &[f64],
        mut w: f64,
        mut x: f64,
        mut y: f64,
        mut z: f64,
        mut o: &mut [f64],
    ) {
        let mut f: f64 = (p[(emotes::FLIP) as usize] * w);
        let mut t: f64 = (p[(emotes::TURN) as usize] * w);
        let mut cf: f64 = f64::cos(f);
        let mut sf: f64 = f64::sin(f);
        let mut ct: f64 = f64::cos(t);
        let mut st: f64 = f64::sin(t);
        x -= ((p[(emotes::SHIFT) as usize] * w) / SCALE);
        let mut h: f64 = ((y - 12.0) + ((p[(emotes::LIFT) as usize] * w) / SCALE));
        let mut d: f64 = ((x * st) + (z * ct));
        super::set(
            &mut *o,
            ((x * ct) - (z * st)),
            ((12.0 + (h * cf)) + (d * sf)),
            ((d * cf) - (h * sf)),
        );
    }

    pub fn reach(
        mut p: &mut [f64],
        mut side: i32,
        mut to: &[f64],
        mut pole: &[f64],
        mut down: &[f64],
        mut planted: f64,
    ) {
        let mut root = [f64::from(side), 0.0, 0.0];
        let mut v: Vec<f64> = vec![0.0; (3) as usize];
        let mut u: Vec<f64> = vec![0.0; (3) as usize];
        let mut w: Vec<f64> = vec![0.0; (3) as usize];
        let mut k: Vec<f64> = vec![0.0; (3) as usize];
        let mut m: Vec<f64> = vec![0.0; (9) as usize];
        let mut f: Vec<f64> = vec![0.0; (9) as usize];
        let mut sink: f64 = 0.0;
        let mut ex: f64 = 0.0;
        let mut ez: f64 = 0.0;
        let mut ec: f64 = 1.0;
        for n in (0..8) {
            for i in (0..3) {
                v[(i) as usize] = ((to[(i) as usize] - root[(i) as usize])
                    - ((down[(i) as usize] * sink) * planted));
            }
            let mut far: f64 = Self::length(&v);
            let mut d: f64 = f64::min(9.98, f64::max((6.7 - (0.7 * planted)), far));
            let mut dot: f64 = 0.0;
            for i in (0..3) {
                v[(i) as usize] *= (d / far);
                u[(i) as usize] = (v[(i) as usize] / d);
                dot += (pole[(i) as usize] * u[(i) as usize]);
            }
            let mut a: f64 = ((((UPPER * UPPER) - (FORE * FORE)) + (d * d)) / (2.0 * d));
            let mut h: f64 = f64::sqrt(f64::max(0.0, ((UPPER * UPPER) - (a * a))));
            for i in (0..3) {
                w[(i) as usize] = (pole[(i) as usize] - (u[(i) as usize] * dot));
            }
            let mut l: f64 = Self::length(&w);
            if (l == 0.0) {
                l = 1.0;
            }
            for i in (0..3) {
                k[(i) as usize] = (((u[(i) as usize] * a) + ((w[(i) as usize] / l) * h)) / UPPER);
            }
            {
                let a2_0 = k[2];
                let a2_1 = (-k[0]);
                let a2_2 = k[1];
                Self::swing(a2_0, a2_1, a2_2, &mut m)
            };
            for i in (0..3) {
                w[(i) as usize] = ((v[(i) as usize] - (k[(i) as usize] * UPPER)) / FORE);
            }
            ex = (((m[2] * w[0]) + (m[5] * w[1])) + (m[8] * w[2]));
            ez = (-(((m[0] * w[0]) + (m[3] * w[1])) + (m[6] * w[2])));
            ec = (((m[1] * w[0]) + (m[4] * w[1])) + (m[7] * w[2]));
            Self::swing(ex, ez, ec, &mut f);
            let mut sx: f64 = 0.0;
            let mut sz: f64 = 0.0;
            for r in (0..3) {
                sx += (down[(r) as usize]
                    * (((m[(r * 3) as usize] * f[0]) + (m[((r * 3) + 1) as usize] * f[3]))
                        + (m[((r * 3) + 2) as usize] * f[6])));
                sz += (down[(r) as usize]
                    * (((m[(r * 3) as usize] * f[2]) + (m[((r * 3) + 1) as usize] * f[5]))
                        + (m[((r * 3) + 2) as usize] * f[8])));
            }
            sink = (2.0 * (f64::abs(sx) + f64::abs(sz)));
            for r in (0..3) {
                root[(r) as usize] = (m[(r * 3) as usize] * f64::from(side));
            }
        }
        let mut arm: i32 = (if (side < 0) {
            emotes::R_ARM_X
        } else {
            emotes::L_ARM_X
        });
        let mut elbow: i32 = (if (side < 0) {
            emotes::R_ELBOW_X
        } else {
            emotes::L_ELBOW_X
        });
        let mut bent: f64 = f64::acos(Self::one(ec));
        let mut r: f64 = f64::sqrt(((ex * ex) + (ez * ez)));
        p[(arm) as usize] = f64::atan2(m[7], m[8]);
        p[(arm + 1) as usize] = (f64::asin(Self::one((-m[6]))) - p[(emotes::BODY_Y) as usize]);
        p[(arm + 2) as usize] = f64::atan2(m[3], m[0]);
        p[(elbow) as usize] = (if (r < 1e-6) { 0.0 } else { ((bent * ex) / r) });
        p[(elbow + 1) as usize] = (if (r < 1e-6) { 0.0 } else { ((bent * ez) / r) });
    }

    pub fn swing(mut x: f64, mut z: f64, mut c: f64, mut m: &mut [f64]) {
        let mut k: f64 = (1.0 / f64::max(1e-3, (1.0 + c)));
        m[0] = (c + ((x * x) * k));
        m[1] = (-z);
        m[2] = ((x * z) * k);
        m[3] = z;
        m[4] = c;
        m[5] = (-x);
        m[6] = m[2];
        m[7] = x;
        m[8] = (c + ((z * z) * k));
    }

    pub fn leg_below(
        mut p: &[f64],
        mut leg: i32,
        mut leg_z: i32,
        mut knee: i32,
        mut f: f64,
    ) -> f64 {
        let mut a: f64 = f64::sqrt(
            ((p[(knee) as usize] * p[(knee) as usize])
                + (p[(knee + 1) as usize] * p[(knee + 1) as usize])),
        );
        let mut s: f64 = (if (a == 0.0) { 0.0 } else { (f64::sin(a) / a) });
        let mut m: Vec<f64> = vec![0.0; (9) as usize];
        {
            let a0_0 = (p[(knee) as usize] * s);
            let a0_1 = (p[(knee + 1) as usize] * s);
            Self::swing(a0_0, a0_1, f64::cos(a), &mut m)
        };
        let mut cx: f64 = f64::cos(p[(leg) as usize]);
        let mut sx: f64 = f64::sin(p[(leg) as usize]);
        let mut cz: f64 = f64::cos(p[(leg_z) as usize]);
        let mut sz: f64 = f64::sin(p[(leg_z) as usize]);
        let mut cf: f64 = f64::cos(f);
        let mut sf: f64 = f64::sin(f);
        let mut low: f64 = -99.0;
        for x in ((-2)..=2).step_by(4) {
            for z in ((-2)..=2).step_by(4) {
                for end in (0..=6).step_by(6) {
                    let mut vx: f64 =
                        (((m[0] * f64::from(x)) + (m[1] * f64::from(end))) + (m[2] * f64::from(z)));
                    let mut vy: f64 = ((((m[3] * f64::from(x)) + (m[4] * f64::from(end)))
                        + (m[5] * f64::from(z)))
                        + HALF_LEG);
                    let mut vz: f64 =
                        (((m[6] * f64::from(x)) + (m[7] * f64::from(end))) + (m[8] * f64::from(z)));
                    let mut up: f64 = ((vy * cx) - (vz * sx));
                    let mut back: f64 = ((vy * sx) + (vz * cx));
                    low = f64::max(low, ((((vx * sz) + (up * cz)) * cf) - (back * sf)));
                }
            }
        }
        return low;
    }

    pub fn track(mut keys: &[&[f64]], mut b: f64) -> f64 {
        return despertar::Despertar::track(&*keys, b, 1);
    }

    pub fn mix(mut a: f64, mut b: f64, mut w: f64) -> f64 {
        return (a + ((b - a) * w));
    }

    pub fn length(mut v: &[f64]) -> f64 {
        return f64::sqrt((((v[0] * v[0]) + (v[1] * v[1])) + (v[2] * v[2])));
    }

    pub fn one(mut x: f64) -> f64 {
        return (if (x < -1.0) {
            -1.0
        } else {
            (if (x > 1.0) { 1.0 } else { x })
        });
    }

    pub fn square(mut x: f64) -> f64 {
        return (x * x);
    }
}
