//! A Bell, a fadinha do vento.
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

use super::pet_brain::Senses;

pub const D: f64 = (std::f64::consts::PI / 180.0);
pub const TAU: f64 = (std::f64::consts::PI * 2.0);
pub const HEAD: i32 = 0;
pub const ARM_L: i32 = 3;
pub const FORE_L: i32 = 6;
pub const ARM_R: i32 = 9;
pub const FORE_R: i32 = 12;
pub const LEG_L: i32 = 15;
pub const SHIN_L: i32 = 18;
pub const LEG_R: i32 = 19;
pub const SHIN_R: i32 = 22;
pub const ROT: i32 = 23;
pub const POS: i32 = 26;
pub const MOTE: i32 = 9;
pub const DUEL_GLARE: i32 = 1;
pub const DUEL_PRANK: i32 = 2;
pub const DUEL_CHASE: i32 = 3;
pub const DUEL_BACKS: i32 = 4;
pub const SCALE: f64 = 0.23;
pub const HOME: &'static [f64] = &[14.0, -6.5, -1.0];
pub const SEAT: &'static [f64] = &[7.0, -1.1, -1.2];
pub const HAIR: i32 = 29;
pub const CURL: i32 = 31;
pub const FLARE: i32 = 33;
pub const SWAY: i32 = 34;
pub const SHUT: i32 = 36;
pub const MOUTH: i32 = 37;
pub const WING_AMP: i32 = 38;
pub const WING_BACK: i32 = 39;
pub const PHASE: i32 = 40;
pub const BROW: i32 = 41;
pub const GROW: i32 = 42;
pub const CROWN: i32 = 43;
pub const SIZE: i32 = 44;
pub const NONE: i32 = 0;
pub const WAVE: i32 = 1;
pub const SPIN: i32 = 2;
pub const GIGGLE: i32 = 3;
pub const LAP: i32 = 4;
pub const BLOW: i32 = 5;
pub const POKE: i32 = 6;
pub const STRETCH: i32 = 7;
pub const LEN: &'static [f64] = &[0.0, 48.0, 36.0, 40.0, 72.0, 52.0, 56.0, 40.0];
pub const MOTES: i32 = 20;
pub const PETALS: i32 = 8;
pub const FRAMES: i32 = 8;
pub const SEGS: i32 = 4;
pub const WINGS: &'static [&'static [f64]] = &[
    &[
        17.0, 8.5, -26.0, 0.55, 0.8, 7.0, 1.1, 0.4, 2.0, 0.0, 84.0, 88.0, 128.0,
    ],
    &[
        26.0, 16.25, 36.0, 0.0, 1.0, 0.0, 1.1, -2.0, 2.0, 0.0, 0.0, 128.0, 80.0,
    ],
];
pub const DUST_UV: &'static [&'static [f64]] = &[&[
    (94.0 / 512.0),
    (90.0 / 256.0),
    (126.0 / 512.0),
    (122.0 / 256.0),
]];

#[derive(Debug, Clone)]
pub struct BellBrain {
    pub pose: Vec<f64>,
    pub motes: Vec<f64>,
    pub seed: i32,
    pub born: bool,
    pub sitting: bool,
    pub act: i32,
    pub sit: f64,
    pub gust: f64,
    pub drift: f64,
    pub ox: f64,
    pub oz: f64,
    pub wake: bool,
    pub merry: bool,
    pub px: f64,
    pub py: f64,
    pub pz: f64,
    pub vx: f64,
    pub vy: f64,
    pub vz: f64,
    pub phase: f64,
    pub act_t: f64,
    pub act_at: f64,
    pub gain: f64,
    pub still_since: f64,
    pub sat_at: f64,
    pub sit_for: f64,
    pub sleep: f64,
    pub dance: f64,
    pub lean: f64,
    pub startle_t: f64,
    pub blink_at: f64,
    pub shut_until: f64,
    pub gaze_at: f64,
    pub gx: f64,
    pub gy: f64,
    pub hx: f64,
    pub hy: f64,
    pub ca: f64,
    pub cva: f64,
    pub cb: f64,
    pub cvb: f64,
    pub flare: f64,
    pub vflare: f64,
    pub dust: f64,
    pub gale: f64,
    pub gale_w: f64,
    pub way: f64,
    pub tip: f64,
    pub rx: f64,
    pub ry: f64,
    pub rz: f64,
    pub jx: f64,
    pub jy: f64,
    pub jz: f64,
    pub last: i32,
    pub mote: i32,
    pub senses: Senses,
}

impl BellBrain {
    pub fn new(seed: i32) -> Self {
        Self {
            pose: vec![0.0; SIZE as usize],
            motes: vec![0.0; (MOTES * MOTE) as usize],
            seed: seed,
            born: false,
            sitting: false,
            act: 0,
            sit: 0.0,
            gust: 0.0,
            drift: 0.0,
            ox: 0.0,
            oz: 0.0,
            wake: false,
            merry: false,
            px: 0.0,
            py: 0.0,
            pz: 0.0,
            vx: 0.0,
            vy: 0.0,
            vz: 0.0,
            phase: 0.0,
            act_t: 0.0,
            act_at: 0.0,
            gain: 0.0,
            still_since: 0.0,
            sat_at: 0.0,
            sit_for: 0.0,
            sleep: 0.0,
            dance: 0.0,
            lean: 0.0,
            startle_t: 0.0,
            blink_at: 0.0,
            shut_until: 0.0,
            gaze_at: 0.0,
            gx: 0.0,
            gy: 0.0,
            hx: 0.0,
            hy: 0.0,
            ca: 0.0,
            cva: 0.0,
            cb: 0.0,
            cvb: 0.0,
            flare: 0.0,
            vflare: 0.0,
            dust: 0.0,
            gale: 0.0,
            gale_w: 0.0,
            way: 0.0,
            tip: 0.0,
            rx: 0.0,
            ry: 0.0,
            rz: 0.0,
            jx: 0.0,
            jy: 0.0,
            jz: 0.0,
            last: 0,
            mote: 0,
            senses: Senses::new(HOME, SEAT),
        }
    }

    pub fn free(&mut self) -> bool {
        return ((self.born && (self.act == 0)) && (self.sit < 0.02));
    }

    pub fn restart(&mut self) {
        self.born = false;
        self.motes.fill(0.0);
    }

    pub fn rnd(&mut self) -> f64 {
        self.seed = self.seed.wrapping_add(0x6D2B_79F5);
        let s = self.seed as u32;
        let t = (s ^ (s >> 15)).wrapping_mul(1 | s);
        let t = t.wrapping_add((t ^ (t >> 7)).wrapping_mul(61 | t)) ^ t;
        return f64::from(t ^ (t >> 14)) / 4_294_967_296.0;
    }

    pub fn put(&mut self, mut at: i32, mut a: f64, mut b: f64, mut c: f64) {
        self.pose[(at) as usize] = a;
        self.pose[(at + 1) as usize] = b;
        self.pose[(at + 2) as usize] = c;
    }

    pub fn to(&mut self, mut at: i32, mut w: f64, mut a: f64, mut b: f64, mut c: f64) {
        self.pose[(at) as usize] += ((a - self.pose[(at) as usize]) * w);
        self.pose[(at + 1) as usize] += ((b - self.pose[(at + 1) as usize]) * w);
        self.pose[(at + 2) as usize] += ((c - self.pose[(at + 2) as usize]) * w);
    }

    pub fn one(&mut self, mut at: i32, mut w: f64, mut a: f64) {
        self.pose[(at) as usize] += ((a - self.pose[(at) as usize]) * w);
    }

    pub fn clamp(mut v: f64, mut lo: f64, mut hi: f64) -> f64 {
        return (if (v < lo) {
            lo
        } else {
            (if (v > hi) { hi } else { v })
        });
    }

    pub fn smooth(mut t: f64) -> f64 {
        let mut k: f64 = Self::clamp(t, 0.0, 1.0);
        return ((k * k) * (3.0 - (2.0 * k)));
    }

    pub fn env(mut k: f64, mut a: f64, mut b: f64) -> f64 {
        return (Self::smooth((k / a)) * Self::smooth(((1.0 - k) / b)));
    }

    pub fn ease(mut rate: f64, mut dt: f64) -> f64 {
        return (1.0 - f64::exp(((-rate) * dt)));
    }

