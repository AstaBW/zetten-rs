//! As auras do pé: Vento, Pena, Coração, Sakura e Sombra.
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

pub const WIND: i32 = 0;
pub const FEATHER: i32 = 1;
pub const HEART: i32 = 2;
pub const SAKURA: i32 = 3;
pub const SHADOW: i32 = 4;
pub const SOLID: i32 = 0;
pub const SOFT: i32 = 1;
pub const PASSES: i32 = 2;
pub const VERTEX: i32 = 7;
pub const MAX: i32 = 56;
pub const ST: i32 = 11;
pub const TRAIL: i32 = 16;
pub const FLOOR: f64 = 23.85;
pub const PI: f64 = std::f64::consts::PI;
pub const HX: &'static [f64] = &[
    0.0,
    0.056042691145995645,
    0.3535533905932737,
    0.7885805074747375,
    1.0,
    0.7885805074747375,
    0.35355339059327384,
    0.05604269114599569,
    1.836676017326774e-48,
    -0.056042691145995596,
    -0.3535533905932737,
    -0.7885805074747368,
    -1.0,
    -0.7885805074747372,
    -0.353553390593274,
    -0.056042691145995915,
    -1.4693408138614192e-47,
];
pub const HY: &'static [f64] = &[
    0.46875,
    0.6380958219989882,
    0.8816626073623883,
    0.8036360994813424,
    0.40625000000000006,
    -0.0491943612397501,
    -0.4441626073623882,
    -0.7675375602405803,
    -0.90625,
    -0.7675375602405804,
    -0.44416260736238833,
    -0.04919436123975085,
    0.4062499999999998,
    0.8036360994813426,
    0.8816626073623882,
    0.638095821998989,
    0.46875,
];

#[derive(Debug, Clone)]
pub struct AuraFx {
    pub mesh: Vec<Vec<f64>>,
    pub length: Vec<i32>,
    pub kind: i32,
    pub p: Vec<f64>,
    pub trail: Vec<f64>,
    pub seed: i32,
    pub next: i32,
    pub pass: i32,
    pub t: f64,
    pub show: f64,
    pub px: f64,
    pub py: f64,
    pub pz: f64,
    pub yaw: f64,
    pub born: f64,
    pub vx: f64,
    pub vz: f64,
    pub speed: f64,
    pub floor_on: f64,
    pub energy: f64,
    pub gust: f64,
    pub dead: f64,
    pub emit: f64,
    pub trail_at: f64,
    pub r: f64,
    pub g: f64,
    pub b: f64,
    pub dx: f64,
    pub dy: f64,
    pub dz: f64,
    pub sx: f64,
    pub sy: f64,
    pub sz: f64,
    pub nx: f64,
    pub ny: f64,
    pub nz: f64,
    pub lx: f64,
    pub lz: f64,
    pub beat_at: f64,
    pub whirl: f64,
    pub cx: f64,
    pub cy: f64,
    pub cz: f64,
}

impl AuraFx {
    pub fn new(kind: i32, seed: i32) -> Self {
        Self {
            mesh: vec![Vec::new(), Vec::new()],
            length: vec![0, 0],
            kind: kind,
            p: vec![0.0; (MAX * ST) as usize],
            trail: vec![0.0; (TRAIL * 4) as usize],
            seed: seed,
            next: 0,
            pass: 0,
            t: 0.0,
            show: 0.0,
            px: 0.0,
            py: 0.0,
            pz: 0.0,
            yaw: 0.0,
            born: 0.0,
            vx: 0.0,
            vz: 0.0,
            speed: 0.0,
            floor_on: 1.0,
            energy: 0.0,
            gust: 9.0,
            dead: 9.0,
            emit: 0.0,
            trail_at: 0.0,
            r: 1.0,
            g: 1.0,
            b: 1.0,
            dx: 0.0,
            dy: 0.0,
            dz: 0.0,
            sx: 0.0,
            sy: 0.0,
            sz: 0.0,
            nx: 0.0,
            ny: 0.0,
            nz: 0.0,
            lx: 0.0,
            lz: 0.0,
            beat_at: 0.0,
            whirl: 0.0,
            cx: 0.0,
            cy: 0.0,
            cz: 0.0,
        }
    }

    pub fn sin(mut x: f64) -> f64 {
        return f64::sin(x);
    }

    pub fn cos(mut x: f64) -> f64 {
        return f64::cos(x);
    }

    pub fn sqrt(mut x: f64) -> f64 {
        return f64::sqrt(x);
    }

    pub fn floor(mut x: f64) -> f64 {
        return f64::floor(x);
    }

    pub fn abs(mut x: f64) -> f64 {
        return f64::abs(x);
    }

    pub fn pow(mut x: f64, mut y: f64) -> f64 {
        return f64::powf(x, y);
    }

    pub fn min(mut a: f64, mut b: f64) -> f64 {
        return f64::min(a, b);
    }

    pub fn max(mut a: f64, mut b: f64) -> f64 {
        return f64::max(a, b);
    }

    pub fn frac(mut x: f64) -> f64 {
        return (x - f64::floor(x));
    }

    pub fn smooth(mut x: f64) -> f64 {
        let mut c: f64 = Self::max(0.0, Self::min(1.0, x));
        return ((c * c) * (3.0 - (2.0 * c)));
    }

    pub fn rnd(&mut self) -> f64 {
        self.seed = (((self.seed).wrapping_mul(1103515245)).wrapping_add(12345) & 0x7fffffff);
        return (f64::from((self.seed >> 8)) / 8388608.0);
    }

    pub fn spawn(
        &mut self,
        mut x: f64,
        mut y: f64,
        mut z: f64,
        mut ux: f64,
        mut uy: f64,
        mut uz: f64,
        mut life: f64,
        mut size: f64,
    ) {
        let mut o: i32 = (self.next * ST);
        self.next = ((self.next + 1) % MAX);
        let mut c: f64 = Self::cos(self.yaw);
        let mut s: f64 = Self::sin(self.yaw);
        self.p[(o) as usize] = ((self.px + (c * x)) + (s * z));
        self.p[(o + 1) as usize] = (self.py + y);
        self.p[(o + 2) as usize] = ((self.pz - (s * x)) + (c * z));
        self.p[(o + 3) as usize] = ((c * ux) + (s * uz));
        self.p[(o + 4) as usize] = uy;
        self.p[(o + 5) as usize] = (((-s) * ux) + (c * uz));
        self.p[(o + 6) as usize] = 0.0;
        self.p[(o + 7) as usize] = life;
        self.p[(o + 8) as usize] = (self.rnd() * 6.283);
        self.p[(o + 9) as usize] = ((self.rnd() * 2.0) - 1.0);
        self.p[(o + 10) as usize] = size;
    }

