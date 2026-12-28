//! Os efeitos do Despertar Sombrio.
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
use super::{despertar, emotes};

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
pub const INKED: &'static [i32] = &[HEAD, BODY, R_ARM, R_LEG];
pub const SWING: &'static [&'static [f64]] = &[
    &[7.2, 0.9, -0.15, -0.2, 0.0, -0.55, -0.85],
    &[7.54, 0.45, -0.88, 0.15, 0.3, 0.0, -0.95],
    &[7.6, 0.45, -0.88, 0.15, 0.3, 0.0, -0.95],
    &[7.88, -0.74, 0.42, -0.52, -0.3, -0.6, -0.72],
    &[8.6, -0.66, 0.48, -0.58, -0.25, -0.55, -0.8],
];
pub const LENGTH: f64 = 26.0;
pub const HILT: &'static [&'static [f64]] = &[
    &[-4.3, 0.0],
    &[-4.0, 0.85],
    &[-3.3, 0.85],
    &[-3.2, 0.5],
    &[2.0, 0.5],
    &[2.05, 3.3],
    &[3.1, 2.9],
    &[3.15, 0.0],
];
pub const BLADE: &'static [&'static [f64]] = &[
    &[3.1, 2.0],
    &[5.5, 2.6],
    &[9.5, 2.35],
    &[13.0, 2.65],
    &[17.0, 2.4],
    &[20.5, 2.6],
    &[23.2, 1.6],
    &[LENGTH, 0.0],
];
pub const CRACK: &'static [&'static [f64]] = &[
    &[4.0, 0.2, 7.5, -0.5],
    &[7.5, -0.5, 10.5, 0.6],
    &[10.5, 0.6, 14.5, -0.3],
    &[14.5, -0.3, 18.0, 0.5],
    &[18.0, 0.5, 22.5, -0.1],
    &[7.5, -0.5, 9.0, -1.6],
    &[10.5, 0.6, 12.2, 1.7],
    &[14.5, -0.3, 16.0, -1.6],
    &[18.0, 0.5, 19.4, 1.6],
];
pub const BOLT: f64 = 0.3;
pub const CRACKS: i32 = 9;

#[derive(Debug, Clone)]
pub struct DespertarFx {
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
    pub old: Vec<f64>,
    pub bolt: Vec<f64>,
}

impl DespertarFx {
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
            old: vec![0.0; (emotes::SIZE) as usize],
            bolt: vec![0.0; (4 * 32) as usize],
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
        return false;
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
        let mut order: f64 = (if (which == R_ARM) {
            (((12.0 - y) / 12.0) * 0.34)
        } else {
            (if (which == BODY) {
                ((0.24 + (((x + 4.0) / 8.0) * 1.18)) + ((f64::abs((y - 3.0)) / 9.0) * 0.1))
            } else {
                (if (which == R_LEG) {
                    ((0.46 + (((y - 12.0) / 12.0) * 0.3)) + (f64::max(0.0, (x + 1.0)) * 0.12))
                } else {
                    ((0.4 + (((x + 4.0) / 8.0) * 0.98)) + (((y + 8.0) / 8.0) * 0.06))
                })
            })
        });
        let mut in_: f64 = ((creep - order)
            - ((0.42 * f64::min(1.0, (creep * 5.0)))
                * (Self::noise(((x * 0.55) + 9.0), ((y * 0.4) + 5.0), ((z * 0.55) + 13.0)) - 0.5)));
        if (in_ <= 0.0) {
            return false;
        }
        let mut grain: f64 = Self::rnd(
            ((((x * 2.0) + 0.5).floor() as i32) + (64 * (((y * 2.0) + 0.5).floor() as i32))),
            ((((z * 2.0) + 0.5).floor() as i32) + 40),
        );
        let mut streak: f64 = (emotes::Emotes::smooth(
            ((Self::noise(
                ((x * 1.9) + 3.0),
                ((y * 0.3) - (t * 2.4)),
                ((z * 1.9) + 7.0),
            ) - 0.7)
                / 0.12),
        ) * 0.85);
        let mut hot: f64 = f64::max(
            streak,
            (0.9 * (1.0 - emotes::Emotes::smooth((in_ / 0.045)))),
        );
        self.color[0] = ((0.035 + (0.025 * grain)) + (0.88 * hot));
        self.color[1] = ((0.025 + (0.015 * grain)) + (0.03 * hot));
        self.color[2] = ((0.045 + (0.02 * grain)) + (0.06 * hot));
        self.color[3] = (0.98 * emotes::Emotes::smooth((in_ / 0.02)));
        return true;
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

    pub fn glow(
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
        let mut skin: f64 = (if chest { 1.12 } else { 0.32 });
        let mut hat: f64 = (if helmet { 1.14 } else { 0.58 });
        let mut rim: f64 = Self::rim(t);
        if (rim > 0.02) {
            self.body(
                RIM,
                slim,
                ((if chest { 1.05 } else { 0.3 }) + 0.36),
                1.0,
                0.07,
                0.11,
                (0.95 * rim),
                &*p,
            );
            self.body(
                HALO,
                slim,
                ((if chest { 1.05 } else { 0.3 }) + 0.95),
                1.0,
                0.03,
                0.08,
                (0.3 * rim),
                &*p,
            );
        }
        let mut creep: f64 = Self::creep(t);
        if (creep > 0.0) {
            self.over_skin(INKED, t, creep, &*p, slim, skin, hat);
        }
        self.trail(t);
        self.wisps(t, (if far { 14 } else { 46 }));
        self.stand(&*p, weight);
        self.sword(t, &*p);
        self.blade(t);
        self.bolts(t, (if far { 3 } else { 7 }));
        self.floor(t);
        self.eye(t, hat);
        self.sparks(t, (if far { 20 } else { 44 }));
        self.flashes(t);
    }