    pub fn dust_3(
        &mut self,
        mut age: f64,
        mut out: &mut dyn FnMut(f64, f64, f64, f64, f64),
        mut spots: &[&[f64]],
    ) {
        {
            let mut n: i32 = 0;
            'l0: while ((n * MOTE) < (self.motes.len() as i32)) {
                'l0_body: {
                    let mut o: i32 = (n * MOTE);
                    if (self.motes[(o + 7) as usize] == 0.0) {
                        break 'l0_body;
                    }
                    let mut t: f64 =
                        ((age - self.motes[(o + 6) as usize]) / self.motes[(o + 7) as usize]);
                    if ((t < 0.0) || (t >= 1.0)) {
                        break 'l0_body;
                    }
                    let mut r: f64 = (((self.motes[(o + 8) as usize]
                        * f64::sin(((f64::min(1.0, (t * 4.0)) * std::f64::consts::PI) / 2.0)))
                        * (1.0 - (t * t)))
                        * (0.8 + (0.2 * f64::sin(((age * 0.9) + f64::from((n * 2)))))));
                    let mut x: f64 = self.motes[(o) as usize];
                    let mut y: f64 = self.motes[(o + 1) as usize];
                    let mut z: f64 = self.motes[(o + 2) as usize];
                    let uv = spots[(n % (spots.len() as i32)) as usize];
                    for q in (0..2) {
                        let mut rx: f64 = (if (q == 0) { r } else { 0.0 });
                        let mut rz: f64 = (if (q == 0) { 0.0 } else { r });
                        out((x - rx), (y - r), (z - rz), uv[0], uv[1]);
                        out((x + rx), (y - r), (z + rz), uv[2], uv[1]);
                        out((x + rx), (y + r), (z + rz), uv[2], uv[3]);
                        out((x - rx), (y - r), (z - rz), uv[0], uv[1]);
                        out((x + rx), (y + r), (z + rz), uv[2], uv[3]);
                        out((x - rx), (y + r), (z - rz), uv[0], uv[3]);
                    }
                }
                n += 1;
            }
        }
    }

    pub fn start(&mut self, mut age: f64) {
        self.born = true;
        self.vz = 0.0;
        self.vy = 0.0;
        self.vx = 0.0;
        self.pz = 0.0;
        self.py = 0.0;
        self.px = 0.0;
        self.phase = 0.0;
        self.last = 0;
        self.act = 0;
        self.act_t = age;
        self.act_at = (age + 16.0);
        self.gain = 0.0;
        self.still_since = age;
        self.merry = false;
        self.wake = false;
        self.sitting = false;
        self.sit_for = 0.0;
        self.sat_at = 0.0;
        self.lean = 0.0;
        self.dance = 0.0;
        self.sleep = 0.0;
        self.sit = 0.0;
        self.startle_t = -1000.0;
        self.blink_at = (age + 40.0);
        self.shut_until = 0.0;
        self.gaze_at = (age + 30.0);
        self.hy = 0.0;
        self.hx = 0.0;
        self.gy = 0.0;
        self.gx = 0.0;
        self.cvb = 0.0;
        self.cb = 0.0;
        self.cva = 0.0;
        self.ca = 0.0;
        self.flare = 16.0;
        self.vflare = 0.0;
        self.dust = 0.0;
        self.mote = 0;
        self.tip = 0.0;
        self.way = 0.0;
        self.gale_w = 0.0;
        self.gale = 0.0;
        self.jz = 0.0;
        self.jy = 0.0;
        self.jx = 0.0;
        self.rz = 0.0;
        self.ry = 0.0;
        self.rx = 0.0;
    }

    pub fn step(&mut self, mut dt: f64, mut i: &Senses) {
        let mut age: f64 = i.age;
        if (!self.born) {
            self.start(age);
        }
        if ((!(dt > 0.0)) || (dt > 20.0)) {
            dt = 0.0;
        }
        let mut moving: bool = ((((f64::abs(i.side) + f64::abs(i.up)) + f64::abs(i.fwd)) > 0.6)
            || (f64::abs(i.turn) > 6.0));
        let mut windy: bool = (i.gale > 0.0);
        let mut busy: bool = ((((moving || (i.swing > 0.01)) || i.hurt) || i.dance) || windy);
        if busy {
            self.still_since = age;
        }
        let mut cut: bool = (windy
            && ((i.gale < (self.gale - 0.05)) || (i.gale > ((self.gale + (dt / 20.0)) + 0.3))));
        if windy {
            if (((self.gale < 4.2) && (i.gale >= 4.2)) && (i.gale < 4.6)) {
                self.dust += 6.0;
            }
            self.gale = i.gale;
            self.gale_w = i.gale_w;
            self.merry = (i.gale > 10.3);
            self.act_at = (age + 5.0);
        } else {
            self.gale_w = f64::max(0.0, (self.gale_w - (0.12 * dt)));
        }
        if i.hold {
            self.still_since = age;
        }
        if ((((!self.sitting) && i.sits) && (self.act == 0)) && ((age - self.still_since) > 230.0))
        {
            self.sitting = true;
            self.sat_at = age;
            self.sit_for = (380.0 + (self.rnd() * 220.0));
            self.act_at = (age + 50.0);
        }
        if (self.sitting
            && (((busy || (!i.sits)) || i.hold) || ((age - self.sat_at) > self.sit_for)))
        {
            if (busy && (self.sleep > 0.5)) {
                self.startle(age);
            }
            self.sitting = false;
            self.still_since = age;
            self.act = 0;
            self.last = STRETCH;
            self.act_at = (age + 12.0);
            self.wake = (!busy);
        }
        let mut asleep: bool = (self.sitting && ((age - self.sat_at) > 190.0));
        self.sit += (((if self.sitting { 1.0 } else { 0.0 }) - self.sit)
            * Self::ease((if self.sitting { 0.14 } else { 0.3 }), dt));
        self.sleep += (((if asleep { 1.0 } else { 0.0 }) - self.sleep)
            * Self::ease((if asleep { 0.05 } else { 0.5 }), dt));
        self.dance +=
            (((if (i.dance && (!windy)) { 1.0 } else { 0.0 }) - self.dance) * Self::ease(0.2, dt));
        self.lean += ((Self::clamp((i.fwd * 8.0), -14.0, 50.0) - self.lean) * Self::ease(0.18, dt));
        if (i.hurt && ((age - self.startle_t) > 20.0)) {
            self.startle(age);
        }
        if i.hold {
            self.act_at = f64::max(self.act_at, (age + 24.0));
        }
        if (((((self.act == 0) && (age >= self.act_at)) && (!busy)) && (!asleep)) && (!i.hold)) {
            let mut n: i32;
            if self.merry {
                n = GIGGLE;
            } else if self.wake {
                n = STRETCH;
            } else if (self.last == 0) {
                n = WAVE;
            } else if self.sitting {
                n = (if (self.rnd() < 0.5) { WAVE } else { GIGGLE });
            } else {
                n = (1 + ((f64::floor((self.rnd() * 6.0))) as i32));
                if (n == self.last) {
                    n = ((n % 6) + 1);
                }
                if ((n == POKE) && (i.lap < 8.0)) {
                    n = WAVE;
                }
            }
            self.merry = false;
            self.wake = false;
            self.last = n;
            self.act = self.last;
            self.act_t = age;
            self.gain = 1.0;
        }
        let mut k: f64 = (if (self.act == 0) {
            1.0
        } else {
            ((age - self.act_t) / LEN[(self.act) as usize])
        });
        if (self.act != 0) {
            if busy {
                if (self.act == LAP) {
                    self.act_t -= (2.0 * dt);
                } else {
                    self.gain -= (0.2 * dt);
                }
            }
            if (((k >= 1.0) || (k < 0.0)) || (self.gain <= 0.0)) {
                self.act = 0;
                k = 1.0;
                self.act_at = (age
                    + (if i.eager {
                        (14.0 + (self.rnd() * 26.0))
                    } else {
                        (80.0 + (self.rnd() * 110.0))
                    }));
            }
        }
        let mut g: f64 = (if (self.act == 0) {
            0.0
        } else {
            Self::smooth(self.gain)
        });
        let mut tx: f64 = Self::clamp(((-i.side) * 0.9), -6.0, 6.0);
        let mut ty: f64 = Self::clamp((i.up * 0.8), -4.0, 5.0);
        let mut tz: f64 =
            (Self::clamp(((i.fwd * 0.9) + (i.turn * 0.18)), -6.0, 7.0) - (i.swing * 3.0));
        {
            let mut left: f64 = dt;
            'l0: while (left > 0.0) {
                'l0_body: {
                    let mut h: f64 = f64::min(1.0, left);
                    self.vx += ((((tx - self.px) * 0.11) - (self.vx * 0.52)) * h);
                    self.vy += ((((ty - self.py) * 0.11) - (self.vy * 0.52)) * h);
                    self.vz += ((((tz - self.pz) * 0.11) - (self.vz * 0.52)) * h);
                    self.px += (self.vx * h);
                    self.py += (self.vy * h);
                    self.pz += (self.vz * h);
                }
                left -= 1.0;
            }
        }
        let mut speed: f64 =
            f64::sqrt((((self.vx * self.vx) + (self.vy * self.vy)) + (self.vz * self.vz)));
        let mut air: f64 = (1.0 - self.sit);
        let mut spin: f64 = (if (self.act == SPIN) {
            (Self::env(k, 0.2, 0.3) * g)
        } else {
            0.0
        });
        let mut lap: f64 = (if (self.act == LAP) {
            (Self::env(k, 0.18, 0.2) * g)
        } else {
            0.0
        });
        self.phase = ((self.phase
            + (((((0.95 + f64::min(0.5, (speed * 0.7))) + (lap * 0.35)) + (self.gale_w * 0.3))
                * (1.0 - (self.sit * 0.86)))
                * dt))
            % (TAU * 1000.0));
        if (age >= self.blink_at) {
            self.shut_until = (age + 2.6);
            self.blink_at = (if (self.rnd() < 0.25) {
                (age + 6.0)
            } else {
                ((age + 45.0) + (self.rnd() * 80.0))
            });
        }
        if (age >= self.gaze_at) {
            if (self.rnd() < 0.4) {
                self.gx = 46.0;
                self.gy = -4.0;
            } else {
                self.gx = (-34.0 + (self.rnd() * 68.0));
                self.gy = (-14.0 + (self.rnd() * 24.0));
            }
            self.gaze_at = ((age + 24.0) + (self.rnd() * 60.0));
        }
        let mut look: f64 = Self::ease(0.28, dt);
        let mut awake: f64 = (1.0 - self.sleep);
        self.hx += (((self.gx * awake) - self.hx) * look);
        self.hy += (((self.gy * awake) - self.hy) * look);

        let mut flap: f64 = f64::sin((self.phase - 1.1));
        let mut s1: f64 = f64::sin((age * 0.09));
        let mut s2: f64 = f64::sin(((age * 0.07) + 1.4));
        let mut s3: f64 = f64::sin((age * 0.05));
        self.put(
            HEAD,
            (self.hy + (i.look_pitch * 0.3)),
            (self.hx + (i.look_yaw * 0.35)),
            (s3 * 5.0),
        );
        self.put(ARM_L, (-8.0 + (s1 * 6.0)), 0.0, (-38.0 + (s2 * 7.0)));
        self.put(FORE_L, (-22.0 + (s2 * 6.0)), 0.0, -8.0);
        self.put(ARM_R, (-8.0 + (s2 * 6.0)), 0.0, (38.0 + (s1 * 7.0)));
        self.put(FORE_R, (-22.0 + (s1 * 6.0)), 0.0, 8.0);
        self.put(LEG_L, (6.0 + (s2 * 9.0)), 0.0, -3.0);
        self.pose[(SHIN_L) as usize] = (24.0 + (s1 * 9.0));
        self.put(LEG_R, (-8.0 + (s1 * 9.0)), 0.0, 3.0);
        self.pose[(SHIN_R) as usize] = (46.0 + (s2 * 10.0));
        let mut shut: bool = (age < self.shut_until);
        let mut mouth: bool = false;
        let mut fly: f64 = (Self::clamp((self.lean / 40.0), 0.0, 1.0) * air);
        self.to(ARM_L, fly, 42.0, 0.0, -16.0);
        self.to(ARM_R, fly, 42.0, 0.0, 16.0);
        self.to(LEG_L, fly, (16.0 + (s1 * 5.0)), 0.0, -2.0);
        self.to(LEG_R, fly, (10.0 + (s2 * 5.0)), 0.0, 2.0);
        self.one(SHIN_L, fly, 14.0);
        self.one(SHIN_R, fly, 24.0);
        self.one(HEAD, fly, -26.0);
        let mut pitch: f64 = ((7.0 + self.lean) + Self::clamp(((-self.vz) * 30.0), -10.0, 16.0));
        let mut yaw: f64 = (-12.0 + (i.look_yaw * 0.25));
        let mut roll: f64 = (Self::clamp((self.vx * 40.0), -28.0, 28.0) + (s3 * 3.0));
        let mut x: f64 = ((i.home[0] + (f64::sin((age * 0.045)) * 0.9)) + self.px);
        let mut y: f64 =
            (((i.home[1] + (f64::sin((age * 0.071)) * 0.7)) + ((flap * 0.16) * air)) + self.py);
        let mut z: f64 = ((i.home[2] + (f64::sin((age * 0.09)) * 0.6)) + self.pz);
        if (g > 0.0) {
            let mut e: f64 = (Self::env(k, 0.2, 0.22) * g);
            let mut w1: f64 = f64::sin(((age - self.act_t) * 0.75));
            if (self.act == WAVE) {
                self.to(ARM_L, e, -10.0, 0.0, -98.0);
                self.to(FORE_L, e, 0.0, 0.0, (-46.0 + (w1 * 36.0)));
                self.to(HEAD, e, -4.0, 10.0, (-10.0 + (w1 * 3.0)));
                yaw += ((6.0 - yaw) * e);
                roll += ((w1 * 3.0) * e);
                shut = (shut || (((k > 0.42) && (k < 0.78)) && (g > 0.5)));
                mouth = (e > 0.6);
            } else if (self.act == SPIN) {
                yaw += ((720.0 * Self::smooth(k)) * g);
                self.to(ARM_L, spin, -10.0, 0.0, -98.0);
                self.to(FORE_L, spin, 0.0, 0.0, -44.0);
                self.to(ARM_R, spin, -10.0, 0.0, 98.0);
                self.to(FORE_R, spin, 0.0, 0.0, 44.0);
                self.to(LEG_L, spin, 0.0, 0.0, 0.0);
                self.one(SHIN_L, spin, 4.0);
                self.to(LEG_R, spin, -28.0, 0.0, 16.0);
                self.one(SHIN_R, spin, 74.0);
                self.to(HEAD, spin, -12.0, 0.0, 0.0);
                y -= (1.6 * spin);
                shut = (shut || (spin > 0.6));
            } else if (self.act == GIGGLE) {
                let mut h: f64 = f64::abs(f64::sin(((age - self.act_t) * 0.85)));
                self.to(ARM_R, e, -62.0, -38.0, 0.0);
                self.to(FORE_R, e, -98.0, 0.0, 0.0);
                self.to(ARM_L, e, -6.0, 0.0, -14.0);
                self.to(FORE_L, e, -58.0, 40.0, 0.0);
                self.to(HEAD, e, (10.0 - (h * 7.0)), 8.0, 9.0);
                pitch += ((4.0 + (h * 5.0)) * e);
                y -= ((h * 0.32) * e);
                shut = (shut || (e > 0.5));
                mouth = ((e > 0.5) && (h > 0.45));
            } else if (self.act == LAP) {
                let mut a: f64 = (TAU * Self::smooth(k));
                let mut r: f64 = i.lap;
                x += (((r * f64::cos(a)) - r) * g);
                z -= ((r * f64::sin(a)) * g);
                y -= (((f64::sin((k * std::f64::consts::PI)) * 2.2) + (f64::sin((a * 2.0)) * 1.1))
                    * g);
                yaw += ((a / D) * g);
                pitch += (34.0 * lap);
                roll -= (20.0 * lap);
                self.to(ARM_L, lap, -158.0, 0.0, -10.0);
                self.to(FORE_L, lap, 0.0, 0.0, 0.0);
                self.to(ARM_R, lap, 30.0, 0.0, 24.0);
                self.to(LEG_L, lap, (14.0 + (s1 * 6.0)), 0.0, -2.0);
                self.to(LEG_R, lap, (24.0 + (s2 * 6.0)), 0.0, 2.0);
                self.one(SHIN_L, lap, 10.0);
                self.one(SHIN_R, lap, 30.0);
                self.to(HEAD, lap, -28.0, 0.0, 0.0);
                mouth = (lap > 0.6);
            } else if (self.act == BLOW) {
                let mut inn: f64 =
                    ((Self::smooth((k / 0.18)) * (1.0 - Self::smooth(((k - 0.3) / 0.12)))) * g);
                let mut out: f64 =
                    ((Self::smooth(((k - 0.32) / 0.1)) * Self::smooth(((1.0 - k) / 0.2))) * g);
                self.to(ARM_L, inn, -74.0, 34.0, 0.0);
                self.to(FORE_L, inn, -84.0, 0.0, 0.0);
                self.to(ARM_R, inn, -74.0, -34.0, 0.0);
                self.to(FORE_R, inn, -84.0, 0.0, 0.0);
                self.to(ARM_L, out, -78.0, -22.0, 0.0);
                self.to(FORE_L, out, -16.0, 0.0, 0.0);
                self.to(ARM_R, out, -78.0, 22.0, 0.0);
                self.to(FORE_R, out, -16.0, 0.0, 0.0);
                self.to(
                    HEAD,
                    f64::max(inn, out),
                    (if (inn > out) { -16.0 } else { 6.0 }),
                    0.0,
                    0.0,
                );
                pitch += ((-13.0 * inn) + (13.0 * out));
                z += ((1.1 * inn) - (0.8 * out));
                shut = (shut || (inn > 0.4));
                mouth = (out > 0.4);
            } else if (self.act == POKE) {
                let mut jab: f64 = ((f64::max(0.0, f64::sin(((k - 0.28) * 34.0)))
                    * Self::smooth(((k - 0.26) / 0.06)))
                    * Self::smooth(((0.68 - k) / 0.06)));
                yaw += ((84.0 - yaw) * e);
                x -= ((6.2 + (jab * 0.7)) * e);
                y -= (0.6 * e);
                z -= (1.4 * e);
                self.to(ARM_R, e, (-64.0 - (jab * 26.0)), 0.0, 6.0);
                self.to(FORE_R, e, (-44.0 + (jab * 42.0)), 0.0, 0.0);
                self.to(ARM_L, e, 16.0, 0.0, -30.0);
                self.to(HEAD, e, 4.0, 0.0, 11.0);
                shut = (shut || (((k > 0.7) && (k < 0.92)) && (g > 0.5)));
                mouth = ((k > 0.7) && (k < 0.92));
            } else if (self.act == STRETCH) {
                self.to(ARM_L, e, 0.0, 0.0, -100.0);
                self.to(FORE_L, e, 0.0, 0.0, -50.0);
                self.to(ARM_R, e, 0.0, 0.0, 100.0);
                self.to(FORE_R, e, 0.0, 0.0, 50.0);
                self.to(HEAD, e, -20.0, 0.0, 0.0);
                self.to(LEG_L, e, 2.0, 0.0, 0.0);
                self.to(LEG_R, e, 2.0, 0.0, 0.0);
                self.one(SHIN_L, e, 3.0);
                self.one(SHIN_R, e, 3.0);
                pitch -= (12.0 * e);
                shut = (shut || (e > 0.35));
                mouth = (e > 0.45);
            }
        }
        let mut brow: f64 = 0.0;
        if ((i.duel > 0) && (i.duel_w > 0.0)) {
            let mut w: f64 = Self::smooth(i.duel_w);
            let mut d: f64 = i.duel_t;
            let mut jit: f64 = f64::sin(((age * 4.7) + 1.0));
            if (i.duel == DUEL_GLARE) {
                let mut up: f64 =
                    ((Self::smooth((d / 14.0)) * (1.0 - Self::smooth(((d - 84.0) / 14.0)))) * w);
                let mut knock: f64 = (Self::env(((d - 84.0) / 18.0), 0.15, 0.7) * w);
                let mut off: f64 =
                    ((Self::smooth(((d - 100.0) / 8.0)) * Self::smooth(((150.0 - d) / 10.0))) * w);
                let mut push: f64 = (f64::sin((d * 0.17)) * 0.7);
                let mut clash: f64 = (Self::smooth(((d - 12.0) / 4.0)) * up);
                x += (((((2.8 + push) + ((jit * 0.1) * clash)) - x) * up) + (2.4 * knock));
                y += ((((i.home[1] - 6.0) - y) * up)
                    - ((f64::sin(
                        (Self::clamp(((d - 100.0) / 10.0), 0.0, 1.0) * std::f64::consts::PI),
                    ) * 0.9)
                        * w));
                z += (((i.home[2] + 0.4) - z) * up);
                yaw += ((90.0 - yaw) * up);
                yaw += ((-58.0 - yaw) * off);
                pitch += ((((24.0 + (push * 6.0)) - pitch) * up) - (46.0 * knock));
                pitch += ((-5.0 - pitch) * off);
                roll += ((((jit * 1.5) * clash) - roll) * up);
                self.to(ARM_L, up, 32.0, 0.0, (-32.0 + (jit * 3.0)));
                self.to(FORE_L, up, -40.0, 0.0, 0.0);
                self.to(ARM_R, up, 32.0, 0.0, (32.0 + (jit * 3.0)));
                self.to(FORE_R, up, -40.0, 0.0, 0.0);
                self.to(LEG_L, up, (28.0 - (push * 14.0)), 0.0, -4.0);
                self.one(SHIN_L, up, 28.0);
                self.to(LEG_R, up, (8.0 + (push * 14.0)), 0.0, 4.0);
                self.one(SHIN_R, up, 42.0);
                self.to(HEAD, up, (-12.0 - (push * 5.0)), 0.0, (jit * 1.6));
                self.to(ARM_L, knock, -20.0, 0.0, -112.0);
                self.to(ARM_R, knock, -20.0, 0.0, 112.0);
                self.crossed(off);
                self.to(HEAD, off, -18.0, -22.0, 6.0);
                if (w > 0.4) {
                    shut = ((off > 0.4) && (d < 138.0));
                    mouth = (knock > 0.3);
                    brow = (if ((d > 6.0) && (d < 144.0)) { 1.0 } else { 0.0 });
                }
            } else if (i.duel == DUEL_PRANK) {
                let mut on: f64 =
                    ((Self::smooth((d / 8.0)) * Self::smooth(((176.0 - d) / 10.0))) * w);
                let mut hum: f64 =
                    ((Self::smooth((d / 6.0)) * (1.0 - Self::smooth(((d - 46.0) / 3.0)))) * w);
                let mut tug: f64 = (((f64::max(0.0, f64::sin(((d - 48.0) * 0.55)))
                    * Self::smooth(((d - 43.0) / 5.0)))
                    * (1.0 - Self::smooth(((d - 70.0) / 5.0))))
                    * w);
                let mut inn: f64 = ((Self::smooth(((d - 78.0) / 7.0))
                    * (1.0 - Self::smooth(((d - 90.0) / 4.0))))
                    * w);
                let mut out: f64 = ((Self::smooth(((d - 92.0) / 3.0))
                    * (1.0 - Self::smooth(((d - 110.0) / 6.0))))
                    * w);
                let mut dusted: f64 = (Self::env(((d - 113.0) / 20.0), 0.2, 0.2) * w);
                let mut bleh: f64 =
                    ((Self::smooth(((d - 136.0) / 6.0)) * Self::smooth(((172.0 - d) / 8.0))) * w);
                let mut sway: f64 = f64::sin((d * 0.24));
                let mut wig: f64 = f64::sin((d * 0.9));
                x += ((i.home[0] - x) * on);
                y += (((((i.home[1] + ((sway * 0.4) * hum))
                    - (2.2 * Self::env(((d - 69.0) / 12.0), 0.2, 0.5)))
                    - ((f64::abs(f64::sin((d * 0.45))) * 0.7) * bleh))
                    - y)
                    * on);
                z += (((((i.home[2] + (tug * 1.1)) + (inn * 0.7)) - (out * 0.7)) - z) * on);
                yaw += ((-22.0 - yaw) * hum);
                yaw += ((((187.0 - yaw) * Self::smooth(((d - 70.0) / 7.0)))
                    * (1.0 - Self::smooth(((d - 128.0) / 8.0))))
                    * w);
                yaw += ((((80.0 - yaw) * Self::smooth(((d - 128.0) / 8.0)))
                    * Self::smooth(((176.0 - d) / 8.0)))
                    * w);
                pitch += ((((((4.0 - (16.0 * tug)) - (15.0 * inn)) + (15.0 * out))
                    + (10.0 * bleh))
                    - pitch)
                    * on);
                roll += ((((sway * 8.0) * hum) - roll) * on);
                self.to(ARM_L, hum, 26.0, 0.0, -8.0);
                self.to(FORE_L, hum, -20.0, 0.0, 20.0);
                self.to(ARM_R, hum, 26.0, 0.0, 8.0);
                self.to(FORE_R, hum, -20.0, 0.0, -20.0);
                self.to(HEAD, hum, -6.0, -12.0, (sway * 13.0));
                self.to(HEAD, tug, -40.0, 0.0, 0.0);
                self.to(ARM_L, tug, -30.0, 0.0, -80.0);
                self.to(ARM_R, tug, -30.0, 0.0, 80.0);
                self.to(ARM_L, inn, -74.0, 34.0, 0.0);
                self.to(FORE_L, inn, -84.0, 0.0, 0.0);
                self.to(ARM_R, inn, -74.0, -34.0, 0.0);
                self.to(FORE_R, inn, -84.0, 0.0, 0.0);
                self.to(ARM_L, out, -78.0, -22.0, 0.0);
                self.to(FORE_L, out, -16.0, 0.0, 0.0);
                self.to(ARM_R, out, -78.0, 22.0, 0.0);
                self.to(FORE_R, out, -16.0, 0.0, 0.0);
                self.to(
                    HEAD,
                    f64::max(inn, out),
                    (if (inn > out) { -18.0 } else { 8.0 }),
                    0.0,
                    0.0,
                );
                self.to(ARM_L, dusted, -60.0, (26.0 + (wig * 12.0)), 0.0);
                self.to(FORE_L, dusted, -46.0, 0.0, 0.0);
                self.to(ARM_R, dusted, -60.0, (-26.0 + (wig * 12.0)), 0.0);
                self.to(FORE_R, dusted, -46.0, 0.0, 0.0);
                self.to(HEAD, dusted, -8.0, 0.0, 0.0);
                self.to(ARM_L, bleh, 0.0, 0.0, -128.0);
                self.to(FORE_L, bleh, 0.0, 0.0, (-58.0 + (wig * 24.0)));
                self.to(ARM_R, bleh, 0.0, 0.0, 128.0);
                self.to(FORE_R, bleh, 0.0, 0.0, (58.0 + (wig * 24.0)));
                self.to(HEAD, bleh, 6.0, 0.0, (f64::sin((d * 0.45)) * 9.0));
                if (w > 0.4) {
                    shut = (((((hum > 0.5) && (d < 45.0)) || (inn > 0.5)) || (dusted > 0.5))
                        || (bleh > 0.5));
                    mouth = (((tug > 0.3) || (out > 0.4)) || (bleh > 0.4));
                    brow = (if ((d > 70.0) && (d < 114.0)) {
                        1.0
                    } else {
                        0.0
                    });
                }
            } else if (i.duel == DUEL_CHASE) {
                let mut c: f64 = Self::clamp(((d - 20.0) / 88.0), 0.0, 1.0);
                let mut q: f64 = (720.0 * Self::smooth(c));
                let mut on: f64 =
                    ((Self::smooth((d / 8.0)) * Self::smooth(((140.0 - d) / 10.0))) * w);
                let mut mad: f64 =
                    ((Self::smooth((d / 6.0)) * (1.0 - Self::smooth(((d - 16.0) / 8.0)))) * w);
                let mut run: f64 = ((Self::smooth(((d - 16.0) / 8.0))
                    * (1.0 - Self::smooth(((d - 102.0) / 8.0))))
                    * w);
                let mut pant: f64 =
                    ((Self::smooth(((d - 108.0) / 6.0)) * Self::smooth(((140.0 - d) / 10.0))) * w);
                let mut grab: f64 = f64::sin((d * 0.9));
                let mut puff: f64 = f64::sin(((d * 0.5) + 1.0));
                x += (((14.4 * f64::cos((q * D))) - x) * on);
                y += ((((((i.home[1] - (2.0 * f64::sin((c * std::f64::consts::PI))))
                    + f64::sin(((q * 2.0) * D)))
                    - ((f64::abs(grab) * 0.7) * mad))
                    + ((puff * 0.3) * pant))
                    - y)
                    * on);
                z += (((i.home[2] - (14.4 * f64::sin((q * D)))) - z) * on);
                yaw += (((84.0 - yaw) * mad) + (if (c < 1.0) { q } else { 0.0 }));
                pitch += ((((8.0 + (28.0 * run)) + ((18.0 + (puff * 4.0)) * pant)) - pitch) * on);
                roll += (((-16.0 * run) - roll) * on);
                self.to(ARM_L, mad, (-112.0 + (grab * 24.0)), 0.0, -10.0);
                self.to(FORE_L, mad, -56.0, 0.0, 0.0);
                self.to(ARM_R, mad, (-112.0 - (grab * 24.0)), 0.0, 10.0);
                self.to(FORE_R, mad, -56.0, 0.0, 0.0);
                self.to(HEAD, mad, 2.0, 0.0, (grab * 4.0));
                self.to(ARM_L, run, (-146.0 + (grab * 22.0)), 0.0, -8.0);
                self.to(FORE_L, run, -8.0, 0.0, 0.0);
                self.to(ARM_R, run, (-146.0 - (grab * 22.0)), 0.0, 8.0);
                self.to(FORE_R, run, -8.0, 0.0, 0.0);
                self.to(LEG_L, run, (16.0 + (grab * 12.0)), 0.0, -2.0);
                self.one(SHIN_L, run, 16.0);
                self.to(LEG_R, run, (16.0 - (grab * 12.0)), 0.0, 2.0);
                self.one(SHIN_R, run, 26.0);
                self.to(HEAD, run, -30.0, 0.0, 0.0);
                self.to(ARM_L, pant, -38.0, 0.0, -8.0);
                self.to(FORE_L, pant, -14.0, 0.0, 0.0);
                self.to(ARM_R, pant, -38.0, 0.0, 8.0);
                self.to(FORE_R, pant, -14.0, 0.0, 0.0);
                self.to(HEAD, pant, (14.0 + (puff * 8.0)), 0.0, 0.0);
                if (w > 0.4) {
                    shut = ((pant > 0.5) && (puff > 0.0));
                    mouth = (((run > 0.3) || (pant > 0.3)) || (mad > 0.5));
                    brow = (if (d < 110.0) { 1.0 } else { 0.0 });
                }
            } else {
                let mut turned: f64 =
                    ((Self::smooth((d / 10.0)) * Self::smooth(((150.0 - d) / 12.0))) * w);
                let mut spy: f64 = (f64::max(
                    Self::env(((d - 44.0) / 15.0), 0.3, 0.3),
                    (Self::smooth(((d - 90.0) / 5.0)) * (1.0 - Self::smooth(((d - 105.0) / 2.0)))),
                ) * w);
                let mut jump: f64 = (Self::env(((d - 97.0) / 13.0), 0.25, 0.5) * w);
                x += ((i.home[0] - x) * turned);
                y += ((((i.home[1] + (f64::sin((d * 0.12)) * 0.3)) - (1.7 * jump)) - y) * turned);
                z += ((i.home[2] - z) * turned);
                yaw += ((-74.0 - yaw) * turned);
                pitch += ((-3.0 - pitch) * turned);
                roll += ((0.0 - roll) * turned);
                self.crossed(turned);
                self.to(
                    HEAD,
                    turned,
                    -16.0,
                    (if (d > 105.0) { -30.0 } else { -10.0 }),
                    5.0,
                );
                self.to(LEG_L, turned, -4.0, 0.0, -3.0);
                self.one(SHIN_L, turned, 14.0);
                self.to(LEG_R, turned, -16.0, 0.0, 2.0);
                self.one(SHIN_R, turned, 34.0);
                self.to(HEAD, spy, -4.0, 76.0, -8.0);
                self.to(ARM_L, jump, -30.0, 0.0, -96.0);
                self.to(ARM_R, jump, -30.0, 0.0, 96.0);
                if ((w > 0.4) && (turned > 0.4)) {
                    shut = ((spy < 0.4) && (jump < 0.3));
                    mouth = (jump > 0.3);
                    brow = (if (jump > 0.3) { 0.0 } else { 1.0 });
                }
            }
        }
        if (self.dance > 0.01) {
            let mut w: f64 = self.dance;
            let mut b: f64 = f64::sin(((age * std::f64::consts::PI) / 10.0));
            let mut hop: f64 = f64::abs(f64::cos(((age * std::f64::consts::PI) / 10.0)));
            self.to(ARM_L, w, -20.0, 0.0, (-96.0 - (b * 48.0)));
            self.to(FORE_L, w, 0.0, 0.0, 34.0);
            self.to(ARM_R, w, -20.0, 0.0, (96.0 - (b * 48.0)));
            self.to(FORE_R, w, 0.0, 0.0, -34.0);
            self.to(LEG_L, w, (-14.0 + (b * 22.0)), 0.0, -6.0);
            self.to(LEG_R, w, (-14.0 - (b * 22.0)), 0.0, 6.0);
            self.one(SHIN_L, w, (36.0 - (b * 20.0)));
            self.one(SHIN_R, w, (36.0 + (b * 20.0)));
            self.to(HEAD, w, (6.0 - (hop * 10.0)), 10.0, (b * 12.0));
            roll += ((b * 13.0) * w);
            yaw += ((f64::sin(((age * std::f64::consts::PI) / 20.0)) * 24.0) * w);
            y -= ((hop * 1.1) * w);
            mouth = (mouth || (w > 0.5));
        }
        if (i.swing > 0.01) {
            let mut w: f64 = i.swing;
            self.to(ARM_R, w, -96.0, -10.0, 0.0);
            self.to(FORE_R, w, -4.0, 0.0, 0.0);
            self.to(ARM_L, (w * 0.8), 10.0, 0.0, -22.0);
            self.to(FORE_L, (w * 0.8), -96.0, 0.0, 0.0);
            yaw += (16.0 * w);
            mouth = (mouth || (w > 0.35));
        }
        if (self.sit > 0.001) {
            let mut w: f64 = Self::smooth(self.sit);
            let mut nap: f64 = self.sleep;
            let mut breath: f64 = f64::sin((age * 0.1));
            let mut kick: f64 = ((f64::sin((age * 0.16)) * 20.0) * awake);
            let mut free: f64 = (if (self.act == NONE) {
                1.0
            } else {
                (1.0 - (Self::env(k, 0.2, 0.22) * g))
            });
            self.to(LEG_L, w, -84.0, 0.0, -7.0);
            self.to(LEG_R, w, -84.0, 0.0, 7.0);
            self.one(SHIN_L, w, (72.0 + kick));
            self.one(SHIN_R, w, (72.0 - kick));
            self.to(
                ARM_L,
                (w * free),
                (20.0 - (nap * 40.0)),
                0.0,
                (-20.0 + (nap * 8.0)),
            );
            self.to(FORE_L, (w * free), (-8.0 - (nap * 34.0)), (nap * 30.0), 0.0);
            self.to(
                ARM_R,
                (w * free),
                (20.0 - (nap * 40.0)),
                0.0,
                (20.0 - (nap * 8.0)),
            );
            self.to(
                FORE_R,
                (w * free),
                (-8.0 - (nap * 34.0)),
                ((-nap) * 30.0),
                0.0,
            );
            self.to(HEAD, (w * nap), (24.0 + (breath * 4.0)), 14.0, 13.0);
            pitch += (((-4.0 + (nap * (7.0 + (breath * 1.5)))) - pitch) * w);
            yaw += (((-6.0 + (i.look_yaw * 0.1)) - yaw) * w);
            roll += ((0.0 - roll) * w);
            let mut up: f64 = (f64::sin((w * std::f64::consts::PI)) * 1.4);
            x += ((i.seat[0] - x) * w);
            y += (((i.seat[1] - y) * w) - up);
            z += ((i.seat[2] - z) * w);
            shut = (shut || (nap > 0.4));
        }
        let mut grow: f64 = 1.0;
        let mut crown: f64 = 0.0;
        let mut trail: f64 = 0.0;
        let mut whirl: f64 = 0.0;
        if (self.gale_w > 0.0) {
            let mut t: f64 = self.gale;
            let mut w: f64 = Self::smooth(self.gale_w);
            let mut on: f64 =
                ((w * Self::smooth(((t - 0.1) / 0.3))) * (1.0 - Self::smooth(((t - 10.75) / 0.5))));
            let mut wob: f64 = f64::sin((age * 0.5));
            let mut beat: f64 = f64::sin((t * 8.5));
            let mut kick2: f64 = f64::sin((age * 0.8));
            let mut awe: f64 =
                ((Self::smooth(((t - 0.12) / 0.14)) * (1.0 - Self::smooth(((t - 0.5) / 0.2)))) * w);
            let mut peek: f64 =
                ((Self::smooth(((t - 0.5) / 0.22)) * (1.0 - Self::smooth(((t - 1.0) / 0.12)))) * w);
            let mut tap: f64 = (Self::env(((t - 0.62) / 0.26), 0.45, 0.4) * w);
            let mut dart: f64 =
                ((Self::smooth(((t - 1.0) / 0.12)) * (1.0 - Self::smooth(((t - 4.2) / 0.02)))) * w);
            let mut burst: f64 =
                ((Self::smooth(((t - 4.2) / 0.03)) * (1.0 - Self::smooth(((t - 4.62) / 0.3)))) * w);
            let mut lead: f64 =
                ((Self::smooth(((t - 4.55) / 0.3)) * (1.0 - Self::smooth(((t - 6.1) / 0.25)))) * w);
            let mut inn: f64 = ((Self::smooth(((t - 6.28) / 0.2))
                * (1.0 - Self::smooth(((t - 6.58) / 0.08))))
                * w);
            let mut puff: f64 =
                ((Self::smooth(((t - 6.6) / 0.07)) * (1.0 - Self::smooth(((t - 7.08) / 0.1)))) * w);
            let mut pull: f64 =
                ((Self::smooth(((t - 7.1) / 0.1)) * (1.0 - Self::smooth(((t - 7.5) / 0.06)))) * w);
            let mut raise: f64 = ((Self::smooth(((t - 7.58) / 0.15))
                * (1.0 - Self::smooth(((t - 7.88) / 0.06))))
                * w);
            let mut chop: f64 = ((Self::smooth(((t - 7.86) / 0.07))
                * (1.0 - Self::smooth(((t - 8.35) / 0.25))))
                * w);
            let mut proud: f64 = ((Self::smooth(((t - 8.65) / 0.3))
                * (1.0 - Self::smooth(((t - 10.35) / 0.15))))
                * w);
            let mut hi: f64 = (Self::env(((t - 9.28) / 0.9), 0.2, 0.22) * w);
            let mut lose: f64 = ((Self::smooth(((t - 10.38) / 0.12))
                * (1.0 - Self::smooth(((t - 10.95) / 0.25))))
                * w);
            let mut to_book: f64 = Self::smooth(((t - 0.38) / 0.36));
            let mut to_ride: f64 = Self::smooth(((t - 0.99) / 0.17));
            let mut to_palm: f64 = Self::smooth(((t - 6.12) / 0.4));
            let mut to_pull: f64 = Self::smooth(((t - 7.1) / 0.42));
            let mut to_cut: f64 = Self::smooth(((t - 7.5) / 0.3));
            let mut to_home: f64 = Self::smooth(((t - 8.35) / 0.5));
            let mut qx: f64 = i.home[0];
            let mut qy: f64 = (i.home[1] - (1.6 * Self::env(((t - 0.12) / 0.34), 0.4, 0.5)));
            let mut qz: f64 = i.home[2];
            qx += (((i.book[0] + 0.4) - qx) * to_book);
            qy += ((((i.book[1] - 6.6) - (0.5 * tap)) - qy) * to_book);
            qz += (((i.book[2] + 1.6) - qz) * to_book);
            qx += ((i.ride[0] - qx) * to_ride);
            qy += ((i.ride[1] - qy) * to_ride);
            qz += ((i.ride[2] - qz) * to_ride);
            qx += (((((i.palm[0] + 10.0) + inn) - (puff * 0.7)) - qx) * to_palm);
            qy += ((((i.palm[1] - 3.0) + (wob * 0.3)) - qy) * to_palm);
            qz += (((i.palm[2] + 3.6) - qz) * to_palm);
            qx += (((i.palm[0] + 13.0) - qx) * to_pull);
            qy += (((i.palm[1] - 5.5) - qy) * to_pull);
            qz += (((i.palm[2] + 4.5) - qz) * to_pull);
            qx += (((i.home[0] - 2.0) - qx) * to_cut);
            qy += ((((i.home[1] - 7.5) + (2.6 * chop)) - qy) * to_cut);
            qz += ((((i.home[2] + 1.0) - (3.0 * chop)) - qz) * to_cut);
            qx += (((i.home[0] + 0.4) - qx) * to_home);
            qy += (((((i.home[1] - 2.0) + (wob * 0.35)) - (1.2 * lose)) - qy) * to_home);
            qz += (((i.home[2] - 1.0) - qz) * to_home);
            if (on <= 0.0) {
                self.way = yaw;
            }
            if (dt > 0.0) {
                let mut sx: f64 = ((i.ride[0] - self.rx) / dt);
                let mut sy: f64 = ((i.ride[1] - self.ry) / dt);
                let mut sz: f64 = ((i.ride[2] - self.rz) / dt);
                let mut flat: f64 = f64::sqrt(((sx * sx) + (sz * sz)));
                let mut aim: f64 = -6.0;
                let mut rate: f64 = 0.3;
                if (t < 0.6) {
                    aim = ((f64::atan2(((qx + 4.0) - i.book[0]), ((qz + 6.0) - i.book[2])) / D)
                        * 0.6);
                } else if (t < 1.1) {
                    aim = -4.0;
                } else if (t < 6.2) {
                    aim = (if (flat > 0.05) {
                        (f64::atan2((-sx), (-sz)) / D)
                    } else {
                        self.way
                    });
                    rate = 0.8;
                } else if (t < 7.6) {
                    aim = ((f64::atan2((qx - i.palm[0]), (qz - i.palm[2])) / D) - 26.0);
                }
                aim -= self.way;
                self.way += ((aim - (360.0 * f64::round((aim / 360.0)))) * Self::ease(rate, dt));
                let mut climb: f64 = (f64::atan2(sy, (flat + 0.05)) / D);
                self.tip += (((if (t < 4.4) {
                    Self::clamp((74.0 + (climb * 0.9)), 10.0, 150.0)
                } else {
                    Self::clamp((30.0 + (climb * 0.55)), 4.0, 62.0)
                }) - self.tip)
                    * Self::ease(0.5, dt));
            }
            whirl = burst;
            let mut tilt: f64 = (8.0 + (wob * 2.0));
            let mut bank: f64 = (s3 * 4.0);
            tilt += (((20.0 + (tap * 12.0)) - tilt) * peek);
            tilt += ((self.tip - tilt) * f64::max(dart, lead));
            tilt += ((-12.0 - tilt) * burst);
            tilt += ((-15.0 - tilt) * inn);
            tilt += ((14.0 - tilt) * puff);
            tilt += (((-32.0 + (kick2 * 3.0)) - tilt) * pull);
            tilt += ((-16.0 - tilt) * raise);
            tilt += ((28.0 - tilt) * chop);
            tilt += ((-5.0 - tilt) * proud);
            tilt += ((-12.0 - tilt) * lose);
            if ((t > 7.5) && (t < 7.84)) {
                tilt -= (360.0 * Self::smooth(((t - 7.5) / 0.34)));
            }
            bank += (((-18.0 - bank) * dart) + ((20.0 - bank) * lead));
            if ((t > 1.45) && (t < 2.0)) {
                bank -= (360.0 * Self::smooth(((t - 1.45) / 0.55)));
            }
            let mut face: f64 = (((self.way - yaw) + (34.0 * raise)) - (26.0 * chop));
            if ((t > 4.2) && (t < 4.7)) {
                face += (720.0 * Self::smooth(((t - 4.2) / 0.5)));
            }
            face -= (360.0 * f64::round((face / 360.0)));
            self.to(ARM_L, awe, -118.0, 14.0, -18.0);
            self.to(FORE_L, awe, -62.0, 0.0, 0.0);
            self.to(ARM_R, awe, -118.0, -14.0, 18.0);
            self.to(FORE_R, awe, -62.0, 0.0, 0.0);
            self.to(HEAD, awe, 2.0, 0.0, (kick2 * 6.0));
            self.to(ARM_L, peek, -72.0, 0.0, -16.0);
            self.to(FORE_L, peek, -20.0, 0.0, 0.0);
            self.to(ARM_R, peek, (-72.0 - (62.0 * tap)), 0.0, 16.0);
            self.to(FORE_R, peek, (-20.0 - (30.0 * tap)), 0.0, 0.0);
            self.to(LEG_L, peek, 30.0, 0.0, -4.0);
            self.one(SHIN_L, peek, (48.0 + (kick2 * 22.0)));
            self.to(LEG_R, peek, 30.0, 0.0, 4.0);
            self.one(SHIN_R, peek, (48.0 - (kick2 * 22.0)));
            self.to(
                HEAD,
                peek,
                (14.0 - (30.0 * Self::smooth(((t - 0.8) / 0.1)))),
                0.0,
                8.0,
            );
            self.to(ARM_L, dart, -170.0, 0.0, -9.0);
            self.to(FORE_L, dart, -4.0, 0.0, 0.0);
            self.to(ARM_R, dart, -170.0, 0.0, 9.0);
            self.to(FORE_R, dart, -4.0, 0.0, 0.0);
            self.to(LEG_L, dart, (14.0 + (kick2 * 9.0)), 0.0, -3.0);
            self.one(SHIN_L, dart, 12.0);
            self.to(LEG_R, dart, (14.0 - (kick2 * 9.0)), 0.0, 3.0);
            self.one(SHIN_R, dart, 20.0);
            self.to(HEAD, dart, -36.0, 0.0, 0.0);
            self.to(
                ARM_L,
                lead,
                (-146.0 + (beat * 26.0)),
                0.0,
                (-20.0 + (beat * 36.0)),
            );
            self.to(FORE_L, lead, -16.0, 0.0, (beat * 22.0));
            self.to(
                ARM_R,
                lead,
                (-146.0 - (beat * 26.0)),
                0.0,
                (20.0 + (beat * 36.0)),
            );
            self.to(FORE_R, lead, -16.0, 0.0, (beat * 22.0));
            self.to(LEG_L, lead, (18.0 + (s1 * 8.0)), 0.0, -4.0);
            self.one(SHIN_L, lead, 18.0);
            self.to(LEG_R, lead, (10.0 + (s2 * 8.0)), 0.0, 4.0);
            self.one(SHIN_R, lead, 44.0);
            self.to(HEAD, lead, -20.0, 0.0, (beat * 9.0));
            self.to(ARM_L, burst, -12.0, 0.0, -138.0);
            self.to(FORE_L, burst, 0.0, 0.0, -12.0);
            self.to(ARM_R, burst, -12.0, 0.0, 138.0);
            self.to(FORE_R, burst, 0.0, 0.0, 12.0);
            self.to(LEG_L, burst, -4.0, 0.0, -26.0);
            self.one(SHIN_L, burst, 6.0);
            self.to(LEG_R, burst, -4.0, 0.0, 26.0);
            self.one(SHIN_R, burst, 6.0);
            self.to(HEAD, burst, -22.0, 0.0, 0.0);
            self.to(ARM_L, inn, -74.0, 34.0, 0.0);
            self.to(FORE_L, inn, -84.0, 0.0, 0.0);
            self.to(ARM_R, inn, -74.0, -34.0, 0.0);
            self.to(FORE_R, inn, -84.0, 0.0, 0.0);
            self.to(ARM_L, puff, -78.0, -24.0, 0.0);
            self.to(FORE_L, puff, -16.0, 0.0, 0.0);
            self.to(ARM_R, puff, -78.0, 24.0, 0.0);
            self.to(FORE_R, puff, -16.0, 0.0, 0.0);
            self.to(
                HEAD,
                f64::max(inn, puff),
                (if (inn > puff) { -18.0 } else { 6.0 }),
                0.0,
                0.0,
            );
            self.to(ARM_L, pull, -92.0, 12.0, 0.0);
            self.to(FORE_L, pull, (-10.0 + (kick2 * 8.0)), 0.0, 0.0);
            self.to(ARM_R, pull, -92.0, -12.0, 0.0);
            self.to(FORE_R, pull, (-10.0 - (kick2 * 8.0)), 0.0, 0.0);
            self.to(LEG_L, pull, -44.0, 0.0, -8.0);
            self.one(SHIN_L, pull, 34.0);
            self.to(LEG_R, pull, -30.0, 0.0, 8.0);
            self.one(SHIN_R, pull, 26.0);
            self.to(HEAD, pull, 12.0, 0.0, (kick2 * 5.0));
            self.to(ARM_L, raise, -174.0, 0.0, 10.0);
            self.to(FORE_L, raise, -34.0, 0.0, 0.0);
            self.to(ARM_R, raise, -174.0, 0.0, -10.0);
            self.to(FORE_R, raise, -34.0, 0.0, 0.0);
            self.to(ARM_L, chop, -58.0, 12.0, 0.0);
            self.to(FORE_L, chop, -4.0, 0.0, 0.0);
            self.to(ARM_R, chop, -58.0, -12.0, 0.0);
            self.to(FORE_R, chop, -4.0, 0.0, 0.0);
            self.to(LEG_L, chop, -40.0, 0.0, -5.0);
            self.one(SHIN_L, chop, 46.0);
            self.to(LEG_R, chop, 28.0, 0.0, 5.0);
            self.one(SHIN_R, chop, 10.0);
            self.to(HEAD, chop, -20.0, 0.0, 0.0);
            self.to(ARM_L, proud, 8.0, 0.0, -52.0);
            self.to(FORE_L, proud, -14.0, 0.0, 98.0);
            self.to(ARM_R, proud, 8.0, 0.0, 52.0);
            self.to(FORE_R, proud, -14.0, 0.0, -98.0);
            self.to(LEG_L, proud, 0.0, 0.0, -9.0);
            self.one(SHIN_L, proud, 6.0);
            self.to(LEG_R, proud, 0.0, 0.0, 9.0);
            self.one(SHIN_R, proud, 6.0);
            self.to(HEAD, proud, -13.0, 0.0, (7.0 * (1.0 - hi)));
            self.to(ARM_L, hi, -10.0, 0.0, -112.0);
            self.to(
                FORE_L,
                hi,
                0.0,
                0.0,
                (-36.0 + (f64::sin((t * 15.0)) * 34.0)),
            );
            self.to(HEAD, hi, -4.0, 4.0, -10.0);
            self.to(ARM_L, lose, -152.0, 0.0, -14.0);
            self.to(FORE_L, lose, -44.0, 0.0, 0.0);
            self.to(ARM_R, lose, -152.0, 0.0, 14.0);
            self.to(FORE_R, lose, -44.0, 0.0, 0.0);
            self.to(HEAD, lose, -26.0, 0.0, (kick2 * 5.0));
            let mut size: f64 = ((1.0 - (0.5 * Self::smooth(((t - 1.02) / 0.13))))
                + (0.32 * Self::smooth(((t - 1.18) / 0.22))));
            size *= (1.0 - Self::smooth(((t - 2.34) / 0.38)));
            if (t >= 4.2) {
                size = (((Self::smooth(((t - 4.2) / 0.13))
                    * (1.32 + (0.4 * Self::env(((t - 4.2) / 0.42), 0.3, 0.6))))
                    * (1.0 - Self::smooth(((t - 10.42) / 0.4))))
                    + Self::smooth(((t - 10.42) / 0.4)));
            }
            grow = (1.0 + ((size - 1.0) * w));
            crown = ((Self::smooth(((t - 4.4) / 0.35))
                * (1.0 - Self::smooth(((t - 10.42) / 0.2))))
                * w);
            trail = (if (grow < 0.1) {
                0.14
            } else {
                (if (((t > 1.05) && (t < 2.6)) || ((t > 4.2) && (t < 6.3))) {
                    1.1
                } else {
                    0.3
                })
            });
            if ((w > 0.4) && (t < 11.1)) {
                shut = (((inn > 0.4) || (pull > 0.5)) || ((proud > 0.5) && (hi < 0.4)));
                mouth = (((((((((awe > 0.4) || ((peek > 0.5) && (t > 0.84))) || (dart > 0.4))
                    || (burst > 0.3))
                    || (lead > 0.4))
                    || (puff > 0.4))
                    || (chop > 0.3))
                    || (hi > 0.4))
                    || (lose > 0.4));
                brow = (if (((pull > 0.5) || (raise > 0.3)) || (chop > 0.4)) {
                    1.0
                } else {
                    0.0
                });
            }
            x += ((qx - x) * on);
            y += ((qy - y) * on);
            z += ((qz - z) * on);
            yaw += (face * on);
            pitch += ((tilt - pitch) * on);
            roll += ((bank - roll) * on);
            if cut {
                self.jx = (self.pose[(POS) as usize] - x);
                self.jy = (self.pose[(POS + 1) as usize] - y);
                self.jz = (self.pose[(POS + 2) as usize] - z);
            }
            let mut less: f64 = f64::exp((-0.3 * dt));
            self.jx *= less;
            self.jy *= less;
            self.jz *= less;
            x += self.jx;
            y += self.jy;
            z += self.jz;
        }
        if windy {
            self.rx = i.ride[0];
            self.ry = i.ride[1];
            self.rz = i.ride[2];
        }
        let mut st: f64 = ((age - self.startle_t) / 18.0);
        if ((st >= 0.0) && (st < 1.0)) {
            let mut w: f64 = Self::env(st, 0.12, 0.5);
            self.to(ARM_L, w, -118.0, 14.0, -18.0);
            self.to(FORE_L, w, -62.0, 0.0, 0.0);
            self.to(ARM_R, w, -118.0, -14.0, 18.0);
            self.to(FORE_R, w, -62.0, 0.0, 0.0);
            self.to(HEAD, w, -10.0, 0.0, (f64::sin((age * 3.0)) * 5.0));
            y -= (2.4 * w);
            shut = false;
            mouth = true;
        }
        self.put(ROT, pitch, yaw, roll);
        let mut loose: f64 = ((Self::smooth(self.gale_w)
            * Self::smooth(((self.gale - 2.2) / 0.2)))
            * (1.0 - Self::smooth(((self.gale - 4.4) / 0.3))));
        let mut reach: f64 = f64::hypot(x, z);
        let mut near: f64 = ((6.6 * Self::clamp(((y + 12.4) / 2.0), 0.0, 1.0)) * (1.0 - loose));
        if ((i.lap >= 8.0) && (reach < near)) {
            x *= (near / reach);
            z *= (near / reach);
        }
        self.put(POS, x, y, z);
        if (dt > 0.0) {
            let mut vx1: f64 = ((x - self.ox) / dt);
            let mut vz1: f64 = ((z - self.oz) / dt);
            let mut sy: f64 = f64::sin((yaw * D));
            let mut cy: f64 = f64::cos((yaw * D));
            let mut on: f64 = (if ((i.duel > 0) || (self.gale_w > 0.3)) {
                11.0
            } else {
                0.0
            });
            self.gust += ((Self::clamp(((-((vx1 * sy) + (vz1 * cy))) * on), -30.0, 46.0)
                - self.gust)
                * Self::ease(0.35, dt));
            self.drift += ((Self::clamp((((vx1 * cy) - (vz1 * sy)) * on), -30.0, 30.0)
                - self.drift)
                * Self::ease(0.35, dt));
        }
        self.ox = x;
        self.oz = z;
        let mut ta: f64 = Self::clamp(
            ((((self.vz * 26.0) + (self.lean * 0.7)) + (spin * 34.0)) + self.gust),
            -30.0,
            62.0,
        );
        let mut tb: f64 = Self::clamp(
            ((((-self.vx) * 30.0) + (i.turn * 0.8)) + self.drift),
            -30.0,
            30.0,
        );
        {
            let mut left: f64 = dt;
            'l1: while (left > 0.0) {
                'l1_body: {
                    let mut h: f64 = f64::min(1.0, left);
                    self.cva += ((((ta - self.ca) * 0.16) - (self.cva * 0.24)) * h);
                    self.cvb += ((((tb - self.cb) * 0.16) - (self.cvb * 0.24)) * h);
                    self.ca += (self.cva * h);
                    self.cb += (self.cvb * h);
                    let mut tf: f64 = ((((17.0 + Self::clamp((self.vy * 34.0), -9.0, 26.0))
                        + ((spin + whirl) * 34.0))
                        + (self.sit * 40.0))
                        + (self.dance * 8.0));
                    self.vflare += ((((tf - self.flare) * 0.2) - (self.vflare * 0.32)) * h);
                    self.flare += (self.vflare * h);
                }
                left -= 1.0;
            }
        }
        self.pose[(HAIR) as usize] = ((self.ca * 0.55) + (s1 * 2.5));
        self.pose[(HAIR + 1) as usize] = ((self.cb * 0.5) + (s2 * 2.0));
        self.pose[(CURL) as usize] = ((((-self.ca) * 0.8) + (s2 * 6.0)) + ((flap * 2.0) * air));
        self.pose[(CURL + 1) as usize] = (self.cb + (s1 * 6.0));
        self.pose[(FLARE) as usize] = self.flare;
        self.pose[(SWAY) as usize] =
            (Self::clamp(((self.lean * 0.4) + (self.vz * 20.0)), -14.0, 26.0) * air);
        self.pose[(SWAY + 1) as usize] = (Self::clamp(((-self.vx) * 24.0), -16.0, 16.0) * air);
        self.pose[(SHUT) as usize] = (if shut { 1.0 } else { 0.0 });
        self.pose[(MOUTH) as usize] = (if mouth { 1.0 } else { 0.0 });
        self.pose[(WING_AMP) as usize] =
            (((33.0 * (1.0 - (self.sit * (0.8 + (self.sleep * 0.12))))) + (lap * 6.0))
                + (self.gale_w * 6.0));
        self.pose[(WING_BACK) as usize] =
            (((20.0 + (self.sit * 40.0)) + (fly * 16.0)) + (lap * 12.0));
        self.pose[(PHASE) as usize] = self.phase;
        self.pose[(BROW) as usize] = brow;
        self.pose[(GROW) as usize] = grow;
        self.pose[(CROWN) as usize] = crown;
        self.fly(
            dt,
            age,
            i,
            (if (trail > 0.0) {
                trail
            } else {
                (if moving {
                    0.34
                } else {
                    (if ((spin > 0.1) || (lap > 0.1)) {
                        0.6
                    } else {
                        (if (self.dance > 0.5) {
                            0.25
                        } else {
                            (if i.eager { 0.1 } else { ((0.05 * air) + 0.01) })
                        })
                    })
                })
            }),
            k,
            g,
        );
    }

    pub fn crossed(&mut self, mut w: f64) {
        self.to(ARM_L, w, -40.0, 0.0, -6.0);
        self.to(FORE_L, w, -6.0, 0.0, 92.0);
        self.to(ARM_R, w, -54.0, 0.0, 8.0);
        self.to(FORE_R, w, -4.0, 0.0, -84.0);
    }

    pub fn startle(&mut self, mut age: f64) {
        self.startle_t = age;
        self.dust += 5.0;
    }

    pub fn fly(
        &mut self,
        mut dt: f64,
        mut age: f64,
        mut i: &Senses,
        mut rate: f64,
        mut k: f64,
        mut g: f64,
    ) {
        let mut drag: f64 = f64::exp((-0.07 * dt));
        for n in (0..MOTES) {
            let mut o: i32 = (n * MOTE);
            if (self.motes[(o + 7) as usize] == 0.0) {
                continue;
            }
            if (((age - self.motes[(o + 6) as usize]) >= self.motes[(o + 7) as usize])
                || (age < self.motes[(o + 6) as usize]))
            {
                self.motes[(o + 7) as usize] = 0.0;
                continue;
            }
            self.motes[(o + 3) as usize] *= drag;
            self.motes[(o + 4) as usize] = ((self.motes[(o + 4) as usize] * drag) + (0.004 * dt));
            self.motes[(o + 5) as usize] *= drag;
            self.motes[(o) as usize] += (((self.motes[(o + 3) as usize]
                + (f64::sin(((age * 0.3) + (f64::from(n) * 2.1))) * 0.05))
                - i.side)
                * dt);
            self.motes[(o + 1) as usize] += ((self.motes[(o + 4) as usize] + i.up) * dt);
            self.motes[(o + 2) as usize] += (((self.motes[(o + 5) as usize]
                + (f64::cos(((age * 0.27) + (f64::from(n) * 1.7))) * 0.05))
                + i.fwd)
                * dt);
        }
        let mut blow: bool = ((((((self.act == BLOW) && (k > 0.36)) && (k < 0.72)) && (g > 0.5))
            || (((i.duel == DUEL_PRANK) && (i.duel_t > 92.0)) && (i.duel_t < 110.0)))
            || ((self.gale_w > 0.5)
                && (((self.gale > 6.6) && (self.gale < 7.12))
                    || ((self.gale > 7.88) && (self.gale < 8.2)))));
        let mut spark: bool = ((((i.duel == DUEL_GLARE) && (i.duel_t > 14.0))
            && (i.duel_t < 90.0))
            && (i.duel_w > 0.5));
        self.dust = f64::min(
            6.0,
            (self.dust
                + ((if blow {
                    0.9
                } else {
                    (if spark {
                        (if (i.duel_t > 84.0) { 1.4 } else { 0.5 })
                    } else {
                        rate
                    })
                }) * dt)),
        );
        while (self.dust >= 1.0) {
            self.dust -= 1.0;
            let mut o: i32 = (self.mote * MOTE);
            let mut a: f64 = (self.pose[(ROT + 1) as usize] * D);
            let mut fx: f64 = (-f64::sin(a));
            let mut fz: f64 = (-f64::cos(a));
            self.mote = ((self.mote + 1) % MOTES);
            let mut r1: f64 = (self.rnd() - 0.5);
            let mut r2: f64 = (self.rnd() - 0.5);
            let mut r3: f64 = (self.rnd() - 0.5);
            if blow {
                self.motes[(o) as usize] = ((self.pose[(POS) as usize] + (fx * 2.3)) + (r1 * 0.5));
                self.motes[(o + 1) as usize] = ((self.pose[(POS + 1) as usize] - 1.4) + (r2 * 0.5));
                self.motes[(o + 2) as usize] =
                    ((self.pose[(POS + 2) as usize] + (fz * 2.3)) + (r3 * 0.5));
                self.motes[(o + 3) as usize] = ((fx * 0.62) + (r1 * 0.3));
                self.motes[(o + 4) as usize] = ((r2 * 0.26) - 0.03);
                self.motes[(o + 5) as usize] = ((fz * 0.62) + (r3 * 0.3));
            } else {
                self.motes[(o) as usize] = (self.pose[(POS) as usize] + (r1 * 5.6));
                self.motes[(o + 1) as usize] = (self.pose[(POS + 1) as usize] + (r2 * 5.0));
                self.motes[(o + 2) as usize] = ((self.pose[(POS + 2) as usize] + 0.6) + (r3 * 3.0));
                self.motes[(o + 3) as usize] = (r1 * 0.05);
                self.motes[(o + 4) as usize] = 0.01;
                self.motes[(o + 5) as usize] = (r3 * 0.05);
            }
            self.motes[(o + 6) as usize] = age;
            self.motes[(o + 7) as usize] = (18.0 + (self.rnd() * 16.0));
            self.motes[(o + 8) as usize] = (0.6 + (self.rnd() * 0.55));
            if spark {
                self.motes[(o) as usize] = ((f64::sin((i.duel_t * 0.17)) * 0.7) + (r1 * 0.8));
                self.motes[(o + 1) as usize] = ((self.pose[(POS + 1) as usize] - 2.7) + r2);
                self.motes[(o + 2) as usize] = (self.pose[(POS + 2) as usize] + r3);
                self.motes[(o + 3) as usize] = (r1 * 0.9);
                self.motes[(o + 4) as usize] = ((r2 * 0.8) - 0.08);
                self.motes[(o + 5) as usize] = (r3 * 0.9);
                self.motes[(o + 7) as usize] = (6.0 + (self.rnd() * 8.0));
            }
        }
    }

    pub fn petal(&mut self, mut n: i32, mut age: f64) -> f64 {
        let mut yaw: f64 = (((f64::from(n) * 360.0) / f64::from(PETALS)) * D);
        let mut out: f64 = (((self.pose[(FLARE) as usize]
            + (f64::sin(((age * 0.13) + (f64::from(n) * 1.7))) * 3.0))
            - (self.pose[(SWAY) as usize] * f64::cos(yaw)))
            - (self.pose[(SWAY + 1) as usize] * f64::sin(yaw)));
        return (-f64::max(2.0, out));
    }

    pub fn u(mut f: i32, mut u: f64) -> f64 {
        return ((f64::from(((f % 4) * 128)) + u) / 512.0);
    }

    pub fn v(mut f: i32, mut v: f64) -> f64 {
        return ((f64::from(((f / 4) * 128)) + v) / 256.0);
    }

    pub fn wings(&mut self, mut age: f64, mut out: &mut dyn FnMut(f64, f64, f64, f64, f64)) {
        let mut f: i32 = (((((f64::floor((age * 0.3))) as i32) % FRAMES) + FRAMES) % FRAMES);
        for &w in WINGS.iter() {
            let mut r: f64 = (w[2] * D);
            let mut cr: f64 = f64::cos(r);
            let mut sr: f64 = f64::sin(r);
            let mut step: f64 = (w[0] / f64::from(SEGS));
            let mut v0: f64 = Self::v(f, (w[10] + 0.5));
            let mut v1: f64 = Self::v(f, (w[12] - 0.5));
            for side in ((-1)..=1).rev().step_by(2) {
                let mut x: f64 = w[6];
                let mut y: f64 = w[7];
                let mut z: f64 = w[8];
                let mut ax: f64 = 0.0;
                let mut ay: f64 = 0.0;
                let mut az: f64 = 0.0;
                let mut bx: f64 = 0.0;
                let mut by: f64 = 0.0;
                let mut bz: f64 = 0.0;
                let mut pu: f64 = 0.0;
                for n in (0..=SEGS) {
                    let mut a: f64 = (((self.pose[(WING_BACK) as usize] + w[5])
                        + (((f64::sin(
                            ((self.pose[(PHASE) as usize] - w[3]) - (f64::from(n) * 0.42)),
                        ) * self.pose[(WING_AMP) as usize])
                            * w[4])
                            * (0.72 + (f64::from(n) * 0.12))))
                        * D);
                    let mut ca: f64 = f64::cos(a);
                    let mut sa: f64 = f64::sin(a);
                    if (n > 0) {
                        x += ((step * ca) * cr);
                        y -= (step * sr);
                        z += ((step * sa) * cr);
                    }
                    let mut hx: f64 = (((sr * ca) * w[1]) / 2.0);
                    let mut hy: f64 = ((cr * w[1]) / 2.0);
                    let mut hz: f64 = (((sr * sa) * w[1]) / 2.0);
                    let mut cu: f64 = Self::u(
                        f,
                        Self::clamp(
                            (w[9] + (((w[11] - w[9]) * f64::from(n)) / f64::from(SEGS))),
                            (w[9] + 0.5),
                            (w[11] - 0.5),
                        ),
                    );
                    let mut nax: f64 = (f64::from(side) * (x - hx));
                    let mut nay: f64 = (y - hy);
                    let mut naz: f64 = (z - hz);
                    let mut nbx: f64 = (f64::from(side) * (x + hx));
                    let mut nby: f64 = (y + hy);
                    let mut nbz: f64 = (z + hz);
                    if (n > 0) {
                        out(ax, ay, az, pu, v0);
                        out(nax, nay, naz, cu, v0);
                        out(nbx, nby, nbz, cu, v1);
                        out(ax, ay, az, pu, v0);
                        out(nbx, nby, nbz, cu, v1);
                        out(bx, by, bz, pu, v1);
                    }
                    ax = nax;
                    ay = nay;
                    az = naz;
                    bx = nbx;
                    by = nby;
                    bz = nbz;
                    pu = cu;
                }
            }
        }
    }

    pub fn dust(&mut self, mut age: f64, mut out: &mut dyn FnMut(f64, f64, f64, f64, f64)) {
        self.dust_3(age, out, DUST_UV);
    }
}
