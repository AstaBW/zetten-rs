//! Os efeitos da Coroa dos Ventos.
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
use super::{despertar, emotes, vento};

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
pub const LIT_ARM: &'static [i32] = &[L_ARM];
pub const RISE: &'static [&'static [f64]] = &[
    &[0.0, 4.5],
    &[0.34, -17.0],
    &[0.58, -17.0],
    &[0.8, 6.0],
    &[1.0, 1.0],
];
pub const POINTS: &'static [f64] = &[2.6, 4.4, 3.2, 5.6, 3.2, 4.4, 2.6];
pub const CROWN: f64 = 4.42;
pub const SWING: &'static [&'static [f64]] = &[
    &[7.12, 1.0, -0.1, -0.25, 0.0, -0.3, -1.0],
    &[7.48, 1.0, 0.0, -0.1, 0.0, -0.3, -1.0],
    &[7.74, -0.35, -0.9, 0.3, 0.6, 0.0, 0.75],
    &[7.84, -0.35, -0.9, 0.3, 0.6, 0.0, 0.75],
    &[7.98, -0.05, -0.45, -0.9, 0.6, -0.5, 0.2],
    &[8.12, 0.78, 0.34, -0.5, 0.5, -0.75, -0.3],
    &[8.55, 0.76, 0.4, -0.48, 0.5, -0.75, -0.3],
    &[8.9, 0.1, 0.75, -0.65, 0.0, -0.5, -0.6],
    &[9.25, -0.5, 0.86, -0.2, -0.3, -0.1, -0.95],
];
pub const LENGTH: f64 = 25.0;
pub const HILT: &'static [&'static [f64]] = &[
    &[-3.6, 0.0],
    &[-3.2, 0.7],
    &[-2.6, 0.5],
    &[2.0, 0.42],
    &[2.3, 0.8],
    &[2.9, 0.0],
];
pub const BLADE: &'static [&'static [f64]] = &[
    &[2.4, 0.5],
    &[4.2, 1.35],
    &[7.0, 1.05],
    &[12.0, 1.3],
    &[18.0, 1.5],
    &[21.5, 1.15],
    &[LENGTH, 0.0],
];

#[derive(Debug, Clone)]
pub struct VentoFx {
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
    pub fairy: bool,
    pub spot: Vec<f64>,
    pub right: Vec<f64>,
    pub down3: Vec<f64>,
    pub out3: Vec<f64>,
    pub leaf: Vec<f64>,
    pub up3: Vec<f64>,
    pub c0: Vec<f64>,
    pub c1: Vec<f64>,
    pub c2: Vec<f64>,
    pub c3: Vec<f64>,
    pub last: f64,
    pub old: Vec<f64>,
}