    pub fn creep(mut t: f64) -> f64 {
        return ((((0.03 * despertar::Despertar::heart(t))
            + (0.74 * emotes::Emotes::smooth(((t - 1.7) / 2.7))))
            + (0.28 * emotes::Emotes::smooth(((t - despertar::BURST) / 0.3))))
            - (1.25 * emotes::Emotes::smooth(((t - despertar::END) / 0.55))));
    }

    pub fn rim(mut t: f64) -> f64 {
        return f64::min(
            1.0,
            ((0.4 * despertar::Despertar::heart(t))
                + (((0.95 * emotes::Emotes::smooth(((t - despertar::BURST) / 0.1)))
                    * (1.0 - (0.55 * emotes::Emotes::smooth(((t - 6.6) / 0.8)))))
                    * (1.0 - emotes::Emotes::smooth(((t - despertar::END) / 0.4))))),
        );
    }

    pub fn power(mut t: f64) -> f64 {
        let mut leak: f64 = ((0.4 * emotes::Emotes::smooth(((t - 1.0) / 2.4)))
            * (1.0 - emotes::Emotes::smooth(((t - 4.35) / 0.15))));
        return f64::max(
            leak,
            ((emotes::Emotes::smooth(((t - despertar::BURST) / 0.08))
                * (1.0 - (0.45 * emotes::Emotes::smooth(((t - 8.0) / 0.7)))))
                * (1.0 - emotes::Emotes::smooth(((t - 10.1) / 0.5)))),
        );
    }

    pub fn sword(&mut self, mut t: f64, mut p: &[f64]) {
        self.hand(L_ARM, &*p);
        for i in 0..(3) as usize {
            self.left[i] = self.at[i];
        }
        self.hand(R_ARM, &*p);
        for i in 0..(3) as usize {
            self.grip[i] = self.at[i];
        }
        {
            let a2_1 = (self.left[0] - self.grip[0]);
            let a2_2 = (self.left[1] - self.grip[1]);
            let a2_3 = (self.left[2] - self.grip[2]);
            Self::set(&mut self.point, a2_1, a2_2, a2_3)
        };
        if (!Self::normal(&mut self.point)) {
            Self::set(&mut self.point, 1.0, 0.0, 0.0);
        }
        let mut free: f64 = emotes::Emotes::smooth((((t - despertar::FREE) + 0.05) / 0.22));
        for i in (0..3) {
            let mut one: f64 = despertar::Despertar::track(SWING, t, (1 + i));
            self.point[(i) as usize] += ((one - self.point[(i) as usize]) * free);
            self.face[(i) as usize] = despertar::Despertar::track(SWING, t, (4 + i));
        }
        self.aim(LENGTH);
    }

    pub fn sword_at(&mut self, mut t: f64, mut p: &[f64], mut out: &mut [f64]) {
        self.show = 1.0;
        self.ground = (GROUND + (p[(emotes::LIFT) as usize] / 0.9375));
        self.place(&*p);
        self.sword(t, &*p);
        for i in 0..(3) as usize {
            out[i] = self.grip[i];
        }
        for i in 0..(3) as usize {
            out[(3) as usize + i] = self.point[i];
        }
        for i in 0..(3) as usize {
            out[(6) as usize + i] = self.left[i];
        }
    }

    pub fn forged(mut t: f64) -> f64 {
        return (emotes::Emotes::smooth(((t - 0.3) / 0.6))
            * (1.0 - emotes::Emotes::smooth(((t - despertar::END) / 0.5))));
    }

