//! Os efeitos do Treino 5x30.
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

use super::Mesh;
use super::joint::Joint;
use super::{emotes, treino};

pub const SKIN: i32 = 0;
pub const SHAPE: i32 = 1;
pub const RIM: i32 = 2;
pub const HALO: i32 = 3;
pub const LIGHT: i32 = 4;
pub const PASSES: i32 = 5;
pub const VERTEX: i32 = 7;
pub const GROUND: f64 = (1.5078 * 16.0);
pub const PI: f64 = std::f64::consts::PI;
pub const HEAD: i32 = 0;
pub const BODY: i32 = 1;
pub const R_ARM: i32 = 2;
pub const L_ARM: i32 = 3;
pub const R_LEG: i32 = 4;
pub const L_LEG: i32 = 5;
pub const BOX: &'static [&'static [f64]] = &[
    &[-4.0, -8.0, -4.0, 8.0, 8.0, 8.0],
    &[-4.0, 0.0, -2.0, 8.0, 12.0, 4.0],
    &[-3.0, -2.0, -2.0, 4.0, 12.0, 4.0],
    &[-1.0, -2.0, -2.0, 4.0, 12.0, 4.0],
    &[-2.0, 0.0, -2.0, 4.0, 12.0, 4.0],
    &[-2.0, 0.0, -2.0, 4.0, 12.0, 4.0],
];
pub const SLIM_R: &'static [f64] = &[-2.0, -2.0, -2.0, 3.0, 12.0, 4.0];
pub const SLIM_L: &'static [f64] = &[-1.0, -2.0, -2.0, 3.0, 12.0, 4.0];
pub const PARTS: &'static [i32] = &[HEAD, BODY, R_ARM, L_ARM, R_LEG, L_LEG];
pub const CHEST: i32 = 0;
pub const ARM: i32 = 1;
pub const SHOULDER: i32 = 2;
pub const BELLY: i32 = 3;
pub const BACK: i32 = 4;
pub const THIGH: i32 = 5;
pub const CALF: i32 = 6;
pub const COVER: i32 = 7;
pub const FLOOR: f64 = 23.6;
pub const BIG: &'static [f64] = &[
    -9.89, 0.0, -5.59, 0.86, -9.89, 0.86, -9.03, 1.72, -9.89, 1.72, -6.45, 2.58, -6.45, 2.58,
    -5.59, 3.44, -6.45, 3.44, -5.59, 4.3, -9.89, 4.3, -9.03, 5.16, -6.45, 4.3, -5.59, 5.16, -9.03,
    5.16, -6.45, 6.02, -4.73, 0.0, -3.87, 0.86, -1.29, 0.0, -0.43, 0.86, -4.73, 0.86, -3.87, 1.72,
    -1.29, 0.86, -0.43, 1.72, -3.87, 1.72, -3.01, 2.58, -2.15, 1.72, -1.29, 2.58, -3.01, 2.58,
    -2.15, 3.44, -3.87, 3.44, -3.01, 4.3, -2.15, 3.44, -1.29, 4.3, -4.73, 4.3, -3.87, 5.16, -1.29,
    4.3, -0.43, 5.16, -4.73, 5.16, -3.87, 6.02, -1.29, 5.16, -0.43, 6.02, 0.43, 0.0, 4.73, 0.86,
    3.01, 0.86, 3.87, 1.72, 2.15, 1.72, 3.01, 2.58, 3.01, 2.58, 3.87, 3.44, 3.87, 3.44, 4.73, 4.3,
    0.43, 4.3, 1.29, 5.16, 3.87, 4.3, 4.73, 5.16, 1.29, 5.16, 3.87, 6.02, 6.45, 0.0, 9.03, 0.86,
    5.59, 0.86, 6.45, 1.72, 9.03, 0.86, 9.89, 1.72, 5.59, 1.72, 6.45, 2.58, 8.17, 1.72, 9.89, 2.58,
    5.59, 2.58, 6.45, 3.44, 7.31, 2.58, 8.17, 3.44, 9.03, 2.58, 9.89, 3.44, 5.59, 3.44, 7.31, 4.3,
    9.03, 3.44, 9.89, 4.3, 5.59, 4.3, 6.45, 5.16, 9.03, 4.3, 9.89, 5.16, 6.45, 5.16, 9.03, 6.02,
];
pub const SMALL: &'static [f64] = &[
    -9.87, 7.0, -7.77, 7.42, -9.87, 7.42, -9.45, 7.84, -9.87, 7.84, -8.19, 8.26, -8.19, 8.26,
    -7.77, 8.68, -8.19, 8.68, -7.77, 9.1, -9.87, 9.1, -9.45, 9.52, -8.19, 9.1, -7.77, 9.52, -9.45,
    9.52, -8.19, 9.94, -7.35, 7.0, -6.93, 7.42, -5.67, 7.0, -5.25, 7.42, -7.35, 7.42, -6.51, 7.84,
    -6.09, 7.42, -5.25, 7.84, -7.35, 7.84, -6.93, 8.26, -6.51, 7.84, -6.09, 8.26, -5.67, 7.84,
    -5.25, 8.26, -7.35, 8.26, -6.93, 8.68, -6.51, 8.26, -6.09, 8.68, -5.67, 8.26, -5.25, 8.68,
    -7.35, 8.68, -6.93, 9.1, -5.67, 8.68, -5.25, 9.1, -7.35, 9.1, -6.93, 9.52, -5.67, 9.1, -5.25,
    9.52, -7.35, 9.52, -6.93, 9.94, -5.67, 9.52, -5.25, 9.94, -3.99, 7.0, -3.57, 7.42, -4.41, 7.84,
    -3.57, 8.26, -3.99, 8.26, -3.57, 8.68, -3.99, 8.68, -3.57, 9.1, -3.99, 9.1, -3.57, 9.52, -4.41,
    9.52, -3.15, 9.94, -2.31, 7.84, -0.63, 8.26, -2.31, 8.26, -1.89, 8.68, -0.63, 8.26, -0.21,
    8.68, -2.31, 8.68, -1.89, 9.1, -0.63, 8.68, -0.21, 9.1, -2.31, 9.1, -1.89, 9.52, -0.63, 9.1,
    -0.21, 9.52, -2.31, 9.52, -1.89, 9.94, -0.63, 9.52, -0.21, 9.94, 1.89, 7.0, 2.31, 7.42, 1.47,
    7.42, 1.89, 7.84, 1.47, 7.84, 1.89, 8.26, 1.05, 8.26, 1.47, 8.68, 0.63, 8.68, 1.05, 9.1, 0.63,
    9.1, 1.05, 9.52, 0.21, 9.52, 0.63, 9.94, 2.73, 7.0, 4.41, 7.42, 2.73, 7.42, 3.15, 7.84, 4.41,
    7.42, 4.83, 7.84, 2.73, 7.84, 3.15, 8.26, 4.41, 7.84, 4.83, 8.26, 2.73, 8.26, 3.15, 8.68, 4.41,
    8.26, 4.83, 8.68, 2.73, 8.68, 3.15, 9.1, 4.41, 8.68, 4.83, 9.1, 2.73, 9.1, 3.15, 9.52, 4.41,
    9.1, 4.83, 9.52, 2.73, 9.52, 4.41, 9.94, 5.67, 7.84, 6.93, 8.26, 6.93, 8.26, 7.35, 8.68, 5.67,
    8.68, 7.35, 9.1, 5.25, 9.1, 5.67, 9.52, 6.93, 9.1, 7.35, 9.52, 5.67, 9.52, 7.35, 9.94, 7.77,
    7.84, 8.19, 8.26, 9.45, 7.84, 9.87, 8.26, 7.77, 8.26, 8.19, 8.68, 9.45, 8.26, 9.87, 8.68, 8.19,
    8.68, 9.87, 9.1, 9.45, 9.1, 9.87, 9.52, 8.19, 9.52, 9.45, 9.94,
];
pub const ARROW: &'static [&'static [f64]] = &[
    &[0.0, -5.0],
    &[-4.4, -0.4],
    &[4.4, -0.4],
    &[0.0, -5.0],
    &[-2.0, -0.4],
    &[-2.0, 5.0],
    &[2.0, 5.0],
    &[2.0, -0.4],
];
pub const BREATHS: &'static [f64] = &[2.5, 4.5, 8.5, 10.5, 13.5, 15.5, 17.5, 20.95];
pub const STARS: &'static [f64] = &[21.0, 21.5];