impl VentoFx {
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
            haze: vec![0.35, 1.0, 0.8],
            soft: true,
            lit: 2.1,
            sides: vec![0.0; (6 * 32) as usize],
            fairy: false,
            spot: vec![0.0; (3) as usize],
            right: vec![0.0; (3) as usize],
            down3: vec![0.0; (3) as usize],
            out3: vec![0.0; (3) as usize],
            leaf: vec![0.0; (3) as usize],
            up3: vec![0.0; (3) as usize],
            c0: vec![0.0; (3) as usize],
            c1: vec![0.0; (3) as usize],
            c2: vec![0.0; (3) as usize],
            c3: vec![0.0; (3) as usize],
            last: 0.0,
            old: vec![0.0; (emotes::SIZE) as usize],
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
        let mut in_: f64 = ((creep - ((12.0 - y) / 12.0))
            - (0.3 * (Self::noise(((x * 0.6) + 3.0), ((y * 0.5) + 8.0), ((z * 0.6) + 2.0)) - 0.5)));
        if (in_ <= 0.0) {
            return false;
        }
        let mut flow: f64 = emotes::Emotes::smooth(
            ((Self::noise(
                ((x * 0.9) + 5.0),
                ((y * 0.45) + (t * 3.4)),
                ((z * 0.9) + 9.0),
            ) - 0.42)
                / 0.3),
        );
        let mut hot: f64 = f64::max(flow, (1.0 - emotes::Emotes::smooth((in_ / 0.12))));
        self.color[0] = (0.3 + (0.62 * hot));
        self.color[1] = (0.95 + (0.05 * hot));
        self.color[2] = (0.6 + (0.3 * hot));
        self.color[3] = ((0.62 + (0.32 * hot)) * emotes::Emotes::smooth((in_ / 0.05)));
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
                ((if chest { 1.05 } else { 0.3 }) + 0.34),
                0.35,
                1.0,
                0.55,
                (0.9 * rim),
                &*p,
            );
            self.body(
                HALO,
                slim,
                ((if chest { 1.05 } else { 0.3 }) + 0.95),
                0.1,
                1.0,
                0.4,
                (0.26 * rim),
                &*p,
            );
        }
        let mut creep: f64 = Self::creep(t);
        if (creep > 0.0) {
            self.over_skin(LIT_ARM, t, creep, &*p, slim, skin, hat);
        }
        self.trail(t);
        self.stand(&*p, weight);
        self.wield(t, &*p);
        self.blade(t);
        self.book(t, &*p);
        self.wisp(t, &*p);
        if self.fairy {
            self.comet(t);
        }
        self.crown(t, hat);
        self.bracelets(t, &*p, chest);
        self.swirl(t, &*p);
        self.moon(t);
        self.gusts(t, (if far { 14 } else { 40 }));
        self.blast(t, (if far { 8 } else { 16 }));
        self.scarves(t, (if far { 2 } else { 3 }));
        self.floor(t);
        self.eyes(t, hat);
        self.motes(t, (if far { 18 } else { 48 }));
        self.flashes(t);
    }

    pub fn rim(mut t: f64) -> f64 {
        let mut soul: f64 = ((0.7 * emotes::Emotes::smooth(((t - vento::SOUL) / 0.08)))
            * (1.0 - emotes::Emotes::smooth((((t - vento::SOUL) - 0.12) / 0.5))));
        return f64::min(
            1.0,
            (soul
                + ((emotes::Emotes::smooth(((t - vento::BURST) / 0.08))
                    * (1.0 - (0.55 * emotes::Emotes::smooth(((t - vento::LAND) / 0.6)))))
                    * (1.0 - emotes::Emotes::smooth(((t - vento::END) / 0.45))))),
        );
    }

    pub fn creep(mut t: f64) -> f64 {
        return ((1.3 * emotes::Emotes::smooth((((t - vento::BURST) - 0.1) / 0.6)))
            - (1.4 * emotes::Emotes::smooth(((t - vento::END) / 0.5))));
    }

    pub fn pale(&mut self) {
        Self::set(&mut self.ink, 0.7, 0.93, 0.78);
        Self::set(&mut self.edge, 0.2, 1.0, 0.48);
        self.lit = 1.35;
        self.soft = true;
    }

    pub fn book_size(mut t: f64) -> f64 {
        return f64::max(
            0.0,
            (emotes::Emotes::back_out(((t - 0.22) / 0.42))
                * (1.0 - emotes::Emotes::smooth((((t - vento::SOUL) + 0.12) / 0.28)))),
        );
    }

    pub fn book_open(mut t: f64) -> f64 {
        return (emotes::Emotes::smooth(((t - vento::BOOK) / 0.42))
            * (1.0 - emotes::Emotes::smooth(((t - 2.28) / 0.32))));
    }

    pub fn book_at(&mut self, mut t: f64, mut p: &[f64]) {
        self.limb(L_ARM, 1.0, 10.0, -1.0, &*p);
        let mut open: f64 = Self::book_open(t);
        let mut yaw: f64 = (((1.0 - open) * 1.25) + (0.1 * f64::sin((t * 1.7))));
        let mut tilt: f64 = (0.3 + (0.08 * f64::sin((t * 2.3))));
        {
            let a2_1 = (self.at[0] + 4.3);
            let a2_2 = ((self.at[1] - 4.8) - (0.5 * f64::sin((t * 3.0))));
            let a2_3 = (self.at[2] - 0.4);
            Self::set(&mut self.spot, a2_1, a2_2, a2_3)
        };
        let mut c: f64 = f64::cos(yaw);
        let mut s: f64 = f64::sin(yaw);
        let mut ct: f64 = f64::cos(tilt);
        let mut st: f64 = f64::sin(tilt);
        Self::set(&mut self.out3, ((-s) * ct), (-st), ((-c) * ct));
        Self::set(&mut self.right, c, 0.0, (-s));
        Self::cross(&mut self.down3, &self.right, &self.out3);
    }

    pub fn on_book(
        &mut self,
        mut o: &mut [f64],
        mut half: f64,
        mut along: f64,
        mut h: f64,
        mut in_: f64,
        mut angle: f64,
        mut size: f64,
    ) {
        let mut s: f64 = f64::sin(angle);
        let mut c: f64 = f64::cos(angle);
        for i in (0..3) {
            o[(i) as usize] = (self.spot[(i) as usize]
                + (size
                    * ((((((self.right[(i) as usize] * half) * s)
                        + (self.out3[(i) as usize] * c))
                        * along)
                        + (self.down3[(i) as usize] * h))
                        + (((self.out3[(i) as usize] * s)
                            - ((self.right[(i) as usize] * half) * c))
                            * in_))));
        }
    }

    pub fn slab(
        &mut self,
        mut pass: i32,
        mut half: f64,
        mut a0: f64,
        mut a1: f64,
        mut h: f64,
        mut i0: f64,
        mut i1: f64,
        mut angle: f64,
        mut size: f64,
        mut r: f64,
        mut g: f64,
        mut b: f64,
        mut alpha: f64,
    ) {
        for f in (0..6) {
            let mut flip: bool = (half < 0.0);
            for k in (0..4) {
                let mut u: f64 = (if ((k == 1) || (k == 2)) { 1.0 } else { 0.0 });
                let mut v: f64 = (if (k >= 2) { 1.0 } else { 0.0 });
                let mut along: f64;
                let mut y: f64;
                let mut in_: f64;
                if (f < 2) {
                    along = (a0 + ((a1 - a0) * u));
                    y = (h * ((2.0 * v) - 1.0));
                    in_ = (if (f == 0) { i0 } else { i1 });
                } else if (f < 4) {
                    along = (if (f == 2) { a0 } else { a1 });
                    y = (h * ((2.0 * v) - 1.0));
                    in_ = (i0 + ((i1 - i0) * u));
                } else {
                    along = (a0 + ((a1 - a0) * u));
                    in_ = (i0 + ((i1 - i0) * v));
                    y = (if (f == 4) { (-h) } else { h });
                }
                {
                    let mut a0_0 = std::mem::take(
                        (if (k == 0) {
                            &mut self.c0
                        } else {
                            (if (k == 1) {
                                &mut self.c1
                            } else {
                                (if (k == 2) { &mut self.c2 } else { &mut self.c3 })
                            })
                        }),
                    );
                    let r = self.on_book(&mut a0_0, half, along, y, in_, angle, size);
                    *(if (k == 0) {
                        &mut self.c0
                    } else {
                        (if (k == 1) {
                            &mut self.c1
                        } else {
                            (if (k == 2) { &mut self.c2 } else { &mut self.c3 })
                        })
                    }) = a0_0;
                    r
                };
            }
            let mut turn: bool = ((((f == 0) || (f == 3)) || (f == 4)) != flip);
            let mut shade: f64 = (if (f == 1) {
                1.0
            } else {
                (if (f == 0) { 0.92 } else { 0.78 })
            });
            if turn {
                {
                    let a1_1 = self.c0.clone();
                    let a1_2 = self.c1.clone();
                    let a1_3 = self.c2.clone();
                    let a1_4 = self.c3.clone();
                    self.face_9(
                        pass,
                        &a1_1,
                        &a1_2,
                        &a1_3,
                        &a1_4,
                        (r * shade),
                        (g * shade),
                        (b * shade),
                        alpha,
                    )
                };
            } else {
                {
                    let a2_1 = self.c0.clone();
                    let a2_2 = self.c3.clone();
                    let a2_3 = self.c2.clone();
                    let a2_4 = self.c1.clone();
                    self.face_9(
                        pass,
                        &a2_1,
                        &a2_2,
                        &a2_3,
                        &a2_4,
                        (r * shade),
                        (g * shade),
                        (b * shade),
                        alpha,
                    )
                };
            }
        }
    }

    pub fn stamp(
        &mut self,
        mut half: f64,
        mut a0: f64,
        mut a1: f64,
        mut h0: f64,
        mut h1: f64,
        mut in_: f64,
        mut angle: f64,
        mut size: f64,
        mut r: f64,
        mut g: f64,
        mut b: f64,
    ) {
        {
            let mut a0_0 = std::mem::take(&mut self.c0);
            let r = self.on_book(&mut a0_0, half, a0, h0, in_, angle, size);
            *(&mut self.c0) = a0_0;
            r
        };
        {
            let mut a1_0 = std::mem::take(&mut self.c1);
            let r = self.on_book(&mut a1_0, half, a1, h0, in_, angle, size);
            *(&mut self.c1) = a1_0;
            r
        };
        {
            let mut a2_0 = std::mem::take(&mut self.c2);
            let r = self.on_book(&mut a2_0, half, a1, h1, in_, angle, size);
            *(&mut self.c2) = a2_0;
            r
        };
        {
            let mut a3_0 = std::mem::take(&mut self.c3);
            let r = self.on_book(&mut a3_0, half, a0, h1, in_, angle, size);
            *(&mut self.c3) = a3_0;
            r
        };
        {
            let a4_1 = self.c0.clone();
            let a4_2 = self.c1.clone();
            let a4_3 = self.c2.clone();
            let a4_4 = self.c3.clone();
            self.face_9(SHAPE, &a4_1, &a4_2, &a4_3, &a4_4, r, g, b, 1.0)
        };
    }

    pub fn book(&mut self, mut t: f64, mut p: &[f64]) {
        let mut size: f64 = Self::book_size(t);
        if (size <= 0.02) {
            return;
        }
        self.book_at(t, &*p);
        let mut open: f64 = Self::book_open(t);
        let mut angle: f64 = (0.13 + (1.2 * open));
        for half in ((-1)..=1).step_by(2) {
            self.slab(
                SHAPE,
                f64::from(half),
                0.0,
                5.7,
                4.0,
                -0.4,
                0.0,
                angle,
                size,
                0.05,
                0.3,
                0.19,
                1.0,
            );
            self.slab(
                SHAPE,
                f64::from(half),
                0.0,
                5.2,
                3.6,
                0.0,
                0.62,
                angle,
                size,
                0.93,
                1.0,
                0.86,
                1.0,
            );
            self.slab(
                RIM,
                f64::from(half),
                -0.35,
                6.1,
                4.4,
                -0.8,
                0.85,
                angle,
                size,
                0.25,
                1.0,
                0.5,
                0.95,
            );
            self.slab(
                HALO,
                f64::from(half),
                -0.9,
                6.8,
                5.1,
                -1.4,
                1.3,
                angle,
                size,
                0.1,
                1.0,
                0.4,
                0.25,
            );
            let mut out: f64 = -0.44;
            self.stamp(
                f64::from(half),
                0.6,
                5.2,
                -3.5,
                -3.2,
                out,
                angle,
                size,
                0.86,
                0.78,
                0.42,
            );
            self.stamp(
                f64::from(half),
                0.6,
                5.2,
                3.2,
                3.5,
                out,
                angle,
                size,
                0.86,
                0.78,
                0.42,
            );
            self.stamp(
                f64::from(half),
                0.6,
                0.9,
                -3.2,
                3.2,
                out,
                angle,
                size,
                0.86,
                0.78,
                0.42,
            );
            self.stamp(
                f64::from(half),
                4.9,
                5.2,
                -3.2,
                3.2,
                out,
                angle,
                size,
                0.86,
                0.78,
                0.42,
            );
            self.stamp(
                f64::from(half),
                2.2,
                3.6,
                -0.7,
                0.7,
                (out - 0.02),
                angle,
                size,
                0.45,
                1.0,
                0.62,
            );
            if (open > 0.1) {
                for k in (0..7) {
                    self.stamp(
                        f64::from(half),
                        0.7,
                        (2.4 + (2.2 * Self::rnd(((k * 3) + half), 61))),
                        (-2.9 + (0.92 * f64::from(k))),
                        (-2.55 + (0.92 * f64::from(k))),
                        0.66,
                        angle,
                        size,
                        0.36,
                        0.62,
                        0.42,
                    );
                }
            }
        }
        if (open > 0.6) {
            for i in (0..3) {
                let mut turn: f64 = ((t / 0.62) + (f64::from(i) / 3.0));
                let mut k: f64 = emotes::Emotes::smooth((turn - f64::floor(turn)));
                let mut a: f64 = (angle * (1.0 - (2.0 * k)));
                let mut bow: f64 = (0.5 * f64::sin((PI * k)));
                for j in (0..3) {
                    let mut s0: f64 = ((5.1 * f64::from(j)) / 3.0);
                    let mut s1: f64 = ((5.1 * f64::from((j + 1))) / 3.0);
                    let mut a0: f64 = (a + ((bow * f64::from(j)) / 3.0));
                    let mut a1: f64 = (a + ((bow * f64::from((j + 1))) / 3.0));
                    let mut tone: f64 = (0.86 + (0.12 * k));
                    {
                        let mut a18_0 = std::mem::take(&mut self.c0);
                        let r = self.on_book(
                            &mut a18_0,
                            1.0,
                            s0,
                            -3.5,
                            (0.7 * (1.0 - (2.0 * k))),
                            a0,
                            size,
                        );
                        *(&mut self.c0) = a18_0;
                        r
                    };
                    {
                        let mut a19_0 = std::mem::take(&mut self.c1);
                        let r = self.on_book(
                            &mut a19_0,
                            1.0,
                            s1,
                            -3.5,
                            (0.7 * (1.0 - (2.0 * k))),
                            a1,
                            size,
                        );
                        *(&mut self.c1) = a19_0;
                        r
                    };
                    {
                        let mut a20_0 = std::mem::take(&mut self.c2);
                        let r = self.on_book(
                            &mut a20_0,
                            1.0,
                            s1,
                            3.5,
                            (0.7 * (1.0 - (2.0 * k))),
                            a1,
                            size,
                        );
                        *(&mut self.c2) = a20_0;
                        r
                    };
                    {
                        let mut a21_0 = std::mem::take(&mut self.c3);
                        let r = self.on_book(
                            &mut a21_0,
                            1.0,
                            s0,
                            3.5,
                            (0.7 * (1.0 - (2.0 * k))),
                            a0,
                            size,
                        );
                        *(&mut self.c3) = a21_0;
                        r
                    };
                    {
                        let a22_1 = self.c0.clone();
                        let a22_2 = self.c1.clone();
                        let a22_3 = self.c2.clone();
                        let a22_4 = self.c3.clone();
                        self.face_9(
                            SHAPE,
                            &a22_1,
                            &a22_2,
                            &a22_3,
                            &a22_4,
                            tone,
                            1.0,
                            (tone * 0.95),
                            1.0,
                        )
                    };
                }
            }
        }
        let mut shine: f64 = ((open * size) * (0.85 + (0.15 * f64::sin((t * 11.0)))));
        let mut pop: f64 = Self::pulse(((t - vento::WISP) + 0.12), 0.5);
        if (shine <= 0.02) {
            return;
        }
        for i in (0..9) {
            let mut a: f64 =
                ((f64::from((i - 4)) * 0.27) + (0.06 * f64::sin(((t * 2.0) + f64::from(i)))));
            let mut len: f64 = ((9.0 + (5.0 * Self::rnd(i, 63))) + (5.0 * pop));
            let mut w: f64 = 0.05;
            let mut s: f64 = f64::sin(a);
            let mut c: f64 = f64::cos(a);
            let mut h: f64 = (1.8 * (Self::rnd(i, 64) - 0.5));
            for k in (0..3) {
                let mut base: f64 = ((self.spot[(k) as usize] + (self.out3[(k) as usize] * 1.0))
                    + (self.down3[(k) as usize] * h));
                let mut dir: f64 = (((self.right[(k) as usize] * s)
                    + ((self.out3[(k) as usize] * c) * 0.5))
                    - (if (k == 1) { (0.7 * c) } else { 0.0 }));
                let mut wide: f64 =
                    ((self.right[(k) as usize] * c) - (self.out3[(k) as usize] * s));
                self.c0[(k) as usize] = (base - (wide * 0.4));
                self.c1[(k) as usize] = (base + (wide * 0.4));
                self.c2[(k) as usize] = ((base + (dir * len)) + (wide * (0.8 + (w * len))));
                self.c3[(k) as usize] = ((base + (dir * len)) - (wide * (0.8 + (w * len))));
            }
            {
                let a36_0 = self.c0.clone();
                let a36_1 = self.c1.clone();
                let a36_2 = self.c2.clone();
                let a36_3 = self.c3.clone();
                self.band(
                    &a36_0,
                    &a36_1,
                    &a36_2,
                    &a36_3,
                    0.45,
                    1.0,
                    0.6,
                    (0.4 * shine),
                    (0.4 * shine),
                    0.0,
                    0.0,
                )
            };
        }
        self.ball(
            (self.spot[0] + self.out3[0]),
            (self.spot[1] + self.out3[1]),
            (self.spot[2] + self.out3[2]),
            (9.0 + (5.0 * pop)),
            0.15,
            1.0,
            0.42,
            (0.55 * shine),
        );
        self.ball(
            (self.spot[0] + (self.out3[0] * 1.5)),
            (self.spot[1] + (self.out3[1] * 1.5)),
            (self.spot[2] + (self.out3[2] * 1.5)),
            (3.6 + (3.0 * pop)),
            0.85,
            1.0,
            0.88,
            (0.7 * shine),
        );
    }

    pub fn path(&mut self, mut q: f64, mut o: &mut [f64]) {
        let mut a: f64 = (-0.35 - ((7.2 * emotes::Emotes::smooth(q)) * (0.55 + (0.45 * q))));
        let mut r: f64 = (9.5 + (3.0 * f64::sin((PI * q))));
        let mut dive: f64 = emotes::Emotes::smooth(((q - 0.78) / 0.22));
        let mut leave: f64 = emotes::Emotes::smooth((q / 0.2));
        let mut y: f64 = ((-3.0 - (10.0 * f64::sin((PI * f64::min(1.0, (q * 0.95))))))
            + (0.8 * f64::sin((q * 26.0))));
        let mut x: f64 = (f64::cos(a) * r);
        let mut z: f64 = (f64::sin(a) * r);
        x += ((0.0 - x) * dive);
        y += ((4.5 - y) * dive);
        z += ((-2.4 - z) * dive);
        {
            let a10_1 = (self.spot[0] + ((x - self.spot[0]) * leave));
            let a10_2 = ((self.spot[1] - 2.0) + (((y - self.spot[1]) + 2.0) * leave));
            let a10_3 = ((self.spot[2] - 1.0) + (((z - self.spot[2]) + 1.0) * leave));
            Self::set(&mut *o, a10_1, a10_2, a10_3)
        };
    }

    pub fn orbit(&mut self, mut t: f64, mut o: &mut [f64]) {
        let mut k: f64 = f64::min(1.0, ((t - vento::BURST) / (vento::LAND - vento::BURST)));
        let mut a: f64 = (((-PI) / 2.0) + ((7.35 * k) * (1.35 - (0.35 * k))));
        let mut r: f64 = (2.4 + (12.6 * emotes::Emotes::smooth((k / 0.16))));
        Self::set(
            &mut *o,
            (f64::cos(a) * r),
            despertar::Despertar::track(RISE, k, 1),
            (f64::sin(a) * r),
        );
    }

    pub fn guide(
        &mut self,
        mut t: f64,
        mut now: &[f64],
        mut book: &mut [f64],
        mut ride: &mut [f64],
        mut palm: &mut [f64],
    ) {
        for i in 0..(emotes::SIZE) as usize {
            self.pose[i] = now[i];
        }
        {
            let a0_0 = self.pose.clone();
            self.place(&a0_0)
        };
        {
            let a1_1 = self.pose.clone();
            self.book_at(f64::min(t, 2.3), &a1_1)
        };
        if (t >= vento::BURST) {
            {
                let mut a2_1 = std::mem::take(&mut self.from);
                let r = self.orbit(t, &mut a2_1);
                *(&mut self.from) = a2_1;
                r
            };
        } else {
            {
                let mut a3_1 = std::mem::take(&mut self.from);
                let r = self.path(
                    f64::max(
                        0.0,
                        f64::min(1.0, ((t - vento::WISP) / (vento::SOUL - vento::WISP))),
                    ),
                    &mut a3_1,
                );
                *(&mut self.from) = a3_1;
                r
            };
        }
        {
            let a4_4 = self.pose.clone();
            self.limb(L_ARM, 1.0, 13.2, 0.0, &a4_4)
        };
        for i in (0..3) {
            book[(i) as usize] = self.spot[(i) as usize];
            ride[(i) as usize] = self.from[(i) as usize];
            palm[(i) as usize] = self.at[(i) as usize];
        }
    }

    pub fn comet(&mut self, mut t: f64) {
        let mut x: f64 = (t - vento::BURST);
        if ((x <= 0.0) || (x >= 2.4)) {
            return;
        }
        let mut on: f64 = (emotes::Emotes::smooth((x / 0.12))
            * (1.0 - emotes::Emotes::smooth(((x - 1.95) / 0.4))));
        let mut n: i32 = 18;
        for k in (0..=n) {
            let mut u: f64 = (f64::from(k) / f64::from(n));
            let mut back: f64 = (t - (u * 0.55));
            if (back < vento::BURST) {
                break;
            }
            {
                let mut a6_1 = std::mem::take(&mut self.tip);
                let r = self.orbit(back, &mut a6_1);
                *(&mut self.tip) = a6_1;
                r
            };
            self.streak(
                k,
                (1.3 * (1.0 - u)),
                0.55,
                0.68,
                ((0.7 * on) * (1.0 - u)),
                ((0.7 * on) * (1.0 - f64::max(0.0, (u - (1.0 / f64::from(n)))))),
            );
        }
        {
            let mut a8_1 = std::mem::take(&mut self.from);
            let r = self.orbit(t, &mut a8_1);
            *(&mut self.from) = a8_1;
            r
        };
        self.ball(
            self.from[0],
            self.from[1],
            self.from[2],
            9.0,
            0.2,
            1.0,
            0.45,
            (0.42 * on),
        );
    }

    pub fn streak(
        &mut self,
        mut k: i32,
        mut w: f64,
        mut r: f64,
        mut b: f64,
        mut now: f64,
        mut before: f64,
    ) {
        {
            let a0_1 = self.tip[0];
            let a0_2 = (self.tip[1] + w);
            let a0_3 = self.tip[2];
            Self::set(&mut self.middle, a0_1, a0_2, a0_3)
        };
        self.tip[1] -= w;
        if (k > 0) {
            {
                let a1_0 = self.tip.clone();
                let a1_1 = self.middle.clone();
                let a1_2 = self.middle0.clone();
                let a1_3 = self.tip0.clone();
                self.band(
                    &a1_0, &a1_1, &a1_2, &a1_3, r, 1.0, b, now, now, before, before,
                )
            };
        }
        for i in 0..(3) as usize {
            self.tip0[i] = self.tip[i];
        }
        for i in 0..(3) as usize {
            self.middle0[i] = self.middle[i];
        }
    }

    pub fn wisp(&mut self, mut t: f64, mut p: &[f64]) {
        let mut q: f64 = ((t - vento::WISP) / (vento::SOUL - vento::WISP));
        if ((q <= 0.0) || (q >= 1.12)) {
            return;
        }
        self.book_at(f64::min(t, 2.3), &*p);
        let mut n: i32 = 14;
        for k in (0..=n) {
            let mut u: f64 = (f64::from(k) / f64::from(n));
            let mut back: f64 = (q - (u * 0.3));
            if (back < 0.0) {
                break;
            }
            {
                let mut a1_1 = std::mem::take(&mut self.tip);
                let r = self.path(f64::min(1.0, back), &mut a1_1);
                *(&mut self.tip) = a1_1;
                r
            };
            self.streak(
                k,
                ((if self.fairy { 1.2 } else { 0.8 }) * (1.0 - u)),
                0.45,
                0.62,
                (0.75 * (1.0 - u)),
                (0.75 * (1.0 - f64::max(0.0, (u - (1.0 / f64::from(n)))))),
            );
        }
        if (q >= 1.0) {
            return;
        }
        {
            let mut a3_1 = std::mem::take(&mut self.from);
            let r = self.path(q, &mut a3_1);
            *(&mut self.from) = a3_1;
            r
        };
        {
            let mut a4_1 = std::mem::take(&mut self.along);
            let r = self.path(f64::min(1.0, (q + 0.02)), &mut a4_1);
            *(&mut self.along) = a4_1;
            r
        };
        {
            let a5_1 = (self.along[0] - self.from[0]);
            let a5_2 = (self.along[1] - self.from[1]);
            let a5_3 = (self.along[2] - self.from[2]);
            Self::set(&mut self.along, a5_1, a5_2, a5_3)
        };
        if (!Self::normal(&mut self.along)) {
            Self::set(&mut self.along, 0.0, -1.0, 0.0);
        }
        {
            let a8_1 = (-self.along[2]);
            let a8_3 = self.along[0];
            Self::set(&mut self.side, a8_1, 0.0, a8_3)
        };
        if (!Self::normal(&mut self.side)) {
            Self::set(&mut self.side, 1.0, 0.0, 0.0);
        }
        if self.fairy {
            self.ball(
                self.from[0],
                self.from[1],
                self.from[2],
                ((8.0 * emotes::Emotes::smooth((q / 0.1)))
                    * (1.0 - (0.4 * emotes::Emotes::smooth(((q - 0.85) / 0.15))))),
                0.2,
                1.0,
                0.45,
                0.5,
            );
            return;
        }
        let mut size: f64 = (emotes::Emotes::smooth((q / 0.1))
            * (1.0 - (0.5 * emotes::Emotes::smooth(((q - 0.85) / 0.15)))));
        let mut flap: f64 = (0.35 + (0.55 * f64::sin((t * 34.0))));
        for i in (0..4) {
            let mut s: f64 = (if (i < 2) { 1.0 } else { -1.0 });
            let mut big: f64 = (if ((i % 2) == 0) { 1.0 } else { 0.62 });
            let mut rise: f64 = (if ((i % 2) == 0) {
                (0.55 + flap)
            } else {
                (-0.35 + (0.6 * flap))
            });
            for k in (0..3) {
                let mut up: f64 = (if (k == 1) { -1.0 } else { 0.0 });
                let mut dir: f64 =
                    (((self.side[(k) as usize] * s) * f64::cos(rise)) + (up * f64::sin(rise)));
                let mut over: f64 = self.along[(k) as usize];
                self.c0[(k) as usize] = self.from[(k) as usize];
                self.c1[(k) as usize] =
                    (self.from[(k) as usize] + ((size * big) * ((dir * 3.4) + (over * 1.5))));
                self.c2[(k) as usize] =
                    (self.from[(k) as usize] + ((size * big) * ((dir * 7.0) + (over * 0.6))));
                self.c3[(k) as usize] =
                    (self.from[(k) as usize] + ((size * big) * ((dir * 2.4) - (over * 1.2))));
            }
            {
                let a34_0 = self.c0.clone();
                let a34_1 = self.c1.clone();
                let a34_2 = self.c2.clone();
                let a34_3 = self.c3.clone();
                self.band(
                    &a34_0, &a34_1, &a34_2, &a34_3, 0.8, 1.0, 0.86, 1.0, 0.85, 0.6, 0.85,
                )
            };
        }
        self.spark(
            self.from[0],
            self.from[1],
            self.from[2],
            (1.1 * size),
            1.0,
            0.95,
            1.0,
            0.93,
        );
        self.ball(
            self.from[0],
            self.from[1],
            self.from[2],
            (5.5 * size),
            0.2,
            1.0,
            0.45,
            0.6,
        );
        self.ball(
            self.from[0],
            self.from[1],
            self.from[2],
            (2.0 * size),
            0.95,
            1.0,
            0.95,
            0.9,
        );
    }

    pub fn birth(mut across: bool, mut t: f64) -> f64 {
        let mut off: f64 = (1.0 - emotes::Emotes::smooth((((t - vento::END) + 0.35) / 0.3)));
        let mut burst: f64 = emotes::Emotes::smooth((((t - vento::BURST) + 0.02) / 0.06));
        if across {
            return ((burst
                * ((1.0 - (0.75 * emotes::Emotes::smooth((((t - vento::LAND) + 0.2) / 0.5))))
                    + ((0.45 * emotes::Emotes::smooth(((t - vento::SLASH) / 0.1)))
                        * (1.0 - emotes::Emotes::smooth(((t - 8.6) / 0.5))))))
                * off);
        }
        return (f64::max(
            ((0.25 * emotes::Emotes::smooth(((t - 2.9) / 0.6)))
                + (0.2 * emotes::Emotes::smooth(((t - vento::OPEN) / 0.1)))),
            (burst * (0.6 - (0.25 * emotes::Emotes::smooth(((t - 8.6) / 0.6))))),
        ) * off);
    }

    pub fn gusts(&mut self, mut t: f64, mut count: i32) {
        let mut n: i32 = 8;
        for i in (0..count) {
            let mut across: bool = ((i % 2) == 0);
            let mut life: f64 = ((if across { 0.5 } else { 0.85 }) + (0.4 * Self::rnd(i, 7)));
            let mut turn: f64 = ((t / life) + Self::rnd(i, 8));
            let mut k: f64 = (turn - f64::floor(turn));
            let mut born: f64 = (t - (k * life));
            let mut id: i32 = (i + (((f64::floor(turn)) as i32) * 71));
            if ((born < 0.0) || (Self::rnd(id, 9) >= Self::birth(across, born))) {
                continue;
            }
            let mut fat: f64 = ((0.35 + ((1.25 * Self::rnd(id, 10)) * Self::rnd(id, 15)))
                * f64::sqrt(f64::max(
                    0.0,
                    f64::sin((PI * f64::min(1.0, (0.04 + (0.96 * k))))),
                )));
            let mut long0: f64 = (if across {
                (0.2 + (0.16 * Self::rnd(id, 12)))
            } else {
                (0.26 + (0.16 * Self::rnd(id, 12)))
            });
            let mut front: bool = (Self::rnd(id, 4) < 0.3);
            let mut lane: f64 =
                ((if front { -1.0 } else { 1.0 }) * (9.0 + (15.0 * Self::rnd(id, 5))));
            let mut high: f64 = (-17.0 + (38.0 * Self::rnd(id, 3)));
            let mut a0: f64 = ((Self::rnd(id, 11) * 2.0) * PI);
            let mut spin: f64 = (3.6 + (2.4 * Self::rnd(id, 13)));
            let mut r0: f64 = (13.0 + (13.0 * Self::rnd(id, 14)));
            if (across && front) {
                high = (if (Self::rnd(id, 16) < 0.4) {
                    (-17.0 - (5.0 * Self::rnd(id, 3)))
                } else {
                    (21.0 + (4.0 * Self::rnd(id, 3)))
                });
            }
            for j in (0..=n) {
                let mut u: f64 = (f64::from(j) / f64::from(n));
                let mut q: f64 = (k - (long0 * u));
                let mut w: f64 =
                    (fat * f64::powf(f64::max(0.0, f64::sin((PI * f64::powf(u, 0.8)))), 1.15));
                if across {
                    Self::set(
                        &mut self.from,
                        (-52.0 + (108.0 * q)),
                        ((high - (9.0 * q)) + (2.2 * f64::sin(((5.0 * q) + f64::from(id))))),
                        ((lane + ((if front { -3.0 } else { 9.0 }) * q))
                            + (2.0 * f64::sin(((4.0 * q) + (f64::from(id) * 2.0))))),
                    );
                } else {
                    let mut a: f64 = (a0 + (spin * q));
                    let mut r: f64 = (r0 + (6.0 * q));
                    {
                        let a79_2 = (((self.ground - 2.0)
                            - ((10.0 + (30.0 * Self::rnd(id, 5))) * q))
                            - (4.0 * Self::rnd(id, 3)));
                        Self::set(&mut self.from, (f64::cos(a) * r), a79_2, (f64::sin(a) * r))
                    };
                    w *= Self::clear(&self.from);
                }
                self.spine[(j * 4) as usize] = self.from[0];
                self.spine[((j * 4) + 1) as usize] =
                    f64::min(self.from[1], ((self.ground - 0.4) - w));
                self.spine[((j * 4) + 2) as usize] = self.from[2];
                self.spine[((j * 4) + 3) as usize] = w;
            }
            self.leaf(n, (((i % 4) == 1) || ((i % 7) == 0)), ((i % 3) == 0));
        }
        self.soft = true;
    }

    pub fn clear(mut v: &[f64]) -> f64 {
        return (1.0
            - ((((0.9 * emotes::Emotes::smooth(((12.0 - f64::abs(v[0])) / 6.0)))
                * emotes::Emotes::smooth(((-v[2]) / 5.0)))
                * emotes::Emotes::smooth(((13.0 - v[1]) / 6.0)))
                * emotes::Emotes::smooth(((v[1] + 20.0) / 5.0))));
    }

    pub fn leaf(&mut self, mut n: i32, mut white: bool, mut halo: bool) {
        if white {
            Self::set(&mut self.ink, 0.72, 0.95, 0.76);
        } else {
            Self::set(&mut self.ink, 0.07, 0.72, 0.32);
        }
        Self::set(
            &mut self.edge,
            (if white { 0.3 } else { 0.55 }),
            1.0,
            (if white { 0.5 } else { 0.68 }),
        );
        self.lit = 1.3;
        self.flat = 0.2;
        self.soft = halo;
        Self::set(&mut self.side, 0.0, 1.0, 0.0);
        {
            let a4_1 = self.side.clone();
            self.tube(n, &a4_1, 0.85)
        };
    }

    pub fn blast(&mut self, mut t: f64, mut count: i32) {
        let mut x: f64 = (t - vento::BURST);
        if ((x <= 0.0) || (x >= 0.62)) {
            return;
        }
        let mut k: f64 = (x / 0.62);
        let mut out: f64 = (1.0 - (((1.0 - k) * (1.0 - k)) * (1.0 - k)));
        for i in (0..count) {
            let mut a: f64 =
                ((((f64::from(i) + (0.6 * Self::rnd(i, 91))) * 2.0) * PI) / f64::from(count));
            let mut up: f64 = (-0.25 + (1.05 * Self::rnd(i, 92)));
            let mut reach: f64 = ((34.0 + (20.0 * Self::rnd(i, 93))) * out);
            let mut len: f64 = ((13.0 + (8.0 * Self::rnd(i, 94))) * (1.0 - (0.5 * k)));
            let mut toward: f64 = (if (f64::sin(a) < -0.3) { 0.45 } else { 1.0 });
            for j in (0..=7) {
                let mut u: f64 = (f64::from(j) / 7.0);
                let mut r: f64 = f64::max(2.0, ((reach * toward) - (len * u)));
                let mut curl: f64 = (a + (0.55 * (1.0 - (r / 60.0))));
                self.spine[(j * 4) as usize] = (f64::cos(curl) * r);
                self.spine[((j * 4) + 1) as usize] =
                    f64::min((6.0 - ((up * r) * 0.8)), (self.ground - 1.0));
                self.spine[((j * 4) + 2) as usize] = (f64::sin(curl) * r);
                self.spine[((j * 4) + 3) as usize] = ((((0.7 + (1.1 * Self::rnd(i, 95)))
                    * toward)
                    * f64::powf(f64::max(0.0, f64::sin((PI * f64::powf(u, 0.8)))), 1.15))
                    * (1.0 - (k * k)));
            }
            self.leaf(7, ((i % 3) == 0), ((i % 2) == 0));
        }
        self.soft = true;
    }

    pub fn scarves(&mut self, mut t: f64, mut count: i32) {
        let mut force: f64 = vento::Vento::wind(t);
        if (force <= 0.05) {
            return;
        }
        let mut n: i32 = 22;
        for i in (0..count) {
            let mut a0: f64 = ((((f64::from(i) * 2.0) * PI) / f64::from(count))
                + (t * (2.6 + (0.5 * f64::from(i)))));
            let mut base: f64 =
                (((t * (0.32 + (0.05 * f64::from(i)))) + (f64::from(i) * 0.37)) % 1.0);
            let mut lean: f64 = (0.6 * f64::from(i));
            for k in (0..=n) {
                let mut u: f64 = (f64::from(k) / f64::from(n));
                let mut a: f64 = (a0 + (4.4 * u));
                let mut r: f64 = ((12.0 + (4.0 * f64::sin((((2.4 * u) + lean) + t)))) + (6.0 * u));
                let mut y: f64 = ((self.ground - 1.0) - (34.0 * ((0.55 * base) + (0.62 * u))));
                let mut w: f64 = ((0.7 + (0.9 * Self::rnd(i, 97))) * f64::sin((PI * u)));
                Self::set(&mut self.tip, (f64::cos(a) * r), (y - w), (f64::sin(a) * r));
                {
                    let a10_1 = self.tip[0];
                    let a10_3 = self.tip[2];
                    Self::set(&mut self.middle, a10_1, (y + w), a10_3)
                };
                let mut alpha: f64 = (((0.5 * force) * f64::sin((PI * u)))
                    * f64::sin((PI * f64::min(1.0, (0.1 + (0.9 * base))))));
                alpha *= Self::clear(&self.tip);
                if (k > 0) {
                    {
                        let a12_0 = self.tip.clone();
                        let a12_1 = self.middle.clone();
                        let a12_2 = self.middle0.clone();
                        let a12_3 = self.tip0.clone();
                        self.band(
                            &a12_0,
                            &a12_1,
                            &a12_2,
                            &a12_3,
                            0.86,
                            1.0,
                            0.9,
                            alpha,
                            (0.25 * alpha),
                            (0.25 * self.last),
                            self.last,
                        )
                    };
                }
                self.last = alpha;
                for i in 0..(3) as usize {
                    self.tip0[i] = self.tip[i];
                }
                for i in 0..(3) as usize {
                    self.middle0[i] = self.middle[i];
                }
            }
        }
    }

    pub fn motes(&mut self, mut t: f64, mut count: i32) {
        let mut force: f64 = ((f64::max(
            f64::max(
                ((0.5 * emotes::Emotes::smooth(((t - 1.0) / 0.5)))
                    * (1.0 - emotes::Emotes::smooth(((t - 2.7) / 0.4)))),
                (0.7 * emotes::Emotes::smooth(((t - 2.8) / 0.5))),
            ),
            emotes::Emotes::smooth(((t - vento::OPEN) / 0.15)),
        ) * (1.0 - (0.35 * emotes::Emotes::smooth(((t - 8.6) / 0.6)))))
            * (1.0 - emotes::Emotes::smooth(((t - 11.0) / 0.3))));
        let mut fast: f64 = (emotes::Emotes::smooth(((t - vento::OPEN) / 0.12))
            * (1.0 - emotes::Emotes::smooth(((t - vento::LAND) / 0.5))));
        for i in (0..count) {
            let mut life: f64 = (1.1 + (0.9 * Self::rnd(i, 7)));
            let mut turn: f64 = ((t / life) + Self::rnd(i, 8));
            let mut k: f64 = (turn - f64::floor(turn));
            let mut id: i32 = (i + (((f64::floor(turn)) as i32) * 53));
            if (Self::rnd(id, 9) >= force) {
                continue;
            }
            let mut a: f64 = (((Self::rnd(id, 3) * 2.0) * PI) + (1.3 * k));
            let mut r: f64 = (7.0 + (23.0 * Self::rnd(id, 4)));
            let mut y: f64 = ((self.ground - 1.0) - (k * (20.0 + (26.0 * Self::rnd(id, 5)))));
            let mut s: f64 = ((0.28 + (0.5 * Self::rnd(id, 6))) * (1.0 - (0.6 * k)));
            let mut alpha: f64 = (f64::min(1.0, (k * 6.0)) * (1.0 - (k * k)));
            let mut white: bool = ((i % 4) == 0);
            self.streak_9(
                (f64::cos(a) * r),
                y,
                (f64::sin(a) * r),
                s,
                (s * (1.5 + ((5.0 * fast) * Self::rnd(id, 10)))),
                alpha,
                (if white { 0.88 } else { 0.25 }),
                1.0,
                (if white { 0.86 } else { 0.45 }),
            );
        }
        self.burst_sparks(
            (t - vento::SOUL),
            0.6,
            0.0,
            4.5,
            -3.0,
            (count / 3),
            14.0,
            500,
            0.4,
            1.0,
            0.6,
        );
        self.burst_sparks(
            (t - vento::BURST),
            0.8,
            0.0,
            6.0,
            0.0,
            count,
            60.0,
            510,
            0.45,
            1.0,
            0.6,
        );
        self.on_sword(20.0, 0.0, 0.0);
        self.burst_sparks(
            ((t - vento::SLASH) - 0.12),
            0.5,
            self.at[0],
            f64::min(self.at[1], (self.ground - 1.0)),
            self.at[2],
            (count / 2),
            24.0,
            520,
            0.6,
            1.0,
            0.7,
        );
    }

    pub fn streak_9(
        &mut self,
        mut x: f64,
        mut y: f64,
        mut z: f64,
        mut w: f64,
        mut h: f64,
        mut a: f64,
        mut r: f64,
        mut g: f64,
        mut b: f64,
    ) {
        if ((a <= 0.01) || (w <= 0.02)) {
            return;
        }
        self.light(
            (x - w),
            y,
            z,
            x,
            (y - h),
            z,
            (x + w),
            y,
            z,
            x,
            f64::min((y + h), (self.ground - 0.2)),
            z,
            r,
            g,
            b,
            a,
        );
        self.light(
            x,
            y,
            (z - w),
            x,
            (y - h),
            z,
            x,
            y,
            (z + w),
            x,
            f64::min((y + h), (self.ground - 0.2)),
            z,
            r,
            g,
            b,
            a,
        );
    }

    pub fn spike(mut i: i32, mut t: f64) -> f64 {
        return f64::max(
            0.0,
            (emotes::Emotes::back_out((((t - CROWN) - (0.07 * f64::from(i))) / 0.32))
                * (1.0
                    - emotes::Emotes::smooth((((t - vento::END) - (0.04 * f64::from(i))) / 0.3)))),
        );
    }

    pub fn crown(&mut self, mut t: f64, mut hat: f64) {
        if ((t < CROWN) || (t > (vento::END + 0.7))) {
            return;
        }
        self.pale();
        let mut last: i32 = ((POINTS.len() as i32) - 1);
        let mut sway: f64 = (0.09 * f64::sin((t * 1.3)));
        let mut hover: f64 = ((0.35 * f64::sin((t * 2.1)))
            - (3.0 * emotes::Emotes::smooth(((t - vento::END) / 0.6))));
        let mut gone: f64 = (1.0 - emotes::Emotes::smooth((((t - vento::END) - 0.1) / 0.35)));
        let mut made: f64 = (emotes::Emotes::smooth(((t - CROWN) / 0.45)) * gone);
        let mut n: i32 = 12;
        for row in (0..2) {
            for k in (0..=n) {
                let mut a: f64 = ((-1.72 + (((3.44 * f64::from(k)) / f64::from(n)) * made)) + sway);
                self.halo(a, (if (row == 0) { 0.0 } else { -1.5 }), hat, hover);
                for i in 0..(3) as usize {
                    self.spine[(k * 4) as usize + i] = self.at[i];
                }
                self.spine[((k * 4) + 3) as usize] = (((if (row == 0) { 0.42 } else { 0.2 })
                    * gone)
                    * (if ((k == 0) || (k == n)) { 0.6 } else { 1.0 }));
            }
            self.flat = 1.0;
            self.soft = (row == 0);
            Self::set(&mut self.side, 0.0, 1.0, 0.0);
            if (made > 0.05) {
                {
                    let a11_1 = self.side.clone();
                    self.tube(n, &a11_1, gone)
                };
            }
        }
        for i in (0..=last) {
            let mut size: f64 = Self::spike(i, t);
            let mut a: f64 = ((-1.62 + ((3.24 * f64::from(i)) / f64::from(last))) + sway);
            let mut high: f64 = (POINTS[(i) as usize] * size);
            if (size <= 0.02) {
                continue;
            }
            for k in (0..=4) {
                let mut u: f64 = (f64::from(k) / 4.0);
                self.halo(a, ((-high) * u), (hat + 0.0), hover);
                for i in 0..(3) as usize {
                    self.spine[(k * 4) as usize + i] = self.at[i];
                }
                self.spine[((k * 4) + 3) as usize] = (size
                    * (if (k == 0) {
                        0.26
                    } else {
                        (if (k == 1) {
                            0.3
                        } else {
                            (if (k == 2) {
                                0.78
                            } else {
                                (if (k == 3) { 0.5 } else { 0.0 })
                            })
                        })
                    }));
            }
            self.halo((a + 0.1), 0.0, hat, hover);
            {
                let a15_1 = (self.at[0] - self.spine[0]);
                let a15_2 = (self.at[1] - self.spine[1]);
                let a15_3 = (self.at[2] - self.spine[2]);
                Self::set(&mut self.side, a15_1, a15_2, a15_3)
            };
            self.flat = 0.4;
            self.soft = ((i % 2) == 1);
            {
                let a16_1 = self.side.clone();
                self.tube(4, &a16_1, 1.0)
            };
            if ((i % 2) == 1) {
                self.halo(
                    a,
                    (((-high) - 1.1) - (0.25 * f64::sin(((t * 3.0) + f64::from(i))))),
                    hat,
                    hover,
                );
                self.spark(
                    self.at[0],
                    self.at[1],
                    self.at[2],
                    (0.42 * size),
                    0.95,
                    0.9,
                    1.0,
                    0.92,
                );
            }
        }
        self.soft = true;
    }

    pub fn halo(&mut self, mut a: f64, mut up: f64, mut hat: f64, mut hover: f64) {
        let mut r: f64 = ((5.5 + (hat * 0.5)) - (0.12 * up));
        let mut x: f64 = (0.7 + (r * f64::cos(a)));
        let mut z: f64 = (r * f64::sin(a));
        self.to(
            HEAD,
            (x - (0.1 * up)),
            ((((-8.6 - (hat * 0.7)) + (0.2 * x)) + up) + hover),
            z,
        );
    }

    pub fn bracelets(&mut self, mut t: f64, mut p: &[f64], mut chest: bool) {
        let mut size: f64 = (emotes::Emotes::smooth((((t - vento::BURST) - 0.35) / 0.4))
            * (1.0 - emotes::Emotes::smooth(((t - vento::END) / 0.35))));
        if (size <= 0.03) {
            return;
        }
        self.pale();
        let mut n: i32 = 12;
        for i in (0..2) {
            let mut y: f64 = (6.2 + (2.6 * f64::from(i)));
            let mut spin: f64 = (t * (if (i == 0) { 2.4 } else { -3.1 }));
            let mut r: f64 = ((if (i == 0) { 3.9 } else { 3.4 }) + (if chest { 0.8 } else { 0.0 }));
            for k in (0..=n) {
                let mut a: f64 = (((f64::from(k) * 2.0) * PI) / f64::from(n));
                self.limb(
                    L_ARM,
                    (1.0 + ((f64::cos(a) * r) * size)),
                    (y + (0.7 * f64::sin((a + spin)))),
                    ((f64::sin(a) * r) * size),
                    &*p,
                );
                for i in 0..(3) as usize {
                    self.spine[(k * 4) as usize + i] = self.at[i];
                }
                self.spine[((k * 4) + 3) as usize] = (0.2 * size);
            }
            self.flat = 1.0;
            self.soft = false;
            Self::set(&mut self.side, 0.0, 1.0, 0.0);
            {
                let a9_1 = self.side.clone();
                self.tube(n, &a9_1, 0.9)
            };
            for k in (0..4) {
                let mut a: f64 = (spin + ((f64::from(k) * PI) / 2.0));
                let mut c: f64 = f64::cos(a);
                let mut s: f64 = f64::sin(a);
                self.limb(
                    L_ARM,
                    (1.0 + ((c * (r + 0.7)) * size)),
                    (y + (0.7 * f64::sin((a + spin)))),
                    ((s * (r + 0.7)) * size),
                    &*p,
                );
                self.spark(
                    self.at[0],
                    self.at[1],
                    self.at[2],
                    (0.5 * size),
                    0.95,
                    0.85,
                    1.0,
                    0.9,
                );
            }
        }
        self.soft = true;
    }

    pub fn swirl(&mut self, mut t: f64, mut p: &[f64]) {
        let mut size: f64 = (emotes::Emotes::smooth(((t - 6.5) / 0.4))
            * (1.0 - emotes::Emotes::smooth(((t - 7.3) / 0.3))));
        if (size <= 0.03) {
            return;
        }
        self.limb(L_ARM, 1.0, 13.2, 0.0, &*p);
        for i in 0..(3) as usize {
            self.from[i] = self.at[i];
        }
        self.limb(L_ARM, 1.0, 9.0, 0.0, &*p);
        {
            let a8_1 = (self.from[0] - self.at[0]);
            let a8_2 = (self.from[1] - self.at[1]);
            let a8_3 = (self.from[2] - self.at[2]);
            Self::set(&mut self.along, a8_1, a8_2, a8_3)
        };
        Self::normal(&mut self.along);
        {
            let a10_1 = self.along[2];
            let a10_3 = (-self.along[0]);
            Self::set(&mut self.right, a10_1, 0.0, a10_3)
        };
        if (!Self::normal(&mut self.right)) {
            Self::set(&mut self.right, 1.0, 0.0, 0.0);
        }
        Self::cross(&mut self.down3, &self.along, &self.right);
        let mut radius: f64 = (6.4 * size);
        let mut n: i32 = 12;
        for i in (0..4) {
            for k in (0..=n) {
                let mut u: f64 = (f64::from(k) / f64::from(n));
                let mut a: f64 = ((((f64::from(i) * PI) / 2.0) - (t * 13.0)) - (3.4 * u));
                let mut r: f64 = (radius * (0.08 + (0.92 * u)));
                let mut w: f64 =
                    ((1.15 * size) * f64::sin((PI * f64::min(1.0, (0.15 + (0.85 * u))))));
                for d in (0..3) {
                    let mut dir: f64 = ((self.right[(d) as usize] * f64::cos(a))
                        + (self.down3[(d) as usize] * f64::sin(a)));
                    let mut deep: f64 = ((self.along[(d) as usize] * 1.8) * (1.0 - u));
                    self.tip[(d) as usize] = ((self.from[(d) as usize] + (dir * (r + w))) - deep);
                    self.middle[(d) as usize] =
                        ((self.from[(d) as usize] + (dir * f64::max(0.0, (r - w)))) - deep);
                }
                let mut alpha: f64 = ((0.92 * size) * (1.0 - (0.55 * u)));
                if (k > 0) {
                    {
                        let a14_0 = self.tip.clone();
                        let a14_1 = self.middle.clone();
                        let a14_2 = self.middle0.clone();
                        let a14_3 = self.tip0.clone();
                        self.band(
                            &a14_0,
                            &a14_1,
                            &a14_2,
                            &a14_3,
                            0.55,
                            1.0,
                            0.7,
                            alpha,
                            (0.35 * alpha),
                            (0.35 * self.last),
                            self.last,
                        )
                    };
                }
                self.last = alpha;
                for i in 0..(3) as usize {
                    self.tip0[i] = self.tip[i];
                }
                for i in 0..(3) as usize {
                    self.middle0[i] = self.middle[i];
                }
            }
        }
        self.pale();
        for k in (0..=16) {
            let mut a: f64 = (((f64::from(k) * 2.0) * PI) / 16.0);
            for d in (0..3) {
                self.spine[((k * 4) + d) as usize] = (self.from[(d) as usize]
                    + ((((self.right[(d) as usize] * f64::cos(a))
                        + (self.down3[(d) as usize] * f64::sin(a)))
                        * radius)
                        * 1.12));
            }
            self.spine[((k * 4) + 3) as usize] = (0.22 * size);
        }
        self.flat = 1.0;
        {
            let a16_1 = self.along.clone();
            self.tube(16, &a16_1, 0.9)
        };
        self.ball(
            self.from[0],
            self.from[1],
            self.from[2],
            (9.0 * size),
            0.2,
            1.0,
            0.45,
            (0.5 * size),
        );
        self.ball(
            self.from[0],
            self.from[1],
            self.from[2],
            (2.8 * size),
            0.95,
            1.0,
            0.95,
            (0.9 * size),
        );
    }

    pub fn forged(mut t: f64) -> f64 {
        return (emotes::Emotes::smooth(((t - vento::DRAW) / 0.36))
            * (1.0 - emotes::Emotes::smooth(((t - vento::END) / 0.5))));
    }

    pub fn wield(&mut self, mut t: f64, mut p: &[f64]) {
        self.hand(R_ARM, &*p);
        for i in 0..(3) as usize {
            self.grip[i] = self.at[i];
        }
        for i in (0..3) {
            self.point[(i) as usize] = despertar::Despertar::track(SWING, t, (1 + i));
            self.face[(i) as usize] = despertar::Despertar::track(SWING, t, (4 + i));
        }
        self.aim(LENGTH);
    }

    pub fn sword_at(&mut self, mut t: f64, mut p: &[f64], mut out: &mut [f64]) {
        self.show = 1.0;
        self.stand(&*p, 1.0);
        self.wield(t, &*p);
        for i in 0..(3) as usize {
            out[i] = self.grip[i];
        }
        for i in 0..(3) as usize {
            out[(3) as usize + i] = self.point[i];
        }
    }

    pub fn blade(&mut self, mut t: f64) {
        let mut made: f64 = Self::forged(t);
        if (made <= 0.02) {
            return;
        }
        self.pale();
        self.flat = 0.8;
        self.line(HILT, f64::min(1.0, (made * 3.0)));
        {
            let a3_1 = self.wide.clone();
            self.tube(((HILT.len() as i32) - 1), &a3_1, 0.9)
        };
        for s in ((-1)..=1).step_by(2) {
            for k in (0..=3) {
                let mut u: f64 = (f64::from(k) / 3.0);
                self.on_sword(
                    (2.3 + ((1.5 * u) * u)),
                    (((f64::from(s) * 3.6) * u) * f64::min(1.0, (made * 3.0))),
                    0.0,
                );
                for i in 0..(3) as usize {
                    self.spine[(k * 4) as usize + i] = self.at[i];
                }
                self.spine[((k * 4) + 3) as usize] = (if (k == 0) {
                    0.35
                } else {
                    (if (k == 1) {
                        0.62
                    } else {
                        (if (k == 2) { 0.45 } else { 0.0 })
                    })
                });
            }
            self.flat = 0.6;
            {
                let a5_1 = self.point.clone();
                self.tube(3, &a5_1, 0.9)
            };
        }
        self.flat = 0.22;
        self.line(BLADE, made);
        {
            let a7_1 = self.wide.clone();
            self.tube(((BLADE.len() as i32) - 1), &a7_1, 1.0)
        };
        for f in ((-1)..=1).step_by(2) {
            self.quad(
                LIGHT,
                (3.5 * made),
                0.3,
                (0.36 * f64::from(f)),
                (3.5 * made),
                -0.3,
                (0.36 * f64::from(f)),
                (21.0 * made),
                -0.12,
                (0.36 * f64::from(f)),
                (21.0 * made),
                0.12,
                (0.36 * f64::from(f)),
                0.1,
                0.85,
                0.4,
                0.85,
            );
        }
        let mut n: i32 = 18;
        for i in (0..2) {
            for k in (0..=n) {
                let mut u: f64 = (f64::from(k) / f64::from(n));
                let mut a: f64 = (((u * 9.0) - (t * 12.0)) + (f64::from(i) * PI));
                let mut r: f64 = (2.3 - (1.1 * u));
                let mut alpha: f64 = ((0.75 * made) * f64::sin((PI * u)));
                self.on_sword(
                    (((3.0 + (21.0 * u)) * made) - 0.5),
                    (f64::cos(a) * r),
                    (f64::sin(a) * r),
                );
                for i in 0..(3) as usize {
                    self.tip[i] = self.at[i];
                }
                self.on_sword(
                    (((3.0 + (21.0 * u)) * made) + 0.5),
                    (f64::cos(a) * r),
                    (f64::sin(a) * r),
                );
                for i in 0..(3) as usize {
                    self.middle[i] = self.at[i];
                }
                if (k > 0) {
                    {
                        let a11_0 = self.tip.clone();
                        let a11_1 = self.middle.clone();
                        let a11_2 = self.middle0.clone();
                        let a11_3 = self.tip0.clone();
                        self.band(
                            &a11_0, &a11_1, &a11_2, &a11_3, 0.6, 1.0, 0.75, alpha, alpha,
                            self.last, self.last,
                        )
                    };
                }
                self.last = alpha;
                for i in 0..(3) as usize {
                    self.tip0[i] = self.tip[i];
                }
                for i in 0..(3) as usize {
                    self.middle0[i] = self.middle[i];
                }
            }
        }
    }

    pub fn trail(&mut self, mut t: f64) {
        if ((t < vento::SLASH) || (t > 8.5)) {
            return;
        }
        let mut now: f64 = self.ground;
        let mut fade: f64 = (1.0 - emotes::Emotes::smooth(((t - 8.12) / 0.24)));
        let mut n: i32 = 14;
        for k in (0..=n) {
            let mut back: f64 = f64::max(
                (vento::SLASH - 0.04),
                (f64::min(t, 8.14) - (f64::from(k) * 0.017)),
            );
            vento::Vento::upper(back, &mut self.old);
            {
                let a3_0 = self.old.clone();
                self.stand(&a3_0, 1.0)
            };
            {
                let a4_1 = self.old.clone();
                self.wield(back, &a4_1)
            };
            let mut dy: f64 = (now - self.ground);
            for i in (0..3) {
                self.on_sword(
                    (if (i == 0) {
                        LENGTH
                    } else {
                        (if (i == 1) { 20.0 } else { 7.0 })
                    }),
                    0.0,
                    0.0,
                );
                {
                    let a6_1 = self.at[0];
                    let a6_2 = f64::min((self.at[1] + dy), (now - 0.3));
                    let a6_3 = self.at[2];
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
                        a6_1,
                        a6_2,
                        a6_3,
                    )
                };
            }
            let mut a: f64 = (fade * (1.0 - (f64::from(k) / f64::from(n))));
            let mut b: f64 = (fade * (1.0 - ((f64::from(k) - 1.0) / f64::from(n))));
            if (k > 0) {
                {
                    let a7_0 = self.tip.clone();
                    let a7_1 = self.tip0.clone();
                    let a7_2 = self.middle0.clone();
                    let a7_3 = self.middle.clone();
                    self.band(
                        &a7_0,
                        &a7_1,
                        &a7_2,
                        &a7_3,
                        0.85,
                        1.0,
                        0.9,
                        (0.9 * a),
                        (0.9 * b),
                        (0.55 * b),
                        (0.55 * a),
                    )
                };
                {
                    let a8_0 = self.middle.clone();
                    let a8_1 = self.middle0.clone();
                    let a8_2 = self.inner0.clone();
                    let a8_3 = self.inner.clone();
                    self.band(
                        &a8_0,
                        &a8_1,
                        &a8_2,
                        &a8_3,
                        0.15,
                        1.0,
                        0.42,
                        (0.5 * a),
                        (0.5 * b),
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

    pub fn moon(&mut self, mut t: f64) {
        let mut x: f64 = (((t - vento::SLASH) - 0.12) / 0.62);
        if ((x <= 0.0) || (x >= 1.0)) {
            return;
        }
        let mut go: f64 = (1.0 - ((1.0 - x) * (1.0 - x)));
        let mut radius: f64 = (11.0 + (14.0 * go));
        let mut z: f64 = (-9.0 - (27.0 * go));
        let mut fade: f64 = (emotes::Emotes::smooth((x / 0.08))
            * (1.0 - emotes::Emotes::smooth(((x - 0.45) / 0.55))));
        let mut cx: f64 = 0.87;
        let mut sx: f64 = 0.5;
        let mut n: i32 = 20;
        for k in (0..=n) {
            let mut a: f64 = (((f64::from(k) / f64::from(n)) - 0.5) * 2.5);
            let mut c: f64 = f64::cos(a);
            let mut s: f64 = f64::sin(a);
            let mut thick: f64 = f64::cos((a * 1.25));
            let mut wide0: f64 = (5.5 * thick);
            for i in (0..3) {
                let mut r: f64 = (radius
                    - (if (i == 0) {
                        0.0
                    } else {
                        (if (i == 1) { (0.35 * wide0) } else { wide0 })
                    }));
                let mut ahead: f64 = ((z - ((0.5 * r) * c)) + (0.35 * radius));
                let mut px: f64 = (s * r);
                let mut py: f64 = ((0.45 * c) * r);
                {
                    let a6_2 = f64::min(
                        (((3.0 + (px * sx)) + py) - (0.3 * radius)),
                        (self.ground - 0.4),
                    );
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
                        ((px * cx) - (py * 0.25)),
                        a6_2,
                        ahead,
                    )
                };
            }
            if (k > 0) {
                {
                    let a7_0 = self.tip.clone();
                    let a7_1 = self.tip0.clone();
                    let a7_2 = self.middle0.clone();
                    let a7_3 = self.middle.clone();
                    self.band(
                        &a7_0,
                        &a7_1,
                        &a7_2,
                        &a7_3,
                        0.93,
                        1.0,
                        0.95,
                        (0.95 * fade),
                        (0.95 * fade),
                        (0.85 * fade),
                        (0.85 * fade),
                    )
                };
                {
                    let a8_0 = self.middle.clone();
                    let a8_1 = self.middle0.clone();
                    let a8_2 = self.inner0.clone();
                    let a8_3 = self.inner.clone();
                    self.band(
                        &a8_0,
                        &a8_1,
                        &a8_2,
                        &a8_3,
                        0.18,
                        1.0,
                        0.45,
                        (0.75 * fade),
                        (0.75 * fade),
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
    }

    pub fn floor(&mut self, mut t: f64) {
        let mut force: f64 = (f64::max(
            (0.55 * emotes::Emotes::smooth(((t - 2.95) / 0.6))),
            (emotes::Emotes::smooth(((t - vento::BURST) / 0.2))
                * (1.0 - (0.35 * emotes::Emotes::smooth(((t - 8.6) / 0.6))))),
        ) * (1.0 - emotes::Emotes::smooth(((t - vento::END) / 0.6))));
        let mut y: f64 = (self.ground - 0.15);
        if (force > 0.02) {
            let mut n: i32 = 12;
            for i in (0..5) {
                let mut x0: f64 = 0.0;
                let mut z0: f64 = 0.0;
                let mut w0: f64 = 0.0;
                for k in (0..=n) {
                    let mut u: f64 = (f64::from(k) / f64::from(n));
                    let mut a: f64 =
                        (((((f64::from(i) * 2.0) * PI) / 5.0) + (t * 3.6)) - (2.7 * u));
                    let mut r: f64 = ((3.5 + (21.0 * u)) * (0.55 + (0.45 * force)));
                    let mut x1: f64 = (f64::cos(a) * r);
                    let mut z1: f64 = (f64::sin(a) * r);
                    let mut w1: f64 = (2.6 * f64::sin((PI * f64::min(1.0, (0.08 + (0.92 * u))))));
                    if (k > 0) {
                        self.flat(
                            y,
                            x0,
                            z0,
                            (w0 + 0.9),
                            x1,
                            z1,
                            (w1 + 0.9),
                            0.08,
                            0.85,
                            0.35,
                            ((0.38 * force) * (1.0 - (0.7 * u))),
                        );
                        self.flat(
                            (y - 0.06),
                            x0,
                            z0,
                            (w0 * 0.45),
                            x1,
                            z1,
                            (w1 * 0.45),
                            0.75,
                            1.0,
                            0.82,
                            ((0.85 * force) * (1.0 - (0.7 * u))),
                        );
                    }
                    x0 = x1;
                    z0 = z1;
                    w0 = w1;
                }
            }
        }
        self.wave((t - vento::SOUL), 0.5, 20.0, 4.0, 0.2, 1.0, 0.45, 1.0, 0.6);
        self.wave((t - vento::BURST), 0.6, 64.0, 7.0, 0.2, 1.0, 0.45, 1.0, 0.7);
        self.wave(
            ((t - vento::BURST) - 0.14),
            0.6,
            44.0,
            5.0,
            0.6,
            1.0,
            0.7,
            1.0,
            0.85,
        );
        self.wave(
            ((t - vento::LAND) - 0.12),
            0.45,
            26.0,
            4.0,
            0.2,
            1.0,
            0.45,
            1.0,
            0.6,
        );
        self.wave(
            ((t - vento::SLASH) - 0.16),
            0.45,
            36.0,
            4.0,
            0.3,
            1.0,
            0.5,
            1.0,
            0.7,
        );
    }

    pub fn eyes(&mut self, mut t: f64, mut hat: f64) {
        let mut on: f64 = (emotes::Emotes::smooth(((t - vento::OPEN) / 0.08))
            * (1.0 - emotes::Emotes::smooth((((t - vento::END) - 0.1) / 0.3))));
        if (on <= 0.02) {
            return;
        }
        let mut star: f64 = f64::max(
            Self::pulse((t - vento::OPEN), 0.5),
            (0.85 * Self::pulse((t - 9.3), 0.6)),
        );
        let mut flare: f64 = (on * ((0.55 + (0.12 * f64::sin((t * 6.0)))) + (0.7 * star)));
        let mut z: f64 = ((-4.0 - hat) - 0.08);
        let mut y: f64 = (-3.5 + self.eye_down);
        for s in ((-1)..=1).step_by(2) {
            self.glow(
                HEAD,
                (f64::from(s) * 2.0),
                y,
                z,
                (1.3 + (1.1 * flare)),
                1.0,
                0.8,
                0.2,
                (0.55 * on),
            );
            self.mark(
                ((f64::from(s) * 2.0) - 1.05),
                (y - 0.55),
                ((f64::from(s) * 2.0) + 1.05),
                (y + 0.55),
                (z - 0.03),
                1.0,
                0.74,
                0.12,
                on,
            );
            self.mark(
                ((f64::from(s) * 1.55) - 0.45),
                (y - 0.42),
                ((f64::from(s) * 1.55) + 0.45),
                (y + 0.42),
                (z - 0.06),
                1.0,
                0.97,
                0.72,
                on,
            );
            let mut ray: f64 = (6.0 * star);
            if (ray > 0.1) {
                for i in ((-1)..=1).step_by(2) {
                    self.quad_in(
                        HEAD,
                        (f64::from(s) * 2.0),
                        (y - 0.25),
                        (f64::from(s) * 2.0),
                        (y + 0.25),
                        ((f64::from(s) * 2.0) + (f64::from(i) * ray)),
                        (y + 0.02),
                        ((f64::from(s) * 2.0) + (f64::from(i) * ray)),
                        (y - 0.02),
                        (z - 0.09),
                        1.0,
                        0.92,
                        0.5,
                        0.95,
                        0.0,
                    );
                    self.quad_in(
                        HEAD,
                        ((f64::from(s) * 2.0) - 0.2),
                        y,
                        ((f64::from(s) * 2.0) + 0.2),
                        y,
                        ((f64::from(s) * 2.0) + 0.02),
                        (y + ((f64::from(i) * ray) * 0.6)),
                        ((f64::from(s) * 2.0) - 0.02),
                        (y + ((f64::from(i) * ray) * 0.6)),
                        (z - 0.09),
                        1.0,
                        0.92,
                        0.5,
                        0.95,
                        0.0,
                    );
                }
            }
        }
    }

    pub fn flashes(&mut self, mut t: f64) {
        let mut soul: f64 = Self::pulse(((t - vento::SOUL) + 0.08), 0.55);
        if (soul > 0.01) {
            self.to(BODY, 0.0, 4.5, -2.6);
            self.ball(
                self.at[0],
                self.at[1],
                self.at[2],
                (12.0 * soul),
                0.2,
                1.0,
                0.45,
                (0.7 * soul),
            );
            self.ball(
                self.at[0],
                self.at[1],
                self.at[2],
                (4.5 * soul),
                0.95,
                1.0,
                0.95,
                (0.9 * soul),
            );
        }
        let mut x: f64 = (t - vento::BURST);
        let mut bang: f64 = (if (x < 0.0) {
            0.0
        } else {
            (if (x < 0.05) {
                (x / 0.05)
            } else {
                (1.0 - emotes::Emotes::smooth(((x - 0.05) / 0.35)))
            })
        });
        if (bang > 0.01) {
            self.ball(
                0.0,
                6.0,
                0.0,
                (36.0 * (0.5 + (0.5 * bang))),
                0.15,
                1.0,
                0.42,
                (0.6 * bang),
            );
            self.ball(0.0, 6.0, 0.0, (16.0 * bang), 0.92, 1.0, 0.94, (0.85 * bang));
        }
        let mut cut: f64 = Self::pulse(((t - vento::SLASH) - 0.06), 0.32);
        if (cut > 0.01) {
            self.on_sword(18.0, 0.0, 0.0);
            self.ball(
                self.at[0],
                self.at[1],
                self.at[2],
                (11.0 * cut),
                0.3,
                1.0,
                0.5,
                (0.7 * cut),
            );
        }
    }
}
