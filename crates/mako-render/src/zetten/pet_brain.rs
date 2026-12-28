//! O que a Bell e o Liebe sentem do dono e o relógio das brigas dos dois (`PetBrain.Senses` e `PetFeud` do Java).

/// O que o pet sente do dono neste quadro. Espaço do jogador: pixels, x para a esquerda dele, y para baixo, z para trás.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Senses {
    pub age: f64,
    /// Movimento do dono em pixels por tick, e o giro do corpo em graus por tick.
    pub side: f64,
    pub up: f64,
    pub fwd: f64,
    pub turn: f64,
    pub swing: f64,
    pub look_yaw: f64,
    pub look_pitch: f64,
    pub hurt: bool,
    pub dance: bool,
    pub dark: bool,
    pub low: bool,
    pub sneak: bool,
    pub sits: bool,
    pub eager: bool,
    pub duel: i32,
    pub duel_t: f64,
    pub duel_w: f64,
    pub hold: bool,
    pub gale: f64,
    pub gale_w: f64,
    pub book: [f64; 3],
    pub ride: [f64; 3],
    pub palm: [f64; 3],
    pub home: [f64; 3],
    pub seat: [f64; 3],
    pub lap: f64,
    first: [[f64; 3]; 2],
}

impl Senses {
    pub(crate) fn new(home: &[f64], seat: &[f64]) -> Self {
        let place = |from: &[f64]| std::array::from_fn(|i| from.get(i).copied().unwrap_or(0.0));
        let (home, seat): ([f64; 3], [f64; 3]) = (place(home), place(seat));
        Self {
            age: 0.0,
            side: 0.0,
            up: 0.0,
            fwd: 0.0,
            turn: 0.0,
            swing: 0.0,
            look_yaw: 0.0,
            look_pitch: 0.0,
            hurt: false,
            dance: false,
            dark: false,
            low: false,
            sneak: false,
            sits: false,
            eager: false,
            duel: 0,
            duel_t: 0.0,
            duel_w: 0.0,
            hold: false,
            gale: 0.0,
            gale_w: 0.0,
            book: [0.0; 3],
            ride: [0.0; 3],
            palm: [0.0; 3],
            home,
            seat,
            lap: home[0],
            first: [home, seat],
        }
    }

    /// Copia o que o dono faz; `mirrored` é como sente quem mora no ombro direito. O lugar e a cena continuam os dele.
    pub(crate) fn feel(&mut self, owner: &Owner, mirrored: bool) {
        let flip = if mirrored { -1.0 } else { 1.0 };
        self.age = owner.age;
        self.side = owner.side * flip;
        self.up = owner.up;
        self.fwd = owner.fwd;
        self.turn = owner.turn * flip;
        self.swing = owner.swing;
        self.look_yaw = owner.look_yaw * flip;
        self.look_pitch = owner.look_pitch;
        self.hurt = owner.hurt;
        self.low = owner.low;
        self.sneak = owner.sneak;
        self.eager = owner.eager;
        self.sits = !owner.eager && !owner.sneak;
        for (at, first) in [
            (&mut self.home, self.first[0]),
            (&mut self.seat, self.first[1]),
        ] {
            at[0] = first[0] + owner.shoulder.0;
            at[1] = first[1] + owner.shoulder.1;
        }
        self.lap = self.home[0];
    }

    /// Sem rival por perto.
    pub(crate) fn alone(&mut self) {
        self.duel = 0;
        self.duel_t = 0.0;
        self.duel_w = 0.0;
        self.hold = false;
    }
}

/// O dono, para os dois pets.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Owner {
    pub age: f64,
    pub side: f64,
    pub up: f64,
    pub fwd: f64,
    pub turn: f64,
    pub swing: f64,
    pub look_yaw: f64,
    pub look_pitch: f64,
    pub hurt: bool,
    pub low: bool,
    pub sneak: bool,
    /// Com uma tela aberta ele se mostra mais.
    pub eager: bool,
    /// Fazendo um emote.
    pub dance: bool,
    /// Afastamento (braço fino) e altura (armadura, agachado) do ombro.
    pub shoulder: (f64, f64),
}

