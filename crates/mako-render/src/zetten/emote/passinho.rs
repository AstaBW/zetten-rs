//! O Passinho de BH.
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

use super::emotes;

pub const SECONDS: f64 = 9.84;
pub const STEP: f64 = 0.48;
pub const HIP_X: f64 = 1.9;
pub const HALF_LEG: f64 = 6.0;
pub const SOLE: f64 = 2.0;
pub const FOOT_R: &'static [&'static [f64]] = &[
    &[0.5, 1.0, -8.5, 0.0, 2.5],
    &[1.2, 2.0, 5.5, -4.5, 3.5],
    &[2.35, 3.0, -8.5, 0.0, 4.0],
    &[3.2, 4.0, 5.5, -4.5, 3.5],
    &[4.3, 4.8, -3.5, -2.5, 2.5],
    &[6.05, 6.4, -4.5, 0.0, 1.0],
    &[6.6, 6.95, -3.5, -2.5, 1.0],
    &[8.05, 8.4, -4.5, 0.0, 1.0],
    &[8.5, 9.0, -2.2, 0.0, 1.5],
    &[9.05, 9.5, -2.6, -7.0, 2.5],
    &[9.6, 10.0, -2.2, 0.0, 2.0],
    &[11.05, 11.5, -2.6, -7.0, 2.5],
    &[11.6, 12.0, -2.0, 0.0, 2.0],
    &[12.5, 13.0, -2.0, 0.0, 2.0],
    &[13.55, 14.0, -8.5, 0.0, 2.5],
    &[14.2, 15.0, 5.5, -4.5, 3.5],
    &[15.3, 15.8, -3.5, -2.5, 2.5],
    &[17.05, 17.3, -4.0, 0.0, 1.0],
    &[17.5, 18.0, -7.0, -1.0, 2.0],
];
pub const FOOT_L: &'static [&'static [f64]] = &[
    &[0.1, 0.55, 3.5, -2.5, 1.0],
    &[2.05, 2.4, 4.5, 0.0, 1.0],
    &[2.6, 2.95, 3.5, -2.5, 1.0],
    &[4.05, 4.4, 5.0, 0.0, 1.0],
    &[4.55, 5.0, 8.5, 0.0, 2.5],
    &[5.2, 6.0, -5.5, -4.5, 3.5],
    &[6.35, 7.0, 8.5, 0.0, 4.0],
    &[7.2, 8.0, -5.5, -4.5, 3.5],
    &[8.35, 9.0, 2.2, 0.0, 3.0],
    &[10.05, 10.5, 2.6, -7.0, 2.5],
    &[10.6, 11.0, 2.2, 0.0, 2.0],
    &[12.05, 12.5, 2.0, 0.0, 2.0],
    &[13.05, 13.5, 3.5, -2.5, 2.0],
    &[15.05, 15.4, 5.0, 0.0, 1.0],
    &[15.55, 16.0, 8.5, 0.0, 2.5],
    &[16.2, 17.0, -5.5, -4.5, 3.5],
    &[17.3, 17.75, 7.0, -1.0, 3.0],
];
pub const HIP_SIDE: &'static [&'static [f64]] = &[
    &[0.0, 0.0],
    &[1.0, 1.6],
    &[1.5, 2.8],
    &[2.0, 3.2],
    &[2.5, 2.6],
    &[3.0, 1.6],
    &[3.5, 2.8],
    &[4.0, 3.2],
    &[5.0, -1.6],
    &[5.5, -2.8],
    &[6.0, -3.2],
    &[6.5, -2.6],
    &[7.0, -1.6],
    &[7.5, -2.8],
    &[8.0, -3.2],
    &[9.0, 0.0],
    &[13.4, 0.0],
    &[14.0, 1.6],
    &[14.5, 2.8],
    &[15.0, 3.2],
    &[16.0, -1.6],
    &[16.5, -2.8],
    &[17.0, -3.2],
    &[18.0, 0.0],
];
pub const HIP_DROP: &'static [&'static [f64]] = &[
    &[0.0, 0.2],
    &[0.5, 0.4],
    &[1.0, 3.0],
    &[1.5, 1.2],
    &[2.0, 1.9],
    &[2.5, 0.9],
    &[3.0, 3.0],
    &[3.5, 1.2],
    &[4.0, 1.9],
    &[4.5, 0.9],
    &[5.0, 3.0],
    &[5.5, 1.2],
    &[6.0, 1.9],
    &[6.5, 0.9],
    &[7.0, 3.0],
    &[7.5, 1.2],
    &[8.0, 1.9],
    &[8.5, 0.8],
    &[9.0, 1.2],
    &[9.5, 2.0],
    &[10.0, 1.0],
    &[10.5, 2.0],
    &[11.0, 1.0],
    &[11.5, 2.0],
    &[12.0, 1.6],
    &[12.5, 0.5],
    &[13.0, 1.2],
    &[13.5, 0.6],
    &[14.0, 3.2],
    &[14.5, 1.2],
    &[15.0, 1.9],
    &[15.5, 0.9],
    &[16.0, 3.2],
    &[16.5, 1.2],
    &[17.0, 1.9],
    &[17.4, 0.8],
    &[18.0, 3.6],
];
pub const SIDE: &'static [&'static [f64]] = &[
    &[0.0, 1.0],
    &[4.3, 1.0],
    &[4.8, -1.0],
    &[8.3, -1.0],
    &[8.8, 0.0],
    &[13.4, 0.0],
    &[13.9, 1.0],
    &[15.3, 1.0],
    &[15.8, -1.0],
    &[17.3, -1.0],
    &[17.9, 0.0],
];
pub const CROSS: &'static [&'static [f64]] = &[
    &[0.0, 0.4],
    &[1.0, 0.0],
    &[1.2, 0.0],
    &[2.0, 1.0],
    &[2.3, 1.0],
    &[3.0, 0.0],
    &[3.2, 0.0],
    &[4.0, 1.0],
    &[4.3, 1.0],
    &[5.0, 0.0],
    &[5.2, 0.0],
    &[6.0, 1.0],
    &[6.3, 1.0],
    &[7.0, 0.0],
    &[7.2, 0.0],
    &[8.0, 1.0],
    &[8.3, 1.0],
    &[9.0, 0.5],
    &[13.4, 0.5],
    &[14.0, 0.0],
    &[14.2, 0.0],
    &[15.0, 1.0],
    &[15.3, 1.0],
    &[16.0, 0.0],
    &[16.2, 0.0],
    &[17.0, 1.0],
    &[17.3, 1.0],
    &[18.0, 0.5],
];
pub const ARMS: &'static [&'static [f64]] = &[
    &[0.0, 0.5],
    &[1.0, 0.0],
    &[2.0, 1.0],
    &[3.0, 0.0],
    &[4.0, 1.0],
    &[4.5, 0.55],
    &[5.0, 1.0],
    &[6.0, 0.0],
    &[7.0, 1.0],
    &[8.0, 0.0],
    &[9.0, 0.5],
    &[9.5, 0.0],
    &[10.0, 0.5],
    &[10.5, 1.0],
    &[11.0, 0.5],
    &[11.5, 0.0],
    &[12.0, 0.5],
    &[13.4, 0.5],
    &[14.0, 0.0],
    &[15.0, 1.0],
    &[15.5, 0.55],
    &[16.0, 1.0],
    &[17.0, 0.0],
    &[18.0, 0.5],
];
pub const SPIN: &'static [&'static [f64]] = &[&[12.05, 0.0], &[13.75, 1.0]];
pub const TUCK: &'static [&'static [f64]] =
    &[&[11.9, 0.0], &[12.3, 1.0], &[13.4, 1.0], &[13.95, 0.0]];