#[derive(Debug, Clone)]
pub struct TreinoFx {
    pub mesh: Vec<Mesh>,
    pub pose: Vec<f64>,
    pub joint: Joint,
    pub quad: Vec<f64>,
    pub part: Vec<Vec<f64>>,
    pub at: Vec<f64>,
    pub ground: f64,
    pub show: f64,
    pub eye_down: f64,
    pub corner: Vec<f64>,
    pub down: Vec<f64>,
    pub across: Vec<f64>,
    pub color: Vec<f64>,
    pub grip: Vec<f64>,
    pub point: Vec<f64>,
    pub face: Vec<f64>,
    pub wide: Vec<f64>,
    pub left: Vec<f64>,
    pub tip: Vec<f64>,
    pub middle: Vec<f64>,
    pub inner: Vec<f64>,
    pub tip0: Vec<f64>,
    pub middle0: Vec<f64>,
    pub inner0: Vec<f64>,
    pub spine: Vec<f64>,
    pub side: Vec<f64>,
    pub from: Vec<f64>,
    pub ring: Vec<f64>,
    pub next: Vec<f64>,
    pub n1: Vec<f64>,
    pub n2: Vec<f64>,
    pub along: Vec<f64>,
    pub flat: f64,
    pub ink: Vec<f64>,
    pub edge: Vec<f64>,
    pub haze: Vec<f64>,
    pub soft: bool,
    pub lit: f64,
    pub sides: Vec<f64>,
    pub eye_x: f64,
    pub eye_z: f64,
    pub glow: Vec<f64>,
    pub past: Vec<f64>,
    pub spot: Vec<f64>,
    pub other: Vec<f64>,
    pub weight: f64,
}

impl TreinoFx {
    pub fn new() -> Self {
        Self {
            mesh: vec![Mesh::default(); 5],
            pose: vec![0.0; (emotes::SIZE) as usize],
            joint: Joint::default(),
            quad: vec![0.0; (23) as usize],
            part: vec![vec![0.0; (12) as usize]; (6) as usize],
            at: vec![0.0; (3) as usize],
            ground: 0.0,
            show: 0.0,
            eye_down: 0.0,
            corner: vec![0.0; (3) as usize],
            down: vec![0.0; (3) as usize],
            across: vec![0.0; (3) as usize],
            color: vec![0.0; (4) as usize],
            grip: vec![0.0; (3) as usize],
            point: vec![0.0; (3) as usize],
            face: vec![0.0; (3) as usize],
            wide: vec![0.0; (3) as usize],
            left: vec![0.0; (3) as usize],
            tip: vec![0.0; (3) as usize],
            middle: vec![0.0; (3) as usize],
            inner: vec![0.0; (3) as usize],
            tip0: vec![0.0; (3) as usize],
            middle0: vec![0.0; (3) as usize],
            inner0: vec![0.0; (3) as usize],
            spine: vec![0.0; (4 * 32) as usize],
            side: vec![0.0; (3) as usize],
            from: vec![0.0; (3) as usize],
            ring: vec![0.0; (12) as usize],
            next: vec![0.0; (12) as usize],
            n1: vec![0.0; (3) as usize],
            n2: vec![0.0; (3) as usize],
            along: vec![0.0; (3) as usize],
            flat: 0.5,
            ink: vec![0.035, 0.025, 0.04],
            edge: vec![1.0, 0.07, 0.11],
            haze: vec![1.0, 0.4, 0.7],
            soft: true,
            lit: 2.1,
            sides: vec![0.0; (6 * 32) as usize],
            eye_x: 0.0,
            eye_z: -1.0,
            glow: vec![0.0; (8) as usize],
            past: vec![0.0; (emotes::SIZE) as usize],
            spot: vec![0.0; (3) as usize],
            other: vec![0.0; (3) as usize],
            weight: 0.0,
        }
    }

    pub fn build_8(
        &mut self,
        mut t: f64,
        mut weight: f64,
        mut now: &[f64],
        mut slim: bool,
        mut chest: bool,
        mut helmet: bool,
        mut far: bool,
        mut eyes: i32,
    ) {
        for i in 0..(emotes::SIZE) as usize {
            self.pose[i] = now[i];
        }
        self.eye_down = f64::from(eyes);
        {
            let a0_2 = self.pose.clone();
            self.build(t, weight, &a0_2, slim, chest, helmet, far)
        };
    }

    pub fn start(&mut self, mut weight: f64, mut p: &[f64]) -> bool {
        for m in &mut self.mesh {
            m.clear();
        }
        self.show = weight;
        if self.show <= 0.01 {
            return false;
        }
        self.stand(p, weight);
        return true;
    }

    pub fn stand(&mut self, mut p: &[f64], mut weight: f64) {
        self.ground = (GROUND + ((p[(emotes::LIFT) as usize] * weight) / 0.9375));
        self.place(&*p);
    }

    pub fn place(&mut self, mut p: &[f64]) {
        let mut c: f64 = f64::cos(p[(emotes::BODY_Y) as usize]);
        let mut s: f64 = f64::sin(p[(emotes::BODY_Y) as usize]);
        {
            let a0_4 = p[(emotes::HEAD_X) as usize];
            let a0_5 = (p[(emotes::HEAD_Y) as usize] + p[(emotes::BODY_Y) as usize]);
            let a0_6 = p[(emotes::HEAD_Z) as usize];
            let a0_7 = p[(emotes::BEND) as usize];
            Self::matrix(
                &mut self.part[(HEAD) as usize],
                0.0,
                0.0,
                0.0,
                a0_4,
                a0_5,
                a0_6,
                a0_7,
            )
        };
        {
            let a1_4 = p[(emotes::BODY_X) as usize];
            let a1_5 = p[(emotes::BODY_Y) as usize];
            let a1_6 = p[(emotes::BODY_Z) as usize];
            let a1_7 = p[(emotes::BEND) as usize];
            Self::matrix(
                &mut self.part[(BODY) as usize],
                0.0,
                0.0,
                0.0,
                a1_4,
                a1_5,
                a1_6,
                a1_7,
            )
        };
        {
            let a2_4 = p[(emotes::R_ARM_X) as usize];
            let a2_5 = (p[(emotes::R_ARM_Y) as usize] + p[(emotes::BODY_Y) as usize]);
            let a2_6 = p[(emotes::R_ARM_Z) as usize];
            let a2_7 = p[(emotes::BEND) as usize];
            Self::matrix(
                &mut self.part[(R_ARM) as usize],
                ((-c) * 5.0),
                2.0,
                (s * 5.0),
                a2_4,
                a2_5,
                a2_6,
                a2_7,
            )
        };
        {
            let a3_4 = p[(emotes::L_ARM_X) as usize];
            let a3_5 = (p[(emotes::L_ARM_Y) as usize] + p[(emotes::BODY_Y) as usize]);
            let a3_6 = p[(emotes::L_ARM_Z) as usize];
            let a3_7 = p[(emotes::BEND) as usize];
            Self::matrix(
                &mut self.part[(L_ARM) as usize],
                (c * 5.0),
                2.0,
                ((-s) * 5.0),
                a3_4,
                a3_5,
                a3_6,
                a3_7,
            )
        };
        {
            let a4_2 = (12.0 + p[(emotes::R_LEG_Y) as usize]);
            let a4_4 = p[(emotes::R_LEG_X) as usize];
            let a4_6 = p[(emotes::R_LEG_Z) as usize];
            Self::matrix(
                &mut self.part[(R_LEG) as usize],
                -1.9,
                a4_2,
                0.0,
                a4_4,
                0.0,
                a4_6,
                0.0,
            )
        };
        {
            let a5_2 = (12.0 + p[(emotes::L_LEG_Y) as usize]);
            let a5_4 = p[(emotes::L_LEG_X) as usize];
            let a5_6 = p[(emotes::L_LEG_Z) as usize];
            Self::matrix(
                &mut self.part[(L_LEG) as usize],
                1.9,
                a5_2,
                0.0,
                a5_4,
                0.0,
                a5_6,
                0.0,
            )
        };
    }

    pub fn matrix(
        mut m: &mut [f64],
        mut px: f64,
        mut py: f64,
        mut pz: f64,
        mut x: f64,
        mut y: f64,
        mut z: f64,
        mut bend: f64,
    ) {
        let mut cx: f64 = f64::cos(x);
        let mut sx: f64 = f64::sin(x);
        let mut cy: f64 = f64::cos(y);
        let mut sy: f64 = f64::sin(y);
        let mut cz: f64 = f64::cos(z);
        let mut sz: f64 = f64::sin(z);
        m[0] = (cz * cy);
        m[1] = (((cz * sy) * sx) - (sz * cx));
        m[2] = (((cz * sy) * cx) + (sz * sx));
        m[3] = px;
        m[4] = (sz * cy);
        m[5] = (((sz * sy) * sx) + (cz * cx));
        m[6] = (((sz * sy) * cx) - (cz * sx));
        m[7] = py;
        m[8] = (-sy);
        m[9] = (cy * sx);
        m[10] = (cy * cx);
        m[11] = pz;
        if (bend == 0.0) {
            return;
        }
        let mut cb: f64 = f64::cos(bend);
        let mut sb: f64 = f64::sin(bend);
        m[7] -= 12.0;
        for k in (4..8) {
            let mut a: f64 = m[(k) as usize];
            let mut b: f64 = m[(k + 4) as usize];
            m[(k) as usize] = ((a * cb) - (b * sb));
            m[(k + 4) as usize] = ((a * sb) + (b * cb));
        }
        m[7] += 12.0;
    }

