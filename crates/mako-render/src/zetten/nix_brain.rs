//! O Liebe, o diabinho do ombro direito.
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
pub const SCALE: f64 = 0.24;
pub const HOME: &'static [f64] = &[13.2, -6.5, -1.0];
pub const SEAT: &'static [f64] = &[7.0, -1.25, -1.0];
pub const TAILS: i32 = 7;
pub const TUFTS: i32 = 12;
pub const HAIR: i32 = 29;
pub const BRISTLE: i32 = 31;
pub const EARS: i32 = 32;
pub const EYES: i32 = 34;
pub const MOUTH: i32 = 35;
pub const WING_AMP: i32 = 36;
pub const WING_BACK: i32 = 37;
pub const PHASE: i32 = 38;
pub const RAGE: i32 = 39;
pub const SLASH: i32 = 40;
pub const TAIL: i32 = 41;
pub const SIZE: i32 = 55;
pub const ACT_NONE: i32 = 0;
pub const ACT_HMPH: i32 = 1;
pub const ACT_LAUGH: i32 = 2;
pub const ACT_FLIP: i32 = 3;
pub const ACT_BOX: i32 = 4;
pub const ACT_CALL: i32 = 5;
pub const ACT_PEEK: i32 = 6;
pub const ACT_BONK: i32 = 7;
pub const ACT_LASSO: i32 = 8;
pub const ACT_POWER: i32 = 9;
pub const ACT_YAWN: i32 = 10;
pub const EYE_SHUT: i32 = 0;
pub const EYE_OPEN: i32 = 1;
pub const EYE_HALF: i32 = 2;
pub const EYE_FURY: i32 = 3;
pub const EYE_WIDE: i32 = 4;
pub const EYE_GLEE: i32 = 5;
pub const EYES_COUNT: i32 = 6;
pub const LIP_FLAT: i32 = 0;
pub const LIP_GRIN: i32 = 1;
pub const LIP_SHOUT: i32 = 2;
pub const LIP_SMIRK: i32 = 3;
pub const LIP_YAWN: i32 = 4;
pub const MOUTHS_COUNT: i32 = 5;
pub const LEN: &'static [f64] = &[
    0.0, 46.0, 58.0, 34.0, 62.0, 54.0, 100.0, 66.0, 64.0, 88.0, 52.0,
];
pub const MOTES: i32 = 16;
pub const CALM_UP: &'static [f64] = &[-34.0, -4.0, 22.0, 34.0, 34.0, 24.0, 8.0];
pub const CALM_OUT: &'static [f64] = &[40.0, 20.0, 4.0, -6.0, -12.0, -12.0, -8.0];
pub const FURY_UP: &'static [f64] = &[18.0, 16.0, 14.0, 6.0, -6.0, -14.0, -16.0];
pub const FURY_OUT: &'static [f64] = &[26.0, 8.0, 2.0, 0.0, -4.0, -6.0, -4.0];
pub const SEAT_UP: &'static [f64] = &[-52.0, -30.0, 6.0, 26.0, 34.0, 34.0, 24.0];
pub const SEAT_OUT: &'static [f64] = &[18.0, 12.0, 10.0, 8.0, 6.0, 4.0, 2.0];
pub const TUFT: &'static [&'static [f64]] = &[
    &[0.0, 4.0, 1.0],
    &[0.0, -23.0, 1.0],
    &[0.0, 31.0, 1.0],
    &[3.0, -50.0, 0.9],
    &[3.0, 58.0, 0.9],
    &[8.0, -77.0, 0.8],
    &[8.0, 85.0, 0.8],
    &[-42.0, -24.0, 0.9],
    &[-42.0, 40.0, 0.9],
    &[-78.0, 6.0, 0.7],
    &[-150.0, 0.0, 0.5],
    &[0.0, 0.0, 0.4],
];
pub const SEGS: i32 = 3;
pub const FLAMES: i32 = 7;
pub const SPOTS: &'static [&'static [f64]] = &[
    &[
        (100.0 / 256.0),
        (2.0 / 128.0),
        (116.0 / 256.0),
        (18.0 / 128.0),
    ],
    &[
        (100.0 / 256.0),
        (22.0 / 128.0),
        (116.0 / 256.0),
        (38.0 / 128.0),
    ],
];

#[derive(Debug, Clone)]
pub struct NixBrain {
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
    pub ready: bool,
    pub dancing: bool,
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
    pub lean: f64,
    pub rage: f64,
    pub heat: f64,
    pub hurt_t: f64,
    pub stance_at: f64,
    pub fold: f64,
    pub hips: f64,
    pub walk_since: f64,
    pub loll: f64,
    pub dash: f64,
    pub fall: f64,
    pub crouch: f64,
    pub dance: f64,
    pub dusk: f64,
    pub dance_t: f64,
    pub shy_t: f64,
    pub stare: f64,
    pub stare_at: f64,
    pub lasso: f64,
    pub blink_at: f64,
    pub shut_until: f64,
    pub gaze_at: f64,
    pub gx: f64,
    pub gy: f64,
    pub hx: f64,
    pub hy: f64,
    pub ear_at: f64,
    pub ear_t: f64,
    pub ca: f64,
    pub cva: f64,
    pub cb: f64,
    pub cvb: f64,
    pub dust: f64,
    pub last: i32,
    pub mote: i32,
    pub paw: i32,
    pub stance: i32,
    pub ear_side: i32,
    pub whip_up: Vec<f64>,
    pub whip_out: Vec<f64>,
    pub senses: Senses,
}