    pub fn blade(&mut self, mut t: f64) {
        let mut made: f64 = Self::forged(t);
        if (made <= 0.02) {
            return;
        }
        let mut heat: f64 = f64::min(
            1.0,
            (((0.25 * emotes::Emotes::smooth(((t - 0.9) / 0.6)))
                + (0.6 * despertar::Despertar::heart(t)))
                + Self::power(t)),
        );
        let mut glow: f64 = (f64::min(
            1.0,
            ((0.35 * emotes::Emotes::smooth(((t - 0.5) / 0.4))) + (0.6 * heat)),
        ) * emotes::Emotes::smooth((made / 0.2)));
        Self::set(&mut self.ink, 0.1, 0.045, 0.05);
        self.flat = 0.75;
        self.line(HILT, made);
        {
            let a31_1 = self.wide.clone();
            self.tube(((HILT.len() as i32) - 1), &a31_1, glow)
        };
        Self::set(&mut self.ink, 0.075, 0.068, 0.085);
        self.flat = 0.24;
        self.line(BLADE, made);
        {
            let a34_1 = self.wide.clone();
            self.tube(((BLADE.len() as i32) - 1), &a34_1, glow)
        };
        for k in (0..((BLADE.len() as i32) - 1)) {
            let mut s0: f64 = (BLADE[(k) as usize][0] * made);
            let mut s1: f64 = (BLADE[(k + 1) as usize][0] * made);
            let mut w0: f64 = (BLADE[(k) as usize][1] * made);
            let mut w1: f64 = (BLADE[(k + 1) as usize][1] * made);
            for i in (0..4) {
                let mut e: f64 = (if (i < 2) { 1.0 } else { -1.0 });
                let mut f: f64 = (if ((i % 2) == 0) { 1.0 } else { -1.0 });
                let mut c: f64 = (if (i < 2) { 0.44 } else { 0.3 });
                self.quad(
                    SHAPE,
                    s0,
                    (w0 * e),
                    (0.03 * f),
                    s1,
                    (w1 * e),
                    (0.03 * f),
                    s1,
                    ((w1 - (0.55 * f64::min(1.0, w1))) * e),
                    ((0.05 + (0.13 * f64::min(1.0, w1))) * f),
                    s0,
                    ((w0 - 0.55) * e),
                    (0.18 * f),
                    c,
                    (c * 0.92),
                    c,
                    1.0,
                );
            }
        }
        if (heat <= 0.02) {
            return;
        }
        for &c in CRACK.iter() {
            let mut ds: f64 = (c[2] - c[0]);
            let mut dw: f64 = (c[3] - c[1]);
            let mut l: f64 = f64::sqrt(((ds * ds) + (dw * dw)));
            let mut ns: f64 = ((-dw) / l);
            let mut nw: f64 = (ds / l);
            for pass in (0..2) {
                let mut r: f64 = ((if (pass == 0) { 0.42 } else { 0.17 }) * made);
                let mut a: f64 = (heat * (if (pass == 0) { 0.55 } else { 1.0 }));
                let mut end: f64 = (if (((c[0] >= 18.0) || (c[3] > 1.0)) || (c[3] < -1.0)) {
                    0.25
                } else {
                    1.0
                });
                for f in ((-1)..=1).step_by(2) {
                    let mut h0: f64 = (f64::from(f) * (0.68 - (0.2 * f64::abs(c[1]))));
                    let mut h1: f64 = (f64::from(f) * (0.68 - (0.2 * f64::abs(c[3]))));
                    self.quad(
                        LIGHT,
                        ((c[0] + (ns * r)) * made),
                        (c[1] + (nw * r)),
                        h0,
                        ((c[2] + ((ns * r) * end)) * made),
                        (c[3] + ((nw * r) * end)),
                        h1,
                        ((c[2] - ((ns * r) * end)) * made),
                        (c[3] - ((nw * r) * end)),
                        h1,
                        ((c[0] - (ns * r)) * made),
                        (c[1] - (nw * r)),
                        h0,
                        1.0,
                        (if (pass == 0) { 0.05 } else { 0.42 }),
                        (if (pass == 0) { 0.09 } else { 0.4 }),
                        a,
                    );
                }
            }
        }
    }

    pub fn past(&mut self, mut t: f64, mut now: f64) -> f64 {
        despertar::Despertar::upper(f64::max(0.0, t), &mut self.old);
        {
            let a1_0 = self.old.clone();
            self.place(&a1_0)
        };
        self.ground = (GROUND + (self.old[(emotes::LIFT) as usize] / 0.9375));
        {
            let a2_1 = self.old.clone();
            self.sword(t, &a2_1)
        };
        return (now - self.ground);
    }

    pub fn trail(&mut self, mut t: f64) {
        if ((t < despertar::SLASH) || (t > 8.25)) {
            return;
        }
        let mut now: f64 = self.ground;
        let mut fade: f64 = (1.0 - emotes::Emotes::smooth(((t - 7.92) / 0.3)));
        let mut n: i32 = 14;
        for k in (0..=n) {
            let mut dy: f64 = self.past(
                f64::max(
                    (despertar::SLASH - 0.04),
                    (f64::min(t, 7.9) - (f64::from(k) * 0.016)),
                ),
                now,
            );
            for i in (0..3) {
                self.on_sword(
                    (if (i == 0) {
                        LENGTH
                    } else {
                        (if (i == 1) { 22.0 } else { 9.0 })
                    }),
                    0.0,
                    0.0,
                );
                {
                    let a4_1 = self.at[0];
                    let a4_2 = f64::min((self.at[1] + dy), (now - 0.3));
                    let a4_3 = self.at[2];
                    Self::set(
                        (if (i == 0) {
                            &mut self.tip
                        } else {
                            (if (i == 1) {
                                &mut self.middle
                            } else {
                                &mut self.inner
                            })
                        }),
                        a4_1,
                        a4_2,
                        a4_3,
                    )
                };
            }
            let mut a: f64 = (fade * (1.0 - (f64::from(k) / f64::from(n))));
            let mut b: f64 = (fade * (1.0 - ((f64::from(k) - 1.0) / f64::from(n))));
            if (k > 0) {
                {
                    let a5_0 = self.tip.clone();
                    let a5_1 = self.tip0.clone();
                    let a5_2 = self.middle0.clone();
                    let a5_3 = self.middle.clone();
                    self.band(
                        &a5_0,
                        &a5_1,
                        &a5_2,
                        &a5_3,
                        1.0,
                        0.35,
                        0.38,
                        (0.95 * a),
                        (0.95 * b),
                        (0.7 * b),
                        (0.7 * a),
                    )
                };
                {
                    let a6_0 = self.middle.clone();
                    let a6_1 = self.middle0.clone();
                    let a6_2 = self.inner0.clone();
                    let a6_3 = self.inner.clone();
                    self.band(
                        &a6_0,
                        &a6_1,
                        &a6_2,
                        &a6_3,
                        0.9,
                        0.03,
                        0.08,
                        (0.7 * a),
                        (0.7 * b),
                        0.0,
                        0.0,
                    )
                };
            }
            for i in 0..(3) as usize {
                self.tip0[i] = self.tip[i];
            }
            for i in 0..(3) as usize {
                self.middle0[i] = self.middle[i];
            }
            for i in 0..(3) as usize {
                self.inner0[i] = self.inner[i];
            }
        }
        self.ground = now;
    }