    pub fn to(&mut self, mut which: i32, mut x: f64, mut y: f64, mut z: f64) {
        self.at[0] = ((((self.part[(which) as usize][0] * x)
            + (self.part[(which) as usize][1] * y))
            + (self.part[(which) as usize][2] * z))
            + self.part[(which) as usize][3]);
        self.at[1] = ((((self.part[(which) as usize][4] * x)
            + (self.part[(which) as usize][5] * y))
            + (self.part[(which) as usize][6] * z))
            + self.part[(which) as usize][7]);
        self.at[2] = ((((self.part[(which) as usize][8] * x)
            + (self.part[(which) as usize][9] * y))
            + (self.part[(which) as usize][10] * z))
            + self.part[(which) as usize][11]);
    }

    pub fn body(
        &mut self,
        mut pass: i32,
        mut slim: bool,
        mut grow: f64,
        mut r: f64,
        mut g: f64,
        mut b: f64,
        mut a: f64,
        mut p: &[f64],
    ) {
        for i in (0..6) {
            self.begin(i, slim, &*p);
            let mut extra: f64 = (if (i == HEAD) { 0.3 } else { 0.0 });
            for f in (0..6) {
                self.face(i, slim, f, (grow + extra));
                self.emit(pass, i, r, g, b, a);
            }
        }
    }

