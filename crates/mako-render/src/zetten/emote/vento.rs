//! As poses da Coroa dos Ventos.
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

pub const SECONDS: f64 = 11.4;
pub const BOOK: f64 = 0.75;
pub const WISP: f64 = 1.15;
pub const SOUL: f64 = 2.75;
pub const OPEN: f64 = 3.72;
pub const BURST: f64 = 4.2;
pub const LAND: f64 = 6.3;
pub const DRAW: f64 = 7.1;
pub const SLASH: f64 = 7.88;
pub const END: f64 = 10.4;
pub const FOOT_R: &'static [&'static [f64]] = &[
    &[3.95, 4.2, -4.2, 1.4, 1.0],
    &[6.3, 6.6, -5.0, 1.8, 0.0],
    &[7.8, 8.1, -6.2, -3.6, 2.2],
    &[8.75, 9.2, -3.0, 1.6, 1.6],
    &[10.55, 10.95, -2.4, 0.0, 1.2],
];
pub const FOOT_L: &'static [&'static [f64]] = &[
    &[4.0, 4.25, 4.2, -1.2, 1.0],
    &[6.3, 6.6, 5.0, -2.0, 0.0],
    &[8.95, 9.4, 3.2, -1.4, 1.6],
    &[10.7, 11.1, 2.4, 0.0, 1.2],
];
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
        0.5, 0.4, 0.05, -0.12, 0.24, -0.42, 0.0, 0.0, 0.0, 0.12, -0.25, -0.62, 0.05, -0.3, -0.98,
    ],
    &[
        0.78, 0.5, 0.07, -0.22, 0.22, -0.42, 0.03, -1.12, -0.62, 0.0, -0.5, -0.64, 0.05, -0.3,
        -0.98,
    ],
    &[
        1.12, 0.4, 0.02, 0.0, 0.1, -0.36, 0.0, -0.95, 0.3, 0.4, -0.95, -0.66, 0.05, -0.32, -0.98,
    ],
    &[
        1.5, 0.3, -0.02, -0.06, -0.18, -0.3, 0.0, -0.55, 0.1, 0.24, -0.7, -0.62, 0.05, -0.32, -0.96,
    ],
    &[
        2.05, 0.3, -0.05, 0.1, -0.34, 0.3, 0.05, -0.2, 0.0, 0.16, -0.35, -0.52, 0.0, -0.28, -0.9,
    ],
    &[
        2.68, 0.5, 0.0, 0.02, 0.16, 0.02, 0.0, -0.72, -0.72, 0.04, -1.5, -0.22, 0.0, -0.16, -0.4,
    ],
    &[
        2.95, 0.9, 0.09, 0.0, 0.34, 0.0, 0.0, -0.66, -0.72, 0.04, -1.52, -0.06, 0.0, -0.12, -0.2,
    ],
    &[
        3.3, 0.7, 0.07, 0.0, 0.55, 0.0, 0.0, 0.02, 0.0, 0.13, -0.14, 0.02, 0.0, -0.13, -0.14,
    ],
    &[
        3.66, 0.8, 0.08, 0.0, 0.58, 0.0, 0.0, 0.02, 0.0, 0.13, -0.18, 0.02, 0.0, -0.13, -0.18,
    ],
    &[
        3.84, 0.8, 0.05, 0.0, 0.02, 0.0, 0.0, 0.02, 0.0, 0.14, -0.24, 0.02, 0.0, -0.14, -0.24,
    ],
    &[
        4.12, 2.8, 0.24, 0.0, 0.04, 0.0, 0.0, -0.1, -0.1, 0.12, -0.85, -0.1, 0.1, -0.12, -0.85,
    ],
    &[
        4.36, 0.6, -0.17, 0.0, -0.24, 0.0, 0.0, 0.32, 0.0, 0.72, -0.12, 0.32, 0.0, -0.72, -0.12,
    ],
    &[
        5.05, 0.5, -0.1, 0.42, 0.14, 0.4, 0.08, 0.3, 0.0, 0.26, -0.5, -0.2, 0.0, -0.62, -0.24,
    ],
    &[
        5.7, 0.5, -0.12, 0.5, 0.08, 0.32, 0.12, 0.34, 0.0, 0.3, -0.55, -0.32, 0.0, -0.74, -0.2,
    ],
    &[
        6.3, 0.8, 0.0, 0.34, 0.1, 0.1, 0.03, 0.16, 0.0, 0.26, -0.4, -0.5, 0.1, -0.36, -0.3,
    ],
    &[
        6.58, 3.0, 0.16, 0.2, 0.12, 0.0, 0.0, 0.1, 0.0, 0.24, -0.6, -1.24, 0.24, -0.08, -0.14,
    ],
    &[
        6.86, 2.2, 0.05, 0.26, 0.05, 0.0, 0.02, 0.14, 0.0, 0.26, -0.7, -1.5, 0.32, -0.04, -0.06,
    ],
    &[
        7.12, 2.4, 0.1, -0.12, 0.08, 0.0, 0.0, -1.42, -0.6, 0.0, -0.12, -1.46, 0.36, -0.02, -0.1,
    ],
    &[
        7.48, 2.2, 0.0, 0.36, 0.04, 0.0, 0.0, -1.08, 0.5, 0.22, -0.4, -1.3, 0.2, -0.06, -0.1,
    ],
    &[
        7.74, 2.2, -0.07, 0.4, 0.02, 0.0, 0.0, -2.4, -0.12, 0.05, -0.42, -0.5, 0.0, -0.3, -0.35,
    ],
    &[
        7.84, 2.2, -0.07, 0.4, 0.02, 0.0, 0.0, -2.42, -0.12, 0.05, -0.42, -0.4, 0.0, -0.32, -0.4,
    ],
    &[
        8.12, 3.8, 0.26, -0.5, 0.02, 0.05, -0.07, -0.92, -0.5, 0.06, -0.12, 0.5, 0.0, -0.5, -0.5,
    ],
    &[
        8.55, 3.6, 0.23, -0.46, 0.02, 0.05, -0.07, -0.84, -0.46, 0.08, -0.14, 0.46, 0.0, -0.48,
        -0.52,
    ],
    &[
        9.25, 0.9, -0.03, 0.42, -0.02, 0.06, 0.08, 0.06, 0.0, 0.34, -0.16, -0.12, 0.0, -0.3, -0.26,
    ],
    &[
        10.35, 0.9, -0.03, 0.42, -0.02, 0.06, 0.06, 0.08, 0.0, 0.32, -0.18, -0.1, 0.0, -0.28, -0.28,
    ],
    &[
        11.05, 0.3, 0.02, 0.0, 0.05, 0.0, 0.0, 0.03, 0.0, 0.1, -0.12, 0.03, 0.0, -0.1, -0.12,
    ],
];