impl NixBrain {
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
            ready: false,
            dancing: false,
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
            lean: 0.0,
            rage: 0.0,
            heat: 0.0,
            hurt_t: 0.0,
            stance_at: 0.0,
            fold: 0.0,
            hips: 0.0,
            walk_since: 0.0,
            loll: 0.0,
            dash: 0.0,
            fall: 0.0,
            crouch: 0.0,
            dance: 0.0,
            dusk: 0.0,
            dance_t: 0.0,
            shy_t: 0.0,
            stare: 0.0,
            stare_at: 0.0,
            lasso: 0.0,
            blink_at: 0.0,
            shut_until: 0.0,
            gaze_at: 0.0,
            gx: 0.0,
            gy: 0.0,
            hx: 0.0,
            hy: 0.0,
            ear_at: 0.0,
            ear_t: 0.0,
            ca: 0.0,
            cva: 0.0,
            cb: 0.0,
            cvb: 0.0,
            dust: 0.0,
            last: 0,
            mote: 0,
            paw: 0,
            stance: 0,
            ear_side: 0,
            whip_up: vec![0.0; (TAILS) as usize],
            whip_out: vec![0.0; (TAILS) as usize],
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
        self.act_at = (age + 12.0);
        self.gain = 0.0;
        self.still_since = age;
        self.wake = false;
        self.sitting = false;
        self.sit_for = 0.0;
        self.sat_at = 0.0;
        self.lean = 0.0;
        self.sleep = 0.0;
        self.sit = 0.0;
        self.heat = 0.0;
        self.rage = 0.0;
        self.hurt_t = -1000.0;
        self.ready = true;
        self.paw = 1;
        self.stance = 0;
        self.stance_at = (age + 200.0);
        self.fold = 1.0;
        self.hips = 0.0;
        self.walk_since = age;
        self.dusk = 0.0;
        self.dance = 0.0;
        self.crouch = 0.0;
        self.fall = 0.0;
        self.dash = 0.0;
        self.loll = 0.0;
        self.shy_t = -1000.0;
        self.dance_t = self.shy_t;
        self.dancing = false;
        self.stare = 0.0;
        self.stare_at = (age + 100.0);
        self.lasso = 0.0;
        self.blink_at = (age + 40.0);
        self.shut_until = 0.0;
        self.gaze_at = (age + 30.0);
        self.hy = 0.0;
        self.hx = 0.0;
        self.gy = 0.0;
        self.gx = 0.0;
        self.ear_at = (age + 50.0);
        self.ear_t = -1000.0;
        self.ear_side = 1;
        self.cvb = 0.0;
        self.cb = 0.0;
        self.cva = 0.0;
        self.ca = 0.0;
        for n in (0..TAILS) {
            self.whip_out[(n) as usize] = 0.0;
            self.whip_up[(n) as usize] = 0.0;
        }
        self.dust = 0.0;
        self.mote = 0;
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
        let mut busy: bool =
            (((((moving || (i.swing > 0.01)) || i.hurt) || i.dance) || i.dark) || i.sneak);
        if busy {
            self.still_since = age;
        }
        if i.hold {
            self.still_since = age;
        }
        if ((((!self.sitting) && i.sits) && (self.act == 0)) && ((age - self.still_since) > 240.0))
        {
            self.sitting = true;
            self.sat_at = age;
            self.sit_for = (400.0 + (self.rnd() * 240.0));
            self.act_at = (age + 60.0);
        }
        if (self.sitting
            && (((busy || (!i.sits)) || i.hold) || ((age - self.sat_at) > self.sit_for)))
        {
            self.sitting = false;
            self.still_since = age;
            self.act = 0;
            self.last = ACT_YAWN;
            self.act_at = (age + 12.0);
            self.wake = (!busy);
        }
        let mut asleep: bool = (self.sitting && ((age - self.sat_at) > 200.0));
        self.sit += (((if self.sitting { 1.0 } else { 0.0 }) - self.sit)
            * Self::ease((if self.sitting { 0.14 } else { 0.32 }), dt));
        self.sleep += (((if asleep { 1.0 } else { 0.0 }) - self.sleep)
            * Self::ease((if asleep { 0.05 } else { 0.5 }), dt));
        if (i.swing < 0.15) {
            self.ready = true;
        } else if self.ready {
            self.ready = false;
            self.paw = (-self.paw);
            self.heat = f64::min(1.3, (self.heat + 0.24));
        }
        self.heat = f64::max(0.0, (self.heat - (0.009 * dt)));
        if (i.hurt && ((age - self.hurt_t) > 14.0)) {
            self.hurt_t = age;
            self.dust += 6.0;
        }
        let mut furious: bool =
            (((((age - self.hurt_t) < 80.0) || (self.heat > 0.7)) || i.low) || i.dark);
        self.rage += (((if furious { 1.0 } else { 0.0 }) - self.rage)
            * Self::ease((if furious { 0.3 } else { 0.07 }), dt));
        if ((!(((i.fwd > 1.4) && (i.fwd < 3.9)) && (f64::abs(i.up) < 2.5))) || furious) {
            self.walk_since = age;
        }
        let mut strolling: bool = ((age - self.walk_since) > 14.0);
        let mut dancing_now: bool = (i.dance && (!i.dark));
        self.loll += (((if strolling { 1.0 } else { 0.0 }) - self.loll)
            * Self::ease((if strolling { 0.1 } else { 0.25 }), dt));
        self.dash +=
            ((Self::clamp(((i.fwd - 3.7) / 0.6), 0.0, 1.0) - self.dash) * Self::ease(0.2, dt));
        self.fall +=
            ((Self::clamp((((-i.up) - 7.0) / 6.0), 0.0, 1.0) - self.fall) * Self::ease(0.25, dt));
        self.crouch += (((if i.sneak { 1.0 } else { 0.0 }) - self.crouch) * Self::ease(0.25, dt));
        self.dusk += (((if i.dark { 1.0 } else { 0.0 }) - self.dusk) * Self::ease(0.14, dt));
        if (dancing_now && (!self.dancing)) {
            self.dance_t = age;
        }
        if (((!dancing_now) && self.dancing) && ((age - self.dance_t) > 50.0)) {
            self.shy_t = age;
        }
        self.dancing = dancing_now;
        self.dance += (((if dancing_now { 1.0 } else { 0.0 }) - self.dance) * Self::ease(0.2, dt));
        self.lean += (((Self::clamp((i.fwd * 4.0), -14.0, 16.0) * (1.0 - self.loll)) - self.lean)
            * Self::ease(0.18, dt));
        self.stare = (if ((i.look_yaw < -38.0) && (!busy)) {
            (self.stare + dt)
        } else {
            0.0
        });
        let mut stared: bool = (((self.stare > 26.0) && (age > self.stare_at)) && (!self.sitting));
        if (age >= self.stance_at) {
            let mut r: f64 = self.rnd();
            self.stance = (if (r < 0.45) {
                0
            } else {
                (if (r < 0.75) { 1 } else { 2 })
            });
            self.stance_at = ((age + 150.0) + (self.rnd() * 170.0));
        }
        self.fold +=
            (((if (self.stance == 0) { 1.0 } else { 0.0 }) - self.fold) * Self::ease(0.14, dt));
        self.hips +=
            (((if (self.stance == 2) { 1.0 } else { 0.0 }) - self.hips) * Self::ease(0.14, dt));
        if i.hold {
            self.act_at = f64::max(self.act_at, (age + 24.0));
        }
        if (((((self.act == 0) && ((age >= self.act_at) || stared)) && (!busy)) && (!asleep))
            && (!i.hold))
        {
            let mut n: i32;
            if self.wake {
                n = ACT_YAWN;
            } else if (self.last == 0) {
                n = ACT_FLIP;
            } else if stared {
                n = ACT_HMPH;
                self.stare_at = (age + 260.0);
            } else if self.sitting {
                let mut r: f64 = self.rnd();
                n = (if (r < 0.3) {
                    ACT_HMPH
                } else {
                    (if (r < 0.6) {
                        ACT_LAUGH
                    } else {
                        (if (r < 0.8) { ACT_CALL } else { ACT_LASSO })
                    })
                });
            } else {
                n = (1 + ((f64::floor((self.rnd() * 9.0))) as i32));
                if (n == self.last) {
                    n = ((n % 9) + 1);
                }
                if ((n == ACT_POWER) && (self.rnd() < 0.35)) {
                    n = ACT_LAUGH;
                }
                if (((n == ACT_PEEK) || (n == ACT_BONK)) && (i.lap < 8.0)) {
                    n = (if (n == ACT_PEEK) { ACT_FLIP } else { ACT_BOX });
                }
            }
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
                self.gain -= (0.16 * dt);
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
        let mut t: f64 = (age - self.act_t);
        let mut tx: f64 = Self::clamp(((-i.side) * 0.9), -6.0, 6.0);
        let mut ty: f64 = Self::clamp((i.up * 0.8), -4.0, 5.0);
        let mut tz: f64 = ((Self::clamp(((i.fwd * 0.8) + (i.turn * 0.18)), -6.0, 6.0)
            - (i.swing * 4.0))
            - ((self.rage * 2.5) * (1.0 - self.dusk)));
        {
            let mut left: f64 = dt;
            'l0: while (left > 0.0) {
                'l0_body: {
                    let mut h: f64 = f64::min(1.0, left);
                    self.vx += ((((tx - self.px) * 0.13) - (self.vx * 0.5)) * h);
                    self.vy += ((((ty - self.py) * 0.13) - (self.vy * 0.5)) * h);
                    self.vz += ((((tz - self.pz) * 0.13) - (self.vz * 0.5)) * h);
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
        let mut awake: f64 = (1.0 - self.sleep);
        let mut charge: f64 = (if (self.act == ACT_POWER) {
            ((Self::smooth((k / 0.12)) * Self::smooth(((0.56 - k) / 0.05))) * g)
        } else {
            0.0
        });
        let mut burst: f64 = (if (self.act == ACT_POWER) {
            ((Self::smooth(((k - 0.53) / 0.05)) * Self::smooth(((1.0 - k) / 0.24))) * g)
        } else {
            0.0
        });
        let mut spat: f64 = (if (i.duel == DUEL_GLARE) {
            (((0.62 * Self::smooth(((i.duel_t - 18.0) / 24.0)))
                * (1.0 - Self::smooth(((i.duel_t - 84.0) / 5.0))))
                * i.duel_w)
        } else {
            (if (i.duel == DUEL_PRANK) {
                (((0.5 * Self::smooth(((i.duel_t - 146.0) / 8.0)))
                    * Self::smooth(((176.0 - i.duel_t) / 12.0)))
                    * i.duel_w)
            } else {
                0.0
            })
        });
        let mut fury: f64 = f64::max(
            f64::max(self.rage, spat),
            f64::max(((charge * 0.6) * Self::smooth(((k - 0.2) / 0.3))), burst),
        );
        self.phase = ((self.phase
            + ((((((0.72 + f64::min(0.5, (speed * 0.6))) + (self.dash * 0.35)) + (fury * 0.3))
                - (self.loll * 0.3))
                * (1.0 - (self.sit * 0.9)))
                * dt))
            % (TAU * 1000.0));
        if (age >= self.blink_at) {
            self.shut_until = (age + 2.6);
            self.blink_at = (if (self.rnd() < 0.2) {
                (age + 6.0)
            } else {
                ((age + 55.0) + (self.rnd() * 90.0))
            });
        }
        if (age >= self.gaze_at) {
            if (self.rnd() < 0.35) {
                self.gx = 42.0;
                self.gy = -2.0;
            } else {
                self.gx = (-36.0 + (self.rnd() * 66.0));
                self.gy = (-12.0 + (self.rnd() * 20.0));
            }
            self.gaze_at = ((age + 26.0) + (self.rnd() * 70.0));
        }
        if (age >= self.ear_at) {
            self.ear_t = age;
            self.ear_side = (if (self.rnd() < 0.5) { (-1) } else { 1 });
            self.ear_at = ((age + 40.0) + (self.rnd() * 90.0));
        }
        let mut look: f64 = Self::ease(0.3, dt);
        self.hx += ((((self.gx * awake) * (1.0 - fury)) - self.hx) * look);
        self.hy += ((((self.gy * awake) * (1.0 - fury)) - self.hy) * look);

        let mut flap: f64 = f64::sin((self.phase - 1.1));
        let mut s1: f64 = f64::sin((age * 0.08));
        let mut s2: f64 = f64::sin(((age * 0.063) + 1.4));
        let mut s3: f64 = f64::sin((age * 0.045));
        self.put(
            HEAD,
            (self.hy + (i.look_pitch * 0.3)),
            (self.hx + (i.look_yaw * 0.3)),
            (s3 * 4.0),
        );
        self.put(ARM_L, (-14.0 + (s1 * 5.0)), 0.0, (-26.0 + (s2 * 5.0)));
        self.put(FORE_L, (-36.0 + (s2 * 6.0)), 0.0, 12.0);
        self.put(ARM_R, (-14.0 + (s2 * 5.0)), 0.0, (26.0 + (s1 * 5.0)));
        self.put(FORE_R, (-36.0 + (s1 * 6.0)), 0.0, -12.0);
        self.put(LEG_L, (-16.0 + (s2 * 7.0)), 0.0, -7.0);
        self.pose[(SHIN_L) as usize] = (38.0 + (s1 * 8.0));
        self.put(LEG_R, (-2.0 + (s1 * 7.0)), 0.0, 6.0);
        self.pose[(SHIN_R) as usize] = (22.0 + (s2 * 8.0));
        let mut calm: f64 = (1.0 - fury);
        self.crossed((self.fold * calm));
        self.akimbo((self.hips * calm));
        let mut eyes: i32 = (if (self.fold > 0.5) {
            EYE_HALF
        } else {
            EYE_OPEN
        });
        let mut mouth: i32 = (if (self.hips > 0.5) {
            LIP_SMIRK
        } else {
            LIP_FLAT
        });
        let mut pitch: f64 = ((5.0 + self.lean) + Self::clamp(((-self.vz) * 26.0), -10.0, 16.0));
        let mut yaw: f64 = (-10.0 + (i.look_yaw * 0.22));
        let mut roll: f64 = (Self::clamp((self.vx * 36.0), -26.0, 26.0) + (s3 * 3.0));
        let mut x: f64 = ((i.home[0] + (f64::sin((age * 0.041)) * 0.7)) + self.px);
        let mut y: f64 =
            (((i.home[1] + (f64::sin((age * 0.067)) * 0.75)) + ((flap * 0.14) * air)) + self.py);
        let mut z: f64 = ((i.home[2] + (f64::sin((age * 0.083)) * 0.5)) + self.pz);
        if (self.loll > 0.001) {
            let mut w: f64 = ((self.loll * air) * calm);
            let mut toe: f64 = (f64::sin((age * 0.24)) * 12.0);
            self.to(ARM_L, w, -190.0, 0.0, 66.0);
            self.to(FORE_L, w, 0.0, 0.0, 112.0);
            self.to(ARM_R, w, -190.0, 0.0, -66.0);
            self.to(FORE_R, w, 0.0, 0.0, -112.0);
            self.to(LEG_L, w, -34.0, 0.0, 4.0);
            self.one(SHIN_L, w, 62.0);
            self.to(LEG_R, w, -66.0, 0.0, -16.0);
            self.one(SHIN_R, w, (70.0 + toe));
            self.to(
                HEAD,
                w,
                (30.0 + (i.look_pitch * 0.2)),
                ((i.look_yaw * 0.3) + (self.hx * 0.4)),
                (s3 * 5.0),
            );
            pitch += (((-62.0 + (s2 * 3.0)) - pitch) * w);
            y -= (0.6 * w);
            if (w > 0.5) {
                eyes = EYE_HALF;
                mouth = LIP_SMIRK;
            }
        }
        if (self.dash > 0.001) {
            let mut w: f64 = (self.dash * air);
            self.to(ARM_R, w, -166.0, 0.0, -46.0);
            self.to(FORE_R, w, 0.0, 0.0, 40.0);
            self.to(ARM_L, w, 34.0, 0.0, -14.0);
            self.to(FORE_L, w, -12.0, 0.0, 0.0);
            self.to(LEG_L, w, (14.0 + (s1 * 5.0)), 0.0, -4.0);
            self.one(SHIN_L, w, 12.0);
            self.to(LEG_R, w, -34.0, 0.0, 4.0);
            self.one(SHIN_R, w, 82.0);
            self.to(HEAD, w, -44.0, (self.hx * 0.2), 0.0);
            pitch += (52.0 * w);
            roll += ((f64::sin((age * 0.21)) * 7.0) * w);
            if (w > 0.5) {
                eyes = EYE_OPEN;
                mouth = LIP_GRIN;
            }
        }
        if (self.crouch > 0.001) {
            let mut w: f64 = ((self.crouch * air) * calm);
            let mut creep: f64 = f64::sin((age * 0.2));
            self.to(ARM_L, w, (-64.0 + (creep * 14.0)), 0.0, -10.0);
            self.to(FORE_L, w, -52.0, 0.0, 8.0);
            self.to(ARM_R, w, (-64.0 - (creep * 14.0)), 0.0, 10.0);
            self.to(FORE_R, w, -52.0, 0.0, -8.0);
            self.to(LEG_L, w, (-52.0 + (creep * 26.0)), 0.0, -4.0);
            self.one(SHIN_L, w, (74.0 - (creep * 20.0)));
            self.to(LEG_R, w, (-52.0 - (creep * 26.0)), 0.0, 4.0);
            self.one(SHIN_R, w, (74.0 + (creep * 20.0)));
            self.to(HEAD, w, -16.0, (creep * 24.0), 0.0);
            pitch += (24.0 * w);
            y += (1.2 * w);
            if (w > 0.5) {
                eyes = EYE_HALF;
                mouth = LIP_GRIN;
            }
        }
        if (g > 0.0) {
            let mut e: f64 = (Self::env(k, 0.18, 0.2) * g);
            if (self.act == ACT_HMPH) {
                self.crossed(e);
                self.to(HEAD, e, -20.0, -24.0, 6.0);
                yaw += ((-28.0 - yaw) * e);
                pitch -= (6.0 * e);
                y -= ((f64::sin((f64::min(1.0, (k * 5.0)) * std::f64::consts::PI)) * 0.9) * g);
                if (e > 0.4) {
                    eyes = EYE_SHUT;
                    mouth = LIP_FLAT;
                }
            } else if (self.act == ACT_LAUGH) {
                let mut h: f64 = f64::abs(f64::sin((t * 0.62)));
                self.to(ARM_L, e, -30.0, 0.0, 2.0);
                self.to(FORE_L, e, -34.0, 0.0, 66.0);
                self.to(ARM_R, e, -14.0, 0.0, (84.0 + (h * 8.0)));
                self.to(FORE_R, e, 0.0, 0.0, 2.0);
                self.to(HEAD, e, (-14.0 - (h * 12.0)), 16.0, 7.0);
                self.to(LEG_L, e, (-34.0 + (h * 22.0)), 0.0, -6.0);
                self.to(LEG_R, e, (-12.0 - (h * 22.0)), 0.0, 6.0);
                self.one(SHIN_L, e, 66.0);
                self.one(SHIN_R, e, 58.0);
                pitch -= ((12.0 - (h * 5.0)) * e);
                yaw += ((16.0 - yaw) * e);
                y -= ((h * 0.55) * e);
                if (e > 0.45) {
                    eyes = EYE_GLEE;
                    mouth = (if (h > 0.4) { LIP_SHOUT } else { LIP_GRIN });
                }
            } else if (self.act == ACT_FLIP) {
                let mut tuck: f64 =
                    ((Self::smooth((k / 0.1)) * Self::smooth(((0.66 - k) / 0.12))) * g);
                let mut land: f64 =
                    ((Self::smooth(((k - 0.58) / 0.1)) * Self::smooth(((1.0 - k) / 0.14))) * g);
                pitch -= ((360.0 * Self::smooth((k / 0.7))) * g);
                y -= ((f64::sin((f64::min(1.0, (k / 0.7)) * std::f64::consts::PI)) * 2.8) * g);
                self.to(ARM_L, tuck, -58.0, 0.0, -8.0);
                self.to(FORE_L, tuck, -84.0, 0.0, 0.0);
                self.to(ARM_R, tuck, -58.0, 0.0, 8.0);
                self.to(FORE_R, tuck, -84.0, 0.0, 0.0);
                self.to(LEG_L, tuck, -112.0, 0.0, -4.0);
                self.one(SHIN_L, tuck, 122.0);
                self.to(LEG_R, tuck, -112.0, 0.0, 4.0);
                self.one(SHIN_R, tuck, 122.0);
                self.to(HEAD, tuck, 18.0, 0.0, 0.0);
                self.akimbo(land);
                self.to(HEAD, land, -10.0, 8.0, 0.0);
                if (land > 0.3) {
                    mouth = LIP_GRIN;
                }
                eyes = EYE_OPEN;
            } else if (self.act == ACT_BOX) {
                let mut beat: f64 = (t / 6.4);
                let mut hit: f64 = f64::floor(beat);
                let mut jab: f64 =
                    (f64::sin((f64::min(1.0, ((beat - hit) * 1.5)) * std::f64::consts::PI))
                        * Self::smooth(((0.7 - k) / 0.04)));
                let mut l: f64 = (if ((hit % 2.0) == 0.0) { jab } else { 0.0 });
                let mut r: f64 = (if ((hit % 2.0) == 0.0) { 0.0 } else { jab });
                let mut rise: f64 =
                    ((Self::smooth(((k - 0.7) / 0.08)) * Self::smooth(((1.0 - k) / 0.12))) * g);
                self.to(ARM_L, e, (-58.0 - (l * 34.0)), 0.0, (-8.0 + (l * 10.0)));
                self.to(FORE_L, e, (-104.0 + (l * 100.0)), 0.0, 8.0);
                self.to(ARM_R, e, (-58.0 - (r * 34.0)), 0.0, (8.0 - (r * 10.0)));
                self.to(FORE_R, e, (-104.0 + (r * 100.0)), 0.0, -8.0);
                self.to(LEG_L, e, -40.0, 0.0, -10.0);
                self.one(SHIN_L, e, 52.0);
                self.to(LEG_R, e, 4.0, 0.0, 10.0);
                self.one(SHIN_R, e, 46.0);
                self.to(HEAD, e, 4.0, 0.0, 0.0);
                yaw += ((((r - l) * 26.0) * e) + ((360.0 * Self::smooth(((k - 0.7) / 0.2))) * g));
                pitch += ((10.0 * e) * (1.0 - rise));
                z -= (((l + r) * 0.9) * e);
                self.to(ARM_R, rise, -150.0, 0.0, -40.0);
                self.to(FORE_R, rise, 0.0, 0.0, 34.0);
                self.to(ARM_L, rise, 24.0, 0.0, -20.0);
                self.to(HEAD, rise, -22.0, 0.0, 0.0);
                y -= (3.0 * rise);
                if (e > 0.3) {
                    eyes = EYE_OPEN;
                    mouth = (if (rise > 0.4) { LIP_SHOUT } else { LIP_GRIN });
                }
            } else if (self.act == ACT_CALL) {
                let mut c: f64 = ((f64::max(0.0, f64::sin((t * 0.5)))
                    * Self::smooth(((k - 0.14) / 0.08)))
                    * Self::smooth(((0.84 - k) / 0.08)));
                self.akimbo(e);
                self.to(ARM_R, e, -76.0, 0.0, 14.0);
                self.to(FORE_R, e, (-16.0 - (c * 88.0)), 0.0, 0.0);
                self.to(HEAD, e, (4.0 - (c * 10.0)), 6.0, -11.0);
                yaw += ((4.0 - yaw) * e);
                pitch -= (10.0 * e);
                if (e > 0.3) {
                    eyes = EYE_OPEN;
                    mouth = LIP_GRIN;
                }
            } else if (self.act == ACT_PEEK) {
                let mut w: f64 = (Self::env(k, 0.2, 0.18) * g);
                let mut a: f64 = ((w * std::f64::consts::PI) / 2.0);
                let mut r: f64 = (i.lap + ((7.6 - i.lap) * w));
                let mut up: f64 =
                    ((Self::smooth(((k - 0.26) / 0.12)) * Self::smooth(((0.88 - k) / 0.1))) * g);
                let mut boo: f64 =
                    ((Self::smooth(((k - 0.56) / 0.04)) * Self::smooth(((0.86 - k) / 0.1))) * g);
                let mut h: f64 = f64::abs(f64::sin((t * 0.62)));
                x += ((r * f64::cos(a)) - i.lap);
                z += (r * f64::sin(a));
                y += (((4.6 - (6.0 * up)) - ((4.4 + (h * 0.5)) * boo)) * w);
                yaw += ((0.0 - yaw) * w);
                pitch += ((0.0 - pitch) * w);
                self.to(ARM_L, up, -104.0, 0.0, -8.0);
                self.to(FORE_L, up, 26.0, 0.0, 0.0);
                self.to(ARM_R, up, -104.0, 0.0, 8.0);
                self.to(FORE_R, up, 26.0, 0.0, 0.0);
                self.to(
                    HEAD,
                    w,
                    8.0,
                    (((f64::sin(((k - 0.36) * 34.0)) * 30.0) * up) * (1.0 - boo)),
                    0.0,
                );
                self.to(ARM_L, boo, -20.0, 0.0, -104.0);
                self.to(FORE_L, boo, -20.0, 0.0, (-62.0 + (h * 16.0)));
                self.to(ARM_R, boo, -20.0, 0.0, 104.0);
                self.to(FORE_R, boo, -20.0, 0.0, (62.0 - (h * 16.0)));
                self.to(HEAD, boo, (6.0 - (h * 14.0)), 0.0, 0.0);
                if (w > 0.4) {
                    eyes = (if (boo > 0.4) {
                        (if (k > 0.68) { EYE_GLEE } else { EYE_FURY })
                    } else {
                        EYE_OPEN
                    });
                    mouth = (if (boo > 0.4) { LIP_SHOUT } else { LIP_FLAT });
                }
            } else if (self.act == ACT_BONK) {
                let mut kn: f64 = (if ((k > 0.28) && (k < 0.6)) {
                    f64::max(0.0, f64::sin((((k - 0.28) / 0.16) * TAU)))
                } else {
                    0.0
                });
                let mut h: f64 = (if (k > 0.62) {
                    f64::abs(f64::sin((t * 0.62)))
                } else {
                    0.0
                });
                yaw += ((86.0 - yaw) * e);
                x -= (((i.lap - 7.7) + (kn * 0.5)) * e);
                y -= ((1.2 + (h * 0.5)) * e);
                z += (0.6 * e);
                self.to(ARM_R, e, (-84.0 + (kn * 22.0)), 0.0, 0.0);
                self.to(FORE_R, e, (-66.0 + (kn * 60.0)), 0.0, 0.0);
                self.to(ARM_L, e, 10.0, 0.0, -44.0);
                self.to(FORE_L, e, 0.0, 0.0, 94.0);
                self.to(HEAD, e, (8.0 - (h * 16.0)), 0.0, -8.0);
                if (e > 0.4) {
                    eyes = (if (k > 0.62) { EYE_GLEE } else { EYE_HALF });
                    mouth = (if (k > 0.62) { LIP_GRIN } else { LIP_SMIRK });
                }
            } else if (self.act == ACT_LASSO) {
                self.crossed(e);
                self.to(
                    HEAD,
                    e,
                    (-18.0 + (f64::sin((age * 0.5)) * 7.0)),
                    (-20.0 + (f64::cos((age * 0.5)) * 12.0)),
                    0.0,
                );
                yaw += ((-14.0 - yaw) * e);
                if (e > 0.4) {
                    eyes = EYE_OPEN;
                    mouth = LIP_SMIRK;
                }
            } else if (self.act == ACT_POWER) {
                let mut shake: f64 = f64::sin((age * 5.1));
                self.to(ARM_L, charge, 16.0, 0.0, -30.0);
                self.to(FORE_L, charge, -78.0, 0.0, 0.0);
                self.to(ARM_R, charge, 16.0, 0.0, 30.0);
                self.to(FORE_R, charge, -78.0, 0.0, 0.0);
                self.to(LEG_L, charge, -58.0, 0.0, -12.0);
                self.one(SHIN_L, charge, 84.0);
                self.to(LEG_R, charge, -58.0, 0.0, 12.0);
                self.one(SHIN_R, charge, 84.0);
                self.to(HEAD, charge, 24.0, 0.0, 0.0);
                pitch += (14.0 * charge);
                x += ((shake * 0.14) * charge);
                y += (0.8 * charge);
                self.to(ARM_L, burst, -20.0, 0.0, -74.0);
                self.to(FORE_L, burst, -30.0, 0.0, -14.0);
                self.to(ARM_R, burst, -20.0, 0.0, 74.0);
                self.to(FORE_R, burst, -30.0, 0.0, 14.0);
                self.to(LEG_L, burst, 6.0, 0.0, -12.0);
                self.one(SHIN_L, burst, 16.0);
                self.to(LEG_R, burst, -30.0, 0.0, 10.0);
                self.one(SHIN_R, burst, 62.0);
                self.to(HEAD, burst, (-30.0 + (shake * 3.0)), 0.0, 0.0);
                pitch -= (12.0 * burst);
                yaw += ((0.0 - yaw) * f64::max(charge, burst));
                y -= (2.8 * burst);
                if (charge > 0.4) {
                    eyes = (if (k > 0.3) { EYE_FURY } else { EYE_SHUT });
                    mouth = LIP_GRIN;
                } else if (burst > 0.3) {
                    eyes = EYE_FURY;
                    mouth = LIP_SHOUT;
                }
            } else if (self.act == ACT_YAWN) {
                self.to(ARM_L, e, 0.0, 0.0, -112.0);
                self.to(FORE_L, e, 0.0, 0.0, -48.0);
                self.to(ARM_R, e, -26.0, 0.0, 8.0);
                self.to(
                    FORE_R,
                    e,
                    (-62.0 + (f64::sin((age * 1.1)) * 14.0)),
                    0.0,
                    -28.0,
                );
                self.to(HEAD, e, -20.0, 0.0, 8.0);
                pitch -= (10.0 * e);
                if (e > 0.3) {
                    eyes = EYE_SHUT;
                    mouth = LIP_YAWN;
                }
            }
        }
        if (self.dance > 0.01) {
            let mut b: f64 = f64::sin(((age * std::f64::consts::PI) / 10.0));
            let mut hop: f64 = f64::abs(f64::cos(((age * std::f64::consts::PI) / 10.0)));
            let mut into: f64 = Self::smooth((((age - self.dance_t) - 44.0) / 24.0));
            let mut cold: f64 = (self.dance * (1.0 - into));
            let mut hot: f64 = (self.dance * into);
            self.crossed(cold);
            self.to(HEAD, cold, (2.0 + (hop * 9.0)), -26.0, 0.0);
            self.one(SHIN_R, cold, (18.0 + (hop * 34.0)));
            self.to(ARM_R, hot, -24.0, 0.0, (92.0 + (hop * 24.0)));
            self.to(FORE_R, hot, 0.0, 0.0, (84.0 - (hop * 44.0)));
            self.to(ARM_L, hot, -34.0, 0.0, -30.0);
            self.to(FORE_L, hot, (-84.0 + (hop * 18.0)), 0.0, 10.0);
            self.to(HEAD, hot, (30.0 - (hop * 46.0)), (b * 10.0), (b * 7.0));
            self.to(LEG_L, hot, (-34.0 + (b * 26.0)), 0.0, -10.0);
            self.to(LEG_R, hot, (-34.0 - (b * 26.0)), 0.0, 10.0);
            self.one(SHIN_L, hot, (56.0 - (b * 22.0)));
            self.one(SHIN_R, hot, (56.0 + (b * 22.0)));
            pitch += (((1.0 - hop) * 12.0) * hot);
            yaw += ((f64::sin(((age * std::f64::consts::PI) / 20.0)) * 26.0) * hot);
            roll += ((b * 9.0) * hot);
            y -= ((hop * 1.3) * hot);
            if (hot > 0.5) {
                eyes = EYE_GLEE;
                mouth = (if (hop > 0.5) { LIP_SHOUT } else { LIP_GRIN });
            } else if (cold > 0.4) {
                eyes = EYE_HALF;
                mouth = LIP_FLAT;
            }
        }
        let mut sh: f64 = ((age - self.shy_t) / 56.0);
        if (((sh >= 0.0) && (sh < 1.0)) && (!busy)) {
            let mut w: f64 = Self::env(sh, 0.06, 0.25);
            self.crossed((w * Self::smooth(((sh - 0.34) / 0.14))));
            self.to(
                HEAD,
                w,
                -4.0,
                (if (sh < 0.5) {
                    (f64::sin((sh * 26.0)) * 42.0)
                } else {
                    -30.0
                }),
                0.0,
            );
            if (w > 0.3) {
                eyes = (if (sh < 0.42) { EYE_WIDE } else { EYE_SHUT });
                mouth = (if (sh < 0.42) { LIP_YAWN } else { LIP_FLAT });
            }
        }
        if (self.fall > 0.01) {
            let mut w: f64 = (self.fall * air);
            let mut r: f64 = f64::sin((age * 1.5));
            self.to(ARM_L, w, 0.0, 0.0, (-124.0 + (r * 22.0)));
            self.to(FORE_L, w, -10.0, 0.0, 0.0);
            self.to(ARM_R, w, 0.0, 0.0, (124.0 + (r * 22.0)));
            self.to(FORE_R, w, -10.0, 0.0, 0.0);
            self.to(LEG_L, w, (-30.0 + (r * 34.0)), 0.0, -8.0);
            self.to(LEG_R, w, (-30.0 - (r * 34.0)), 0.0, 8.0);
            if (w > 0.4) {
                eyes = EYE_WIDE;
                mouth = LIP_SHOUT;
            }
        }
        if (self.rage > 0.01) {
            let mut w: f64 = (((self.rage * air) * (1.0 - self.dance)) * (1.0 - (self.dash * 0.7)));
            self.to(ARM_L, w, (-46.0 + (s1 * 7.0)), 0.0, -40.0);
            self.to(FORE_L, w, -60.0, 0.0, 16.0);
            self.to(ARM_R, w, (-46.0 + (s2 * 7.0)), 0.0, 40.0);
            self.to(FORE_R, w, -60.0, 0.0, -16.0);
            self.to(LEG_L, w, -46.0, 0.0, -12.0);
            self.one(SHIN_L, w, 66.0);
            self.to(LEG_R, w, -10.0, 0.0, 12.0);
            self.one(SHIN_R, w, 58.0);
            self.to(
                HEAD,
                w,
                (-12.0 + (i.look_pitch * 0.3)),
                (i.look_yaw * 0.4),
                (f64::sin((age * 0.5)) * 3.0),
            );
            pitch += (14.0 * w);
            if (self.rage > 0.35) {
                eyes = EYE_FURY;
                mouth = LIP_GRIN;
            }
        }
        if ((i.duel > 0) && (i.duel_w > 0.0)) {
            let mut w: f64 = Self::smooth(i.duel_w);
            let mut d: f64 = i.duel_t;
            let mut jit: f64 = f64::sin((age * 5.1));
            if (i.duel == DUEL_GLARE) {
                let mut up: f64 =
                    ((Self::smooth((d / 14.0)) * (1.0 - Self::smooth(((d - 84.0) / 14.0)))) * w);
                let mut knock: f64 = (Self::env(((d - 84.0) / 18.0), 0.15, 0.7) * w);
                let mut off: f64 =
                    ((Self::smooth(((d - 100.0) / 8.0)) * Self::smooth(((150.0 - d) / 10.0))) * w);
                let mut push: f64 = (f64::sin((d * 0.17)) * 0.7);
                let mut clash: f64 = (Self::smooth(((d - 12.0) / 4.0)) * up);
                x += (((((2.8 - push) + ((jit * 0.1) * clash)) - x) * up) + (2.4 * knock));
                y += ((((i.home[1] - 6.2) - y) * up)
                    - ((f64::sin(
                        (Self::clamp(((d - 100.0) / 10.0), 0.0, 1.0) * std::f64::consts::PI),
                    ) * 0.9)
                        * w));
                z += (((i.home[2] + 0.4) - z) * up);
                yaw += ((90.0 - yaw) * up);
                yaw += ((-58.0 - yaw) * off);
                pitch += ((((24.0 - (push * 6.0)) - pitch) * up) - (46.0 * knock));
                pitch += ((-5.0 - pitch) * off);
                roll += ((((jit * 1.5) * clash) - roll) * up);
                self.to(ARM_L, up, 34.0, 0.0, (-34.0 + (jit * 3.0)));
                self.to(FORE_L, up, -46.0, 0.0, 0.0);
                self.to(ARM_R, up, 34.0, 0.0, (34.0 + (jit * 3.0)));
                self.to(FORE_R, up, -46.0, 0.0, 0.0);
                self.to(LEG_L, up, (30.0 + (push * 16.0)), 0.0, -5.0);
                self.one(SHIN_L, up, 26.0);
                self.to(LEG_R, up, (6.0 - (push * 16.0)), 0.0, 6.0);
                self.one(SHIN_R, up, 44.0);
                self.to(HEAD, up, (-12.0 + (push * 5.0)), 0.0, (jit * 1.6));
                self.to(ARM_L, knock, -20.0, 0.0, -112.0);
                self.to(ARM_R, knock, -20.0, 0.0, 112.0);
                self.crossed(off);
                self.to(HEAD, off, -20.0, -22.0, 6.0);
                if (off > 0.4) {
                    eyes = (if (d > 136.0) { EYE_HALF } else { EYE_SHUT });
                    mouth = LIP_FLAT;
                } else if (knock > 0.3) {
                    eyes = EYE_WIDE;
                    mouth = LIP_YAWN;
                } else if (up > 0.3) {
                    eyes = EYE_FURY;
                    mouth = LIP_GRIN;
                }
            } else if (i.duel == DUEL_PRANK) {
                let mut blown: f64 = Self::smooth(((d - 96.0) / 30.0));
                let mut q: f64 = ((160.0 * Self::smooth(((d - 12.0) / 32.0))) * (1.0 - blown));
                let mut on: f64 =
                    ((Self::smooth((d / 8.0)) * Self::smooth(((176.0 - d) / 10.0))) * w);
                let mut far: f64 = (14.0 + (3.0 * f64::sin((blown * std::f64::consts::PI))));
                let mut sly: f64 =
                    ((Self::smooth((d / 6.0)) * (1.0 - Self::smooth(((d - 44.0) / 5.0)))) * w);
                let mut grab: f64 = ((Self::smooth(((d - 43.0) / 5.0))
                    * (1.0 - Self::smooth(((d - 70.0) / 5.0))))
                    * w);
                let mut tug: f64 = (f64::max(0.0, f64::sin(((d - 48.0) * 0.55))) * grab);
                let mut laugh: f64 = ((Self::smooth(((d - 70.0) / 5.0))
                    * (1.0 - Self::smooth(((d - 95.0) / 2.0))))
                    * w);
                let mut spin: f64 = ((Self::smooth(((d - 95.0) / 2.0))
                    * (1.0 - Self::smooth(((d - 124.0) / 4.0))))
                    * w);
                let mut dizzy: f64 = ((Self::smooth(((d - 125.0) / 4.0))
                    * (1.0 - Self::smooth(((d - 144.0) / 6.0))))
                    * w);
                let mut shout: f64 =
                    ((Self::smooth(((d - 146.0) / 6.0)) * Self::smooth(((176.0 - d) / 8.0))) * w);
                let mut step: f64 = f64::sin((d * 0.45));
                let mut h: f64 = f64::abs(f64::sin((d * 0.62)));
                x += (((far * f64::cos((q * D))) - x) * on);
                y += ((((((i.home[1] - ((f64::abs(step) * 0.8) * sly))
                    - (8.0 * f64::sin((blown * std::f64::consts::PI))))
                    - ((h * 0.5) * laugh))
                    - ((f64::abs(f64::sin((d * 0.5))) * 0.7) * shout))
                    - y)
                    * on);
                z += ((((i.home[2] + (far * f64::sin((q * D)))) + (tug * 1.2)) - z) * on);
                yaw += (((((180.0 - q) - yaw) * Self::smooth(((d - 3.0) / 9.0)))
                    * (1.0 - Self::smooth(((d - 126.0) / 10.0))))
                    * w);
                yaw += ((76.0 - yaw) * shout);
                pitch += (((((((20.0 * sly) - (8.0 * tug)) - ((12.0 - (h * 5.0)) * laugh))
                    + (12.0 * shout))
                    - pitch)
                    * on)
                    - ((720.0 * blown) * (if (d < 127.0) { 1.0 } else { 0.0 })));
                roll +=
                    (((((step * 6.0) * sly) + ((f64::sin((d * 0.4)) * 14.0) * dizzy)) - roll) * on);
                self.to(ARM_L, sly, (-88.0 + (step * 12.0)), 0.0, -14.0);
                self.to(FORE_L, sly, -62.0, 0.0, 0.0);
                self.to(ARM_R, sly, (-88.0 - (step * 12.0)), 0.0, 14.0);
                self.to(FORE_R, sly, -62.0, 0.0, 0.0);
                self.to(LEG_L, sly, (-44.0 + (step * 40.0)), 0.0, -4.0);
                self.one(SHIN_L, sly, 58.0);
                self.to(LEG_R, sly, (-44.0 - (step * 40.0)), 0.0, 4.0);
                self.one(SHIN_R, sly, 58.0);
                self.to(HEAD, sly, 2.0, (step * 8.0), 0.0);
                self.to(ARM_L, grab, (-104.0 + (tug * 30.0)), 0.0, 6.0);
                self.to(FORE_L, grab, (-6.0 - (tug * 46.0)), 0.0, 0.0);
                self.to(ARM_R, grab, (-104.0 + (tug * 30.0)), 0.0, -6.0);
                self.to(FORE_R, grab, (-6.0 - (tug * 46.0)), 0.0, 0.0);
                self.to(HEAD, grab, -10.0, 0.0, 0.0);
                self.to(ARM_L, laugh, -30.0, 0.0, 2.0);
                self.to(FORE_L, laugh, -34.0, 0.0, 66.0);
                self.to(ARM_R, laugh, -92.0, 0.0, -4.0);
                self.to(FORE_R, laugh, (-4.0 - (h * 10.0)), 0.0, 0.0);
                self.to(HEAD, laugh, (-14.0 - (h * 12.0)), 0.0, 7.0);
                self.to(ARM_L, spin, -20.0, 0.0, -112.0);
                self.to(FORE_L, spin, 0.0, 0.0, 0.0);
                self.to(ARM_R, spin, -20.0, 0.0, 112.0);
                self.to(FORE_R, spin, 0.0, 0.0, 0.0);
                self.to(LEG_L, spin, -40.0, 0.0, -26.0);
                self.to(LEG_R, spin, -40.0, 0.0, 26.0);
                self.to(
                    HEAD,
                    dizzy,
                    (f64::sin((d * 0.55)) * 18.0),
                    0.0,
                    (f64::cos((d * 0.55)) * 20.0),
                );
                self.to(ARM_L, dizzy, -6.0, 0.0, -40.0);
                self.to(ARM_R, dizzy, -6.0, 0.0, 40.0);
                self.akimbo(shout);
                self.to(
                    ARM_R,
                    shout,
                    (-146.0 + (f64::sin((d * 1.1)) * 26.0)),
                    0.0,
                    14.0,
                );
                self.to(FORE_R, shout, -58.0, 0.0, 0.0);
                self.to(HEAD, shout, (-8.0 + (h * 8.0)), 0.0, 0.0);
                if (shout > 0.4) {
                    eyes = EYE_FURY;
                    mouth = LIP_SHOUT;
                } else if ((dizzy > 0.4) || (spin > 0.4)) {
                    eyes = EYE_WIDE;
                    mouth = (if (dizzy > 0.4) { LIP_FLAT } else { LIP_YAWN });
                } else if (laugh > 0.4) {
                    eyes = EYE_GLEE;
                    mouth = (if (h > 0.4) { LIP_SHOUT } else { LIP_GRIN });
                } else if ((grab > 0.4) || (sly > 0.4)) {
                    eyes = (if (grab > 0.4) { EYE_OPEN } else { EYE_HALF });
                    mouth = (if (grab > 0.4) { LIP_GRIN } else { LIP_SMIRK });
                }
            } else if (i.duel == DUEL_CHASE) {
                let mut c: f64 = Self::clamp(((d - 20.0) / 88.0), 0.0, 1.0);
                let mut q: f64 = ((720.0 * Self::smooth(c)) - (86.0 * Self::env(c, 0.5, 0.35)));
                let mut on: f64 =
                    ((Self::smooth((d / 8.0)) * Self::smooth(((140.0 - d) / 10.0))) * w);
                let mut taunt: f64 =
                    ((Self::smooth((d / 6.0)) * (1.0 - Self::smooth(((d - 16.0) / 8.0)))) * w);
                let mut panic: f64 = ((Self::smooth(((c - 0.56) / 0.08))
                    * (1.0 - Self::smooth(((c - 0.9) / 0.1))))
                    * w);
                let mut flee: f64 = (((Self::smooth(((d - 16.0) / 8.0))
                    * (1.0 - Self::smooth(((d - 104.0) / 8.0))))
                    * w)
                    * (1.0 - panic));
                let mut pant: f64 =
                    ((Self::smooth(((d - 108.0) / 6.0)) * Self::smooth(((140.0 - d) / 10.0))) * w);
                let mut run: f64 = f64::sin((d * 1.2));
                let mut puff: f64 = f64::sin((d * 0.55));
                let mut h: f64 = f64::abs(f64::sin((d * 0.62)));
                x += (((13.8 * f64::cos((q * D))) - x) * on);
                y += ((((((i.home[1] - (1.6 * f64::sin((c * std::f64::consts::PI))))
                    + (f64::sin(((q * 2.0) * D)) * 1.1))
                    - ((h * 0.6) * taunt))
                    + ((puff * 0.3) * pant))
                    - y)
                    * on);
                z += (((i.home[2] + (13.8 * f64::sin((q * D)))) - z) * on);
                yaw += (((84.0 - yaw) * taunt)
                    + (if (c < 1.0) {
                        ((180.0 * panic) - q)
                    } else {
                        0.0
                    }));
                pitch += ((-62.0 - pitch) * flee);
                pitch += ((42.0 - pitch) * panic);
                pitch += (((24.0 + (puff * 4.0)) - pitch) * pant);
                roll += ((0.0 - roll) * on);
                self.to(ARM_L, taunt, -30.0, 0.0, 2.0);
                self.to(FORE_L, taunt, -34.0, 0.0, 66.0);
                self.to(ARM_R, taunt, -92.0, 0.0, -4.0);
                self.to(FORE_R, taunt, (-4.0 - (h * 12.0)), 0.0, 0.0);
                self.to(HEAD, taunt, (-12.0 - (h * 10.0)), 0.0, 7.0);
                self.to(ARM_L, flee, -190.0, 0.0, 66.0);
                self.to(FORE_L, flee, 0.0, 0.0, 112.0);
                self.to(ARM_R, flee, -190.0, 0.0, -66.0);
                self.to(FORE_R, flee, 0.0, 0.0, -112.0);
                self.to(LEG_L, flee, -34.0, 0.0, 4.0);
                self.one(SHIN_L, flee, 62.0);
                self.to(LEG_R, flee, -66.0, 0.0, -16.0);
                self.one(SHIN_R, flee, (70.0 + (puff * 14.0)));
                self.to(HEAD, flee, 34.0, 0.0, 0.0);
                self.to(ARM_L, panic, (-150.0 + (run * 34.0)), 0.0, -14.0);
                self.to(FORE_L, panic, -10.0, 0.0, 0.0);
                self.to(ARM_R, panic, (-150.0 - (run * 34.0)), 0.0, 14.0);
                self.to(FORE_R, panic, -10.0, 0.0, 0.0);
                self.to(LEG_L, panic, (-16.0 + (run * 52.0)), 0.0, -4.0);
                self.one(SHIN_L, panic, (50.0 - (run * 30.0)));
                self.to(LEG_R, panic, (-16.0 - (run * 52.0)), 0.0, 4.0);
                self.one(SHIN_R, panic, (50.0 + (run * 30.0)));
                self.to(HEAD, panic, -34.0, 0.0, (run * 4.0));
                self.to(ARM_L, pant, -36.0, 0.0, -8.0);
                self.to(FORE_L, pant, -14.0, 0.0, 0.0);
                self.to(ARM_R, pant, -36.0, 0.0, 8.0);
                self.to(FORE_R, pant, -14.0, 0.0, 0.0);
                self.to(HEAD, pant, (14.0 + (puff * 9.0)), 0.0, 0.0);
                if (pant > 0.4) {
                    eyes = EYE_HALF;
                    mouth = LIP_YAWN;
                } else if (panic > 0.4) {
                    eyes = EYE_WIDE;
                    mouth = LIP_SHOUT;
                } else if ((flee > 0.4) || (taunt > 0.4)) {
                    eyes = (if (flee > 0.4) { EYE_HALF } else { EYE_GLEE });
                    mouth = (if (flee > 0.4) { LIP_GRIN } else { LIP_SHOUT });
                }
            } else {
                let mut turned: f64 =
                    ((Self::smooth((d / 10.0)) * Self::smooth(((150.0 - d) / 12.0))) * w);
                let mut spy: f64 = (f64::max(
                    Self::env(((d - 68.0) / 15.0), 0.3, 0.3),
                    (Self::smooth(((d - 88.0) / 5.0)) * (1.0 - Self::smooth(((d - 105.0) / 2.0)))),
                ) * w);
                let mut jump: f64 = (Self::env(((d - 97.0) / 13.0), 0.25, 0.5) * w);
                let mut tap: f64 = (f64::max(0.0, f64::sin((d * 0.5))) * (1.0 - jump));
                x += ((i.home[0] - x) * turned);
                y += (((i.home[1] - (1.7 * jump)) - y) * turned);
                z += ((i.home[2] - z) * turned);
                yaw += ((-74.0 - yaw) * turned);
                pitch += ((-4.0 - pitch) * turned);
                roll += ((0.0 - roll) * turned);
                self.crossed(turned);
                self.to(
                    HEAD,
                    turned,
                    -17.0,
                    (if (d > 105.0) { -30.0 } else { -10.0 }),
                    5.0,
                );
                self.to(LEG_L, turned, -8.0, 0.0, -5.0);
                self.one(SHIN_L, turned, 12.0);
                self.to(LEG_R, turned, (-10.0 - (tap * 22.0)), 0.0, 6.0);
                self.one(SHIN_R, turned, (14.0 + (tap * 10.0)));
                self.to(HEAD, spy, -4.0, 76.0, -8.0);
                self.to(ARM_L, jump, -30.0, 0.0, -96.0);
                self.to(ARM_R, jump, -30.0, 0.0, 96.0);
                if (turned > 0.4) {
                    eyes = (if (jump > 0.3) {
                        EYE_WIDE
                    } else {
                        (if (spy > 0.4) { EYE_HALF } else { EYE_SHUT })
                    });
                    mouth = (if (jump > 0.3) { LIP_YAWN } else { LIP_FLAT });
                }
            }
        }
        if (self.dusk > 0.01) {
            let mut w: f64 = self.dusk;
            let mut q: f64 = f64::sin((age * 4.7));
            self.to(ARM_L, w, -28.0, 0.0, (-66.0 + (s1 * 5.0)));
            self.to(FORE_L, w, -46.0, 0.0, -22.0);
            self.to(ARM_R, w, -28.0, 0.0, (66.0 - (s1 * 5.0)));
            self.to(FORE_R, w, -46.0, 0.0, 22.0);
            self.to(HEAD, w, (-22.0 + (q * 2.0)), 0.0, 0.0);
            pitch += ((-8.0 - pitch) * w);
            yaw += ((0.0 - yaw) * w);
            x += ((q * 0.1) * w);
            y -= (2.2 * w);
            mouth = (if (f64::sin((age * 0.09)) > 0.2) {
                LIP_SHOUT
            } else {
                LIP_GRIN
            });
        }
        let mut slash: f64 = 0.0;
        if (i.swing > 0.01) {
            let mut w: f64 = i.swing;
            let mut r: f64 = (if (self.paw > 0) { w } else { 0.0 });
            let mut l: f64 = (if (self.paw > 0) { 0.0 } else { w });
            self.to(ARM_R, r, -112.0, 22.0, 0.0);
            self.to(FORE_R, r, -8.0, 0.0, 0.0);
            self.to(ARM_L, (r * 0.7), 18.0, 0.0, -30.0);
            self.to(ARM_L, l, -112.0, -22.0, 0.0);
            self.to(FORE_L, l, -8.0, 0.0, 0.0);
            self.to(ARM_R, (l * 0.7), 18.0, 0.0, 30.0);
            yaw += (34.0 * (if (l > 0.0) { (-l) } else { r }));
            pitch += (8.0 * w);
            slash = (if (self.paw > 0) { w } else { (-w) });
            if (w > 0.3) {
                eyes = (if (self.rage > 0.35) {
                    EYE_FURY
                } else {
                    EYE_OPEN
                });
                mouth = LIP_GRIN;
            }
        }
        if (self.sit > 0.001) {
            let mut w: f64 = Self::smooth(self.sit);
            let mut nap: f64 = self.sleep;
            let mut kick: f64 = ((f64::sin((age * 0.13)) * 16.0) * awake);
            let mut free: f64 = (if (self.act == ACT_NONE) {
                1.0
            } else {
                (1.0 - (Self::env(k, 0.18, 0.2) * g))
            });
            let mut nd: f64 = ((age / 84.0) % 1.0);
            let mut drop: f64 = (if (nd < 0.84) {
                Self::smooth((nd / 0.84))
            } else {
                (1.0 - Self::smooth(((nd - 0.84) / 0.05)))
            });
            self.to(LEG_L, w, -84.0, 0.0, -10.0);
            self.one(SHIN_L, w, (78.0 + kick));
            self.to(LEG_R, w, -124.0, 0.0, 12.0);
            self.one(SHIN_R, w, 128.0);
            self.to(ARM_L, (w * free), 36.0, 0.0, -16.0);
            self.to(FORE_L, (w * free), -8.0, 0.0, 0.0);
            self.to(ARM_R, (w * free), -72.0, 0.0, 14.0);
            self.to(FORE_R, (w * free), 8.0, 0.0, 0.0);
            self.crossed((w * nap));
            self.to(
                HEAD,
                (w * nap),
                (4.0 + (drop * 34.0)),
                6.0,
                (4.0 + (drop * 9.0)),
            );
            pitch += (((-4.0 + (nap * (6.0 + (drop * 5.0)))) - pitch) * w);
            yaw += (((-8.0 + (i.look_yaw * 0.1)) - yaw) * w);
            roll += ((0.0 - roll) * w);
            let mut up: f64 = (f64::sin((w * std::f64::consts::PI)) * 1.4);
            x += ((i.seat[0] - x) * w);
            y += (((i.seat[1] - y) * w) - up);
            z += ((i.seat[2] - z) * w);
            if ((self.act == ACT_NONE) && (w > 0.5)) {
                eyes = EYE_HALF;
                mouth = LIP_SMIRK;
            }
            if (nap > 0.4) {
                eyes = (if ((nd > 0.87) && (nd < 0.95)) {
                    EYE_HALF
                } else {
                    EYE_SHUT
                });
                mouth = (if ((nd > 0.3) && (nd < 0.84)) {
                    LIP_YAWN
                } else {
                    LIP_FLAT
                });
            }
        }
        let mut ouch: f64 = (age - self.hurt_t);
        if ((ouch >= 0.0) && (ouch < 64.0)) {
            let mut fl: f64 =
                (Self::env((ouch / 10.0), 0.2, 0.5) * (if (ouch < 10.0) { 1.0 } else { 0.0 }));
            let mut roar: f64 = ((Self::smooth(((ouch - 8.0) / 6.0))
                * Self::smooth(((64.0 - ouch) / 18.0)))
                * (1.0 - self.dusk));
            pitch += (-30.0 * fl);
            x += (1.2 * fl);
            z += (1.6 * fl);
            self.to(HEAD, fl, -16.0, 0.0, 14.0);
            self.to(
                ARM_R,
                roar,
                -30.0,
                0.0,
                (88.0 + (f64::sin((age * 1.3)) * 12.0)),
            );
            self.to(
                FORE_R,
                roar,
                -10.0,
                0.0,
                (78.0 - (f64::sin((age * 1.3)) * 26.0)),
            );
            self.to(
                HEAD,
                roar,
                (-14.0 + (f64::sin((age * 1.9)) * 5.0)),
                (i.look_yaw * 0.4),
                0.0,
            );
            yaw += ((0.0 - yaw) * roar);
            eyes = (if (fl > 0.2) { EYE_WIDE } else { EYE_FURY });
            mouth = (if (fl > 0.2) {
                LIP_YAWN
            } else {
                (if (roar > 0.35) { LIP_SHOUT } else { LIP_GRIN })
            });
        }
        if ((((age < self.shut_until) && (eyes != EYE_WIDE)) && (eyes != EYE_GLEE))
            && (ouch > 20.0))
        {
            eyes = EYE_SHUT;
        }
        self.put(ROT, pitch, yaw, roll);
        let mut reach: f64 = f64::hypot(x, z);
        let mut near: f64 = (7.0 * Self::clamp(((y + 12.4) / 2.0), 0.0, 1.0));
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
            let mut on: f64 = (if (i.duel > 0) { 11.0 } else { 0.0 });
            self.gust += ((Self::clamp(((-((vx1 * sy) + (vz1 * cy))) * on), -30.0, 46.0)
                - self.gust)
                * Self::ease(0.35, dt));
            self.drift += ((Self::clamp((((vx1 * cy) - (vz1 * sy)) * on), -30.0, 30.0)
                - self.drift)
                * Self::ease(0.35, dt));
        }
        self.ox = x;
        self.oz = z;
        let mut flip: f64 = (if (self.act == ACT_FLIP) {
            ((Self::env((k / 0.7), 0.2, 0.2) * (if (k < 0.7) { 1.0 } else { 0.0 })) * g)
        } else {
            0.0
        });
        let mut ta: f64 = Self::clamp(
            ((((((self.vz * 26.0) + (self.dash * 22.0)) + (self.fall * 34.0)) + (flip * 46.0))
                - (self.vy * 12.0))
                + self.gust),
            -34.0,
            62.0,
        );
        let mut tb: f64 = Self::clamp(
            ((((-self.vx) * 32.0) + (i.turn * 0.9)) + self.drift),
            -32.0,
            32.0,
        );
        {
            let mut left: f64 = dt;
            'l1: while (left > 0.0) {
                'l1_body: {
                    let mut h: f64 = f64::min(1.0, left);
                    self.cva += ((((ta - self.ca) * 0.18) - (self.cva * 0.24)) * h);
                    self.cvb += ((((tb - self.cb) * 0.18) - (self.cvb * 0.24)) * h);
                    self.ca += (self.cva * h);
                    self.cb += (self.cvb * h);
                }
                left -= 1.0;
            }
        }
        self.pose[(HAIR) as usize] = (((-self.ca) * 0.5) + (s1 * 2.0));
        self.pose[(HAIR + 1) as usize] = ((self.cb * 0.45) + (s2 * 1.6));
        self.pose[(BRISTLE) as usize] = (fury - (self.sleep * 0.7));
        let mut tw: f64 = ((age - self.ear_t) / 7.0);
        let mut twitch: f64 = (if ((tw >= 0.0) && (tw < 1.0)) {
            (f64::sin((tw * std::f64::consts::PI)) * 22.0)
        } else {
            0.0
        });
        let mut laid: f64 = (((fury * 34.0) + (self.sleep * 18.0)) + (self.dash * 20.0));
        self.pose[(EARS) as usize] = (laid + (if (self.ear_side > 0) { twitch } else { 0.0 }));
        self.pose[(EARS + 1) as usize] = (laid + (if (self.ear_side < 0) { twitch } else { 0.0 }));
        self.pose[(EYES) as usize] = f64::from(eyes);
        self.pose[(MOUTH) as usize] = f64::from(mouth);
        self.pose[(WING_AMP) as usize] = (((24.0 + (fury * 12.0))
            * (1.0 - (self.sit * (0.84 + (self.sleep * 0.1)))))
            * (1.0 - (self.loll * 0.45)));
        self.pose[(WING_BACK) as usize] =
            (((24.0 + (self.sit * 34.0)) + (self.dash * 22.0)) - (fury * 8.0));
        self.pose[(PHASE) as usize] = self.phase;
        self.pose[(RAGE) as usize] = fury;
        self.pose[(SLASH) as usize] = slash;
        let mut sw: f64 = Self::smooth(self.sit);
        let mut spun: f64 = (if (self.act == ACT_LASSO) {
            (Self::env(k, 0.2, 0.2) * g)
        } else {
            0.0
        });
        let mut glad: f64 = f64::max(
            self.dance,
            (if ((self.act == ACT_LAUGH) || (self.act == ACT_CALL)) {
                (Self::env(k, 0.2, 0.2) * g)
            } else {
                0.0
            }),
        );
        self.lasso += ((spun - self.lasso) * Self::ease(0.3, dt));
        for n in (0..TAILS) {
            let mut rise: f64 =
                (CALM_UP[(n) as usize] + (f64::sin(((age * 0.09) - (f64::from(n) * 0.7))) * 5.0));
            let mut out: f64 =
                (CALM_OUT[(n) as usize] + (f64::sin(((age * 0.07) - (f64::from(n) * 0.6))) * 9.0));
            rise += ((f64::sin(((age * 0.5) - (f64::from(n) * 0.8))) * 9.0) * glad);
            out += ((f64::cos(((age * 0.5) - (f64::from(n) * 0.8))) * 11.0) * glad);
            rise += (((FURY_UP[(n) as usize]
                + (f64::sin(((age * 0.8) - (f64::from(n) * 0.9))) * 6.0))
                - rise)
                * fury);
            out += (((FURY_OUT[(n) as usize]
                + (f64::sin(((age * 0.46) - (f64::from(n) * 0.7))) * 17.0))
                - out)
                * fury);
            rise += (((SEAT_UP[(n) as usize]
                + ((f64::sin(((age * 0.08) - (f64::from(n) * 0.7))) * 6.0) * awake))
                - rise)
                * sw);
            out += (((SEAT_OUT[(n) as usize]
                + ((f64::sin(((age * 0.06) - (f64::from(n) * 0.5))) * 8.0) * awake))
                - out)
                * sw);
            rise += (((if (n < 2) {
                f64::from((40 - (n * 26)))
            } else {
                (f64::cos(((age * 0.62) - (f64::from(n) * 0.3))) * 27.0)
            }) - rise)
                * self.lasso);
            out += (((if (n < 2) {
                f64::from((40 + (n * 20)))
            } else {
                (f64::sin(((age * 0.62) - (f64::from(n) * 0.3))) * 27.0)
            }) - out)
                * self.lasso);
            let mut lag: f64 = Self::ease(0.45, dt);
            self.whip_up[(n) as usize] += (((if (n == 0) {
                (((-self.ca) * 0.5) - (self.vy * 9.0))
            } else {
                self.whip_up[(n - 1) as usize]
            }) - self.whip_up[(n) as usize])
                * lag);
            self.whip_out[(n) as usize] += (((if (n == 0) {
                ((self.cb * 0.5) + (self.vx * 8.0))
            } else {
                self.whip_out[(n - 1) as usize]
            }) - self.whip_out[(n) as usize])
                * lag);
            self.pose[(TAIL + (n * 2)) as usize] = (rise + (self.whip_up[(n) as usize] * 0.5));
            self.pose[((TAIL + (n * 2)) + 1) as usize] =
                (out + (self.whip_out[(n) as usize] * 0.5));
        }
        self.fly(
            dt,
            age,
            i,
            (if (burst > 0.3) {
                1.2
            } else {
                (if (charge > 0.3) {
                    0.7
                } else {
                    (if (fury > 0.4) {
                        0.42
                    } else {
                        (if ((self.dash > 0.5) || (flip > 0.3)) {
                            0.4
                        } else {
                            (if i.eager {
                                0.09
                            } else {
                                ((0.045 * air) + 0.005)
                            })
                        })
                    })
                })
            }),
        );
    }

    pub fn crossed(&mut self, mut w: f64) {
        self.to(ARM_L, w, -40.0, 0.0, -6.0);
        self.to(FORE_L, w, -6.0, 0.0, 92.0);
        self.to(ARM_R, w, -54.0, 0.0, 8.0);
        self.to(FORE_R, w, -4.0, 0.0, -84.0);
    }

    pub fn akimbo(&mut self, mut w: f64) {
        self.to(ARM_L, w, 12.0, 0.0, -50.0);
        self.to(FORE_L, w, -8.0, 0.0, 98.0);
        self.to(ARM_R, w, 12.0, 0.0, 50.0);
        self.to(FORE_R, w, -8.0, 0.0, -98.0);
    }

    pub fn fly(&mut self, mut dt: f64, mut age: f64, mut i: &Senses, mut rate: f64) {
        let mut drag: f64 = f64::exp((-0.06 * dt));
        let mut spark: bool = ((((i.duel == DUEL_GLARE) && (i.duel_t > 14.0))
            && (i.duel_t < 90.0))
            && (i.duel_w > 0.5));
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
            self.motes[(o + 4) as usize] = ((self.motes[(o + 4) as usize] * drag)
                + ((if ((n % 2) == 0) { -0.006 } else { 0.004 }) * dt));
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
        self.dust = f64::min(
            8.0,
            (self.dust
                + ((if spark {
                    (if (i.duel_t > 84.0) { 1.6 } else { 0.6 })
                } else {
                    rate
                }) * dt)),
        );
        while (self.dust >= 1.0) {
            self.dust -= 1.0;
            let mut o: i32 = (self.mote * MOTE);
            let mut hot: f64 = (if ((self.mote % 2) == 0) { 1.0 } else { 0.0 });
            self.mote = ((self.mote + 1) % MOTES);
            let mut r1: f64 = (self.rnd() - 0.5);
            let mut r2: f64 = (self.rnd() - 0.5);
            let mut r3: f64 = (self.rnd() - 0.5);
            let mut wide: f64 = (5.4 + (self.pose[(RAGE) as usize] * 2.0));
            self.motes[(o) as usize] = (self.pose[(POS) as usize] + (r1 * wide));
            self.motes[(o + 1) as usize] = ((self.pose[(POS + 1) as usize] + (r2 * 5.0)) + 0.6);
            self.motes[(o + 2) as usize] = ((self.pose[(POS + 2) as usize] + 0.6) + (r3 * 3.4));
            self.motes[(o + 3) as usize] = (r1 * (0.05 + (self.pose[(RAGE) as usize] * 0.16)));
            self.motes[(o + 4) as usize] =
                ((if (hot > 0.0) { -0.05 } else { -0.01 }) - (self.pose[(RAGE) as usize] * 0.09));
            self.motes[(o + 5) as usize] = (r3 * (0.05 + (self.pose[(RAGE) as usize] * 0.12)));
            self.motes[(o + 6) as usize] = age;
            self.motes[(o + 7) as usize] = (16.0 + (self.rnd() * 18.0));
            self.motes[(o + 8) as usize] =
                ((if (hot > 0.0) { 0.42 } else { 0.5 }) + (self.rnd() * 0.4));
            if spark {
                self.motes[(o) as usize] = (((-f64::sin((i.duel_t * 0.17))) * 0.7) + (r1 * 0.8));
                self.motes[(o + 1) as usize] = ((self.pose[(POS + 1) as usize] - 2.9) + r2);
                self.motes[(o + 2) as usize] = (self.pose[(POS + 2) as usize] + r3);
                self.motes[(o + 3) as usize] = (r1 * 0.9);
                self.motes[(o + 4) as usize] = ((r2 * 0.8) - 0.08);
                self.motes[(o + 5) as usize] = (r3 * 0.9);
                self.motes[(o + 7) as usize] = (6.0 + (self.rnd() * 8.0));
            }
        }
    }

    pub fn tuft_x(&mut self, mut n: i32, mut age: f64) -> f64 {
        return (((self.pose[(HAIR) as usize] * TUFT[(n) as usize][2])
            - ((TUFT[(n) as usize][0] * 0.36) * self.pose[(BRISTLE) as usize]))
            + self.shake(n, age));
    }

    pub fn tuft_z(&mut self, mut n: i32, mut age: f64) -> f64 {
        return (((self.pose[(HAIR + 1) as usize] * TUFT[(n) as usize][2])
            - ((TUFT[(n) as usize][1] * 0.3) * self.pose[(BRISTLE) as usize]))
            + self.shake(n, age));
    }

    pub fn shake(&mut self, mut n: i32, mut age: f64) -> f64 {
        return ((f64::sin(((age * 2.6) + f64::from((n * 2)))) * 2.5)
            * f64::max(0.0, self.pose[(BRISTLE) as usize]));
    }

    pub fn bang(&mut self) -> f64 {
        return ((self.pose[(HAIR) as usize] * 0.4)
            - (f64::max(0.0, self.pose[(BRISTLE) as usize]) * 9.0));
    }

    pub fn wings(&mut self, mut age: f64, mut out: &mut dyn FnMut(f64, f64, f64, f64, f64)) {
        let mut r: f64 = (14.0 * D);
        let mut cr: f64 = f64::cos(r);
        let mut sr: f64 = f64::sin(r);
        let mut step: f64 = (10.5 / f64::from(SEGS));
        for side in ((-1)..=1).rev().step_by(2) {
            let mut x: f64 = 1.2;
            let mut y: f64 = -2.0;
            let mut z: f64 = 1.9;
            let mut ax: f64 = 0.0;
            let mut ay: f64 = 0.0;
            let mut az: f64 = 0.0;
            let mut bx: f64 = 0.0;
            let mut by: f64 = 0.0;
            let mut bz: f64 = 0.0;
            for n in (0..=SEGS) {
                let mut a: f64 = ((self.pose[(WING_BACK) as usize]
                    + ((f64::sin((self.pose[(PHASE) as usize] - (f64::from(n) * 0.5)))
                        * self.pose[(WING_AMP) as usize])
                        * (0.7 + (f64::from(n) * 0.16))))
                    * D);
                let mut ca: f64 = f64::cos(a);
                let mut sa: f64 = f64::sin(a);
                if (n > 0) {
                    x += ((step * ca) * cr);
                    y -= (step * sr);
                    z += ((step * sa) * cr);
                }
                let mut hx: f64 = (((sr * ca) * 9.5) / 2.0);
                let mut hy: f64 = ((cr * 9.5) / 2.0);
                let mut hz: f64 = (((sr * sa) * 9.5) / 2.0);
                let mut nax: f64 = (f64::from(side) * (x - hx));
                let mut nay: f64 = (y - hy);
                let mut naz: f64 = (z - hz);
                let mut nbx: f64 = (f64::from(side) * (x + hx));
                let mut nby: f64 = (y + hy);
                let mut nbz: f64 = (z + hz);
                if (n > 0) {
                    Self::quad(
                        out,
                        ax,
                        ay,
                        az,
                        nax,
                        nay,
                        naz,
                        nbx,
                        nby,
                        nbz,
                        bx,
                        by,
                        bz,
                        ((f64::from((n - 1)) * 96.0) / f64::from(SEGS)),
                        0.0,
                        ((f64::from(n) * 96.0) / f64::from(SEGS)),
                        72.0,
                    );
                }
                ax = nax;
                ay = nay;
                az = naz;
                bx = nbx;
                by = nby;
                bz = nbz;
            }
        }
    }

    pub fn burning(&mut self) -> bool {
        return ((self.pose[(RAGE) as usize] > 0.06)
            || (f64::abs(self.pose[(SLASH) as usize]) > 0.1));
    }

    pub fn fire(&mut self, mut age: f64, mut out: &mut dyn FnMut(f64, f64, f64, f64, f64)) {
        let mut heat: f64 = self.pose[(RAGE) as usize];
        let mut cut: f64 = self.pose[(SLASH) as usize];
        if (heat > 0.06) {
            for n in (0..FLAMES) {
                let mut a: f64 = (f64::from(((-24) + (n * 38))) * D);
                let mut c: f64 = f64::cos(a);
                let mut s: f64 = f64::sin(a);
                let mut f: f64 = f64::from(
                    ((((((f64::floor(((age * 0.45) + (f64::from(n) * 1.7)))) as i32) % 4) + 4)
                        % 4)
                        * 32),
                );
                let mut tall: f64 =
                    ((((24.0 + (f64::sin((f64::from(n) * 2.3)) * 6.0)) + (s * 7.0)) * heat)
                        * (0.82 + (0.18 * f64::sin(((age * 0.5) + (f64::from(n) * 1.9))))));
                let mut half: f64 = (4.6 + (heat * 1.6));
                let mut x: f64 = (c * 5.4);
                let mut y: f64 = (10.0 - (f64::max(0.0, s) * 9.0));
                let mut z: f64 = (2.0 + (s * 3.4));
                let mut tx: f64 = (x + ((c * tall) * 0.34));
                let mut tz: f64 = (z + ((f64::max(0.0, s) * tall) * 0.16));
                Self::quad(
                    out,
                    (tx - half),
                    (y - tall),
                    tz,
                    (tx + half),
                    (y - tall),
                    tz,
                    (x + half),
                    y,
                    z,
                    (x - half),
                    y,
                    z,
                    f,
                    78.0,
                    (f + 32.0),
                    126.0,
                );
                Self::quad(
                    out,
                    tx,
                    (y - tall),
                    (tz - half),
                    tx,
                    (y - tall),
                    (tz + half),
                    x,
                    y,
                    (z + half),
                    x,
                    y,
                    (z - half),
                    f,
                    78.0,
                    (f + 32.0),
                    126.0,
                );
            }
        }
        if ((cut > 0.1) || (cut < -0.1)) {
            let mut w: f64 = f64::abs(cut);
            let mut side: f64 = (if (cut > 0.0) { 1.0 } else { -1.0 });
            let mut half: f64 = (8.5 * w);
            let mut a: f64 = ((26.0 * D) * side);
            let mut c: f64 = (f64::cos(a) * half);
            let mut s: f64 = (f64::sin(a) * half);
            let mut x: f64 = (-2.0 * side);
            let mut y: f64 = -3.0;
            let mut z: f64 = (-9.0 - (w * 3.0));
            Self::quad(
                out,
                ((x - (side * c)) + s),
                ((y - (side * s)) - c),
                z,
                ((x + (side * c)) + s),
                ((y + (side * s)) - c),
                z,
                ((x + (side * c)) - s),
                ((y + (side * s)) + c),
                z,
                ((x - (side * c)) - s),
                ((y - (side * s)) + c),
                z,
                124.0,
                0.0,
                188.0,
                64.0,
            );
        }
    }

    pub fn quad(
        mut out: &mut dyn FnMut(f64, f64, f64, f64, f64),
        mut ax: f64,
        mut ay: f64,
        mut az: f64,
        mut bx: f64,
        mut by: f64,
        mut bz: f64,
        mut cx: f64,
        mut cy: f64,
        mut cz: f64,
        mut dx: f64,
        mut dy: f64,
        mut dz: f64,
        mut u0: f64,
        mut v0: f64,
        mut u1: f64,
        mut v1: f64,
    ) {
        let mut l: f64 = ((u0 + 0.5) / 256.0);
        let mut r: f64 = ((u1 - 0.5) / 256.0);
        let mut t: f64 = ((v0 + 0.5) / 128.0);
        let mut m: f64 = ((v1 - 0.5) / 128.0);
        out(ax, ay, az, l, t);
        out(bx, by, bz, r, t);
        out(cx, cy, cz, r, m);
        out(ax, ay, az, l, t);
        out(cx, cy, cz, r, m);
        out(dx, dy, dz, l, m);
    }

    pub fn dust(&mut self, mut age: f64, mut out: &mut dyn FnMut(f64, f64, f64, f64, f64)) {
        self.dust_3(age, out, SPOTS);
    }
}