    pub fn box_(mut which: i32, mut slim: bool) -> &'static [f64] {
        return (if (slim && (which == R_ARM)) {
            SLIM_R
        } else {
            (if (slim && (which == L_ARM)) {
                SLIM_L
            } else {
                BOX[(which) as usize]
            })
        });
    }

    pub fn begin(&mut self, mut which: i32, mut slim: bool, mut p: &[f64]) {
        if (which < R_ARM) {
            return;
        }
        let mut b = Self::box_(which, slim);
        let mut k: i32 = (emotes::R_ELBOW_X + ((which - R_ARM) * 2));
        self.joint.begin(
            (b[0] + (b[3] / 2.0)),
            (b[1] + (b[4] / 2.0)),
            (b[2] + (b[5] / 2.0)),
            (p[(k) as usize] * self.show),
            (p[(k + 1) as usize] * self.show),
        );
    }

    pub fn edges(&mut self, mut which: i32, mut slim: bool, mut f: i32, mut grow: f64) {
        let mut b = Self::box_(which, slim);
        let mut x0: f64 = (b[0] - grow);
        let mut y0: f64 = (b[1] - grow);
        let mut z0: f64 = (b[2] - grow);
        let mut x1: f64 = ((b[0] + b[3]) + grow);
        let mut y1: f64 = ((b[1] + b[4]) + grow);
        let mut z1: f64 = ((b[2] + b[5]) + grow);
        let mut w: f64 = (x1 - x0);
        let mut h: f64 = (y1 - y0);
        let mut d: f64 = (z1 - z0);
        if (f == 0) {
            self.edge(x0, y0, z0, 0.0, h, 0.0, w, 0.0, 0.0);
        } else if (f == 1) {
            self.edge(x1, y0, z1, 0.0, h, 0.0, (-w), 0.0, 0.0);
        } else if (f == 2) {
            self.edge(x0, y0, z1, 0.0, h, 0.0, 0.0, 0.0, (-d));
        } else if (f == 3) {
            self.edge(x1, y0, z0, 0.0, h, 0.0, 0.0, 0.0, d);
        } else if (f == 4) {
            self.edge(x0, y0, z1, 0.0, 0.0, (-d), w, 0.0, 0.0);
        } else {
            self.edge(x0, y1, z0, 0.0, 0.0, d, w, 0.0, 0.0);
        }
    }

    pub fn edge(
        &mut self,
        mut x: f64,
        mut y: f64,
        mut z: f64,
        mut dx: f64,
        mut dy: f64,
        mut dz: f64,
        mut ax: f64,
        mut ay: f64,
        mut az: f64,
    ) {
        self.corner[0] = x;
        self.corner[1] = y;
        self.corner[2] = z;
        self.down[0] = dx;
        self.down[1] = dy;
        self.down[2] = dz;
        self.across[0] = ax;
        self.across[1] = ay;
        self.across[2] = az;
    }

    pub fn piece(&mut self, mut u0: f64, mut u1: f64, mut v0: f64, mut v1: f64) {
        for i in (0..3) {
            self.quad[(i) as usize] = ((self.corner[(i) as usize]
                + (self.across[(i) as usize] * u0))
                + (self.down[(i) as usize] * v0));
            self.quad[(5 + i) as usize] = ((self.corner[(i) as usize]
                + (self.across[(i) as usize] * u0))
                + (self.down[(i) as usize] * v1));
            self.quad[(10 + i) as usize] = ((self.corner[(i) as usize]
                + (self.across[(i) as usize] * u1))
                + (self.down[(i) as usize] * v1));
            self.quad[(15 + i) as usize] = ((self.corner[(i) as usize]
                + (self.across[(i) as usize] * u1))
                + (self.down[(i) as usize] * v0));
        }
    }

    pub fn face(&mut self, mut which: i32, mut slim: bool, mut f: i32, mut grow: f64) {
        self.edges(which, slim, f, grow);
        self.piece(0.0, 1.0, 0.0, 1.0);
    }

    pub fn emit(
        &mut self,
        mut pass: i32,
        mut which: i32,
        mut r: f64,
        mut g: f64,
        mut b: f64,
        mut a: f64,
    ) {
        if (which < R_ARM) {
            for v in (0..20).step_by(5) {
                self.to(
                    which,
                    self.quad[(v) as usize],
                    self.quad[(v + 1) as usize],
                    self.quad[(v + 2) as usize],
                );
                self.mesh[(pass) as usize].vertex(
                    self.at[0],
                    self.at[1],
                    self.at[2],
                    r,
                    g,
                    b,
                    (a * self.show),
                );
            }
            return;
        }
        self.joint.out.clear();
        self.joint.add(&self.quad, 0);
        self.bent(pass, which, r, g, b, a);
    }

    pub fn bent(
        &mut self,
        mut pass: i32,
        mut which: i32,
        mut r: f64,
        mut g: f64,
        mut b: f64,
        mut a: f64,
    ) {
        for o in (0..(self.joint.out.len() as i32)).step_by(23) {
            for v in (o..(o + 20)).step_by(5) {
                self.to(
                    which,
                    self.joint.out[(v) as usize],
                    self.joint.out[(v + 1) as usize],
                    self.joint.out[(v + 2) as usize],
                );
                self.mesh[(pass) as usize].vertex(
                    self.at[0],
                    self.at[1],
                    self.at[2],
                    r,
                    g,
                    b,
                    (a * self.show),
                );
            }
        }
    }

    pub fn hand(&mut self, mut arm: i32, mut p: &[f64]) {
        self.limb(
            arm,
            (if (arm == R_ARM) { -1.0 } else { 1.0 }),
            9.2,
            0.0,
            &*p,
        );
    }

    pub fn limb(&mut self, mut which: i32, mut x: f64, mut y: f64, mut z: f64, mut p: &[f64]) {
        let mut was: f64 = self.show;
        self.show = 1.0;
        self.begin(which, false, &*p);
        self.show = was;
        for v in (0..20).step_by(5) {
            self.quad[(v) as usize] = (x + (if ((v == 0) || (v == 5)) { -0.1 } else { 0.1 }));
            self.quad[(v + 1) as usize] = y;
            self.quad[(v + 2) as usize] = (z + (if ((v == 0) || (v == 15)) { -0.1 } else { 0.1 }));
        }
        self.joint.out.clear();
        self.joint.add(&self.quad, 0);
        self.to(
            which,
            self.joint.out[0],
            self.joint.out[1],
            self.joint.out[2],
        );
    }

    pub fn over_skin(
        &mut self,
        mut parts: &[i32],
        mut t: f64,
        mut creep: f64,
        mut p: &[f64],
        mut slim: bool,
        mut skin: f64,
        mut hat: f64,
    ) {
        for &which in parts.iter() {
            self.begin(which, slim, &*p);
            let mut grow: f64 = (if (which == HEAD) { hat } else { skin });
            let mut b = Self::box_(which, slim);
            for f in (0..6) {
                if ((!self.whole())
                    && (((which == BODY) && (f > 3)) || ((which >= R_LEG) && (f == 4))))
                {
                    continue;
                }
                self.edges(which, slim, f, grow);
                let mut nu: i32 = ((if ((f == 2) || (f == 3)) { b[5] } else { b[3] }) as i32);
                let mut nv: i32 = ((if (f > 3) { b[5] } else { b[4] }) as i32);
                for i in (0..nu) {
                    for j in (0..nv) {
                        if (!self.pixel(
                            which,
                            ((f64::from(i) + 0.5) / f64::from(nu)),
                            ((f64::from(j) + 0.5) / f64::from(nv)),
                            t,
                            creep,
                        )) {
                            continue;
                        }
                        self.piece(
                            (f64::from(i) / f64::from(nu)),
                            (f64::from((i + 1)) / f64::from(nu)),
                            (f64::from(j) / f64::from(nv)),
                            (f64::from((j + 1)) / f64::from(nv)),
                        );
                        self.emit(
                            SKIN,
                            which,
                            self.color[0],
                            self.color[1],
                            self.color[2],
                            self.color[3],
                        );
                    }
                }
                if ((which >= R_ARM) && (f < 4)) {
                    for i in (0..nu) {
                        for side in ((-1)..=1).rev().step_by(2) {
                            if (!self.pixel(
                                which,
                                ((f64::from(i) + 0.5) / f64::from(nu)),
                                (0.5 - ((f64::from(side) * 0.5) / f64::from(nv))),
                                t,
                                creep,
                            )) {
                                continue;
                            }
                            self.piece(
                                (f64::from(i) / f64::from(nu)),
                                (f64::from((i + 1)) / f64::from(nu)),
                                (if (side > 0) { 0.5 } else { 0.0 }),
                                (if (side > 0) { 1.0 } else { 0.5 }),
                            );
                            self.joint.out.clear();
                            self.joint.fill(&self.quad, f64::from(side));
                            self.bent(
                                SKIN,
                                which,
                                self.color[0],
                                self.color[1],
                                self.color[2],
                                self.color[3],
                            );
                        }
                    }
                }
            }
        }
    }

    pub fn whole(&mut self) -> bool {
        return true;
    }

    pub fn pixel(
        &mut self,
        mut which: i32,
        mut u: f64,
        mut v: f64,
        mut t: f64,
        mut creep: f64,
    ) -> bool {
        let mut x: f64 = ((self.corner[0] + (self.across[0] * u)) + (self.down[0] * v));
        let mut y: f64 = ((self.corner[1] + (self.across[1] * u)) + (self.down[1] * v));
        let mut z: f64 = ((self.corner[2] + (self.across[2] * u)) + (self.down[2] * v));
        if ((which == R_ARM) || (which == L_ARM)) {
            x += (if (which == R_ARM) { -5.0 } else { 5.0 });
            y += 2.0;
        } else if (which >= R_LEG) {
            x += (if (which == R_LEG) { -1.9 } else { 1.9 });
            y += 12.0;
        }
        return self.paint(which, x, y, z, t, creep);
    }

    pub fn paint(
        &mut self,
        mut which: i32,
        mut x: f64,
        mut y: f64,
        mut z: f64,
        mut t: f64,
        mut creep: f64,
    ) -> bool {
        let mut show: f64 = self.glow[(COVER) as usize];
        let mut dots: f64 = Self::noise(((x * 1.7) + 31.0), ((y * 1.7) + 7.0), ((z * 1.7) + 19.0));
        if ((show < 0.99) && (dots >= (show * 1.1))) {
            return false;
        }
        if (which == HEAD) {
            let mut v: f64 =
                ((0.055 + (0.05 * dots)) + (if ((y < -7.0) && (z < 1.0)) { 0.05 } else { 0.0 }));
            return self.tone(v, v, (v * 1.12));
        }
        let mut flat: bool = (f64::abs(z) < 1.99);
        let mut body: bool = (which == BODY);
        let mut leg: bool = (which >= R_LEG);
        let mut side: i32 = (if ((which == R_ARM) || (which == R_LEG)) {
            (-1)
        } else {
            1
        });
        let mut row: i32 = Self::clamp(
            f64::floor(
                (if leg {
                    (y - 12.0)
                } else {
                    (if body { y } else { (y + 2.0) })
                }),
            ),
            11,
        );
        let rows = if body {
            if flat {
                FLANK
            } else if z < 0.0 {
                FRONT
            } else {
                REAR
            }
        } else if leg {
            LEG
        } else {
            LIMB
        };
        let column = if flat {
            Self::clamp(z + 2.0, 3)
        } else if body {
            Self::clamp(x + 4.0, 7)
        } else {
            Self::clamp(
                if leg {
                    f64::from(side) * x + 0.1
                } else {
                    x.abs() - 4.0
                },
                3,
            )
        };
        let c = rows[row as usize].as_bytes()[column as usize];
        let up = c.to_ascii_uppercase();
        if c == b'P' || c == b'G' {
            let v = (if c == b'P' { 0.13 } else { 0.27 }) + 0.05 * dots;
            return self.tone(v, v, v * 1.06);
        }
        let v = (if c == b'-' {
            0.46
        } else if c == up {
            0.9
        } else {
            0.74
        }) + 0.03 * dots;
        let k = match up {
            b'C' => self.glow[CHEST as usize],
            b'M' => self.glow[ARM as usize],
            b'F' => 0.6 * self.glow[ARM as usize],
            b'S' => self.glow[SHOULDER as usize],
            b'A' => self.glow[BELLY as usize],
            b'O' => 0.75 * self.glow[BELLY as usize],
            b'B' => self.glow[BACK as usize],
            b'T' => self.glow[THIGH as usize],
            b'K' => self.glow[CALF as usize],
            _ => 0.0,
        };
        return self.tone(
            v + (0.35 + 0.62 * v - v) * k,
            v + (0.05 + 0.36 * v - v) * k,
            v * 1.02 + (0.03 + 0.2 * v - v * 1.02) * k,
        );
    }

    pub fn aim(&mut self, mut length: f64) {
        Self::normal(&mut self.point);
        let mut low: f64 = (((self.ground - 1.2) - self.grip[1]) / length);
        if ((self.point[1] > low) && (low > -1.0)) {
            let mut rest: f64 =
                f64::sqrt(((self.point[0] * self.point[0]) + (self.point[2] * self.point[2])));
            let mut k: f64 = (if (rest < 1e-3) {
                0.0
            } else {
                (f64::sqrt((1.0 - (low * low))) / rest)
            });
            {
                let a1_1 = (self.point[0] * k);
                let a1_3 = (self.point[2] * k);
                Self::set(&mut self.point, a1_1, low, a1_3)
            };
        }
        let mut dot: f64 = (((self.face[0] * self.point[0]) + (self.face[1] * self.point[1]))
            + (self.face[2] * self.point[2]));
        {
            let a2_1 = (self.face[0] - (self.point[0] * dot));
            let a2_2 = (self.face[1] - (self.point[1] * dot));
            let a2_3 = (self.face[2] - (self.point[2] * dot));
            Self::set(&mut self.face, a2_1, a2_2, a2_3)
        };
        if (!Self::normal(&mut self.face)) {
            Self::set(&mut self.face, 0.0, 0.0, -1.0);
        }
        Self::cross(&mut self.wide, &self.point, &self.face);
        Self::normal(&mut self.wide);
    }

    pub fn on_sword(&mut self, mut s: f64, mut w: f64, mut h: f64) {
        for i in (0..3) {
            self.at[(i) as usize] = (((self.grip[(i) as usize] + (self.point[(i) as usize] * s))
                + (self.wide[(i) as usize] * w))
                + (self.face[(i) as usize] * h));
        }
    }

    pub fn line(&mut self, mut shape: &[&[f64]], mut made: f64) {
        for k in (0..(shape.len() as i32)) {
            self.on_sword((shape[(k) as usize][0] * made), 0.0, 0.0);
            for i in 0..(3) as usize {
                self.spine[(k * 4) as usize + i] = self.at[i];
            }
            self.spine[((k * 4) + 3) as usize] = (shape[(k) as usize][1] * made);
        }
    }

    pub fn quad(
        &mut self,
        mut pass: i32,
        mut s0: f64,
        mut w0: f64,
        mut h0: f64,
        mut s1: f64,
        mut w1: f64,
        mut h1: f64,
        mut s2: f64,
        mut w2: f64,
        mut h2: f64,
        mut s3: f64,
        mut w3: f64,
        mut h3: f64,
        mut r: f64,
        mut g: f64,
        mut b: f64,
        mut a: f64,
    ) {
        self.on_sword(s0, w0, h0);
        self.mesh[(pass) as usize].vertex(
            self.at[0],
            self.at[1],
            self.at[2],
            r,
            g,
            b,
            (a * self.show),
        );
        self.on_sword(s1, w1, h1);
        self.mesh[(pass) as usize].vertex(
            self.at[0],
            self.at[1],
            self.at[2],
            r,
            g,
            b,
            (a * self.show),
        );
        self.on_sword(s2, w2, h2);
        self.mesh[(pass) as usize].vertex(
            self.at[0],
            self.at[1],
            self.at[2],
            r,
            g,
            b,
            (a * self.show),
        );
        self.on_sword(s3, w3, h3);
        self.mesh[(pass) as usize].vertex(
            self.at[0],
            self.at[1],
            self.at[2],
            r,
            g,
            b,
            (a * self.show),
        );
    }

    pub fn band(
        &mut self,
        mut a: &[f64],
        mut b: &[f64],
        mut c: &[f64],
        mut d: &[f64],
        mut r: f64,
        mut g: f64,
        mut bl: f64,
        mut aa: f64,
        mut ab: f64,
        mut ac: f64,
        mut ad: f64,
    ) {
        self.mesh[(LIGHT) as usize].vertex(a[0], a[1], a[2], r, g, bl, (aa * self.show));
        self.mesh[(LIGHT) as usize].vertex(b[0], b[1], b[2], r, g, bl, (ab * self.show));
        self.mesh[(LIGHT) as usize].vertex(c[0], c[1], c[2], r, g, bl, (ac * self.show));
        self.mesh[(LIGHT) as usize].vertex(d[0], d[1], d[2], r, g, bl, (ad * self.show));
    }

    pub fn tube(&mut self, mut n: i32, mut first: &[f64], mut glow: f64) {
        for i in 0..(3) as usize {
            self.n1[i] = first[i];
        }
        for k in (0..=n) {
            let mut a: i32 = (i32::max(0, (k - 1)) * 4);
            let mut b: i32 = (i32::min(n, (k + 1)) * 4);
            {
                let a0_1 = (self.spine[(b) as usize] - self.spine[(a) as usize]);
                let a0_2 = (self.spine[(b + 1) as usize] - self.spine[(a + 1) as usize]);
                let a0_3 = (self.spine[(b + 2) as usize] - self.spine[(a + 2) as usize]);
                Self::set(&mut self.along, a0_1, a0_2, a0_3)
            };
            if (!Self::normal(&mut self.along)) {
                Self::set(&mut self.along, 0.0, -1.0, 0.0);
            }
            let mut dot: f64 = (((self.n1[0] * self.along[0]) + (self.n1[1] * self.along[1]))
                + (self.n1[2] * self.along[2]));
            {
                let a3_1 = (self.n1[0] - (self.along[0] * dot));
                let a3_2 = (self.n1[1] - (self.along[1] * dot));
                let a3_3 = (self.n1[2] - (self.along[2] * dot));
                Self::set(&mut self.n1, a3_1, a3_2, a3_3)
            };
            if (!Self::normal(&mut self.n1)) {
                {
                    let a5_1 = self.along[1];
                    let a5_2 = (-self.along[0]);
                    Self::set(&mut self.n1, a5_1, a5_2, 0.0)
                };
            }
            Self::cross(&mut self.n2, &self.along, &self.n1);
            for i in 0..(3) as usize {
                self.sides[(k * 6) as usize + i] = self.n1[i];
            }
            for i in 0..(3) as usize {
                self.sides[((k * 6) + 3) as usize + i] = self.n2[i];
            }
        }
        self.skin(SHAPE, n, 0.0, self.ink[0], self.ink[1], self.ink[2], 1.0);
        if (glow <= 0.02) {
            return;
        }
        self.skin(
            RIM,
            n,
            0.42,
            self.edge[0],
            self.edge[1],
            self.edge[2],
            (0.96 * glow),
        );
        if self.soft {
            self.skin(
                HALO,
                n,
                1.35,
                (self.edge[0] * self.haze[0]),
                (self.edge[1] * self.haze[1]),
                (self.edge[2] * self.haze[2]),
                (0.22 * glow),
            );
        }
    }

    pub fn skin(
        &mut self,
        mut pass: i32,
        mut n: i32,
        mut grow: f64,
        mut r: f64,
        mut g: f64,
        mut b: f64,
        mut a: f64,
    ) {
        let mut floor: f64 = (self.ground
            - (if (pass == SHAPE) {
                0.3
            } else {
                (if (pass == RIM) { 0.2 } else { 0.12 })
            }));
        for k in (0..=n) {
            let mut fat: f64 = self.spine[((k * 4) + 3) as usize];
            let mut thin: f64 = (f64::min(1.0, (fat / 0.4)) * grow);
            let mut w: f64 = (fat + thin);
            let mut h: f64 = ((fat * self.flat) + thin);
            for c in (0..4) {
                let mut p: f64 = (if (c == 0) {
                    w
                } else {
                    (if (c == 2) { (-w) } else { 0.0 })
                });
                let mut q: f64 = (if (c == 1) {
                    h
                } else {
                    (if (c == 3) { (-h) } else { 0.0 })
                });
                for d in (0..3) {
                    self.next[((c * 3) + d) as usize] = ((self.spine[((k * 4) + d) as usize]
                        + (self.sides[((k * 6) + d) as usize] * p))
                        + (self.sides[(((k * 6) + 3) + d) as usize] * q));
                }
                self.next[((c * 3) + 1) as usize] =
                    f64::min(self.next[((c * 3) + 1) as usize], floor);
            }
            if (k > 0) {
                for c in (0..4) {
                    let mut d: i32 = ((c + 1) % 4);
                    let mut k0: f64 = (if ((pass == SHAPE) && (c < 2)) {
                        self.lit
                    } else {
                        1.0
                    });
                    self.mesh[(pass) as usize].vertex(
                        self.ring[(c * 3) as usize],
                        self.ring[((c * 3) + 1) as usize],
                        self.ring[((c * 3) + 2) as usize],
                        (r * k0),
                        (g * k0),
                        (b * k0),
                        (a * self.show),
                    );
                    self.mesh[(pass) as usize].vertex(
                        self.ring[(d * 3) as usize],
                        self.ring[((d * 3) + 1) as usize],
                        self.ring[((d * 3) + 2) as usize],
                        (r * k0),
                        (g * k0),
                        (b * k0),
                        (a * self.show),
                    );
                    self.mesh[(pass) as usize].vertex(
                        self.next[(d * 3) as usize],
                        self.next[((d * 3) + 1) as usize],
                        self.next[((d * 3) + 2) as usize],
                        (r * k0),
                        (g * k0),
                        (b * k0),
                        (a * self.show),
                    );
                    self.mesh[(pass) as usize].vertex(
                        self.next[(c * 3) as usize],
                        self.next[((c * 3) + 1) as usize],
                        self.next[((c * 3) + 2) as usize],
                        (r * k0),
                        (g * k0),
                        (b * k0),
                        (a * self.show),
                    );
                }
            }
            for i in 0..(12) as usize {
                self.ring[i] = self.next[i];
            }
        }
    }

    pub fn flat(
        &mut self,
        mut y: f64,
        mut x0: f64,
        mut z0: f64,
        mut w0: f64,
        mut x1: f64,
        mut z1: f64,
        mut w1: f64,
        mut r: f64,
        mut g: f64,
        mut b: f64,
        mut a: f64,
    ) {
        let mut dx: f64 = (x1 - x0);
        let mut dz: f64 = (z1 - z0);
        let mut l: f64 = f64::sqrt(((dx * dx) + (dz * dz)));
        if (l < 1e-3) {
            return;
        }
        let mut nx: f64 = (((-dz) / l) / 2.0);
        let mut nz: f64 = ((dx / l) / 2.0);
        self.light(
            (x0 - (nx * w0)),
            y,
            (z0 - (nz * w0)),
            (x0 + (nx * w0)),
            y,
            (z0 + (nz * w0)),
            (x1 + (nx * w1)),
            y,
            (z1 + (nz * w1)),
            (x1 - (nx * w1)),
            y,
            (z1 - (nz * w1)),
            r,
            g,
            b,
            a,
        );
    }

    pub fn wave(
        &mut self,
        mut x: f64,
        mut d: f64,
        mut radius: f64,
        mut width: f64,
        mut r0: f64,
        mut g0: f64,
        mut b0: f64,
        mut g1: f64,
        mut b1: f64,
    ) {
        if ((x <= 0.0) || (x >= d)) {
            return;
        }
        let mut q: f64 = (x / d);
        let mut r: f64 = (radius * (1.0 - ((1.0 - q) * (1.0 - q))));
        let mut a: f64 = ((1.0 - q) * 0.85);
        let mut y: f64 = (self.ground - 0.4);

        let mut n: i32 = 32;
        for i in (0..n) {
            let mut a0: f64 = ((f64::from((i * 2)) * std::f64::consts::PI) / f64::from(n));
            let mut a1: f64 = ((f64::from(((i + 1) * 2)) * std::f64::consts::PI) / f64::from(n));
            let mut c0: f64 = f64::cos(a0);
            let mut s0: f64 = f64::sin(a0);
            let mut c1: f64 = f64::cos(a1);
            let mut s1: f64 = f64::sin(a1);
            for k in (0..2) {
                let mut in_: f64 = f64::max(0.0, (if (k == 0) { (r - width) } else { r }));
                let mut out: f64 = (if (k == 0) { r } else { (r + (width * 0.35)) });
                let mut ai: f64 = (if (k == 0) { 0.0 } else { a });
                let mut ao: f64 = (if (k == 0) { a } else { 0.0 });
                self.mesh[(LIGHT) as usize].vertex(
                    (c0 * in_),
                    y,
                    (s0 * in_),
                    r0,
                    g0,
                    b0,
                    (ai * self.show),
                );
                self.mesh[(LIGHT) as usize].vertex(
                    (c1 * in_),
                    y,
                    (s1 * in_),
                    r0,
                    g0,
                    b0,
                    (ai * self.show),
                );
                self.mesh[(LIGHT) as usize].vertex(
                    (c1 * out),
                    y,
                    (s1 * out),
                    r0,
                    g1,
                    b1,
                    (ao * self.show),
                );
                self.mesh[(LIGHT) as usize].vertex(
                    (c0 * out),
                    y,
                    (s0 * out),
                    r0,
                    g1,
                    b1,
                    (ao * self.show),
                );
            }
        }
    }

    pub fn mark(
        &mut self,
        mut x0: f64,
        mut y0: f64,
        mut x1: f64,
        mut y1: f64,
        mut z: f64,
        mut r: f64,
        mut g: f64,
        mut b: f64,
        mut a: f64,
    ) {
        self.quad_in(HEAD, x0, y0, x0, y1, x1, y1, x1, y0, z, r, g, b, a, a);
    }

    pub fn quad_in(
        &mut self,
        mut which: i32,
        mut x0: f64,
        mut y0: f64,
        mut x1: f64,
        mut y1: f64,
        mut x2: f64,
        mut y2: f64,
        mut x3: f64,
        mut y3: f64,
        mut z: f64,
        mut r: f64,
        mut g: f64,
        mut b: f64,
        mut a: f64,
        mut end: f64,
    ) {
        self.to(which, x0, y0, z);
        self.mesh[(LIGHT) as usize].vertex(
            self.at[0],
            self.at[1],
            self.at[2],
            r,
            g,
            b,
            (a * self.show),
        );
        self.to(which, x1, y1, z);
        self.mesh[(LIGHT) as usize].vertex(
            self.at[0],
            self.at[1],
            self.at[2],
            r,
            g,
            b,
            (a * self.show),
        );
        self.to(which, x2, y2, z);
        self.mesh[(LIGHT) as usize].vertex(
            self.at[0],
            self.at[1],
            self.at[2],
            r,
            g,
            b,
            (end * self.show),
        );
        self.to(which, x3, y3, z);
        self.mesh[(LIGHT) as usize].vertex(
            self.at[0],
            self.at[1],
            self.at[2],
            r,
            g,
            b,
            (end * self.show),
        );
    }

    pub fn glow_9(
        &mut self,
        mut which: i32,
        mut x: f64,
        mut y: f64,
        mut z: f64,
        mut radius: f64,
        mut r: f64,
        mut g: f64,
        mut b: f64,
        mut a: f64,
    ) {
        for i in (0..12).step_by(2) {
            self.to(which, x, y, z);
            self.mesh[(LIGHT) as usize].vertex(
                self.at[0],
                self.at[1],
                self.at[2],
                r,
                g,
                b,
                (a * self.show),
            );
            for k in (0..3) {
                let mut an: f64 = ((f64::from((i + k)) * std::f64::consts::PI) / 6.0);
                self.to(
                    which,
                    (x + (f64::cos(an) * radius)),
                    (y + (f64::sin(an) * radius)),
                    z,
                );
                self.mesh[(LIGHT) as usize]
                    .vertex(self.at[0], self.at[1], self.at[2], r, g, b, 0.0);
            }
        }
    }

    pub fn burst_sparks(
        &mut self,
        mut x: f64,
        mut d: f64,
        mut cx: f64,
        mut cy: f64,
        mut cz: f64,
        mut n: i32,
        mut reach: f64,
        mut seed: i32,
        mut red: f64,
        mut green: f64,
        mut blue: f64,
    ) {
        if ((x <= 0.0) || (x >= d)) {
            return;
        }
        let mut k: f64 = (x / d);
        let mut out: f64 = (1.0 - (((1.0 - k) * (1.0 - k)) * (1.0 - k)));
        for i in (0..n) {
            let mut an: f64 = ((Self::rnd((i + seed), 1) * std::f64::consts::PI) * 2.0);
            let mut up: f64 = f64::asin(((Self::rnd((i + seed), 2) * 1.5) - 0.5));
            let mut r: f64 = ((reach * (0.35 + (0.65 * Self::rnd((i + seed), 3)))) * out);
            let mut flat: f64 = f64::cos(up);
            self.spark(
                (cx + ((f64::cos(an) * flat) * r)),
                f64::min(
                    (self.ground - 0.5),
                    ((cy - (f64::sin(up) * r)) + ((((14.0 * k) * k) * reach) / 58.0)),
                ),
                (cz + ((f64::sin(an) * flat) * r)),
                ((if (reach > 30.0) { 0.85 } else { 0.55 }) * (1.0 - (k * 0.8))),
                (1.0 - (k * k)),
                red,
                green,
                blue,
            );
        }
    }

    pub fn spark(
        &mut self,
        mut x: f64,
        mut y: f64,
        mut z: f64,
        mut s: f64,
        mut a: f64,
        mut r: f64,
        mut g: f64,
        mut b: f64,
    ) {
        if ((a <= 0.01) || (s <= 0.02)) {
            return;
        }
        self.light(
            (x - s),
            y,
            z,
            x,
            (y - (s * 1.6)),
            z,
            (x + s),
            y,
            z,
            x,
            (y + (s * 1.6)),
            z,
            r,
            g,
            b,
            a,
        );
        self.light(
            x,
            y,
            (z - s),
            x,
            (y - (s * 1.6)),
            z,
            x,
            y,
            (z + s),
            x,
            (y + (s * 1.6)),
            z,
            r,
            g,
            b,
            a,
        );
    }

    pub fn light(
        &mut self,
        mut x0: f64,
        mut y0: f64,
        mut z0: f64,
        mut x1: f64,
        mut y1: f64,
        mut z1: f64,
        mut x2: f64,
        mut y2: f64,
        mut z2: f64,
        mut x3: f64,
        mut y3: f64,
        mut z3: f64,
        mut r: f64,
        mut g: f64,
        mut b: f64,
        mut a: f64,
    ) {
        self.mesh[(LIGHT) as usize].vertex(x0, y0, z0, r, g, b, (a * self.show));
        self.mesh[(LIGHT) as usize].vertex(x1, y1, z1, r, g, b, (a * self.show));
        self.mesh[(LIGHT) as usize].vertex(x2, y2, z2, r, g, b, (a * self.show));
        self.mesh[(LIGHT) as usize].vertex(x3, y3, z3, r, g, b, (a * self.show));
    }

    pub fn face_9(
        &mut self,
        mut pass: i32,
        mut a: &[f64],
        mut b: &[f64],
        mut c: &[f64],
        mut d: &[f64],
        mut r: f64,
        mut g: f64,
        mut bl: f64,
        mut al: f64,
    ) {
        self.mesh[(pass) as usize].vertex(a[0], a[1], a[2], r, g, bl, (al * self.show));
        self.mesh[(pass) as usize].vertex(b[0], b[1], b[2], r, g, bl, (al * self.show));
        self.mesh[(pass) as usize].vertex(c[0], c[1], c[2], r, g, bl, (al * self.show));
        self.mesh[(pass) as usize].vertex(d[0], d[1], d[2], r, g, bl, (al * self.show));
    }

    pub fn ball(
        &mut self,
        mut x: f64,
        mut y: f64,
        mut z: f64,
        mut radius: f64,
        mut r: f64,
        mut g: f64,
        mut b: f64,
        mut a: f64,
    ) {
        for plane in (0..3) {
            for i in (0..12).step_by(2) {
                self.mesh[(LIGHT) as usize].vertex(x, y, z, r, g, b, (a * self.show));
                for k in (0..3) {
                    let mut an: f64 = ((f64::from((i + k)) * std::f64::consts::PI) / 6.0);
                    let mut c: f64 = (f64::cos(an) * radius);
                    let mut s: f64 = (f64::sin(an) * radius);
                    self.mesh[(LIGHT) as usize].vertex(
                        (x + (if (plane == 1) { 0.0 } else { c })),
                        f64::min(
                            (self.ground - 0.2),
                            (y + (if (plane == 2) { 0.0 } else { s })),
                        ),
                        (z + (if (plane == 0) {
                            0.0
                        } else {
                            (if (plane == 1) { c } else { s })
                        })),
                        r,
                        g,
                        b,
                        0.0,
                    );
                }
            }
        }
    }

    pub fn pulse(mut x: f64, mut d: f64) -> f64 {
        if ((x <= 0.0) || (x >= d)) {
            return 0.0;
        }
        let mut s: f64 = f64::sin(((PI * x) / d));
        return (s * s);
    }

    pub fn set(mut v: &mut [f64], mut x: f64, mut y: f64, mut z: f64) {
        v[0] = x;
        v[1] = y;
        v[2] = z;
    }

    pub fn cross(mut o: &mut [f64], mut a: &[f64], mut b: &[f64]) {
        {
            let a0_1 = ((a[1] * b[2]) - (a[2] * b[1]));
            let a0_2 = ((a[2] * b[0]) - (a[0] * b[2]));
            let a0_3 = ((a[0] * b[1]) - (a[1] * b[0]));
            Self::set(&mut *o, a0_1, a0_2, a0_3)
        };
    }

    pub fn normal(mut v: &mut [f64]) -> bool {
        let mut l: f64 = f64::sqrt((((v[0] * v[0]) + (v[1] * v[1])) + (v[2] * v[2])));
        if (l < 1e-4) {
            return false;
        }
        v[0] /= l;
        v[1] /= l;
        v[2] /= l;
        return true;
    }

    pub fn rnd(mut i: i32, mut salt: i32) -> f64 {
        let mut h: i32 = ((i).wrapping_mul(374761393)).wrapping_add((salt).wrapping_mul(668265263));
        h = (h ^ (((h) as u32 >> 13) as i32)).wrapping_mul(1274126177);
        return (f64::from(((h ^ (((h) as u32 >> 16) as i32)) & 0xFFFF)) / 65535.0);
    }

    pub fn noise(mut x: f64, mut y: f64, mut z: f64) -> f64 {
        let mut ix: i32 = ((f64::floor(x)) as i32);
        let mut iy: i32 = ((f64::floor(y)) as i32);
        let mut iz: i32 = ((f64::floor(z)) as i32);
        let mut fx: f64 = emotes::Emotes::smooth((x - f64::from(ix)));
        let mut fy: f64 = emotes::Emotes::smooth((y - f64::from(iy)));
        let mut fz: f64 = emotes::Emotes::smooth((z - f64::from(iz)));
        let mut n: f64 = 0.0;
        for i in (0..8) {
            let mut a: i32 = (i & 1);
            let mut b: i32 = ((i >> 1) & 1);
            let mut c: i32 = (i >> 2);
            n += (((Self::rnd(((ix + a) + (57 * (iy + b))), (iz + c))
                * (if (a == 0) { (1.0 - fx) } else { fx }))
                * (if (b == 0) { (1.0 - fy) } else { fy }))
                * (if (c == 0) { (1.0 - fz) } else { fz }));
        }
        return n;
    }

    pub fn look(&mut self, mut w: f64, mut now: &[f64], mut x: f64, mut y: f64, mut z: f64) {
        for i in 0..(emotes::SIZE) as usize {
            self.past[i] = now[i];
        }
        self.past[(emotes::FLIP) as usize] *= w;
        self.past[(emotes::TURN) as usize] *= w;
        self.past[(emotes::LIFT) as usize] = 0.0;
        self.past[(emotes::SHIFT) as usize] = 0.0;
        treino::Treino::stage(&self.past, x, (y + 12.0), z, &mut self.spot);
        let mut l: f64 = f64::sqrt(((self.spot[0] * self.spot[0]) + (self.spot[2] * self.spot[2])));
        self.eye_x = (if (l < 1e-3) { 0.0 } else { (self.spot[0] / l) });
        self.eye_z = (if (l < 1e-3) { -1.0 } else { (self.spot[2] / l) });
    }

    pub fn build(
        &mut self,
        mut t: f64,
        mut weight: f64,
        mut p: &[f64],
        mut slim: bool,
        mut chest: bool,
        mut helmet: bool,
        mut far: bool,
    ) {
        if (!self.start(weight, &*p)) {
            return;
        }
        for i in 0..(emotes::SIZE) as usize {
            self.pose[i] = p[i];
        }
        self.weight = weight;
        Self::glow(t, &mut self.glow);
        if (self.glow[(COVER) as usize] > 0.01) {
            self.over_skin(
                PARTS,
                t,
                1.0,
                &*p,
                slim,
                (if chest { 1.12 } else { 0.32 }),
                (if helmet { 1.12 } else { 0.58 }),
            );
        }
        self.ground = 1e6;
        self.sign(t);
        self.arrow(t);
        self.disc(t);
        if (!far) {
            self.bits(t);
        }
        self.stars(t);
    }

    pub fn glow(mut t: f64, mut o: &mut [f64]) {
        let mut b: f64 = treino::Treino::beat(t);
        let mut press: f64 = treino::Treino::press(b);
        let mut up: f64 = emotes::Emotes::smooth(((0.75 - press) / 0.5));
        let mut low: f64 = emotes::Emotes::smooth(((press - 0.35) / 0.4));
        let mut plank: f64 = (Self::part(b, 0.8, 6.8) * up);
        let mut push: f64 = (Self::part(b, 7.3, 12.4) * up);
        let mut crunch: f64 = (Self::part(b, 13.0, 19.6) * low);
        let mut flex: f64 = Self::part(b, 20.7, 21.5);
        o[(CHEST) as usize] = (0.8 * push);
        o[(ARM) as usize] = f64::max((0.8 * plank), f64::max(push, flex));
        o[(SHOULDER) as usize] = f64::max((0.9 * plank), f64::max(push, (0.8 * flex)));
        o[(BELLY) as usize] = f64::max((0.4 * plank), crunch);
        o[(BACK) as usize] = (0.7 * plank);
        o[(THIGH) as usize] = f64::max((0.9 * plank), (0.8 * crunch));
        o[(CALF) as usize] = (0.3 * plank);
        o[(COVER) as usize] = (emotes::Emotes::smooth(((b + 0.05) / 0.6))
            * (1.0 - emotes::Emotes::smooth(((b - treino::END) / 0.4))));
    }

    pub fn part(mut b: f64, mut from: f64, mut to: f64) -> f64 {
        return (emotes::Emotes::smooth(((b - from) / 0.3))
            * (1.0 - emotes::Emotes::smooth(((b - to) / 0.3))));
    }

    pub fn tone(&mut self, mut r: f64, mut g: f64, mut b: f64) -> bool {
        self.color[0] = r;
        self.color[1] = g;
        self.color[2] = b;
        self.color[3] = 1.0;
        return true;
    }

    pub fn clamp(mut v: f64, mut most: i32) -> i32 {
        return (if (v <= 0.0) {
            0
        } else {
            i32::min(most, ((v) as i32))
        });
    }

    pub fn stage(&mut self, mut x: f64, mut y: f64, mut z: f64) {
        {
            let a0_1 = self.weight;
            treino::Treino::unstage(&self.pose, a0_1, x, y, z, &mut self.at)
        };
    }

    pub fn screen(&mut self, mut x: f64, mut y: f64, mut near: f64) {
        self.stage(
            (((-self.eye_z) * x) + (self.eye_x * near)),
            y,
            ((self.eye_x * x) + (self.eye_z * near)),
        );
    }

    pub fn across(&mut self, mut v: &[f64]) -> f64 {
        return (((-self.eye_z) * v[0]) + (self.eye_x * v[2]));
    }

    pub fn arm(&mut self, mut which: i32, mut y: f64, mut z: f64, mut o: &mut [f64]) {
        {
            let a0_4 = self.pose.clone();
            self.limb(
                which,
                (if (which == R_ARM) { -1.5 } else { 1.5 }),
                y,
                z,
                &a0_4,
            )
        };
        {
            let a1_1 = self.at[0];
            let a1_2 = self.at[1];
            let a1_3 = self.at[2];
            treino::Treino::stage(&self.pose, a1_1, a1_2, a1_3, &mut *o)
        };
    }

    pub fn vertex(&mut self, mut pass: i32, mut r: f64, mut g: f64, mut b: f64, mut a: f64) {
        self.mesh[(pass) as usize].vertex(
            self.at[0],
            self.at[1],
            self.at[2],
            r,
            g,
            b,
            (a * self.show),
        );
    }

    pub fn sign(&mut self, mut t: f64) {
        let mut b: f64 = treino::Treino::beat(t);
        let mut swap: f64 = f64::min(1.0, (f64::abs((b - 12.8)) / 0.25));
        let mut gone: f64 = ((1.0 - emotes::Emotes::smooth(((b - treino::END) / 0.35)))
            * emotes::Emotes::smooth(swap));
        let mut beat: f64 = Self::pulse((b - f64::floor(b)), 0.5);
        let mut big: f64 =
            ((emotes::Emotes::back_out(((b - 0.35) / 0.35)) * gone) * (1.0 + (0.035 * beat)));
        let mut small: f64 = (emotes::Emotes::back_out(((b - 0.55) / 0.35)) * gone);
        let mut top: f64 = (if (b > 12.8) { 13.4 } else { -2.0 });
        let mut near: f64 = (if (b > 12.8) { 17.0 } else { -7.0 });
        self.plate(BIG, big, (top + 0.2), 0.3, near, 0.16, 0.16, 0.19);
        self.plate(SMALL, small, (top + 0.12), 0.22, near, 0.16, 0.16, 0.19);
        self.plate(BIG, big, top, 0.0, (near + 0.15), 1.0, 1.0, 1.0);
        self.plate(SMALL, small, top, 0.0, (near + 0.15), 1.0, 1.0, 1.0);
    }

    pub fn plate(
        &mut self,
        mut list: &[f64],
        mut size: f64,
        mut top: f64,
        mut grow: f64,
        mut near: f64,
        mut r: f64,
        mut g: f64,
        mut b: f64,
    ) {
        if (size <= 0.02) {
            return;
        }
        for i in (0..(list.len() as i32)).step_by(4) {
            let mut x0: f64 = ((list[(i) as usize] * size) - grow);
            let mut y0: f64 = (((top + 5.0) + ((list[(i + 1) as usize] - 5.0) * size)) - grow);
            let mut x1: f64 = ((list[(i + 2) as usize] * size) + grow);
            let mut y1: f64 = (((top + 5.0) + ((list[(i + 3) as usize] - 5.0) * size)) + grow);
            for c in (0..4) {
                self.screen(
                    (if (c < 2) { x0 } else { x1 }),
                    (if ((c == 0) || (c == 3)) { y0 } else { y1 }),
                    near,
                );
                self.vertex(SHAPE, r, g, b, 1.0);
            }
        }
    }

    pub fn arrow(&mut self, mut t: f64) {
        let mut b: f64 = treino::Treino::beat(t);
        let mut half: f64 = f64::floor((b * 2.0));
        let mut q: f64 = ((b * 2.0) - half);
        let mut up: bool = ((((half) as i32) & 1) != 0);
        let mut on: f64 = (((emotes::Emotes::smooth(((b - 1.0) / 0.2))
            * (1.0 - emotes::Emotes::smooth(((b - 19.5) / 0.2))))
            * (1.0 - Self::pulse((b - 6.75), 0.8)))
            * (1.0 - Self::pulse((b - 12.4), 0.9)));
        let mut size: f64 = (((0.62 * on) * f64::max(0.0, emotes::Emotes::back_out((q / 0.3))))
            * (1.0 - emotes::Emotes::smooth(((q - 0.82) / 0.18))));
        if (size <= 0.02) {
            return;
        }
        let mut tall: f64 = emotes::Emotes::smooth(((b - 12.6) / 0.4));
        let mut ahead: f64 = (16.5 - (7.5 * tall));
        let mut go: f64 = (5.0 * (emotes::Emotes::smooth(q) - 0.5));
        let mut y: f64 = ((20.0 - (11.0 * tall)) + (if up { (-go) } else { go }));
        {
            let a50_1 = (((-f64::sin(self.pose[(emotes::TURN) as usize])) * ahead)
                + (self.pose[(emotes::SHIFT) as usize] / treino::SCALE));
            let a50_3 = ((-f64::cos(self.pose[(emotes::TURN) as usize])) * ahead);
            Self::set(&mut self.spot, a50_1, y, a50_3)
        };
        let mut x: f64 = {
            let a51_0 = self.spot.clone();
            self.across(&a51_0)
        };
        let mut near: f64 = ((self.eye_x * self.spot[0]) + (self.eye_z * self.spot[2]));
        let mut s: f64 = (if up { size } else { (-size) });
        for k in (0..2) {
            for &c in ARROW.iter() {
                self.screen(
                    ((x + (size * c[0])) + (if (k == 0) { 0.55 } else { 0.0 })),
                    ((y + (s * c[1])) + (if (k == 0) { 0.4 } else { 0.0 })),
                    (near + (f64::from(k) * 0.15)),
                );
                if up {
                    self.vertex(
                        SHAPE,
                        (if (k == 0) { 0.05 } else { 0.16 }),
                        (if (k == 0) { 0.36 } else { 0.66 }),
                        (if (k == 0) { 0.72 } else { 1.0 }),
                        1.0,
                    );
                } else {
                    self.vertex(
                        SHAPE,
                        (if (k == 0) { 0.55 } else { 0.98 }),
                        (if (k == 0) { 0.06 } else { 0.22 }),
                        (if (k == 0) { 0.04 } else { 0.1 }),
                        1.0,
                    );
                }
            }
        }
    }

    pub fn disc(&mut self, mut t: f64) {
        let mut b: f64 = treino::Treino::beat(t);
        let mut r: f64 = (21.0 * emotes::Emotes::back_out(((b - 0.1) / 0.6)));
        let mut a: f64 = ((0.2 * emotes::Emotes::smooth(((b - 0.1) / 0.4)))
            * (1.0 - emotes::Emotes::smooth(((b - treino::END) / 0.4))));
        if ((a <= 0.01) || (r <= 0.1)) {
            return;
        }
        for k in (0..2) {
            for i in (0..40) {
                for c in (0..4) {
                    let mut an: f64 =
                        ((f64::from((i + (if ((c == 1) || (c == 2)) { 1 } else { 0 })))
                            * std::f64::consts::PI)
                            / 20.0);
                    let mut s: f64 = (if (k == 0) {
                        (if (c < 2) { 0.0 } else { r })
                    } else {
                        (if (c < 2) { r } else { (r + 0.5) })
                    });
                    self.stage((f64::cos(an) * s), 23.8, (f64::sin(an) * s));
                    self.vertex(LIGHT, 1.0, 1.0, 1.0, (if (k == 0) { a } else { (2.4 * a) }));
                }
            }
        }
    }

    pub fn bits(&mut self, mut t: f64) {
        let mut b: f64 = treino::Treino::beat(t);
        for &at0 in BREATHS.iter() {
            for i in (0..6) {
                let mut x: f64 = (((b - at0) * treino::BEAT) - (0.02 * f64::from(i)));
                if ((x <= 0.0) || (x > 0.8)) {
                    continue;
                }
                let mut s: f64 = (if ((i % 2) != 0) { 1.0 } else { -1.0 });
                self.to(
                    HEAD,
                    (s * (1.5 + ((7.0 * x) * (1.0 + (0.3 * Self::rnd(i, 8)))))),
                    ((-1.6 + (3.0 * x)) - ((5.0 * x) * x)),
                    (-9.0 - ((9.0 * x) * (0.7 + (0.6 * Self::rnd(i, 7))))),
                );
                {
                    let a50_1 = self.at[0];
                    let a50_2 = self.at[1];
                    let a50_3 = self.at[2];
                    treino::Treino::stage(&self.pose, a50_1, a50_2, a50_3, &mut self.spot)
                };
                self.bit(
                    self.spot[0],
                    self.spot[1],
                    self.spot[2],
                    (0.7 + (2.2 * emotes::Emotes::smooth((x / 0.7)))),
                    0.93,
                    0.95,
                    0.98,
                    ((0.45 * emotes::Emotes::smooth((x / 0.05)))
                        * (1.0 - emotes::Emotes::smooth(((x - 0.2) / 0.55)))),
                );
            }
        }
    }

    pub fn bit(
        &mut self,
        mut x: f64,
        mut y: f64,
        mut z: f64,
        mut size: f64,
        mut r: f64,
        mut g: f64,
        mut b: f64,
        mut a: f64,
    ) {
        if (a <= 0.02) {
            return;
        }
        Self::set(&mut self.other, x, 0.0, z);
        let mut right: f64 = {
            let a1_0 = self.other.clone();
            self.across(&a1_0)
        };
        let mut near: f64 = ((self.eye_x * x) + (self.eye_z * z));
        let mut h: f64 = (size / 2.0);
        y = f64::min(FLOOR, y);
        for c in (0..4) {
            self.screen(
                (right + (if (c < 2) { (-h) } else { h })),
                (y + (if ((c == 0) || (c == 3)) { (-h) } else { h })),
                near,
            );
            self.vertex(LIGHT, r, g, b, a);
        }
    }

    pub fn stars(&mut self, mut t: f64) {
        let mut b: f64 = treino::Treino::beat(t);
        for &s in STARS.iter() {
            let mut k: f64 = (5.0 * Self::pulse((b - s), 0.6));
            if (k <= 0.1) {
                continue;
            }
            for which in (R_ARM..=L_ARM) {
                {
                    let mut a3_3 = std::mem::take(&mut self.spot);
                    let r = self.arm(which, 1.2, -2.6, &mut a3_3);
                    *(&mut self.spot) = a3_3;
                    r
                };
                let mut x: f64 = {
                    let a4_0 = self.spot.clone();
                    self.across(&a4_0)
                };
                let mut y: f64 = self.spot[1];
                let mut near: f64 =
                    (((self.eye_x * self.spot[0]) + (self.eye_z * self.spot[2])) + 2.5);
                for i in (0..2) {
                    for c in (0..4) {
                        let mut along: f64 = (if (c == 0) {
                            (-k)
                        } else {
                            (if (c == 2) { k } else { 0.0 })
                        });
                        let mut wide: f64 = ((if (c == 1) {
                            k
                        } else {
                            (if (c == 3) { (-k) } else { 0.0 })
                        }) * 0.14);
                        self.screen(
                            (x + (if (i == 0) { along } else { wide })),
                            (y + (if (i == 0) { wide } else { along })),
                            near,
                        );
                        self.vertex(LIGHT, 1.0, 1.0, 1.0, 0.95);
                    }
                }
            }
        }
    }
}
const FRONT: &[&str] = &[
    "NNn--nNN", "CCC--CCC", "CCCccCCC", "cCCccCCc", "-cc--cc-", "OoAaaAoO", "O------O", "OoAaaAoO",
    "O------O", "NoAaaAoN", "PPPPPPPP", "PPPPPPPP",
];
const REAR: &[&str] = &[
    "BBb--bBB", "BBB--BBB", "BbB--BbB", "BBb--bBB", "bBB--BBb", "-BB--BB-", "N-b--b-N", "NNb--bNN",
    "NNn--nNN", "NNn--nNN", "PPPPPPPP", "PPPPPPPP",
];
const FLANK: &[&str] = &[
    "NNNN", "NnnN", "NOoN", "-Oo-", "nOon", "-Oo-", "nOon", "-Oo-", "nOon", "NNnN", "PPPP", "PPPP",
];
const LIMB: &[&str] = &[
    "SSSS", "SSSS", "sSSs", "-MM-", "MMMM", "mMMm", "-nn-", "FFFF", "FFFF", "fFFf", "GGGG", "GGGG",
];
const LEG: &[&str] = &[
    "PPPP", "PPPP", "PPPP", "TTTT", "TTTT", "tTTt", "-nn-", "KKKK", "KKKK", "kKKk", "GGGG", "GGGG",
];