#[derive(Debug, Clone)]
pub struct Vento {}

impl Vento {
    pub fn new() -> Self {
        Self {}
    }

    pub fn pose(mut t: f64, mut p: &mut [f64]) {
        let mut drop: f64 = Self::upper(t, &mut *p);
        let mut f: Vec<f64> = vec![0.0; (3) as usize];
        let mut air: f64 = Self::fly(t);
        let mut sway: f64 = f64::sin((t * 2.6));
        for i in ((-1)..=1).step_by(2) {
            passinho::Passinho::foot(
                (if (i < 0) { FOOT_R } else { FOOT_L }),
                (f64::from(i) * 2.4),
                t,
                &mut f,
            );
            let mut x: f64 = (f[0] + (((f64::from(i) * 2.3) - f[0]) * air));
            let mut z: f64 = (f[1]
                + (((if (i < 0) {
                    (3.4 + (0.6 * sway))
                } else {
                    (-0.4 - (0.5 * sway))
                }) - f[1])
                    * air));
            let mut up: f64 =
                (f[2] + (((if (i < 0) { (4.4 + (0.5 * sway)) } else { 0.9 }) - f[2]) * air));
            passinho::Passinho::leg(&mut *p, i, x, z, up, (12.0 - drop), (0.45 - (0.3 * air)));
        }
    }

