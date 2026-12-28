//! As poses do Despertar Sombrio.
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

use super::{emotes, passinho};

pub const SECONDS: f64 = 11.4;
pub const OPEN: f64 = 4.5;
pub const BURST: f64 = 4.85;
pub const FREE: f64 = 7.2;
pub const SLASH: f64 = 7.62;
pub const END: f64 = 10.45;
pub const HEART: &'static [f64] = &[1.2, 1.95, 2.6, 3.1, 3.5, 3.85];
pub const FOOT_R: &'static [&'static [f64]] = &[
    &[0.08, 0.5, -5.5, 0.8, 1.8],
    &[7.5, 7.82, -6.6, -3.2, 2.0],
    &[10.5, 10.9, -2.4, 0.0, 1.6],
];
pub const FOOT_L: &'static [&'static [f64]] =
    &[&[0.2, 0.62, 5.5, -0.4, 1.8], &[10.7, 11.1, 2.4, 0.0, 1.6]];
pub const DROP: i32 = 1;
pub const TORSO: i32 = 2;
pub const TWIST: i32 = 3;
pub const LOOK_X: i32 = 4;
pub const LOOK_Y: i32 = 5;
pub const LOOK_Z: i32 = 6;
pub const RIGHT: i32 = 7;
pub const LEFT: i32 = 11;
pub const KEYS: &'static [&'static [f64]] = &[
    &[
        0.0, 0.3, 0.03, 0.0, 0.05, 0.0, 0.0, 0.03, 0.0, 0.1, -0.1, 0.03, 0.0, -0.1, -0.1,
    ],
    &[
        0.7, 1.5, 0.05, 0.0, 0.12, 0.0, 0.0, -1.3, 0.55, 0.0, -0.14, -1.3, -0.55, 0.0, -0.14,
    ],
    &[
        1.0, 1.6, 0.05, 0.0, 0.14, 0.0, 0.0, -1.28, 0.55, 0.0, -0.16, -1.28, -0.55, 0.0, -0.16,
    ],
    &[
        2.2, 2.0, 0.16, 0.0, 0.6, 0.0, 0.03, -1.2, 0.53, 0.0, -0.24, -1.2, -0.53, 0.0, -0.24,
    ],
    &[
        4.3, 2.7, 0.26, 0.0, 0.78, 0.0, -0.04, -1.12, 0.5, 0.0, -0.36, -1.12, -0.5, 0.0, -0.36,
    ],
    &[
        4.52, 2.7, 0.24, 0.0, 0.26, -0.06, 0.05, -1.12, 0.5, 0.0, -0.36, -1.12, -0.5, 0.0, -0.36,
    ],
    &[
        4.7, 2.9, 0.27, 0.0, 0.24, -0.06, 0.05, -1.02, 0.46, 0.0, -0.58, -1.02, -0.46, 0.0, -0.58,
    ],
    &[
        4.98, 1.9, -0.14, 0.0, -0.26, 0.0, 0.0, -1.62, 0.6, 0.0, -0.02, -1.62, -0.6, 0.0, -0.02,
    ],
    &[
        5.7, 2.4, 0.0, 0.0, 0.02, 0.0, 0.04, -1.42, 0.56, 0.0, -0.12, -1.42, -0.56, 0.0, -0.12,
    ],
    &[
        6.9, 2.9, 0.08, 0.05, 0.08, 0.0, -0.02, -1.36, 0.54, 0.0, -0.2, -1.36, -0.54, 0.0, -0.2,
    ],
    &[
        7.2, 2.6, 0.04, 0.16, 0.08, 0.0, 0.0, -1.55, 0.42, 0.0, -0.22, -1.2, -0.6, 0.0, -0.2,
    ],
    &[
        7.54, 2.2, -0.06, 0.34, 0.02, 0.0, 0.0, -2.4, -0.16, 0.05, -0.35, 0.15, -0.1, -0.35, -0.4,
    ],
    &[
        7.88, 3.4, 0.2, -0.42, 0.1, 0.0, 0.0, -0.62, 0.1, 0.5, -0.1, 0.5, 0.0, -0.5, -0.5,
    ],
    &[
        8.6, 2.4, 0.05, -0.24, 0.1, 0.0, 0.08, -0.5, 0.06, 0.42, -0.14, 0.16, 0.0, -0.26, -0.32,
    ],
    &[
        10.4, 2.4, 0.05, -0.24, 0.12, 0.0, 0.06, -0.46, 0.06, 0.4, -0.16, 0.14, 0.0, -0.26, -0.34,
    ],
    &[
        11.1, 0.3, 0.02, 0.0, 0.05, 0.0, 0.0, 0.03, 0.0, 0.1, -0.12, 0.03, 0.0, -0.1, -0.12,
    ],
];

#[derive(Debug, Clone)]
pub struct Despertar {}

impl Despertar {
    pub fn new() -> Self {
        Self {}
    }

    pub fn pose(mut t: f64, mut p: &mut [f64]) {
        let mut drop: f64 = Self::upper(t, &mut *p);
        let mut f: Vec<f64> = vec![0.0; (3) as usize];
        for i in ((-1)..=1).step_by(2) {
            passinho::Passinho::foot(
                (if (i < 0) { FOOT_R } else { FOOT_L }),
                (f64::from(i) * 2.4),
                t,
                &mut f,
            );
            {
                let a2_2 = f[0];
                let a2_3 = f[1];
                let a2_4 = f[2];
                passinho::Passinho::leg(&mut *p, i, a2_2, a2_3, a2_4, (12.0 - drop), 0.45)
            };
        }
    }