pub const FINAL: &'static [&'static [f64]] = &[&[17.2, 0.0], &[18.0, 1.0]];

#[derive(Debug, Clone)]
pub struct Passinho {}

impl Passinho {
    pub fn new() -> Self {
        Self {}
    }

    pub fn pose(mut t: f64, mut p: &mut [f64]) {
        p.fill(0.0);
        let mut b: f64 = (t / STEP);
        let mut side: f64 = Self::track(SIDE, b);
        let mut cross: f64 = Self::track(CROSS, b);
        let mut open: f64 = (1.0 - cross);
        let mut arms: f64 = Self::track(ARMS, b);
        let mut tuck: f64 = Self::track(TUCK, b);
        let mut end: f64 = Self::track(FINAL, b);
        let mut nod: f64 = f64::sin((std::f64::consts::PI * b));
        let mut hit: f64 = (nod * nod);
        let mut groove: f64 = (1.0 - (end * 0.35));
        let mut twist: f64 = (side * ((0.22 * open) - (0.42 * cross)));
        let mut drop: f64 = (Self::track(HIP_DROP, b) + ((0.35 * hit) * groove));
        p[(emotes::SHIFT) as usize] = Self::track(HIP_SIDE, b);
        p[(emotes::LIFT) as usize] = (-drop);
        p[(emotes::TURN) as usize] = (twist
            + (if (b < 13.75) {
                ((2.0 * std::f64::consts::PI) * Self::track(SPIN, b))
            } else {
                0.0
            }));
        let mut c: f64 = f64::cos(twist);
        let mut s: f64 = f64::sin(twist);
        let mut f: Vec<f64> = vec![0.0; (3) as usize];
        for i in ((-1)..=1).step_by(2) {
            Self::foot(
                (if (i < 0) { FOOT_R } else { FOOT_L }),
                (f64::from(i) * 2.0),
                b,
                &mut f,
            );
            let mut dx: f64 = (f[0] - p[(emotes::SHIFT) as usize]);
            {
                let a15_2 = ((dx * c) - (f[1] * s));
                let a15_3 = ((dx * s) + (f[1] * c));
                let a15_4 = f[2];
                Self::leg(
                    &mut *p,
                    i,
                    a15_2,
                    a15_3,
                    a15_4,
                    (12.0 - drop),
                    (0.35 + (0.5 * end)),
                )
            };
        }
        let mut moving: f64 = f64::abs(side);
        p[(emotes::BEND) as usize] =
            ((((0.12 + ((0.24 * open) * moving)) - ((0.1 * cross) * moving)) + (0.14 * tuck))
                + (0.12 * end));
        p[(emotes::TILT) as usize] = (side * ((0.2 * open) - (0.17 * cross)));
        p[(emotes::BODY_Y) as usize] = ((side * ((-0.3 * open) + (0.34 * cross))) + (0.05 * nod));
        p[(emotes::HEAD_X) as usize] =
            (((-p[(emotes::BEND) as usize]) * 0.75) + ((0.16 * hit) * groove));
        p[(emotes::HEAD_Y) as usize] = ((-twist) - (p[(emotes::BODY_Y) as usize] * 0.8));
        p[(emotes::HEAD_Z) as usize] = ((-p[(emotes::TILT) as usize]) * 0.6);
        Self::arm(
            &mut *p,
            emotes::R_ARM_X,
            emotes::R_ELBOW_X,
            -1.0,
            arms,
            tuck,
        );
        Self::arm(
            &mut *p,
            emotes::L_ARM_X,
            emotes::L_ELBOW_X,
            1.0,
            (1.0 - arms),
            tuck,
        );
        Self::to(&mut *p, emotes::R_ARM_X, -2.3, end);
        Self::to(&mut *p, emotes::R_ARM_Y, -0.1, end);
        Self::to(&mut *p, emotes::R_ARM_Z, 0.5, end);
        Self::to(&mut *p, emotes::R_ELBOW_X, -1.42, end);
        Self::to(&mut *p, emotes::L_ARM_X, -0.62, end);
        Self::to(&mut *p, emotes::L_ARM_Y, -0.1, end);
        Self::to(&mut *p, emotes::L_ARM_Z, -0.42, end);
        Self::to(&mut *p, emotes::L_ELBOW_X, -0.35, end);
        Self::to(&mut *p, emotes::L_ELBOW_Z, 0.35, end);
        Self::to(&mut *p, emotes::BODY_Y, 0.2, end);
        Self::to(&mut *p, emotes::HEAD_Y, 0.12, end);
        Self::to(&mut *p, emotes::HEAD_Z, 0.12, end);
    }