impl Owner {
    fn busy(&self) -> bool {
        self.side.abs() + self.up.abs() + self.fwd.abs() > 4.2
            || self.swing > 0.01
            || self.hurt
            || self.dance
            || self.sneak
            || self.low
    }
}

/// Quanto dura cada cena (ticks) e o trecho em que eles cruzam a cabeça do dono: nele a cena só acelera.
const LEN: [f64; 5] = [0.0, 150.0, 176.0, 140.0, 150.0];
const CROSS_FROM: [f64; 5] = [0.0, 0.0, 10.0, 18.0, 0.0];
const CROSS_TO: [f64; 5] = [0.0, 0.0, 128.0, 110.0, 0.0];

/// As brigas da Bell com o Liebe: escolhe a cena, espera os dois ficarem livres e larga quando o dono corre ou apanha.
#[derive(Debug, Clone)]
pub struct Feud {
    seed: i32,
    before: usize,
    born: bool,
    hold: bool,
    nap: bool,
    last: f64,
    next_at: f64,
    pub(crate) scene: usize,
    t: f64,
    w: f64,
}

impl Feud {
    pub(crate) fn new(seed: i32) -> Self {
        Self {
            seed,
            before: 0,
            born: false,
            hold: false,
            nap: false,
            last: 0.0,
            next_at: 0.0,
            scene: 0,
            t: 0.0,
            w: 0.0,
        }
    }

    fn rnd(&mut self) -> f64 {
        self.seed = self.seed.wrapping_mul(1_103_515_245).wrapping_add(12_345);
        f64::from((self.seed as u32 >> 16) & 0x7fff) / 32_768.0
    }

    /// Anda `dt` ticks. `sat`: um deles está sentado; `free`: os dois estão livres.
    pub(crate) fn step(&mut self, dt: f64, owner: &Owner, sat: bool, free: bool) {
        let age = owner.age;
        let busy = owner.busy();
        if !self.born || age < self.last - 2.0 {
            *self = Self {
                born: true,
                next_at: age + 70.0,
                ..Self::new(self.seed)
            };
        }
        self.last = age;
        if self.scene == 0 {
            if busy {
                self.hold = false;
                self.next_at = self.next_at.max(age + 50.0);
            } else if sat && !self.nap {
                self.next_at = self.next_at.max(age + 200.0 + self.rnd() * 260.0);
            } else if age >= self.next_at {
                self.hold = true;
            }
            self.nap = sat;
            if self.hold && free {
                let mut scene = if self.before == 0 {
                    1
                } else {
                    1 + (self.rnd() * 4.0) as usize
                };
                if scene == self.before {
                    scene = scene % 4 + 1;
                }
                (self.scene, self.before) = (scene, scene);
                (self.t, self.w) = (0.0, 1.0);
            }
        } else {
            let far = self.t > CROSS_FROM[self.scene] && self.t < CROSS_TO[self.scene];
            self.t += dt * if busy && far { 3.0 } else { 1.0 };
            let change = if busy && !far { -0.14 } else { 0.2 };
            self.w = (self.w + change * dt).clamp(0.0, 1.0);
            if self.t >= LEN[self.scene] || self.w <= 0.0 {
                self.scene = 0;
                (self.t, self.w) = (0.0, 0.0);
                self.hold = false;
                let (least, more) = if owner.eager {
                    (50.0, 50.0)
                } else {
                    (220.0, 240.0)
                };
                self.next_at = age + least + self.rnd() * more;
            }
        }
    }

    pub(crate) fn tell(&self, senses: &mut Senses) {
        senses.duel = self.scene as i32;
        senses.duel_t = self.t;
        senses.duel_w = self.w;
        senses.hold = self.hold;
    }
}