    pub fn upper(mut t: f64, mut p: &mut [f64]) -> f64 {
        p.fill(0.0);
        let mut breath: f64 = f64::sin((t * 2.2));
        let mut shake: f64 = Self::shake(t);
        let mut air: f64 = Self::fly(t);
        let mut wave: f64 = f64::sin((t * 1.9));
        let mut drop: f64 = ((despertar::Despertar::track(KEYS, t, DROP)
            + ((0.14 * breath) * (1.0 - shake)))
            + ((0.22 * emotes::Emotes::smooth(((t - SOUL) / 0.08)))
                * (1.0 - emotes::Emotes::smooth((((t - SOUL) - 0.1) / 0.4)))));
        p[(emotes::LIFT) as usize] = ((-drop) + (air * (7.5 + (1.1 * wave))));
        p[(emotes::BEND) as usize] = (((despertar::Despertar::track(KEYS, t, TORSO)
            + (0.018 * breath))
            + ((0.012 * shake) * f64::sin((t * 41.0))))
            + ((0.03 * air) * wave));
        p[(emotes::BODY_Y) as usize] =
            (despertar::Despertar::track(KEYS, t, TWIST) + ((0.07 * air) * f64::sin((t * 1.4))));
        let mut late: f64 = (t - 0.04);
        p[(emotes::HEAD_X) as usize] = ((despertar::Despertar::track(KEYS, late, LOOK_X)
            - p[(emotes::BEND) as usize])
            + ((0.015 * shake) * f64::sin((t * 37.0))));
        p[(emotes::HEAD_Y) as usize] =
            (despertar::Despertar::track(KEYS, late, LOOK_Y) - p[(emotes::BODY_Y) as usize]);
        p[(emotes::HEAD_Z) as usize] = ((despertar::Despertar::track(KEYS, late, LOOK_Z)
            + (0.014 * breath))
            + ((0.02 * air) * wave));
        Self::arm(
            &mut *p,
            emotes::R_ARM_X,
            emotes::R_ELBOW_X,
            RIGHT,
            (t - 0.02),
            1.0,
            breath,
            shake,
            air,
        );
        Self::arm(
            &mut *p,
            emotes::L_ARM_X,
            emotes::L_ELBOW_X,
            LEFT,
            (t - 0.05),
            -1.0,
            breath,
            shake,
            air,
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
        mut air: f64,
    ) {
        let mut drift: f64 = f64::sin(((t * 2.4) + side));
        p[(arm) as usize] = ((((despertar::Despertar::track(KEYS, t, key)
            - p[(emotes::BEND) as usize])
            + (0.015 * breath))
            + ((0.016 * shake) * f64::sin((t * 43.0))))
            + ((0.06 * air) * drift));
        p[(arm + 1) as usize] = despertar::Despertar::track(KEYS, t, (key + 1));
        p[(arm + 2) as usize] = (despertar::Despertar::track(KEYS, t, (key + 2))
            + (side * ((0.012 * breath) + ((0.05 * air) * drift))));
        p[(elbow) as usize] =
            (despertar::Despertar::track(KEYS, t, (key + 3)) - ((0.05 * air) * (1.0 + drift)));
    }

    pub fn fly(mut t: f64) -> f64 {
        return (emotes::Emotes::smooth((((t - BURST) - 0.06) / 0.75))
            * (1.0 - emotes::Emotes::smooth((((t - LAND) + 0.3) / 0.5))));
    }

    pub fn shake(mut t: f64) -> f64 {
        return (emotes::Emotes::smooth(((t - BURST) / 0.08))
            * (1.0 - emotes::Emotes::smooth((((t - BURST) - 0.35) / 0.6))));
    }

    pub fn wind(mut t: f64) -> f64 {
        let mut rising: f64 = ((0.3 * emotes::Emotes::smooth(((t - 2.9) / 0.8)))
            + (0.2 * emotes::Emotes::smooth(((t - OPEN) / 0.2))));
        let mut strong: f64 = (emotes::Emotes::smooth((((t - BURST) + 0.03) / 0.12))
            * ((1.0 - (0.35 * emotes::Emotes::smooth(((t - LAND) / 0.5))))
                - (0.3 * emotes::Emotes::smooth(((t - 8.6) / 0.7)))));
        return (f64::max(rising, strong)
            * (1.0 - emotes::Emotes::smooth((((t - END) + 0.1) / 0.6))));
    }
}