    pub fn step(
        &mut self,
        mut time: f64,
        mut x: f64,
        mut y: f64,
        mut z: f64,
        mut turn: f64,
        mut ground: bool,
        mut on: bool,
    ) {
        let mut dt: f64 = Self::max(0.0, Self::min(0.1, time));
        let mut mx: f64 = (x - self.px);
        let mut my: f64 = (y - self.py);
        let mut mz: f64 = (z - self.pz);
        if ((self.born < 0.5) || ((((mx * mx) + (my * my)) + (mz * mz)) > 9000.0)) {
            self.born = 1.0;
            mx = 0.0;
            my = 0.0;
            mz = 0.0;
            for i in (0..MAX) {
                self.p[((i * ST) + 7) as usize] = 0.0;
            }
            for i in (0..TRAIL) {
                self.trail[(i * 4) as usize] = x;
                self.trail[((i * 4) + 1) as usize] = y;
                self.trail[((i * 4) + 2) as usize] = z;
                self.trail[((i * 4) + 3) as usize] = 0.0;
            }
        }
        self.px = x;
        self.py = y;
        self.pz = z;
        self.yaw = turn;
        self.t += dt;
        self.gust += dt;
        self.dead += dt;
        self.energy = Self::max(0.0, (self.energy - (dt * 0.3)));
        self.whirl += (dt * self.energy);
        self.beat_at += (dt * ((1.05 + (self.energy * 0.75)) + (self.speed * 0.25)));
        self.show += (((if on { 1.0 } else { 0.0 }) - self.show) * Self::min(1.0, (dt * 5.0)));
        self.floor_on +=
            (((if ground { 1.0 } else { 0.0 }) - self.floor_on) * Self::min(1.0, (dt * 9.0)));
        if (dt > 0.0001) {
            self.vx += (((mx / dt) - self.vx) * Self::min(1.0, (dt * 8.0)));
            self.vz += (((mz / dt) - self.vz) * Self::min(1.0, (dt * 8.0)));
        }
        let mut flat: f64 = Self::sqrt(((self.vx * self.vx) + (self.vz * self.vz)));
        self.speed = Self::min(1.0, (flat / 75.0));
        let mut c: f64 = Self::cos(turn);
        let mut s: f64 = Self::sin(turn);
        self.lx = ((-((c * self.vx) - (s * self.vz))) * 0.06);
        self.lz = ((-((s * self.vx) + (c * self.vz))) * 0.06);
        self.trail_at += dt;
        if (self.trail_at >= 0.035) {
            self.trail_at = 0.0;
            for i in (0 + 1..=(TRAIL - 1)).rev() {
                for j in (0..4) {
                    self.trail[((i * 4) + j) as usize] = self.trail[(((i * 4) - 4) + j) as usize];
                }
            }
            self.trail[0] = x;
            self.trail[1] = y;
            self.trail[2] = z;
            self.trail[3] = self.speed;
        }
        for i in (0..MAX) {
            let mut o: i32 = (i * ST);
            if (self.p[(o + 6) as usize] >= self.p[(o + 7) as usize]) {
                continue;
            }
            self.p[(o + 6) as usize] += dt;
            let mut drag: f64 = Self::max(0.0, (1.0 - (dt * 2.2)));
            self.p[(o + 3) as usize] *= drag;
            self.p[(o + 5) as usize] *= drag;
            self.p[(o + 4) as usize] *= drag;
            let mut f: f64 = (self.p[(o + 8) as usize] + (self.p[(o + 6) as usize] * 4.5));
            self.p[(o + 4) as usize] += (dt
                * (if (self.kind == HEART) {
                    -8.0
                } else {
                    (if (self.kind == SHADOW) {
                        -14.0
                    } else {
                        (if (self.kind == FEATHER) {
                            13.0
                        } else {
                            (if (self.kind == SAKURA) { 11.0 } else { 16.0 })
                        })
                    })
                }));
            if ((self.kind != SAKURA) || (self.p[(o + 1) as usize] < (self.py + 23.0))) {
                self.p[(o) as usize] += ((Self::cos(f) * dt) * 7.0);
                self.p[(o + 2) as usize] += ((Self::sin((f * 0.8)) * dt) * 7.0);
            }
            self.p[(o) as usize] += (self.p[(o + 3) as usize] * dt);
            self.p[(o + 1) as usize] += (self.p[(o + 4) as usize] * dt);
            self.p[(o + 2) as usize] += (self.p[(o + 5) as usize] * dt);
            if ((self.p[(o + 1) as usize] > (self.py + 23.1)) && (self.p[(o + 4) as usize] > 0.0)) {
                self.p[(o + 1) as usize] = (self.py + 23.1);
                self.p[(o + 4) as usize] = 0.0;
            }
        }
        if (self.show < 0.3) {
            return;
        }
        let mut run: f64 = self.speed;
        self.emit += (dt
            * (if (self.kind == SAKURA) {
                (7.0 + (run * 9.0))
            } else {
                (if (self.kind == SHADOW) {
                    (5.0 + (run * 9.0))
                } else {
                    (run * (if (self.kind == WIND) { 13.0 } else { 9.0 }))
                })
            }));
        {
            let mut n: i32 = 0;
            'l0: while ((n < 4) && (self.emit >= 1.0)) {
                'l0_body: {
                    self.emit -= 1.0;
                    let mut a: f64 = (self.rnd() * 6.283);
                    let mut d: f64 = (3.0 + (self.rnd() * 6.0));
                    if (self.kind == HEART) {
                        {
                            let a1_1 = (22.0 - (self.rnd() * 4.0));
                            let a1_4 = (-3.0 - (self.rnd() * 5.0));
                            let a1_6 = (1.0 + (self.rnd() * 0.7));
                            let a1_7 = (0.9 + (self.rnd() * 0.7));
                            self.spawn(
                                (Self::cos(a) * d),
                                a1_1,
                                (Self::sin(a) * d),
                                ((Self::cos(a) * 7.0) - (self.lx * 3.0)),
                                a1_4,
                                ((Self::sin(a) * 7.0) - (self.lz * 3.0)),
                                a1_6,
                                a1_7,
                            )
                        };
                    } else if (self.kind == SAKURA) {
                        {
                            let a2_1 = (11.0 + (self.rnd() * 5.0));
                            let a2_4 = (-2.0 - (self.rnd() * 4.0));
                            let a2_6 = (2.7 + (self.rnd() * 1.2));
                            let a2_7 = (1.25 + (self.rnd() * 0.65));
                            self.spawn(
                                (Self::cos(a) * (d + 2.0)),
                                a2_1,
                                (Self::sin(a) * (d + 2.0)),
                                ((Self::cos(a) * 5.0) - (self.lx * 3.0)),
                                a2_4,
                                ((Self::sin(a) * 5.0) - (self.lz * 3.0)),
                                a2_6,
                                a2_7,
                            )
                        };
                    } else if (self.kind == SHADOW) {
                        {
                            let a3_1 = (22.0 - (self.rnd() * 5.0));
                            let a3_4 = (-3.0 - (self.rnd() * 5.0));
                            let a3_6 = (0.7 + (self.rnd() * 0.6));
                            let a3_7 = (0.45 + (self.rnd() * 0.6));
                            self.spawn(
                                (Self::cos(a) * (d + 1.0)),
                                a3_1,
                                (Self::sin(a) * (d + 1.0)),
                                ((Self::cos(a) * 3.0) - (self.lx * 3.0)),
                                a3_4,
                                ((Self::sin(a) * 3.0) - (self.lz * 3.0)),
                                a3_6,
                                a3_7,
                            )
                        };
                    } else {
                        {
                            let a4_1 = (21.0 - (self.rnd() * 9.0));
                            let a4_4 = (-10.0 - (self.rnd() * 12.0));
                            let a4_6 = (1.1 + (self.rnd() * 0.8));
                            let a4_7 = (if (self.kind == WIND) {
                                (1.3 + (self.rnd() * 0.6))
                            } else {
                                (2.4 + self.rnd())
                            });
                            self.spawn(
                                (Self::cos(a) * d),
                                a4_1,
                                (Self::sin(a) * d),
                                ((Self::cos(a) * 9.0) - (self.lx * 3.0)),
                                a4_4,
                                ((Self::sin(a) * 9.0) - (self.lz * 3.0)),
                                a4_6,
                                a4_7,
                            )
                        };
                    }
                }
                n += 1;
            }
        }
    }

    pub fn hit(&mut self) {
        self.energy = Self::min(1.0, (self.energy + 0.34));
        if (self.gust > 0.3) {
            self.gust = 0.0;
        }
        self.burst(5, 1.0);
    }

    pub fn kill(&mut self) {
        if (self.dead < 1.0) {
            return;
        }
        self.energy = 1.0;
        self.gust = 0.0;
        self.dead = 0.0;
        self.burst(16, 1.7);
    }

    pub fn burst(&mut self, mut n: i32, mut force: f64) {
        for i in (0..n) {
            let mut a: f64 = (((f64::from(i) * 6.283) / f64::from(n)) + self.rnd());
            let mut v: f64 = ((22.0 + (self.rnd() * 14.0)) * force);
            if (self.kind == HEART) {
                {
                    let a0_4 = ((-(5.0 + (self.rnd() * 6.0))) * force);
                    let a0_6 = (0.9 + (self.rnd() * 0.6));
                    let a0_7 = (1.1 + (self.rnd() * 0.7));
                    self.spawn(
                        (Self::cos(a) * 5.0),
                        21.0,
                        (Self::sin(a) * 5.0),
                        (Self::cos(a) * v),
                        a0_4,
                        (Self::sin(a) * v),
                        a0_6,
                        a0_7,
                    )
                };
            } else {
                {
                    let a1_4 = ((-(16.0 + (self.rnd() * 14.0))) * force);
                    let a1_6 = (1.0 + (self.rnd() * 0.7));
                    self.spawn(
                        (Self::cos(a) * 5.0),
                        21.0,
                        (Self::sin(a) * 5.0),
                        (Self::cos(a) * v),
                        a1_4,
                        (Self::sin(a) * v),
                        a1_6,
                        (if (self.kind == WIND) {
                            1.7
                        } else {
                            (if (self.kind == SAKURA) {
                                1.8
                            } else {
                                (if (self.kind == SHADOW) { 1.1 } else { 3.0 })
                            })
                        }),
                    )
                };
            }
        }
    }

    pub fn color(&mut self, mut r: f64, mut g: f64, mut b: f64) {
        self.r = r;
        self.g = g;
        self.b = b;
    }

    pub fn vert(&mut self, mut x: f64, mut y: f64, mut z: f64, mut a: f64) {
        let shade = f64::max(0.0, f64::min(1.0, a * self.show));
        let corner = [x, f64::min(24.05, y), z, self.r, self.g, self.b, shade];
        self.mesh[self.pass as usize].extend(corner);
    }

    pub fn band(
        &mut self,
        mut ax: f64,
        mut ay: f64,
        mut az: f64,
        mut au: f64,
        mut av: f64,
        mut aw: f64,
        mut aa: f64,
        mut bx: f64,
        mut by: f64,
        mut bz: f64,
        mut bu: f64,
        mut bv: f64,
        mut bw: f64,
        mut ba: f64,
    ) {
        for k in ((-1)..=1).step_by(2) {
            self.vert(ax, ay, az, aa);
            self.vert(
                (ax + (au * f64::from(k))),
                (ay + (av * f64::from(k))),
                (az + (aw * f64::from(k))),
                0.0,
            );
            self.vert(
                (bx + (bu * f64::from(k))),
                (by + (bv * f64::from(k))),
                (bz + (bw * f64::from(k))),
                0.0,
            );
            self.vert(bx, by, bz, ba);
        }
    }

    pub fn slab(
        &mut self,
        mut ax: f64,
        mut ay: f64,
        mut az: f64,
        mut au: f64,
        mut av: f64,
        mut aw: f64,
        mut aa: f64,
        mut bx: f64,
        mut by: f64,
        mut bz: f64,
        mut bu: f64,
        mut bv: f64,
        mut bw: f64,
        mut ba: f64,
    ) {
        self.vert((ax - au), (ay - av), (az - aw), aa);
        self.vert((ax + au), (ay + av), (az + aw), aa);
        self.vert((bx + bu), (by + bv), (bz + bw), ba);
        self.vert((bx - bu), (by - bv), (bz - bw), ba);
    }

    pub fn aim(&mut self, mut a: f64, mut up: f64, mut roll: f64) {
        let mut ca: f64 = Self::cos(a);
        let mut sa: f64 = Self::sin(a);
        let mut cu: f64 = Self::cos(up);
        let mut su: f64 = Self::sin(up);
        let mut cr: f64 = Self::cos(roll);
        let mut sr: f64 = Self::sin(roll);
        self.dx = (cu * ca);
        self.dy = (-su);
        self.dz = (cu * sa);
        let mut ex: f64 = (-sa);
        let mut ez: f64 = ca;
        let mut fx: f64 = (self.dy * ez);
        let mut fy: f64 = ((self.dz * ex) - (self.dx * ez));
        let mut fz: f64 = ((-self.dy) * ex);
        self.sx = ((ex * cr) + (fx * sr));
        self.sy = (fy * sr);
        self.sz = ((ez * cr) + (fz * sr));
        self.nx = ((fx * cr) - (ex * sr));
        self.ny = (fy * cr);
        self.nz = ((fz * cr) - (ez * sr));
    }

    pub fn leaf(&mut self, mut x: f64, mut y: f64, mut z: f64, mut size: f64, mut a: f64) {
        for k in ((-1)..=1).step_by(2) {
            if (k < 0) {
                self.color(0.62, 1.0, 0.55);
            } else {
                self.color(0.25, 0.86, 0.42);
            }
            let mut w: f64 = ((size * 0.42) * f64::from(k));
            let mut f: f64 = (size * 0.16);
            self.vert(
                (x - (self.dx * size)),
                (y - (self.dy * size)),
                (z - (self.dz * size)),
                a,
            );
            self.vert(
                (((x - ((self.dx * size) * 0.15)) + (self.sx * w)) + (self.nx * f)),
                (((y - ((self.dy * size) * 0.15)) + (self.sy * w)) + (self.ny * f)),
                (((z - ((self.dz * size) * 0.15)) + (self.sz * w)) + (self.nz * f)),
                a,
            );
            self.vert(
                (x + (self.dx * size)),
                (y + (self.dy * size)),
                (z + (self.dz * size)),
                a,
            );
            self.vert(
                (x + ((self.dx * size) * 0.2)),
                (y + ((self.dy * size) * 0.2)),
                (z + ((self.dz * size) * 0.2)),
                a,
            );
        }
    }

    pub fn feather(&mut self, mut x: f64, mut y: f64, mut z: f64, mut len: f64, mut a: f64) {
        for k in ((-1)..=1).step_by(2) {
            for i in (0..7) {
                let mut u: f64 = (0.2 + ((f64::from(i) * 0.8) / 7.0));
                let mut v: f64 = (0.2 + ((f64::from((i + 1)) * 0.8) / 7.0));
                let mut side: f64 = ((len * f64::from(k)) * (if (k < 0) { 0.7 } else { 1.0 }));
                let mut cut: f64 = (if (k > 0) {
                    (if ((i == 2) || (i == 5)) { 0.45 } else { 1.0 })
                } else {
                    (if (i == 4) { 0.4 } else { 1.0 })
                });
                let mut wu: f64 = ((self.vane(u) * side) * cut);
                let mut wv: f64 = (self.vane(v) * side);
                let mut cu: f64 = (((len * 0.3) * u) * u);
                let mut cv: f64 = (((len * 0.3) * v) * v);
                let mut eu: f64 = (len * (u + 0.06));
                let mut ev: f64 = (len * Self::min(1.0, (v + 0.07)));
                let mut fu: f64 = (Self::abs(wu) * 0.35);
                let mut fv: f64 = (Self::abs(wv) * 0.35);
                let mut l: f64 = (if (k < 0) { 0.86 } else { 1.0 });
                self.color((l * 0.86), (l * 0.88), (l * 0.94));
                self.vert(
                    ((x + ((self.dx * len) * u)) + (self.nx * cu)),
                    ((y + ((self.dy * len) * u)) + (self.ny * cu)),
                    ((z + ((self.dz * len) * u)) + (self.nz * cu)),
                    a,
                );
                self.color(l, l, l);
                self.vert(
                    (((x + (self.dx * eu)) + (self.sx * wu)) + (self.nx * (cu + fu))),
                    (((y + (self.dy * eu)) + (self.sy * wu)) + (self.ny * (cu + fu))),
                    (((z + (self.dz * eu)) + (self.sz * wu)) + (self.nz * (cu + fu))),
                    a,
                );
                self.vert(
                    (((x + (self.dx * ev)) + (self.sx * wv)) + (self.nx * (cv + fv))),
                    (((y + (self.dy * ev)) + (self.sy * wv)) + (self.ny * (cv + fv))),
                    (((z + (self.dz * ev)) + (self.sz * wv)) + (self.nz * (cv + fv))),
                    a,
                );
                self.color((l * 0.86), (l * 0.88), (l * 0.94));
                self.vert(
                    ((x + ((self.dx * len) * v)) + (self.nx * cv)),
                    ((y + ((self.dy * len) * v)) + (self.ny * cv)),
                    ((z + ((self.dz * len) * v)) + (self.nz * cv)),
                    a,
                );
            }
        }
        self.color(0.62, 0.66, 0.76);
        for i in (0..4) {
            let mut u: f64 = (f64::from(i) * 0.23);
            let mut v: f64 = (u + 0.23);
            let mut wu: f64 = ((len * 0.028) * (1.0 - u));
            let mut wv: f64 = ((len * 0.028) * (1.0 - v));
            let mut cu: f64 = (len * (((0.3 * u) * u) + 0.012));
            let mut cv: f64 = (len * (((0.3 * v) * v) + 0.012));
            self.slab(
                ((x + ((self.dx * len) * u)) + (self.nx * cu)),
                ((y + ((self.dy * len) * u)) + (self.ny * cu)),
                ((z + ((self.dz * len) * u)) + (self.nz * cu)),
                (self.sx * wu),
                (self.sy * wu),
                (self.sz * wu),
                a,
                ((x + ((self.dx * len) * v)) + (self.nx * cv)),
                ((y + ((self.dy * len) * v)) + (self.ny * cv)),
                ((z + ((self.dz * len) * v)) + (self.nz * cv)),
                (self.sx * wv),
                (self.sy * wv),
                (self.sz * wv),
                a,
            );
        }
    }

    pub fn vane(&mut self, mut u: f64) -> f64 {
        return (0.21
            * Self::pow(
                Self::max(
                    0.0,
                    Self::sin((PI * Self::pow(Self::min(1.0, ((u - 0.14) / 0.86)), 0.62))),
                ),
                0.7,
            ));
    }

    pub fn face(&mut self, mut h: f64, mut roll: f64) {
        let mut ch: f64 = Self::cos(h);
        let mut sh: f64 = Self::sin(h);
        let mut cr: f64 = Self::cos(roll);
        let mut sr: f64 = Self::sin(roll);
        self.nx = ch;
        self.ny = 0.0;
        self.nz = sh;
        self.sx = ((-sh) * cr);
        self.sy = (-sr);
        self.sz = (ch * cr);
        self.dx = (sh * sr);
        self.dy = (-cr);
        self.dz = ((-ch) * sr);
    }

    pub fn at(&mut self, mut u: f64, mut v: f64, mut w: f64, mut a: f64) {
        self.vert(
            (((self.cx + (self.sx * u)) + (self.dx * v)) + (self.nx * w)),
            (((self.cy + (self.sy * u)) + (self.dy * v)) + (self.ny * w)),
            (((self.cz + (self.sz * u)) + (self.dz * v)) + (self.nz * w)),
            a,
        );
    }

    pub fn gloss(&mut self, mut edge: f64, mut high: f64, mut tone: f64) {
        let mut l: f64 = (0.9 + (0.1 * high));
        let mut m: f64 = (1.0 - edge);
        self.color(
            (l * ((0.7 + (0.18 * tone)) + (m * (0.3 - (0.18 * tone))))),
            (l * ((0.02 + (0.2 * tone)) + (m * (0.3 + (0.3 * tone))))),
            (l * ((0.12 + (0.3 * tone)) + (m * (0.28 + (0.2 * tone))))),
        );
    }

    pub fn heart(
        &mut self,
        mut x: f64,
        mut y: f64,
        mut z: f64,
        mut size: f64,
        mut a: f64,
        mut tone: f64,
        mut gap: f64,
        mut far: bool,
    ) {
        self.cx = x;
        self.cy = y;
        self.cz = z;
        for k in ((-1)..=1).step_by(2) {
            let mut deep: f64 = ((size * 0.46) * f64::from(k));
            let mut ring: f64 = (if far { 1.0 } else { 0.6 });
            let mut w: f64 = (if far { 0.0 } else { (deep * 0.76) });
            let mut e: f64 = (if far { 1.0 } else { 0.42 });
            let mut crack: f64 = (if (gap > 0.0) { (size * 0.2) } else { 0.0 });
            for i in (0..16).step_by(2) {
                let mut u: f64 = (if (i < 8) { gap } else { (-gap) });
                let mut v: f64 = ((-gap) * 0.35);
                self.gloss(0.0, 0.6, tone);
                self.at((u + crack), v, deep, a);
                for j in (0..3) {
                    self.gloss(e, HY[(i + j) as usize], tone);
                    self.at(
                        (u + ((HX[(i + j) as usize] * size) * ring)),
                        (v + ((HY[(i + j) as usize] * size) * ring)),
                        w,
                        a,
                    );
                }
                if far {
                    continue;
                }
                for j in (0..2) {
                    let mut n: i32 = (i + j);
                    self.gloss(e, HY[(n) as usize], tone);
                    self.at(
                        (u + ((HX[(n) as usize] * size) * ring)),
                        (v + ((HY[(n) as usize] * size) * ring)),
                        w,
                        a,
                    );
                    self.gloss(e, HY[(n + 1) as usize], tone);
                    self.at(
                        (u + ((HX[(n + 1) as usize] * size) * ring)),
                        (v + ((HY[(n + 1) as usize] * size) * ring)),
                        w,
                        a,
                    );
                    self.gloss(1.0, HY[(n + 1) as usize], tone);
                    self.at(
                        (u + (HX[(n + 1) as usize] * size)),
                        (v + (HY[(n + 1) as usize] * size)),
                        0.0,
                        a,
                    );
                    self.gloss(1.0, HY[(n) as usize], tone);
                    self.at(
                        (u + (HX[(n) as usize] * size)),
                        (v + (HY[(n) as usize] * size)),
                        0.0,
                        a,
                    );
                }
            }
            if (far || (gap > 0.0)) {
                continue;
            }
            let mut c: f64 = ((-size) * f64::from(k));
            self.color(1.0, 0.93, 0.95);
            self.at((c * 0.46), (size * 0.16), (deep * 0.86), a);
            self.at((c * 0.42), (size * 0.32), (deep * 0.85), a);
            self.at((c * 0.24), (size * 0.4), (deep * 0.87), a);
            self.at((c * 0.3), (size * 0.25), (deep * 0.94), a);
        }
    }

    pub fn petal(&mut self, mut h: f64, mut size: f64, mut cup: f64, mut tone: f64, mut a: f64) {
        for k in ((-1)..=1).step_by(2) {
            let mut w: f64 = ((size * 0.4) * f64::from(k));
            let mut l: f64 = (if (k < 0) { 1.0 } else { 0.95 });
            for i in (0..4) {
                self.rib(h, i, w, size, cup, a, tone, l, 0.0);
                self.rib(h, i, w, size, cup, a, tone, l, 1.0);
                self.rib(h, (i + 1), w, size, cup, a, tone, l, 1.0);
                self.rib(h, (i + 1), w, size, cup, a, tone, l, 0.0);
            }
        }
    }

    pub fn rib(
        &mut self,
        mut h: f64,
        mut i: i32,
        mut w: f64,
        mut size: f64,
        mut cup: f64,
        mut a: f64,
        mut tone: f64,
        mut l: f64,
        mut side: f64,
    ) {
        let mut f: f64 = (f64::from(i) * 0.25);
        let mut mid: f64 = (f * 0.86);
        let mut out: f64 = (if (i == 4) { 1.0 } else { (f * 0.98) });
        let mut fat: f64 = (if (i == 0) {
            0.12
        } else {
            (if (i == 1) {
                0.66
            } else {
                (if (i == 2) {
                    1.0
                } else {
                    (if (i == 3) { 0.94 } else { 0.36 })
                })
            })
        });
        if (side > 0.5) {
            self.fold(
                h,
                (size * out),
                (w * fat),
                ((size * cup) * (((f * f) * 0.6) + (fat * 0.3))),
                a,
                Self::max(0.0, (0.75 - (f * 1.1))),
                tone,
                l,
            );
        } else {
            self.fold(
                h,
                (size * mid),
                0.0,
                ((((size * cup) * f) * f) * 0.5),
                a,
                (1.0 - (f * 0.75)),
                tone,
                l,
            );
        }
    }

    pub fn fold(
        &mut self,
        mut h: f64,
        mut f: f64,
        mut g: f64,
        mut w: f64,
        mut a: f64,
        mut deep: f64,
        mut tone: f64,
        mut l: f64,
    ) {
        self.color(
            l,
            (l * ((0.86 - (0.5 * deep)) - (0.13 * tone))),
            (l * ((0.92 - (0.3 * deep)) - (0.07 * tone))),
        );
        self.at(
            ((Self::sin(h) * f) + (Self::cos(h) * g)),
            ((Self::cos(h) * f) - (Self::sin(h) * g)),
            w,
            a,
        );
    }

    pub fn blossom(
        &mut self,
        mut x: f64,
        mut y: f64,
        mut z: f64,
        mut size: f64,
        mut turn: f64,
        mut open: f64,
        mut tone: f64,
        mut a: f64,
    ) {
        self.cx = x;
        self.cy = y;
        self.cz = z;
        for i in (0..5) {
            self.petal((turn + ((f64::from(i) * PI) * 0.4)), size, open, tone, a);
        }
        self.color(1.0, 0.86, 0.42);
        for i in (0..4).step_by(2) {
            let mut e: f64 = ((f64::from(i) * PI) * 0.5);
            let mut r: f64 = (size * 0.13);
            let mut w: f64 = (size * 0.1);
            self.at(0.0, 0.0, w, a);
            self.at((Self::cos(e) * r), (Self::sin(e) * r), (w * 0.7), a);
            self.at(((-Self::sin(e)) * r), (Self::cos(e) * r), (w * 0.7), a);
            self.at(((-Self::cos(e)) * r), ((-Self::sin(e)) * r), (w * 0.7), a);
        }
    }

    pub fn flame(
        &mut self,
        mut h: f64,
        mut r: f64,
        mut low: f64,
        mut tall: f64,
        mut wide: f64,
        mut sway: f64,
        mut a: f64,
    ) {
        let mut ca: f64 = Self::cos(h);
        let mut sa: f64 = Self::sin(h);
        let mut t: f64 = self.t;
        for k in (0..2) {
            let mut big: f64 = (if (k == 0) { 1.7 } else { 1.0 });
            let mut l: f64 = (if (k == 0) { 0.13 } else { 0.008 });
            self.pass = (if (k == 0) { SOFT } else { SOLID });
            self.color(l, l, (l * 1.15));
            let mut ox: f64 = 0.0;
            let mut oy: f64 = 0.0;
            let mut oz: f64 = 0.0;
            let mut ow: f64 = 0.0;
            let mut oa: f64 = 0.0;
            for i in (0..=8) {
                let mut u: f64 = (f64::from(i) / 8.0);
                let mut side: f64 = ((((Self::sin((((t * 6.0) + sway) - (u * 3.4))) * 1.3)
                    + (Self::sin((((t * 10.0) + (sway * 2.0)) - (u * 6.0))) * 0.45))
                    * u)
                    * u);
                let mut d: f64 = ((r + (0.5 * Self::sin((PI * u)))) - ((u * u) * 1.6));
                let mut w: f64 = ((((wide
                    * (0.62
                        + ((0.5 * Self::sin((PI * Self::min(1.0, ((u * 1.5) + 0.12)))))
                            * (1.0 + (0.16 * Self::sin((((t * 8.0) + sway) - (u * 8.0))))))))
                    * Self::pow((1.0 - u), 0.8))
                    * Self::min(1.0, (0.72 + (u * 2.4))))
                    * big);
                let mut b: f64 = (if (k == 0) {
                    ((a * 0.5) * (1.0 - (u * 0.5)))
                } else {
                    1.0
                });
                let mut x: f64 = (((ca * d) - (sa * side)) + (((self.lx * u) * u) * 1.5));
                let mut y: f64 = (low - ((tall * u) * (if (k == 0) { 1.08 } else { 1.0 })));
                let mut z: f64 = (((sa * d) + (ca * side)) + (((self.lz * u) * u) * 1.5));
                if (i > 0) {
                    if (k == 0) {
                        self.band(
                            ox,
                            oy,
                            oz,
                            ((-sa) * ow),
                            0.0,
                            (ca * ow),
                            oa,
                            x,
                            y,
                            z,
                            ((-sa) * w),
                            0.0,
                            (ca * w),
                            b,
                        );
                    } else {
                        self.slab(
                            ox,
                            oy,
                            oz,
                            ((-sa) * ow),
                            0.0,
                            (ca * ow),
                            1.0,
                            x,
                            y,
                            z,
                            ((-sa) * w),
                            0.0,
                            (ca * w),
                            1.0,
                        );
                        self.slab(
                            ox,
                            oy,
                            oz,
                            ((ca * ow) * 0.6),
                            0.0,
                            ((sa * ow) * 0.6),
                            1.0,
                            x,
                            y,
                            z,
                            ((ca * w) * 0.6),
                            0.0,
                            ((sa * w) * 0.6),
                            1.0,
                        );
                    }
                }
                ox = x;
                oy = y;
                oz = z;
                ow = w;
                oa = b;
            }
        }
    }

    pub fn bump(&mut self, mut u: f64, mut c: f64, mut w: f64) -> f64 {
        return Self::max(0.0, (1.0 - ((Self::abs((u - c)) * 24.0) / w)));
    }

    pub fn ecg(&mut self, mut u: f64) -> f64 {
        let mut v: f64 = (u * 24.0);
        return (((((0.16 * self.bump(u, (4.0 / 24.0), 2.0))
            - (0.14 * self.bump(u, (9.0 / 24.0), 1.0)))
            + self.bump(u, (10.0 / 24.0), 1.0))
            - (0.3 * self.bump(u, (11.0 / 24.0), 1.0)))
            + (if (v > 13.0) {
                (0.26 * self.bump(u, (16.0 / 24.0), 3.0))
            } else {
                0.0
            }));
    }

    pub fn beat(&mut self) -> f64 {
        let mut u: f64 = Self::frac(self.beat_at);
        return (Self::sin((PI * Self::max(0.0, Self::min(1.0, ((u - 0.38) / 0.17)))))
            + (0.55 * Self::sin((PI * Self::max(0.0, Self::min(1.0, ((u - 0.58) / 0.18)))))));
    }

    pub fn local(&mut self, mut x: f64, mut y: f64, mut z: f64) {
        let mut c: f64 = Self::cos(self.yaw);
        let mut s: f64 = Self::sin(self.yaw);
        let mut ex: f64 = (x - self.px);
        let mut ez: f64 = (z - self.pz);
        self.dx = ((c * ex) - (s * ez));
        self.dy = (y - self.py);
        self.dz = ((s * ex) + (c * ez));
    }

    pub fn wake(&mut self, mut side: f64, mut y: f64, mut w: f64, mut a: f64) {
        let mut ox: f64 = 0.0;
        let mut oy: f64 = 0.0;
        let mut oz: f64 = 0.0;
        let mut oa: f64 = 0.0;
        let mut ow: f64 = 0.0;
        for i in (0..TRAIL) {
            let mut o: i32 = (i * 4);
            let mut u: f64 = (f64::from(i) / (f64::from(TRAIL) - 1.0));
            self.local(
                self.trail[(o) as usize],
                self.trail[(o + 1) as usize],
                self.trail[(o + 2) as usize],
            );
            let mut wave: f64 =
                ((Self::sin((((self.t * 8.0) + (u * 9.0)) + (side * 1.7))) * 4.2) * u);
            let mut thin: f64 = (w * (1.0 - (u * 0.75)));
            let mut x: f64 = ((self.dx + (side * (1.0 - (u * 0.3)))) + wave);
            let mut yy: f64 = Self::min(
                23.4,
                (((self.dy + y) - (u * 3.0))
                    + ((Self::cos((((self.t * 6.0) + (u * 7.0)) + side)) * 2.6) * u)),
            );
            let mut z: f64 = self.dz;
            let mut b: f64 = (((a * self.trail[(o + 3) as usize]) * Self::smooth((u * 5.0)))
                * Self::pow((1.0 - u), 1.4));
            if (i > 0) {
                self.band(ox, oy, oz, 0.0, ow, 0.0, oa, x, yy, z, 0.0, thin, 0.0, b);
                self.band(
                    ox,
                    oy,
                    oz,
                    ow,
                    0.0,
                    0.0,
                    (oa * 0.7),
                    x,
                    yy,
                    z,
                    thin,
                    0.0,
                    0.0,
                    (b * 0.7),
                );
            }
            ox = x;
            oy = yy;
            oz = z;
            oa = b;
            ow = thin;
        }
    }

    pub fn build(&mut self, mut far: bool) {
        self.mesh[0].clear();
        self.mesh[1].clear();
        if (self.show < 0.02) {
            return;
        }
        if (self.kind == WIND) {
            self.wind(far);
        } else if (self.kind == FEATHER) {
            self.plumes(far);
        } else if (self.kind == HEART) {
            self.love(far);
        } else if (self.kind == SAKURA) {
            self.sakura(far);
        } else {
            self.shadow(far);
        }
        self.loose(far);
    }

    pub fn loose(&mut self, mut far: bool) {
        for i in (0..MAX) {
            let mut o: i32 = (i * ST);
            let mut age: f64 = self.p[(o + 6) as usize];
            let mut life: f64 = self.p[(o + 7) as usize];
            if ((age >= life) || (far && ((i % 2) == 0))) {
                continue;
            }
            self.local(
                self.p[(o) as usize],
                self.p[(o + 1) as usize],
                self.p[(o + 2) as usize],
            );
            let mut x: f64 = self.dx;
            let mut y: f64 = self.dy;
            let mut z: f64 = self.dz;
            let mut u: f64 = (age / life);
            let mut size: f64 = self.p[(o + 10) as usize];
            let mut spin: f64 = self.p[(o + 8) as usize];
            let mut turn: f64 = self.p[(o + 9) as usize];
            let mut a: f64 = (Self::min(1.0, (u * 8.0)) * Self::min(1.0, ((1.0 - u) * 3.0)));
            self.pass = SOLID;
            if (self.kind == HEART) {
                self.face(
                    (spin + ((age * turn) * 1.6)),
                    (Self::sin(((age * 3.0) + spin)) * 0.35),
                );
                {
                    let a0_3 = ((size * Self::smooth((u * 6.0))) * (1.0 + (0.18 * self.beat())));
                    self.heart(
                        x,
                        y,
                        z,
                        a0_3,
                        Self::min(1.0, ((1.0 - u) * 3.5)),
                        (if ((i % 3) == 0) { 0.1 } else { 0.85 }),
                        0.0,
                        far,
                    )
                };
                continue;
            }
            let mut rest: f64 = (if (y > 22.9) { 0.1 } else { 1.0 });
            self.aim(
                (spin + ((age * turn) * 4.0)),
                ((Self::sin(((age * 3.3) + spin)) * 0.7) * rest),
                (((PI * 0.5) * (1.0 - (rest * 0.4))) + (Self::cos(((age * 4.1) + spin)) * rest)),
            );
            if (self.kind == SAKURA) {
                self.cx = x;
                self.cy = y;
                self.cz = z;
                self.petal(
                    0.0,
                    (size * Self::smooth((u * 9.0))),
                    0.3,
                    (f64::from((i % 3)) * 0.5),
                    Self::min(1.0, ((1.0 - u) * 4.0)),
                );
                continue;
            }
            if (self.kind == SHADOW) {
                self.cinder(x, y, z, (size * (1.0 - (u * 0.6))), a);
                continue;
            }
            if (self.kind == WIND) {
                self.leaf(x, y, z, size, a);
            } else {
                self.feather(x, y, z, (size * 1.3), a);
            }
        }
    }

    pub fn wind(&mut self, mut far: bool) {
        let mut t: f64 = self.t;
        let mut e: f64 = self.energy;
        self.pass = SOFT;
        if (self.floor_on > 0.05) {
            for j in (0..3) {
                let mut ox: f64 = 0.0;
                let mut oz: f64 = 0.0;
                let mut ou: f64 = 0.0;
                let mut ow: f64 = 0.0;
                let mut oa: f64 = 0.0;
                self.color(0.42, 1.0, 0.55);
                for i in (0..=12) {
                    let mut u: f64 = (f64::from(i) / 12.0);
                    let mut h: f64 = (((((-t) * 1.7) - self.whirl)
                        + (((f64::from(j) * PI) * 2.0) / 3.0))
                        + (u * 2.6));
                    let mut r: f64 = (3.5 + (u * (8.5 + (e * 3.0))));
                    let mut w: f64 = (0.85 * Self::sin((PI * u)));
                    let mut a: f64 = ((0.5 * Self::sin((PI * u))) * self.floor_on);
                    let mut x: f64 = (Self::cos(h) * r);
                    let mut z: f64 = (Self::sin(h) * r);
                    if (i > 0) {
                        self.band(
                            ox,
                            FLOOR,
                            oz,
                            ou,
                            0.0,
                            ow,
                            oa,
                            x,
                            FLOOR,
                            z,
                            (Self::cos(h) * w),
                            0.0,
                            (Self::sin(h) * w),
                            a,
                        );
                    }
                    ox = x;
                    oz = z;
                    ou = (Self::cos(h) * w);
                    ow = (Self::sin(h) * w);
                    oa = a;
                }
            }
        }
        for j in (0..4) {
            let mut live: f64 = (0.55 + (0.45 * Self::sin(((t * 0.9) + (f64::from(j) * 1.9)))));
            let mut head: f64 =
                (((t * (2.7 + (f64::from(j) * 0.45))) + self.whirl) + (f64::from(j) * 1.7));
            let mut high: f64 = ((22.4 - (f64::from(j) * 2.9))
                - (1.3 * Self::sin(((t * 1.3) + (f64::from(j) * 1.7)))));
            let mut ox: f64 = 0.0;
            let mut oy: f64 = 0.0;
            let mut oz: f64 = 0.0;
            let mut ow: f64 = 0.0;
            let mut oa: f64 = 0.0;
            for i in (0..=14) {
                let mut u: f64 = (f64::from(i) / 14.0);
                let mut h: f64 = (head - (u * 2.5));
                let mut r: f64 = (((7.6 + (1.5 * Self::sin(((t * 0.8) + (f64::from(j) * 2.1)))))
                    + (u * 1.6))
                    + (e * 2.0));
                let mut w: f64 =
                    ((1.35 - (f64::from(j) * 0.16)) * Self::sin((PI * Self::pow(u, 0.6))));
                let mut a: f64 = ((0.9 * live) * Self::sin((PI * Self::pow(u, 0.6))));
                let mut x: f64 = ((Self::cos(h) * r) + ((self.lx * u) * 1.4));
                let mut y: f64 = (high + (u * 1.7));
                let mut z: f64 = ((Self::sin(h) * r) + ((self.lz * u) * 1.4));
                if (i > 0) {
                    self.color(0.45, 1.0, 0.55);
                    self.band(
                        ox,
                        oy,
                        oz,
                        0.0,
                        (ow * 1.9),
                        0.0,
                        (oa * 0.6),
                        x,
                        y,
                        z,
                        0.0,
                        (w * 1.9),
                        0.0,
                        (a * 0.6),
                    );
                    self.color(0.86, 1.0, 0.84);
                    self.band(
                        ox,
                        oy,
                        oz,
                        0.0,
                        (ow * 0.8),
                        0.0,
                        oa,
                        x,
                        y,
                        z,
                        0.0,
                        (w * 0.8),
                        0.0,
                        a,
                    );
                }
                ox = x;
                oy = y;
                oz = z;
                ow = w;
                oa = a;
            }
        }
        if (self.speed > 0.15) {
            self.color(0.7, 1.0, 0.72);
            self.wake(4.0, 21.0, 1.0, 1.0);
            self.wake(-4.0, 17.5, 0.9, 0.95);
            self.wake(1.0, 14.0, 0.7, 0.75);
        }
        if (self.gust < 0.5) {
            let mut u: f64 = (self.gust / 0.5);
            let mut r: f64 = (6.0 + (17.0 * (1.0 - ((1.0 - u) * (1.0 - u)))));
            let mut a: f64 = ((1.0 - u) * 0.95);
            self.color(0.75, 1.0, 0.75);
            for j in (0..4) {
                let mut ox: f64 = 0.0;
                let mut oz: f64 = 0.0;
                let mut ow: f64 = 0.0;
                for i in (0..=8) {
                    let mut h: f64 =
                        ((((f64::from(j) * PI) / 2.0) + (self.gust * 5.0)) + (f64::from(i) * 0.14));
                    let mut w: f64 =
                        ((2.1 * Self::sin(((PI * f64::from(i)) / 8.0))) * (1.0 - (u * 0.5)));
                    let mut x: f64 = (Self::cos(h) * r);
                    let mut z: f64 = (Self::sin(h) * r);
                    if (i > 0) {
                        self.band(ox, 20.5, oz, 0.0, ow, 0.0, a, x, 20.5, z, 0.0, w, 0.0, a);
                        self.band(
                            ox,
                            20.5,
                            oz,
                            (Self::cos(h) * ow),
                            0.0,
                            (Self::sin(h) * ow),
                            a,
                            x,
                            20.5,
                            z,
                            (Self::cos(h) * w),
                            0.0,
                            (Self::sin(h) * w),
                            a,
                        );
                    }
                    ox = x;
                    oz = z;
                    ow = w;
                }
            }
        }
        self.pass = SOLID;
        for i in (0..9) {
            if (far && ((i % 2) == 1)) {
                continue;
            }
            let mut f: f64 = (f64::from(i) * 0.618);
            let mut v: f64 = (((t * (1.25 + (f64::from((i % 3)) * 0.28))) + (self.whirl * 0.5))
                + (f64::from(i) * 2.399));
            let mut r: f64 = ((6.3 + (Self::frac((f * 3.7)) * 5.0))
                + (Self::sin(((t * 1.1) + f64::from(i))) * 0.9));
            let mut y: f64 = ((21.4 - (Self::frac((f * 5.3)) * 9.0))
                - (Self::sin(((t * 1.7) + (f64::from(i) * 1.3))) * 1.4));
            self.aim(
                ((v + (PI * 0.5)) + (Self::sin(((t * 2.3) + f64::from(i))) * 0.6)),
                (Self::sin(((t * 2.9) + f64::from((i * 2)))) * 0.7),
                ((t * (1.6 + (f * 0.2))) + f64::from(i)),
            );
            self.leaf(
                ((Self::cos(v) * r) + (self.lx * 0.7)),
                y,
                ((Self::sin(v) * r) + (self.lz * 0.7)),
                (1.05 + (Self::frac((f * 7.0)) * 0.6)),
                1.0,
            );
        }
    }

    pub fn plumes(&mut self, mut far: bool) {
        let mut t: f64 = self.t;
        let mut e: f64 = self.energy;
        self.pass = SOFT;
        if (self.speed > 0.15) {
            self.color(0.92, 0.96, 1.0);
            self.wake(3.4, 20.5, 0.6, 0.6);
            self.wake(-3.4, 17.5, 0.55, 0.5);
        }
        self.pass = SOLID;
        for i in (0..9) {
            if (far && ((i % 2) == 1)) {
                continue;
            }
            let mut h: f64 =
                (((t * 0.55) + (self.whirl * 0.9)) + (((f64::from(i) * PI) * 2.0) / 9.0));
            let mut open: f64 = (((0.62 + (0.16 * Self::sin(((t * 1.7) + (f64::from(i) * 0.7)))))
                - (self.speed * 0.25))
                + (e * 0.2));
            let mut r: f64 = (7.4 + (e * 1.4));
            let mut y: f64 = (21.4 + (0.7 * Self::sin(((t * 1.9) + (f64::from(i) * 1.4)))));
            self.aim((h + 0.85), open, ((PI * 0.5) + 0.35));
            self.feather(
                ((Self::cos(h) * r) + (self.lx * 0.5)),
                y,
                ((Self::sin(h) * r) + (self.lz * 0.5)),
                (5.6 + (Self::frac((f64::from(i) * 0.618)) * 1.2)),
                1.0,
            );
        }
        for i in (0..7) {
            if (far && ((i % 2) == 0)) {
                continue;
            }
            let mut life: f64 = (3.0 + (f64::from((i % 3)) * 0.5));
            let mut c: f64 = ((t / life) + (f64::from(i) * 0.618));
            let mut u: f64 = Self::frac(c);
            let mut turn_of: f64 = Self::floor(c);
            let mut h: f64 = ((f64::from(i) * 2.399) + (turn_of * 1.7));
            let mut r: f64 = (6.5 + (Self::frac(((f64::from(i) * 0.37) + (turn_of * 0.29))) * 5.5));
            let mut w: f64 = (Self::sin(((u * 9.0) + f64::from(i))) * 2.4);
            self.aim(
                (h + (u * 2.5)),
                (Self::sin((((u * 9.0) + f64::from(i)) + 0.8)) * 0.45),
                ((PI * 0.5) + (Self::cos(((u * 9.0) + f64::from(i))) * 0.7)),
            );
            self.feather(
                ((Self::cos(h) * r) - (Self::sin(h) * w)),
                (11.0 + (10.8 * u)),
                ((Self::sin(h) * r) + (Self::cos(h) * w)),
                (3.0 + (Self::frac((f64::from(i) * 0.77)) * 1.2)),
                (Self::min(1.0, (u * 7.0)) * Self::min(1.0, ((1.0 - u) * 6.0))),
            );
        }
    }

    pub fn love(&mut self, mut far: bool) {
        let mut t: f64 = self.t;
        let mut e: f64 = self.energy;
        let mut b: f64 = self.beat();
        self.pass = SOFT;
        if (self.speed > 0.15) {
            self.color(1.0, 0.42, 0.62);
            self.wake(3.6, 20.5, 0.8, 0.8);
            self.wake(-3.6, 17.0, 0.7, 0.7);
        }
        let mut r: f64 = (9.4 + (e * 1.4));
        let mut tail: f64 = 40.0;
        for j in (0..2) {
            let mut ox: f64 = 0.0;
            let mut oy: f64 = 0.0;
            let mut oz: f64 = 0.0;
            let mut oa: f64 = 0.0;
            for i in ((-1)..40) {
                let mut f: f64 = (if (i < 0) {
                    self.beat_at
                } else {
                    ((Self::floor((self.beat_at * 24.0)) - f64::from(i)) / 24.0)
                });
                let mut u: f64 = (((self.beat_at - f) * 24.0) / tail);
                let mut h: f64 = ((f * 1.5) + (f64::from(j) * PI));
                let mut a: f64 = (Self::pow(Self::max(0.0, (1.0 - u)), 1.3) * 0.95);
                let mut x: f64 = ((Self::cos(h) * r) + ((self.lx * u) * 1.2));
                let mut y: f64 = (17.0 - (4.4 * self.ecg(Self::frac(f))));
                let mut z: f64 = ((Self::sin(h) * r) + ((self.lz * u) * 1.2));
                if (i >= 0) {
                    let mut ex: f64 = (x - ox);
                    let mut ey: f64 = (y - oy);
                    let mut ez: f64 = (z - oz);
                    let mut flat: f64 = (Self::sqrt(((ex * ex) + (ez * ez))) + 0.0001);
                    let mut len: f64 = Self::sqrt(((flat * flat) + (ey * ey)));
                    let mut su: f64 = (((((-ey) * ex) / flat) / len) * 0.3);
                    let mut sv: f64 = ((flat / len) * 0.3);
                    let mut sw: f64 = (((((-ey) * ez) / flat) / len) * 0.3);
                    if (!far) {
                        self.color(1.0, 0.16, 0.4);
                        self.band(
                            ox,
                            oy,
                            oz,
                            (su * 3.6),
                            (sv * 3.6),
                            (sw * 3.6),
                            (oa * 0.5),
                            x,
                            y,
                            z,
                            (su * 3.6),
                            (sv * 3.6),
                            (sw * 3.6),
                            (a * 0.5),
                        );
                    }
                    self.color(1.0, 0.74, 0.84);
                    self.band(ox, oy, oz, su, sv, sw, oa, x, y, z, su, sv, sw, a);
                }
                ox = x;
                oy = y;
                oz = z;
                oa = a;
            }
        }
        if (self.gust < 0.55) {
            let mut u: f64 = (self.gust / 0.55);
            let mut size: f64 = (6.0 + (15.0 * (1.0 - ((1.0 - u) * (1.0 - u)))));
            let mut a: f64 = ((1.0 - u) * 0.95);
            let mut w: f64 = (1.5 * (1.0 - (u * 0.5)));
            self.color(1.0, 0.36, 0.56);
            let mut ox: f64 = 0.0;
            let mut oz: f64 = 0.0;
            for i in (0..=36) {
                let mut h: f64 = ((f64::from(i) * PI) / 18.0);
                let mut x: f64 = (Self::pow(Self::sin(h), 3.0) * size);
                let mut z: f64 = (((-(((((13.0 * Self::cos(h))
                    - (5.0 * Self::cos((2.0 * h))))
                    - (2.0 * Self::cos((3.0 * h))))
                    - Self::cos((4.0 * h)))
                    + 2.5))
                    / 16.0)
                    * size);
                let mut ex: f64 = (x - ox);
                let mut ez: f64 = (z - oz);
                let mut len: f64 = (Self::sqrt(((ex * ex) + (ez * ez))) + 0.0001);
                if (i > 0) {
                    self.band(
                        ox,
                        21.6,
                        oz,
                        (((-ez) / len) * w),
                        0.0,
                        ((ex / len) * w),
                        a,
                        x,
                        21.6,
                        z,
                        (((-ez) / len) * w),
                        0.0,
                        ((ex / len) * w),
                        a,
                    );
                }
                ox = x;
                oz = z;
            }
        }
        self.pass = SOLID;
        for j in (0..2) {
            let mut h: f64 = ((self.beat_at * 1.5) + (f64::from(j) * PI));
            self.face(h, (Self::sin(((t * 2.2) + f64::from(j))) * 0.16));
            {
                let a0_1 = (17.0 - (4.4 * self.ecg(Self::frac(self.beat_at))));
                self.heart(
                    (Self::cos(h) * r),
                    a0_1,
                    (Self::sin(h) * r),
                    (2.5 * (1.0 + (0.24 * b))),
                    1.0,
                    (if (j == 0) { 0.0 } else { 0.9 }),
                    0.0,
                    far,
                )
            };
        }
        for i in (0..9) {
            if (far && ((i % 2) == 1)) {
                continue;
            }
            let mut life: f64 = (2.6 + (f64::from((i % 4)) * 0.45));
            let mut c: f64 = ((t / life) + (f64::from(i) * 0.618));
            let mut u: f64 = Self::frac(c);
            let mut turn_of: f64 = Self::floor(c);
            let mut h: f64 = (((f64::from(i) * 2.399) + (turn_of * 1.9)) + (u * 1.3));
            let mut out: f64 =
                (5.8 + (Self::frac(((f64::from(i) * 0.37) + (turn_of * 0.29))) * 5.4));
            let mut size: f64 = (((1.0
                + (Self::frac(((f64::from(i) * 0.77) + (turn_of * 0.41))) * 0.95))
                * Self::smooth((u * 5.0)))
                * (1.0 + (0.2 * b)));
            self.face(
                (h + (Self::sin(((t * 1.3) + f64::from(i))) * 0.55)),
                (Self::sin(((t * 2.1) + (f64::from(i) * 1.7))) * 0.3),
            );
            self.heart(
                ((Self::cos(h) * out) + (self.lx * 0.6)),
                (22.6 - (12.4 * u)),
                ((Self::sin(h) * out) + (self.lz * 0.6)),
                size,
                Self::min(1.0, ((1.0 - u) * 5.0)),
                (if ((i % 3) == 0) {
                    0.0
                } else {
                    (if ((i % 3) == 1) { 0.95 } else { 0.5 })
                }),
                0.0,
                far,
            );
        }
        if (self.dead < 1.25) {
            let mut u: f64 = (self.dead / 1.25);
            let mut open: f64 = (Self::max(0.0, (u - 0.28)) * 3.6);
            for i in (0..6) {
                let mut h: f64 = ((((f64::from(i) * PI) / 3.0) + 0.4) + (u * 0.5));
                let mut out: f64 = (6.0 + (8.0 * (1.0 - ((1.0 - u) * (1.0 - u)))));
                self.face(h, 0.0);
                self.heart(
                    (Self::cos(h) * out),
                    (19.0 - (5.0 * u)),
                    (Self::sin(h) * out),
                    (3.1 * Self::smooth((u * 7.0))),
                    Self::min(1.0, ((1.0 - u) * 3.0)),
                    0.0,
                    open,
                    far,
                );
            }
        }
    }

    pub fn sakura(&mut self, mut far: bool) {
        let mut t: f64 = self.t;
        let mut e: f64 = self.energy;
        self.pass = SOFT;
        for j in (0..2) {
            let mut head: f64 =
                (((t * (1.5 + (f64::from(j) * 0.35))) + self.whirl) + (f64::from(j) * 2.6));
            let mut high: f64 = ((20.5 - (f64::from(j) * 4.2))
                - (1.2 * Self::sin(((t * 0.9) + f64::from((j * 2))))));
            let mut ox: f64 = 0.0;
            let mut oy: f64 = 0.0;
            let mut oz: f64 = 0.0;
            let mut ow: f64 = 0.0;
            let mut oa: f64 = 0.0;
            for i in (0..=16) {
                let mut u: f64 = (f64::from(i) / 16.0);
                let mut h: f64 = (head - (u * 2.9));
                let mut r: f64 = (((8.2 + (f64::from(j) * 0.8))
                    + (1.2 * Self::sin(((t * 0.7) + (f64::from(j) * 2.1)))))
                    + (e * 2.0));
                let mut w: f64 = (0.95 * Self::sin((PI * Self::pow(u, 0.6))));
                let mut a: f64 = (0.5 * Self::sin((PI * Self::pow(u, 0.6))));
                let mut x: f64 = ((Self::cos(h) * r) + ((self.lx * u) * 1.4));
                let mut y: f64 = (high + (u * 2.4));
                let mut z: f64 = ((Self::sin(h) * r) + ((self.lz * u) * 1.4));
                if (i > 0) {
                    self.color(1.0, 0.55, 0.74);
                    self.band(
                        ox,
                        oy,
                        oz,
                        0.0,
                        (ow * 1.7),
                        0.0,
                        (oa * 0.7),
                        x,
                        y,
                        z,
                        0.0,
                        (w * 1.7),
                        0.0,
                        (a * 0.7),
                    );
                    self.color(1.0, 0.9, 0.95);
                    self.band(
                        ox,
                        oy,
                        oz,
                        0.0,
                        (ow * 0.5),
                        0.0,
                        oa,
                        x,
                        y,
                        z,
                        0.0,
                        (w * 0.5),
                        0.0,
                        a,
                    );
                }
                ox = x;
                oy = y;
                oz = z;
                ow = w;
                oa = a;
            }
        }
        if (self.speed > 0.15) {
            self.color(1.0, 0.68, 0.82);
            self.wake(3.6, 20.5, 0.8, 0.8);
            self.wake(-3.6, 17.0, 0.7, 0.7);
        }
        if (self.gust < 0.55) {
            let mut u: f64 = (self.gust / 0.55);
            let mut size: f64 = (6.0 + (14.0 * (1.0 - ((1.0 - u) * (1.0 - u)))));
            let mut a: f64 = ((1.0 - u) * 0.95);
            let mut w: f64 = (1.3 * (1.0 - (u * 0.5)));
            self.color(1.0, 0.55, 0.75);
            let mut ox: f64 = 0.0;
            let mut oz: f64 = 0.0;
            for i in (0..=60) {
                let mut h: f64 = ((f64::from(i) * PI) / 30.0);
                let mut v: f64 = Self::abs(Self::sin((h * 2.5)));
                let mut r: f64 =
                    (size * ((0.5 + (0.5 * Self::pow(v, 0.55))) - (0.16 * Self::pow(v, 14.0))));
                let mut x: f64 = (Self::cos(h) * r);
                let mut z: f64 = (Self::sin(h) * r);
                let mut ex: f64 = (x - ox);
                let mut ez: f64 = (z - oz);
                let mut len: f64 = (Self::sqrt(((ex * ex) + (ez * ez))) + 0.0001);
                if (i > 0) {
                    self.band(
                        ox,
                        21.6,
                        oz,
                        (((-ez) / len) * w),
                        0.0,
                        ((ex / len) * w),
                        a,
                        x,
                        21.6,
                        z,
                        (((-ez) / len) * w),
                        0.0,
                        ((ex / len) * w),
                        a,
                    );
                }
                ox = x;
                oz = z;
            }
        }
        self.pass = SOLID;
        for i in (0..5) {
            if (far && ((i % 2) == 1)) {
                continue;
            }
            let mut h: f64 = (((t * 0.6) + (self.whirl * 0.7)) + ((f64::from(i) * PI) * 0.4));
            let mut r: f64 =
                ((8.2 + (0.9 * Self::sin(((t * 0.8) + (f64::from(i) * 2.2))))) + (e * 1.5));
            let mut y: f64 = ((20.4 - (Self::frac((f64::from(i) * 0.618)) * 5.5))
                + (0.8 * Self::sin(((t * 1.5) + (f64::from(i) * 1.7)))));
            self.aim(
                (h + (PI * 0.5)),
                (0.95 + (0.25 * Self::sin(((t * 1.1) + f64::from(i))))),
                (0.5 * Self::sin(((t * 0.9) + f64::from((i * 2))))),
            );
            self.blossom(
                ((Self::cos(h) * r) + (self.lx * 0.6)),
                y,
                ((Self::sin(h) * r) + (self.lz * 0.6)),
                (1.75 + (Self::frac((f64::from(i) * 0.37)) * 0.6)),
                ((t * 0.7) + f64::from(i)),
                0.34,
                (f64::from((i % 2)) * 0.6),
                1.0,
            );
        }
        for i in (0..12) {
            if (far && ((i % 2) == 1)) {
                continue;
            }
            let mut f: f64 = (f64::from(i) * 0.618);
            let mut v: f64 = (((t * (1.0 + (f64::from((i % 3)) * 0.22))) + (self.whirl * 0.6))
                + (f64::from(i) * 2.399));
            let mut r: f64 = ((6.6 + (Self::frac((f * 3.7)) * 4.6))
                + (Self::sin(((t * 1.1) + f64::from(i))) * 0.9));
            let mut y: f64 = ((21.8 - (Self::frac((f * 5.3)) * 10.5))
                - (Self::sin(((t * 1.4) + (f64::from(i) * 1.3))) * 1.3));
            self.aim(
                ((v + (PI * 0.5)) + (Self::sin(((t * 2.0) + f64::from(i))) * 0.7)),
                (Self::sin(((t * 2.3) + f64::from((i * 2)))) * 0.8),
                ((t * (1.3 + (f * 0.15))) + f64::from(i)),
            );
            self.cx = ((Self::cos(v) * r) + (self.lx * 0.7));
            self.cy = y;
            self.cz = ((Self::sin(v) * r) + (self.lz * 0.7));
            self.petal(
                0.0,
                (1.35 + (Self::frac((f * 7.0)) * 0.7)),
                0.32,
                (f64::from((i % 3)) * 0.5),
                1.0,
            );
        }
        if (self.dead < 1.25) {
            let mut u: f64 = (self.dead / 1.25);
            for i in (0..7) {
                let mut h: f64 = ((((f64::from(i) * PI) * 2.0) / 7.0) + (u * 0.8));
                let mut out: f64 = (6.0 + (9.0 * (1.0 - ((1.0 - u) * (1.0 - u)))));
                self.aim(h, 0.9, 0.0);
                self.blossom(
                    (Self::cos(h) * out),
                    (19.0 - (6.0 * u)),
                    (Self::sin(h) * out),
                    (3.0 * Self::smooth((u * 6.0))),
                    ((u * 4.0) + f64::from(i)),
                    0.3,
                    (f64::from((i % 2)) * 0.7),
                    Self::min(1.0, ((1.0 - u) * 3.0)),
                );
            }
        }
    }

    pub fn cinder(&mut self, mut x: f64, mut y: f64, mut z: f64, mut size: f64, mut a: f64) {
        for k in ((-1)..=1).step_by(2) {
            if (k < 0) {
                self.color(0.2, 0.2, 0.23);
            } else {
                self.color(0.02, 0.02, 0.025);
            }
            let mut w: f64 = ((size * 0.5) * f64::from(k));
            self.vert(
                (x - (self.dx * size)),
                (y - (self.dy * size)),
                (z - (self.dz * size)),
                a,
            );
            self.vert(
                (x + (self.sx * w)),
                (y + (self.sy * w)),
                (z + (self.sz * w)),
                a,
            );
            self.vert(
                (x + (self.dx * size)),
                (y + (self.dy * size)),
                (z + (self.dz * size)),
                a,
            );
            self.vert(
                (x + ((self.nx * w) * 0.5)),
                (y + ((self.ny * w) * 0.5)),
                (z + ((self.nz * w) * 0.5)),
                a,
            );
        }
    }

    pub fn shadow(&mut self, mut far: bool) {
        let mut t: f64 = self.t;
        let mut e: f64 = self.energy;
        self.pass = SOFT;
        for j in (0..3) {
            let mut head: f64 =
                (((t * (1.5 + (f64::from(j) * 0.3))) + self.whirl) + (f64::from(j) * 2.1));
            let mut high: f64 = ((21.0 - (f64::from(j) * 3.3))
                - (1.2 * Self::sin(((t * 1.1) + (f64::from(j) * 1.7)))));
            let mut ox: f64 = 0.0;
            let mut oy: f64 = 0.0;
            let mut oz: f64 = 0.0;
            let mut ow: f64 = 0.0;
            let mut oa: f64 = 0.0;
            for i in (0..=14) {
                let mut u: f64 = (f64::from(i) / 14.0);
                let mut h: f64 = (head - (u * 2.6));
                let mut r: f64 = (((6.9 + (0.8 * Self::sin(((t * 0.8) + (f64::from(j) * 2.1)))))
                    + (u * 1.4))
                    + (e * 1.6));
                let mut w: f64 =
                    ((1.9 - (f64::from(j) * 0.3)) * Self::sin((PI * Self::pow(u, 0.6))));
                let mut a: f64 = (0.72 * Self::sin((PI * Self::pow(u, 0.6))));
                let mut x: f64 = ((Self::cos(h) * r) + ((self.lx * u) * 1.4));
                let mut y: f64 = ((high - (u * 1.5)) + (Self::sin(((u * 7.0) + (t * 2.0))) * 0.5));
                let mut z: f64 = ((Self::sin(h) * r) + ((self.lz * u) * 1.4));
                if (i > 0) {
                    self.color(0.02, 0.02, 0.03);
                    self.band(ox, oy, oz, 0.0, ow, 0.0, oa, x, y, z, 0.0, w, 0.0, a);
                }
                ox = x;
                oy = y;
                oz = z;
                ow = w;
                oa = a;
            }
        }
        if (self.speed > 0.15) {
            self.color(0.02, 0.02, 0.03);
            self.wake(3.8, 21.0, 1.5, 1.0);
            self.wake(-3.8, 17.5, 1.3, 0.95);
            self.wake(0.6, 14.0, 1.0, 0.8);
        }
        for i in (0..20) {
            if (far && ((i % 2) == 1)) {
                continue;
            }
            let mut life: f64 = (0.8 + (f64::from((i % 4)) * 0.14));
            let mut c: f64 = ((t / life) + (f64::from(i) * 0.618));
            let mut u: f64 = Self::frac(c);
            let mut turn_of: f64 = Self::floor(c);
            let mut h: f64 = (((((f64::from(i) * PI) * 2.0) / 20.0)
                + (0.35 * Self::sin(((turn_of * 2.3) + f64::from(i)))))
                + (t * 0.2));
            let mut r: f64 = (6.9 + (1.5 * Self::sin(((f64::from(i) * 4.1) + (turn_of * 1.3)))));
            let mut grow: f64 = Self::smooth((u * 2.6));
            let mut fade: f64 = (1.0 - Self::smooth(((u - 0.45) * 1.9)));
            let mut tall: f64 = ((((5.0
                + (5.0 * Self::frac(((f64::from(i) * 0.37) + (turn_of * 0.29)))))
                * (1.0 + (e * 0.6)))
                * grow)
                * (0.35 + (0.65 * fade)));
            if (fade > 0.03) {
                self.flame(
                    h,
                    r,
                    (FLOOR - (6.0 * Self::max(0.0, (u - 0.45)))),
                    tall,
                    (((1.5 + (0.7 * Self::frac(((f64::from(i) * 0.77) + (turn_of * 0.41)))))
                        * Self::min(1.0, (grow * 1.5)))
                        * fade),
                    ((f64::from(i) * 1.9) + turn_of),
                    (Self::min(1.0, (u * 6.0)) * fade),
                );
            }
        }
        self.pass = SOFT;
        if (self.gust < 0.5) {
            let mut u: f64 = (self.gust / 0.5);
            let mut r: f64 = (6.0 + (17.0 * (1.0 - ((1.0 - u) * (1.0 - u)))));
            let mut a: f64 = (1.0 - u);
            self.color(0.015, 0.015, 0.02);
            for j in (0..3) {
                let mut ox: f64 = 0.0;
                let mut oz: f64 = 0.0;
                let mut ow: f64 = 0.0;
                for i in (0..=10) {
                    let mut h: f64 = (((((f64::from(j) * PI) * 2.0) / 3.0) - (self.gust * 5.0))
                        + (f64::from(i) * 0.15));
                    let mut w: f64 =
                        ((2.6 * Self::sin(((PI * f64::from(i)) / 10.0))) * (1.0 - (u * 0.5)));
                    let mut x: f64 = (Self::cos(h) * r);
                    let mut z: f64 = (Self::sin(h) * r);
                    if (i > 0) {
                        self.band(ox, 20.0, oz, 0.0, ow, 0.0, a, x, 20.0, z, 0.0, w, 0.0, a);
                        self.band(
                            ox,
                            20.0,
                            oz,
                            (Self::cos(h) * ow),
                            0.0,
                            (Self::sin(h) * ow),
                            a,
                            x,
                            20.0,
                            z,
                            (Self::cos(h) * w),
                            0.0,
                            (Self::sin(h) * w),
                            a,
                        );
                    }
                    ox = x;
                    oz = z;
                    ow = w;
                }
            }
        }
    }
}