    pub fn birth(mut kind: i32, mut t: f64) -> f64 {
        if (t >= 10.2) {
            return 0.0;
        }
        let mut after: f64 = emotes::Emotes::smooth((((t - despertar::BURST) + 0.02) / 0.05));
        let mut calm: f64 = emotes::Emotes::smooth(((t - 8.0) / 0.6));
        if (kind == 0) {
            return f64::max(
                ((0.6 * emotes::Emotes::smooth(((t - 0.8) / 1.8)))
                    * (1.0 - emotes::Emotes::smooth(((t - 4.3) / 0.1)))),
                (after * (1.0 - (0.35 * calm))),
            );
        }
        if (kind == 1) {
            return f64::max(
                ((0.6 * emotes::Emotes::smooth(((t - 2.6) / 1.4)))
                    * (1.0 - emotes::Emotes::smooth(((t - 4.3) / 0.1)))),
                (after * (1.0 - (0.1 * calm))),
            );
        }
        return f64::max(
            ((0.35 * emotes::Emotes::smooth(((t - 1.8) / 1.6)))
                * (1.0 - emotes::Emotes::smooth(((t - 4.3) / 0.1)))),
            (after * (1.0 - (0.55 * calm))),
        );
    }

    pub fn wisps(&mut self, mut t: f64, mut count: i32) {
        let mut now: f64 = self.ground;
        let mut last: f64 = (1.0 - emotes::Emotes::smooth(((t - 10.5) / 0.5)));
        if (last <= 0.0) {
            return;
        }
        let mut n: i32 = 5;
        self.flat = 0.5;
        Self::set(&mut self.ink, 0.035, 0.025, 0.04);
        for i in (0..count) {
            let mut kind: i32 = (if ((i % 5) < 2) {
                0
            } else {
                (if ((i % 5) < 4) { 1 } else { 2 })
            });
            let mut life: f64 = (0.7 + (0.6 * Self::rnd(i, 7)));
            let mut turn: f64 = ((t / life) + Self::rnd(i, 8));
            let mut k: f64 = (turn - f64::floor(turn));
            let mut born: f64 = (t - (k * life));
            let mut id: i32 = (i + (((f64::floor(turn)) as i32) * 71));
            if ((born < 0.0) || (Self::rnd(id, 9) >= Self::birth(kind, born))) {
                continue;
            }
            let mut dy: f64 = self.past(born, now);
            if (kind == 0) {
                let mut s: f64 = Self::rnd(id, 3);
                if (born < despertar::FREE) {
                    s = (if (s < 0.5) {
                        (s * 0.5)
                    } else {
                        (0.45 + (s * 0.55))
                    });
                }
                self.on_sword(
                    ((1.0 + (24.0 * s)) * Self::forged(born)),
                    (3.0 * (Self::rnd(id, 4) - 0.5)),
                    0.0,
                );
            } else if (kind == 1) {
                let mut where_: f64 = Self::rnd(id, 3);
                if (where_ < 0.35) {
                    self.to(R_ARM, -1.0, (1.0 + (8.0 * Self::rnd(id, 4))), 1.0);
                } else if (where_ < 0.65) {
                    self.to(
                        BODY,
                        (-2.0 + (1.5 * Self::rnd(id, 5))),
                        (1.0 + (9.0 * Self::rnd(id, 4))),
                        2.0,
                    );
                } else {
                    self.to(
                        HEAD,
                        (-3.5 + (3.0 * Self::rnd(id, 5))),
                        (-8.0 + (3.0 * Self::rnd(id, 4))),
                        2.0,
                    );
                }
            } else {
                let mut an: f64 = ((Self::rnd(id, 3) * std::f64::consts::PI) * 2.0);
                let mut r: f64 = (4.0 + (13.0 * Self::rnd(id, 4)));
                {
                    let a54_2 = (self.ground - 0.5);
                    Self::set(&mut self.at, (f64::cos(an) * r), a54_2, (f64::sin(an) * r))
                };
            }
            {
                let a55_1 = self.at[0];
                let a55_2 = f64::min((self.at[1] + dy), (now - 0.5));
                let a55_3 = self.at[2];
                Self::set(&mut self.from, a55_1, a55_2, a55_3)
            };
            self.ground = now;
            let mut blast: f64 =
                (1.0 - emotes::Emotes::smooth((((born - despertar::BURST) - 0.12) / 0.3)));
            if (born < (despertar::BURST - 0.04)) {
                blast = 0.0;
            }
            let mut an: f64 = ((Self::rnd(id, 11) * std::f64::consts::PI) * 2.0);
            let mut dx: f64 = f64::cos(an);
            let mut dz: f64 = f64::sin(an);
            let mut rise: f64 =
                ((if (kind == 2) { 17.0 } else { 15.0 }) + (17.0 * Self::rnd(id, 5)));
            let mut push: f64 = ((2.0 + (4.0 * Self::rnd(id, 6)))
                + ((24.0 * blast) * (0.4 + (0.6 * Self::rnd(id, 12)))));
            let mut turn_to: f64 = (if (Self::rnd(id, 13) < 0.5) { 1.0 } else { -1.0 });
            let mut r: f64 = (((last * (0.45 + ((0.85 * Self::rnd(id, 10)) * Self::rnd(id, 15))))
                * (1.0 + (0.6 * blast)))
                * f64::sqrt(f64::max(
                    0.0,
                    f64::sin((PI * f64::min(1.0, (0.08 + (0.92 * k))))),
                )));
            for j in (0..=n) {
                let mut u: f64 = (f64::from(j) / f64::from(n));
                let mut q: f64 = f64::max(0.0, (k - ((0.42 + (0.2 * blast)) * u)));
                let mut out: f64 = (1.0 - ((1.0 - q) * (1.0 - q)));
                let mut twist: f64 = ((6.5 * q) + (Self::rnd(id, 14) * 6.0));
                let mut sway: f64 = (((1.2 + (3.2 * q)) * f64::sin(twist)) * turn_to);
                let mut tail: f64 = (f64::sin((PI * f64::powf(u, 0.75)))
                    * (1.0 + (0.28 * f64::sin(((15.0 * u) + f64::from(id))))));
                let mut fat: f64 = (r * f64::max(0.0, tail));
                self.spine[(j * 4) as usize] = ((self.from[0] + ((dx * push) * out)) - (dz * sway));
                self.spine[((j * 4) + 1) as usize] = f64::min(
                    ((self.from[1]
                        - ((rise * ((0.35 * q) + ((0.65 * q) * q))) * (1.0 - (0.35 * blast))))
                        - ((0.8 * f64::cos(twist)) * q)),
                    ((now - (0.55 * fat)) - 0.25),
                );
                self.spine[((j * 4) + 2) as usize] =
                    ((self.from[2] + ((dz * push) * out)) + (dx * sway));
                self.spine[((j * 4) + 3) as usize] = fat;
            }
            if ((id % 6) == 0) {
                Self::set(&mut self.edge, 0.22, 0.16, 1.0);
            } else {
                Self::set(&mut self.edge, 1.0, 0.07, 0.11);
            }
            Self::set(&mut self.side, (-dz), 0.0, dx);
            self.soft = ((i % 3) == 0);
            {
                let a195_1 = self.side.clone();
                self.tube(
                    n,
                    &a195_1,
                    ((0.9 * emotes::Emotes::smooth((k / 0.12)))
                        * (1.0 - emotes::Emotes::smooth(((k - 0.75) / 0.25)))),
                )
            };
        }
        self.soft = true;
        Self::set(&mut self.edge, 1.0, 0.07, 0.11);
    }