    pub fn arm(
        mut p: &mut [f64],
        mut arm: i32,
        mut elbow: i32,
        mut side: f64,
        mut front: f64,
        mut tuck: f64,
    ) {
        let mut back: f64 = (1.0 - front);
        p[(arm) as usize] = (((-p[(emotes::BEND) as usize]) - (0.62 * front)) + (0.62 * back));
        p[(arm + 1) as usize] = ((side * 0.42) * front);
        p[(arm + 2) as usize] = ((-side) * ((0.14 * front) + (0.34 * back)));
        p[(elbow) as usize] = ((-1.42 * front) - (0.5 * back));
        Self::to(&mut *p, arm, -0.95, tuck);
        Self::to(&mut *p, (arm + 1), (side * 0.5), tuck);
        Self::to(&mut *p, (arm + 2), ((-side) * 0.1), tuck);
        Self::to(&mut *p, elbow, -1.42, tuck);
    }

    pub fn to(mut p: &mut [f64], mut k: i32, mut v: f64, mut w: f64) {
        p[(k) as usize] += ((v - p[(k) as usize]) * w);
    }

    pub fn track(mut keys: &[&[f64]], mut b: f64) -> f64 {
        let mut i: i32 = 0;
        while ((i < ((keys.len() as i32) - 1)) && (b >= keys[(i + 1) as usize][0])) {
            i += 1;
        }
        if ((i == ((keys.len() as i32) - 1)) || (b <= keys[0][0])) {
            return keys[(i) as usize][1];
        }
        let mut from = keys[(i) as usize];
        let mut to = keys[(i + 1) as usize];
        return (from[1]
            + ((to[1] - from[1]) * emotes::Emotes::smooth(((b - from[0]) / (to[0] - from[0])))));
    }