    pub fn upper(mut t: f64, mut p: &mut [f64]) -> f64 {
        p.fill(0.0);
        let mut heart: f64 = Self::heart(t);
        let mut shake: f64 = Self::shake(t);
        let mut breath: f64 = f64::sin((t * 2.3));
        let mut drop: f64 = (((Self::at(t, DROP) + (0.35 * heart))
            + ((0.16 * breath) * (1.0 - shake)))
            + ((0.35 * f64::sin((t * 1.7))) * Self::hold(t)));
        p[(emotes::BEND) as usize] = (((Self::at(t, TORSO) + (0.045 * heart)) + (0.018 * breath))
            + ((0.012 * shake) * f64::sin((t * 43.0))));
        p[(emotes::BODY_Y) as usize] =
            (Self::at(t, TWIST) + ((0.04 * Self::hold(t)) * f64::sin((t * 1.3))));
        p[(emotes::LIFT) as usize] = (-drop);
        let mut late: f64 = (t - 0.04);
        p[(emotes::HEAD_X) as usize] = (((Self::at(late, LOOK_X) - p[(emotes::BEND) as usize])
            + (0.05 * heart))
            + ((0.02 * shake) * f64::sin((t * 37.0))));
        p[(emotes::HEAD_Y) as usize] = ((Self::at(late, LOOK_Y) - p[(emotes::BODY_Y) as usize])
            + ((0.02 * shake) * f64::sin((t * 29.0))));
        p[(emotes::HEAD_Z) as usize] = ((Self::at(late, LOOK_Z) + (0.015 * breath))
            + ((0.018 * shake) * f64::sin((t * 47.0))));
        let mut alone: f64 = emotes::Emotes::smooth(((t - FREE) / 0.3));
        Self::arm(
            &mut *p,
            emotes::R_ARM_X,
            emotes::R_ELBOW_X,
            RIGHT,
            (t - 0.02),
            1.0,
            breath,
            shake,
        );
        Self::arm(
            &mut *p,
            emotes::L_ARM_X,
            emotes::L_ELBOW_X,
            LEFT,
            ((t - 0.02) - (0.02 * alone)),
            -1.0,
            breath,
            shake,
        );
        return drop;
    }

    pub fn arm(
        mut p: &mut [f64],
        mut arm: i32,
        mut elbow: i32,
        mut key: i32,
        mut t: f64,
        mut side: f64,
        mut breath: f64,
        mut shake: f64,
    ) {
        p[(arm) as usize] = (((Self::at(t, key) - p[(emotes::BEND) as usize]) + (0.015 * breath))
            + ((0.02 * shake) * f64::sin((t * 45.0))));
        p[(arm + 1) as usize] = Self::at(t, (key + 1));
        p[(arm + 2) as usize] = (Self::at(t, (key + 2)) + ((side * 0.012) * breath));
        p[(elbow) as usize] = Self::at(t, (key + 3));
    }

    pub fn at(mut t: f64, mut column: i32) -> f64 {
        return Self::track(KEYS, t, column);
    }

    pub fn track(mut keys: &[&[f64]], mut t: f64, mut column: i32) -> f64 {
        let mut i: i32 = 0;
        while ((i < ((keys.len() as i32) - 1)) && (t >= keys[(i + 1) as usize][0])) {
            i += 1;
        }
        if ((i == ((keys.len() as i32) - 1)) || (t <= keys[0][0])) {
            return keys[(i) as usize][(column) as usize];
        }
        let mut a = keys[(i) as usize];
        let mut b = keys[(i + 1) as usize];
        return (a[(column) as usize]
            + ((b[(column) as usize] - a[(column) as usize])
                * emotes::Emotes::smooth(((t - a[0]) / (b[0] - a[0])))));
    }

    pub fn heart(mut t: f64) -> f64 {
        let mut h: f64 = 0.0;
        for &b in HEART.iter() {
            let mut x: f64 = (t - b);
            if ((x > 0.0) && (x < 0.6)) {
                h = f64::max(
                    h,
                    (if (x < 0.09) {
                        emotes::Emotes::smooth((x / 0.09))
                    } else {
                        (1.0 - emotes::Emotes::smooth(((x - 0.09) / 0.5)))
                    }),
                );
            }
        }
        return h;
    }

    pub fn shake(mut t: f64) -> f64 {
        return f64::max(
            ((emotes::Emotes::smooth(((t - 2.0) / 2.0))
                * (1.0 - emotes::Emotes::smooth(((t - 4.35) / 0.15))))
                * 0.7),
            (emotes::Emotes::smooth(((t - BURST) / 0.15))
                * (1.0 - emotes::Emotes::smooth(((t - 6.0) / 1.0)))),
        );
    }

    pub fn hold(mut t: f64) -> f64 {
        return (emotes::Emotes::smooth(((t - 5.4) / 0.5))
            * (1.0 - emotes::Emotes::smooth(((t - 6.8) / 0.4))));
    }
}