    pub fn bolts(&mut self, mut t: f64, mut count: i32) {
        let mut force: f64 = f64::max(
            ((0.35 * emotes::Emotes::smooth(((t - 3.0) / 1.0)))
                * (1.0 - emotes::Emotes::smooth(((t - 4.35) / 0.1)))),
            ((emotes::Emotes::smooth(((t - despertar::BURST) / 0.05))
                * (1.0 - (0.72 * emotes::Emotes::smooth(((t - 7.95) / 0.4)))))
                * (1.0 - emotes::Emotes::smooth(((t - 10.1) / 0.3)))),
        );
        if (force <= 0.02) {
            return;
        }
        self.flat = 1.0;
        for i in (0..count) {
            let mut turn: f64 = ((t / BOLT) + (f64::from(i) / f64::from(count)));
            let mut k: f64 = (turn - f64::floor(turn));
            let mut id: i32 = ((i * 31) + (((f64::floor(turn)) as i32) * 97));
            if (Self::rnd(id, 31) >= force) {
                continue;
            }
            let mut glow: f64 = (emotes::Emotes::smooth((k / 0.1))
                * (1.0 - emotes::Emotes::smooth(((k - 0.45) / 0.55))));
            let mut thin: f64 = (1.0 - (0.5 * k));
            let mut an: f64 = ((Self::rnd(id, 32) * std::f64::consts::PI) * 2.0);
            let mut up: f64 = (-0.1 + (0.95 * Self::rnd(id, 33)));
            let mut len: f64 = ((13.0 + (20.0 * Self::rnd(id, 34))) * (0.55 + (0.45 * force)));
            let mut c: f64 = f64::cos(an);
            let mut s: f64 = f64::sin(an);
            let mut floor: bool = ((i % 3) == 2);
            if ((!floor) && (s < -0.3)) {
                s = (-s);
            }
            if floor {
                {
                    let a64_2 = (self.ground - 0.5);
                    Self::set(&mut self.from, (c * 5.0), a64_2, (s * 5.0))
                };
                up *= 0.5;
            } else {
                self.on_sword((4.0 + (21.0 * Self::rnd(id, 35))), 0.0, 0.0);
                {
                    let a70_1 = self.at[0];
                    let a70_2 = self.at[1];
                    let a70_3 = self.at[2];
                    Self::set(&mut self.from, a70_1, a70_2, a70_3)
                };
            }
            let mut flatten: f64 = f64::sqrt(f64::max(0.05, (1.0 - (up * up))));
            Self::set(&mut self.edge, 1.0, 0.09, 0.13);
            if ((id % 5) == 0) {
                Self::set(&mut self.edge, 0.3, 0.2, 1.0);
            }
            self.zigzag(
                8,
                self.from[0],
                self.from[1],
                self.from[2],
                (c * flatten),
                (-up),
                (s * flatten),
                len,
                (0.5 * thin),
                glow,
                id,
            );
            for j in (0..2) {
                let mut o: i32 = ((2 + (3 * j)) * 4);
                {
                    let a74_1 = self.bolt[(o) as usize];
                    let a74_2 = self.bolt[(o + 1) as usize];
                    let a74_3 = self.bolt[(o + 2) as usize];
                    Self::set(&mut self.from, a74_1, a74_2, a74_3)
                };
                let mut bend: f64 = (an
                    + ((if ((j % 2) == 0) { 1.0 } else { -1.0 })
                        * (0.6 + (0.5 * Self::rnd((id + j), 36)))));
                self.zigzag(
                    4,
                    self.from[0],
                    self.from[1],
                    self.from[2],
                    (f64::cos(bend) * flatten),
                    ((-up) - (0.5 * (Self::rnd((id + j), 37) - 0.3))),
                    (f64::sin(bend) * flatten),
                    (len * (0.45 - (0.08 * f64::from(j)))),
                    (0.32 * thin),
                    glow,
                    ((id + 7) + j),
                );
            }
        }
        Self::set(&mut self.edge, 1.0, 0.07, 0.11);
    }