    pub fn foot(mut moves: &[&[f64]], mut start: f64, mut b: f64, mut f: &mut [f64]) {
        f[0] = start;
        f[1] = 0.0;
        f[2] = 0.0;
        for &m in moves.iter() {
            if (b <= m[0]) {
                break;
            }
            let mut q: f64 = f64::min(1.0, ((b - m[0]) / (m[1] - m[0])));
            let mut w: f64 = emotes::Emotes::smooth(q);
            let mut a: f64 = f64::sin((std::f64::consts::PI * q));
            f[0] += ((m[2] - f[0]) * w);
            f[1] += ((m[3] - f[1]) * w);
            f[2] = (if (q < 1.0) { ((m[4] * a) * a) } else { 0.0 });
        }
    }

    pub fn leg(
        mut p: &mut [f64],
        mut side: i32,
        mut x: f64,
        mut z: f64,
        mut up: f64,
        mut ground: f64,
        mut out: f64,
    ) {
        let mut tx: f64 = (x - (f64::from(side) * HIP_X));
        let mut ty: f64 = (ground - up);
        let mut k: Vec<f64> = vec![0.0; (3) as usize];
        let mut t: Vec<f64> = vec![0.0; (3) as usize];
        let mut q: Vec<f64> = vec![0.0; (4) as usize];
        for n in (0..6) {
            let mut far: f64 = f64::sqrt((((tx * tx) + (ty * ty)) + (z * z)));
            let mut fit: f64 = f64::min(1.0, (((2.0 * HALF_LEG) - 0.02) / far));
            t[0] = (tx * fit);
            t[1] = (ty * fit);
            t[2] = (z * fit);
            let mut d: f64 = (far * fit);
            let mut c: f64 = f64::sqrt(((HALF_LEG * HALF_LEG) - ((d * d) / 4.0)));
            let mut kx: f64 = (f64::from(side) * out);
            let mut dot: f64 = (((kx * t[0]) - t[2]) / (d * d));
            let mut vx: f64 = (kx - (dot * t[0]));
            let mut vy: f64 = ((-dot) * t[1]);
            let mut vz: f64 = (-1.0 - (dot * t[2]));
            let mut l: f64 = f64::sqrt((((vx * vx) + (vy * vy)) + (vz * vz)));
            k[0] = ((t[0] / 2.0) + ((vx / l) * c));
            k[1] = ((t[1] / 2.0) + ((vy / l) * c));
            k[2] = ((t[2] / 2.0) + ((vz / l) * c));
            Self::angles(&k, &t, &mut q);
            ty = ((ground - up) - Self::sole_dip(&q));
        }
        let mut right: bool = (side < 0);
        p[(if right {
            emotes::R_LEG_X
        } else {
            emotes::L_LEG_X
        }) as usize] = q[0];
        p[(if right {
            emotes::R_LEG_Z
        } else {
            emotes::L_LEG_Z
        }) as usize] = q[1];
        p[(if right {
            emotes::R_KNEE_X
        } else {
            emotes::L_KNEE_X
        }) as usize] = q[2];
        p[(if right {
            emotes::R_KNEE_Z
        } else {
            emotes::L_KNEE_Z
        }) as usize] = q[3];
    }