    pub fn zigzag(
        &mut self,
        mut n: i32,
        mut x: f64,
        mut y: f64,
        mut z: f64,
        mut dx: f64,
        mut dy: f64,
        mut dz: f64,
        mut len: f64,
        mut r: f64,
        mut glow: f64,
        mut id: i32,
    ) {
        for k in (0..=n) {
            let mut u: f64 = (f64::from(k) / f64::from(n));
            let mut off: f64 = (if (k == 0) {
                0.0
            } else {
                ((len * 0.17) * (0.4 + (0.6 * u)))
            });
            self.spine[(k * 4) as usize] =
                ((x + ((dx * len) * u)) + (off * (Self::rnd((id + (k * 13)), 41) - 0.5)));
            self.spine[((k * 4) + 1) as usize] = f64::min(
                (self.ground - 0.4),
                ((y + ((dy * len) * u)) + (off * (Self::rnd((id + (k * 13)), 42) - 0.5))),
            );
            self.spine[((k * 4) + 2) as usize] =
                ((z + ((dz * len) * u)) + (off * (Self::rnd((id + (k * 13)), 43) - 0.5)));
            self.spine[((k * 4) + 3) as usize] = (r * (1.0 - (0.85 * u)));
        }
        if (n == 8) {
            for i in 0..((n + 1) * 4) as usize {
                self.bolt[i] = self.spine[i];
            }
        }
        Self::set(&mut self.side, (-dz), 0.0, dx);
        if (((dx * dx) + (dz * dz)) < 1e-3) {
            Self::set(&mut self.side, 1.0, 0.0, 0.0);
        }
        {
            let a26_1 = self.side.clone();
            self.tube(n, &a26_1, glow)
        };
    }

    pub fn floor(&mut self, mut t: f64) {
        let mut pool: f64 = Self::pool(t);
        if (pool > 0.02) {
            let mut n: i32 = 28;
            for i in (0..n) {
                let mut a0: f64 = ((f64::from((i * 2)) * std::f64::consts::PI) / f64::from(n));
                let mut a1: f64 =
                    ((f64::from(((i + 1) * 2)) * std::f64::consts::PI) / f64::from(n));
                let mut r0: f64 = (Self::shore(i, t) * pool);
                let mut r1: f64 = (Self::shore(((i + 1) % n), t) * pool);
                let mut c0: f64 = f64::cos(a0);
                let mut s0: f64 = f64::sin(a0);
                let mut c1: f64 = f64::cos(a1);
                let mut s1: f64 = f64::sin(a1);
                let mut y: f64 = (self.ground - 0.08);
                self.light(
                    0.0,
                    y,
                    0.0,
                    (c0 * r0),
                    y,
                    (s0 * r0),
                    (c1 * r1),
                    y,
                    (s1 * r1),
                    0.0,
                    y,
                    0.0,
                    0.025,
                    0.01,
                    0.025,
                    0.9,
                );
                self.light(
                    (c0 * r0),
                    y,
                    (s0 * r0),
                    (c0 * (r0 + 0.5)),
                    y,
                    (s0 * (r0 + 0.5)),
                    (c1 * (r1 + 0.5)),
                    y,
                    (s1 * (r1 + 0.5)),
                    (c1 * r1),
                    y,
                    (s1 * r1),
                    1.0,
                    0.06,
                    0.1,
                    (0.85 * f64::min(1.0, (pool * 2.0))),
                );
            }
        }
        let mut open: f64 = emotes::Emotes::smooth(((t - despertar::BURST) / 0.22));
        let mut glow: f64 = ((open * (1.0 - emotes::Emotes::smooth(((t - 9.0) / 1.2))))
            * (0.8 + (0.2 * f64::sin((t * 9.0)))));
        if (glow > 0.02) {
            for pass in (0..2) {
                let mut y: f64 = (self.ground - (if (pass == 0) { 0.12 } else { 0.18 }));
                for i in (0..CRACKS) {
                    let mut an: f64 = ((((f64::from(i) + (0.7 * Self::rnd(i, 1))) * 2.0) * PI)
                        / f64::from(CRACKS));
                    let mut len: f64 = ((17.0 + (22.0 * Self::rnd(i, 2))) * open);
                    let mut x0: f64 = 0.0;
                    let mut z0: f64 = 0.0;
                    let mut w0: f64 = 1.3;
                    let mut c: f64 = f64::cos(an);
                    let mut s: f64 = f64::sin(an);
                    for k in (1..=5) {
                        let mut u: f64 = (f64::from(k) / 5.0);
                        let mut off: f64 = (if (k == 5) {
                            0.0
                        } else {
                            (5.0 * (Self::rnd(((i * 7) + k), 3) - 0.5))
                        });
                        let mut x1: f64 = (((c * len) * u) - (s * off));
                        let mut z1: f64 = (((s * len) * u) + (c * off));
                        let mut w1: f64 = (1.3 * (1.0 - u));
                        let mut grow: f64 = (if (pass == 0) { 0.7 } else { 0.0 });
                        if (pass == 0) {
                            self.flat(
                                y,
                                x0,
                                z0,
                                (w0 + grow),
                                x1,
                                z1,
                                (w1 + (grow * (1.0 - u))),
                                0.03,
                                0.01,
                                0.02,
                                (0.75 * glow),
                            );
                        } else {
                            self.flat(
                                y,
                                x0,
                                z0,
                                w0,
                                x1,
                                z1,
                                w1,
                                1.0,
                                (0.16 - (0.1 * u)),
                                0.16,
                                glow,
                            );
                        }
                        x0 = x1;
                        z0 = z1;
                        w0 = w1;
                    }
                }
            }
        }
        self.wave(
            (t - despertar::BURST),
            0.6,
            62.0,
            6.0,
            1.0,
            0.05,
            0.09,
            0.16,
            0.2,
        );
        self.wave((t - 7.84), 0.4, 34.0, 4.0, 1.0, 0.05, 0.09, 0.16, 0.2);
    }

    pub fn pool(mut t: f64) -> f64 {
        return (((0.55 * emotes::Emotes::smooth(((t - 1.4) / 2.6)))
            + (0.45 * emotes::Emotes::smooth(((t - despertar::BURST) / 0.35))))
            * (1.0 - emotes::Emotes::smooth(((t - despertar::END) / 0.6))));
    }

    pub fn shore(mut i: i32, mut t: f64) -> f64 {
        let mut a: f64 = ((f64::from((i * 2)) * std::f64::consts::PI) / 28.0);
        return ((8.5
            + (5.5
                * Self::noise(
                    ((f64::cos(a) * 1.7) + 5.0),
                    ((f64::sin(a) * 1.7) + 5.0),
                    (t * 0.5),
                )))
            + (1.6 * Self::rnd(i, 24)));
    }