    pub fn angles(mut k: &[f64], mut t: &[f64], mut q: &mut [f64]) {
        let mut ax: f64 = f64::asin(Self::unit((k[2] / HALF_LEG)));
        let mut az: f64 = f64::atan2((-k[0]), k[1]);
        let mut sx: f64 = ((t[0] - k[0]) / HALF_LEG);
        let mut sy: f64 = ((t[1] - k[1]) / HALF_LEG);
        let mut sz: f64 = ((t[2] - k[2]) / HALF_LEG);
        let mut cz: f64 = f64::cos(az);
        let mut nz: f64 = f64::sin(az);
        let mut cx: f64 = f64::cos(ax);
        let mut nx: f64 = f64::sin(ax);
        let mut lx: f64 = ((cz * sx) + (nz * sy));
        let mut my: f64 = (((-nz) * sx) + (cz * sy));
        let mut ly: f64 = ((cx * my) + (nx * sz));
        let mut lz: f64 = (((-nx) * my) + (cx * sz));
        let mut a: f64 = f64::acos(Self::unit(ly));
        let mut h: f64 = f64::sqrt(((lx * lx) + (lz * lz)));
        q[0] = ax;
        q[1] = az;
        q[2] = (if (h < 1e-6) { 0.0 } else { ((a * lz) / h) });
        q[3] = (if (h < 1e-6) { 0.0 } else { (((-a) * lx) / h) });
    }

    pub fn sole_dip(mut q: &[f64]) -> f64 {
        let mut a: f64 = f64::sqrt(((q[2] * q[2]) + (q[3] * q[3])));
        let mut ux: f64 = (if (a == 0.0) { 0.0 } else { (q[2] / a) });
        let mut uz: f64 = (if (a == 0.0) { 0.0 } else { (q[3] / a) });
        let mut c: f64 = f64::cos(a);
        let mut s: f64 = f64::sin(a);
        let mut v: f64 = (1.0 - c);
        let mut cz: f64 = f64::cos(q[1]);
        let mut nz: f64 = f64::sin(q[1]);
        let mut cx: f64 = f64::cos(q[0]);
        let mut nx: f64 = f64::sin(q[0]);
        let mut x: f64 =
            ((nz * (c + ((ux * ux) * v))) + (cz * (((cx * uz) * s) - (((nx * ux) * uz) * v))));
        let mut z: f64 =
            ((((nz * ux) * uz) * v) + (cz * ((((-cx) * ux) * s) - (nx * (c + ((uz * uz) * v))))));
        return (SOLE * (f64::abs(x) + f64::abs(z)));
    }

    pub fn unit(mut x: f64) -> f64 {
        return f64::max(-1.0, f64::min(1.0, x));
    }
}