    pub fn eye(&mut self, mut t: f64, mut hat: f64) {
        let mut on: f64 = (emotes::Emotes::smooth(((t - despertar::OPEN) / 0.08))
            * (1.0 - emotes::Emotes::smooth(((t - 10.5) / 0.3))));
        if (on <= 0.02) {
            return;
        }
        let mut open: f64 = Self::pulse((t - despertar::OPEN), 0.45);
        let mut again: f64 = Self::pulse((t - 8.75), 0.6);
        let mut flare: f64 =
            (on * (((0.6 + (0.15 * f64::sin((t * 7.0)))) + (0.6 * open)) + (0.7 * again)));
        let mut z: f64 = ((-4.0 - hat) - 0.08);
        self.glow(
            HEAD,
            -2.0,
            (-3.5 + self.eye_down),
            z,
            (1.5 + (1.4 * flare)),
            1.0,
            0.04,
            0.08,
            (0.75 * on),
        );
        self.mark(
            -3.05,
            (-4.05 + self.eye_down),
            -0.95,
            (-2.95 + self.eye_down),
            (z - 0.03),
            1.0,
            0.06,
            0.1,
            on,
        );
        self.mark(
            -2.4,
            (-3.9 + self.eye_down),
            -1.5,
            (-3.1 + self.eye_down),
            (z - 0.06),
            1.0,
            0.78,
            0.74,
            on,
        );
        let mut star: f64 = (7.0 * f64::max(open, (0.8 * again)));
        if (star > 0.1) {
            for i in ((-1)..=1).step_by(2) {
                self.quad_in(
                    HEAD,
                    -2.0,
                    (-3.75 + self.eye_down),
                    -2.0,
                    (-3.25 + self.eye_down),
                    (-2.0 + (f64::from(i) * star)),
                    (-3.48 + self.eye_down),
                    (-2.0 + (f64::from(i) * star)),
                    (-3.52 + self.eye_down),
                    (z - 0.09),
                    1.0,
                    0.3,
                    0.32,
                    0.95,
                    0.0,
                );
                self.quad_in(
                    HEAD,
                    -2.2,
                    (-3.5 + self.eye_down),
                    -1.8,
                    (-3.5 + self.eye_down),
                    -1.98,
                    ((-3.5 + self.eye_down) + ((f64::from(i) * star) * 0.6)),
                    -2.02,
                    ((-3.5 + self.eye_down) + ((f64::from(i) * star) * 0.6)),
                    (z - 0.09),
                    1.0,
                    0.3,
                    0.32,
                    0.95,
                    0.0,
                );
            }
        }
        let mut x0: f64 = -2.6;
        let mut y0: f64 = (-4.0 + self.eye_down);
        let mut w0: f64 = 0.6;
        let mut a0: f64 = (0.95 * on);
        for k in (1..=5) {
            let mut u: f64 = (f64::from(k) / 5.0);
            let mut x1: f64 = ((-2.6 - ((3.0 + (1.3 * flare)) * u))
                + ((0.7 * f64::sin(((5.0 * u) - (9.0 * t)))) * u));
            let mut y1: f64 =
                (((-4.0 + self.eye_down) - (((1.6 + (2.2 * flare)) * u) * u)) - (0.5 * u));
            let mut w1: f64 = (0.6 * (1.0 - u));
            let mut a1: f64 = ((0.95 * on) * (1.0 - u));
            self.quad_in(
                HEAD,
                x0,
                (y0 - w0),
                x0,
                (y0 + w0),
                x1,
                (y1 + w1),
                x1,
                (y1 - w1),
                (z - 0.02),
                1.0,
                0.07,
                0.11,
                a0,
                a1,
            );
            x0 = x1;
            y0 = y1;
            w0 = w1;
            a0 = a1;
        }
    }

    pub fn sparks(&mut self, mut t: f64, mut count: i32) {
        let mut rising: f64 = Self::power(t);
        for i in (0..count) {
            let mut life: f64 = (0.8 + (0.9 * Self::rnd(i, 7)));
            let mut turn: f64 = ((t / life) + Self::rnd(i, 8));
            let mut k: f64 = (turn - f64::floor(turn));
            let mut id: i32 = (i + (((f64::floor(turn)) as i32) * 53));
            if (Self::rnd(i, 9) >= rising) {
                continue;
            }
            let mut an: f64 = (((Self::rnd(id, 3) * std::f64::consts::PI) * 2.0) + (k * 0.9));
            let mut r: f64 = (6.0 + ((30.0 * Self::rnd(id, 4)) * (0.4 + (0.6 * rising))));
            let mut y: f64 = ((self.ground - 1.0) - (k * (18.0 + (30.0 * Self::rnd(id, 5)))));
            let mut blue: bool = ((i % 7) == 0);
            self.spark(
                (f64::cos(an) * r),
                y,
                (f64::sin(an) * r),
                ((0.3 + (0.5 * Self::rnd(id, 6))) * (1.0 - (k * 0.7))),
                (f64::min(1.0, (k * 7.0)) * (1.0 - (k * k))),
                (if blue { 0.35 } else { 1.0 }),
                (if blue { 0.3 } else { 0.12 }),
                (if blue { 1.0 } else { 0.16 }),
            );
        }
        self.on_sword(11.0, 0.0, 0.0);
        self.burst_sparks(
            (t - despertar::BURST),
            0.75,
            self.at[0],
            self.at[1],
            self.at[2],
            count,
            58.0,
            100,
            1.0,
            0.2,
            0.22,
        );
        self.on_sword(22.0, 0.0, 0.0);
        self.burst_sparks(
            (t - 7.84),
            0.5,
            self.at[0],
            f64::min(self.at[1], (self.ground - 1.0)),
            self.at[2],
            (count / 2),
            22.0,
            300,
            1.0,
            0.2,
            0.22,
        );
    }

    pub fn flashes(&mut self, mut t: f64) {
        let mut x: f64 = (t - despertar::BURST);
        let mut bang: f64 = (if (x < 0.0) {
            0.0
        } else {
            (if (x < 0.05) {
                (x / 0.05)
            } else {
                (1.0 - emotes::Emotes::smooth(((x - 0.05) / 0.3)))
            })
        });
        if (bang > 0.01) {
            self.on_sword(11.0, 0.0, 0.0);
            self.ball(
                self.at[0],
                self.at[1],
                self.at[2],
                (34.0 * (0.5 + (0.5 * bang))),
                1.0,
                0.06,
                0.1,
                (0.6 * bang),
            );
            self.ball(
                self.at[0],
                self.at[1],
                self.at[2],
                (14.0 * bang),
                1.0,
                0.72,
                0.7,
                (0.8 * bang),
            );
        }
        let mut cut: f64 = Self::pulse((t - 7.66), 0.3);
        if (cut > 0.01) {
            self.on_sword(20.0, 0.0, 0.0);
            self.ball(
                self.at[0],
                self.at[1],
                self.at[2],
                (10.0 * cut),
                1.0,
                0.2,
                0.24,
                (0.7 * cut),
            );
        }
    }
}
