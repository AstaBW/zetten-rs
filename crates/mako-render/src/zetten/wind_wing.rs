//! Asas do Vento (`WindWing` do Java): uma vela de luz verde que ondula do ombro até a ponta, com lascas de cristal,
//! feixes de luz, brilhos e um pó que cai dela. Tudo aqui é luz: não recebe sombra.

use std::f64::consts::PI;

use glam::DVec3;

const D: f64 = PI / 180.0;
const COLS: usize = 10;
const ROWS: usize = 2;
type Edge = [[f64; 2]; 4];
const TOP: Edge = [[-0.5, 1.7], [8.0, -1.5], [14.5, 3.0], [15.5, 20.0]];
const LOW: Edge = [[-0.5, -5.8], [9.0, -14.0], [27.5, -9.5], [24.0, 14.5]];
/// Lascas de cristal: borda (0 cima, 1 baixo), u, ângulo, comprimento, meia largura.
const SHARDS: [[f64; 5]; 4] = [
    [1.0, 0.4, -100.0, 9.6, 0.8],
    [1.0, 0.66, -30.0, 9.0, 0.76],
    [0.0, 0.6, 138.0, 8.0, 0.68],
    [0.0, 0.9, 118.0, 6.0, 0.52],
];
const TWIGS: [[f64; 4]; 2] = [[0.34, 58.0, 0.5, 0.8], [0.52, -52.0, 0.42, 0.75]];
/// Feixes de luz: altura no pano (v) e na textura.
const BEAMS: [[f64; 2]; 4] = [[-0.12, 0.0], [0.45, 0.4], [1.0, 0.72], [1.5, 1.0]];

type Art = [f64; 4];
const ART_SAIL: Art = [0.01, 0.01, 0.99, 0.66];
const ART_HALO: Art = [0.02, 0.7, 0.22, 0.98];
const ART_BEAM: Art = [0.27, 0.7, 0.39, 0.98];
const ART_STAR: Art = [0.42, 0.7, 0.68, 0.96];
const ART_MOTE: Art = [0.7, 0.7, 0.8, 0.8];
const ART_LIT: Art = [0.83, 0.7, 0.9, 0.98];
const ART_DIM: Art = [0.92, 0.7, 0.99, 0.98];

/// Uma face no espaço da asa: cheia ou de luz, quanto aparece, os pontos e o lugar na textura (0 a 1).
#[derive(Debug, Clone, Copy)]
pub(super) struct Lit {
    pub soft: bool,
    pub alpha: f64,
    pub corners: [DVec3; 4],
    pub uv: [[f64; 2]; 4],
}

/// Uma coluna: centro, centro no desenho de descanso e o giro (cosseno e seno do lado e de subir).
#[derive(Debug, Clone, Copy, Default)]
struct Column {
    at: DVec3,
    rest: [f64; 2],
    side: (f64, f64),
    up: (f64, f64),
}

/// O momento da batida.
#[derive(Debug, Clone, Copy)]
pub(super) struct Gust {
    pub phase: f64,
    pub air: f64,
    pub walk: f64,
    pub drag: f64,
    /// Relógio das luzes, em segundos.
    pub clock: f64,
}

struct Builder {
    gust: Gust,
    amp: f64,
    columns: [Column; COLS + 1],
    out: Vec<Lit>,
}

fn lerp(a: f64, b: f64, t: f64) -> f64 {
    a + (b - a) * t
}

fn smooth(x: f64) -> f64 {
    let k = x.clamp(0.0, 1.0);
    k * k * (3.0 - 2.0 * k)
}

fn fract(x: f64) -> f64 {
    x - x.floor()
}

fn hash(a: f64, b: f64) -> f64 {
    fract((a * 12.9898 + b * 78.233).sin() * 43_758.545_3)
}

fn bezier(p: &Edge, u: f64, c: usize) -> f64 {
    let w = 1.0 - u;
    w * w * w * p[0][c]
        + 3.0 * w * w * u * p[1][c]
        + 3.0 * w * u * u * p[2][c]
        + u * u * u * p[3][c]
}

fn rest(u: f64, v: f64, axis: usize) -> f64 {
    lerp(bezier(&TOP, u, axis), bezier(&LOW, u, axis), v)
}

fn on(art: Art, s: f64, t: f64) -> [f64; 2] {
    [
        art[0] + (art[2] - art[0]) * s,
        art[1] + (art[3] - art[1]) * t,
    ]
}

/// Os quatro cantos do desenho.
fn whole(art: Art) -> [[f64; 2]; 4] {
    [(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)].map(|(s, t)| on(art, s, t))
}

/// Uma lâmina de cristal.
#[derive(Clone, Copy)]
struct Blade {
    u: f64,
    from: [f64; 2],
    degrees: f64,
    length: f64,
    half: f64,
    back: f64,
}

impl Builder {
    fn turn(&self, u: f64) -> f64 {
        let Gust {
            phase, air, drag, ..
        } = self.gust;
        let wave = phase.sin()
            + 0.7 * smooth(u / 0.6) * (phase - 1.1).sin()
            + 0.9 * smooth((u - 0.3) / 0.7) * (phase - 2.1).sin();
        lerp(27.0, 15.0, air) + drag * (1.0 + 0.6 * u) + self.amp * wave
    }

    fn lift(&self, u: f64) -> f64 {
        let Gust { phase, air, .. } = self.gust;
        lerp(-3.0, 4.0, air)
            + lerp(2.5, 8.0, air) * (phase - 0.4).sin()
            + u * lerp(3.5, 8.0, air) * (phase - 1.6).sin()
    }

    /// Cada coluna gira um pouco depois da anterior: a batida corre pelo pano até a ponta.
    fn bend(&mut self) {
        let mut at = DVec3::ZERO;
        let mut before = [0.0; 2];
        for i in 0..=COLS {
            let u = i as f64 / COLS as f64;
            let (sa, ca) = (self.turn(u) * D).sin_cos();
            let (sb, cb) = (self.lift(u) * D).sin_cos();
            let middle = [rest(u, 0.5, 0), rest(u, 0.5, 1)];
            let (dx, dy) = (middle[0] - before[0], middle[1] - before[1]);
            let out = cb * dx - sb * dy;
            at += DVec3::new(ca * out, sb * dx + cb * dy, sa * out);
            before = middle;
            self.columns[i] = Column {
                at,
                rest: middle,
                side: (ca, sa),
                up: (cb, sb),
            };
        }
    }

    /// O ponto (x, y) do desenho de descanso e `k` para trás, preso na altura `u` da asa.
    fn at(&self, u: f64, [x, y]: [f64; 2], k: f64) -> DVec3 {
        let f = (u * COLS as f64).max(0.0).min(COLS as f64 - 1e-9);
        let i = f as usize;
        let part = f - i as f64;
        let mut sum = DVec3::ZERO;
        for (column, weight) in [(self.columns[i], 1.0 - part), (self.columns[i + 1], part)] {
            let (rx, ry) = (x - column.rest[0], y - column.rest[1]);
            let (ca, sa) = column.side;
            let (cb, sb) = column.up;
            let (dx, dy) = (cb * rx - sb * ry, sb * rx + cb * ry);
            sum += weight * (column.at + DVec3::new(ca * dx - sa * k, dy, sa * dx + ca * k));
        }
        sum
    }

    /// O pano enche de ar no meio e a borda de baixo treme.
    fn belly(&self, u: f64, v: f64) -> f64 {
        let Gust { phase, air, .. } = self.gust;
        1.5 * (PI * (u * 1.15).min(1.0)).sin()
            * 4.0
            * v
            * (1.0 - v)
            * (1.0 + 0.5 * air * (phase - 0.9).cos())
            + (0.35 + 0.5 * air)
                * (v * v + 0.25)
                * smooth(u * 3.0)
                * (phase * 2.0 - 7.0 * u + 1.5 * v).sin()
    }

    fn cloth(&self, u: f64, v: f64, k: f64) -> DVec3 {
        let point = [rest(u, v, 0), rest(u, v, 1)];
        self.at(u, point, self.belly(u, v.clamp(0.0, 1.0)) + k)
    }

    fn quad(&mut self, alpha: Option<f64>, corners: [DVec3; 4], uv: [[f64; 2]; 4]) {
        self.out.push(Lit {
            soft: alpha.is_some(),
            alpha: alpha.unwrap_or(1.0),
            corners,
            uv,
        });
    }

    fn sail(&mut self) {
        for i in 0..COLS {
            for j in 0..ROWS {
                let spots = [(i, j), (i + 1, j), (i + 1, j + 1), (i, j + 1)]
                    .map(|(i, j)| (i as f64 / COLS as f64, j as f64 / ROWS as f64));
                let corners = spots.map(|(u, v)| self.cloth(u, v, 0.0));
                self.quad(None, corners, spots.map(|(u, v)| on(ART_SAIL, u, v)));
            }
        }
    }

    /// O brilho em volta: uma faixa para fora de cada borda, no plano do pano.
    fn halo(&mut self, breath: f64) {
        for (edge, v, side) in [(&TOP, 0.0, 1.0), (&LOW, 1.0, -1.0)] {
            let mut last = None;
            for i in 0..=COLS {
                let u = i as f64 / COLS as f64;
                let (u0, u1) = ((u - 0.02).max(0.0), (u + 0.02).min(1.0));
                let tx = bezier(edge, u1, 0) - bezier(edge, u0, 0);
                let ty = bezier(edge, u1, 1) - bezier(edge, u0, 1);
                let length = tx.hypot(ty);
                let length = if length == 0.0 { 1.0 } else { length };
                let r = 2.0 * smooth(u * 5.0 + 0.15) * smooth((1.02 - u) * 7.0) * side;
                let here = self.cloth(u, v, 0.0);
                let point = [
                    rest(u, v, 0) - ty / length * r,
                    rest(u, v, 1) + tx / length * r,
                ];
                let out = self.at(u, point, self.belly(u, v));
                if let Some((a, b)) = last {
                    self.quad(Some(breath), [a, here, out, b], whole(ART_HALO));
                }
                last = Some((here, out));
            }
        }
    }

    /// Um ponto da lâmina: `f` ao longo dela, `s` para o lado e `k` para trás.
    fn point(&self, blade: Blade, f: f64, s: f64, k: f64) -> DVec3 {
        let (dy, dx) = (blade.degrees * D).sin_cos();
        let point = [
            blade.from[0] + dx * blade.length * f - dy * blade.half * s,
            blade.from[1] + dy * blade.length * f + dx * blade.half * s,
        ];
        self.at(blade.u, point, k)
    }

    fn blade(&mut self, blade: Blade, big: bool, glow: f64) {
        let k = blade.back;
        let from = self.point(blade, 0.0, 0.0, k);
        let tip = self.point(blade, 1.0, 0.0, k);
        let lit = [
            on(ART_LIT, 0.0, 0.0),
            on(ART_LIT, 1.0, 0.68),
            on(ART_LIT, 0.0, 1.0),
            on(ART_LIT, 0.0, 1.0),
        ];
        let dim = [
            on(ART_DIM, 0.0, 0.0),
            on(ART_DIM, 0.0, 1.0),
            on(ART_DIM, 1.0, 0.68),
            on(ART_DIM, 1.0, 0.68),
        ];
        let sides = [
            self.point(blade, 0.68, 1.0, k),
            self.point(blade, 0.68, -1.0, k),
        ];
        self.quad(None, [from, sides[0], tip, tip], lit);
        self.quad(None, [from, tip, sides[1], sides[1]], dim);
        if !big {
            return;
        }
        // A maior tem volume: outra lâmina cruzada.
        let deep = blade.half * 0.8;
        let sides = [
            self.point(blade, 0.68, 0.0, k + deep),
            self.point(blade, 0.68, 0.0, k - deep),
        ];
        self.quad(None, [from, sides[0], tip, tip], lit);
        self.quad(None, [from, tip, sides[1], sides[1]], dim);
        if glow > 0.0 {
            let around = [
                from,
                self.point(blade, 0.55, 3.6, k),
                self.point(blade, 1.14, 0.0, k),
                self.point(blade, 0.55, -3.6, k),
            ];
            self.quad(Some(glow), around, whole(ART_MOTE));
        }
    }

    /// As lascas: uma maior e duas tortas saindo dela.
    fn shards(&mut self, glow: f64) {
        for (n, [edge, u, degrees, length, half]) in SHARDS.into_iter().enumerate() {
            let sway = 5.0 * (self.gust.phase - 1.8 * u - 1.2 + n as f64).sin();
            let degrees = degrees + sway;
            let (dy, dx) = (degrees * D).sin_cos();
            let from = [rest(u, edge, 0) - dx * 0.7, rest(u, edge, 1) - dy * 0.7];
            let blade = Blade {
                u,
                from,
                degrees,
                length,
                half,
                back: self.belly(u, edge),
            };
            self.blade(blade, true, glow);
            let flip = if n % 2 == 0 { 1.0 } else { -1.0 };
            for [at, turn, long, wide] in TWIGS {
                let twig = Blade {
                    from: [from[0] + dx * length * at, from[1] + dy * length * at],
                    degrees: degrees + turn * flip,
                    length: length * long,
                    half: half * wide,
                    ..blade
                };
                self.blade(twig, false, 0.0);
            }
        }
    }

    fn lights(&mut self) {
        let clock = self.gust.clock;
        // Feixes que correm devagar do ombro para a ponta, dos dois lados do pano.
        for i in 0..4 {
            let n = f64::from(i);
            let life = fract(clock * 0.11 + n / 4.0);
            let u = 0.06 + 0.7 * life;
            let alpha = (PI * life).sin() * (0.55 + 0.35 * (clock * 3.1 + n * 2.4).sin());
            let w = 0.012 + 0.014 * hash(n, 3.0);
            for side in [1.0, -1.0] {
                for pair in BEAMS.windows(2) {
                    let ([v0, t0], [v1, t1]) = (pair[0], pair[1]);
                    let k = 0.22 * side;
                    let corners = [
                        self.cloth(u - w, v0, k),
                        self.cloth(u + w, v0, k),
                        self.cloth(u + w, v1, k),
                        self.cloth(u - w, v1, k),
                    ];
                    let uv = [(0.0, t0), (1.0, t0), (1.0, t1), (0.0, t1)];
                    self.quad(Some(alpha), corners, uv.map(|(s, t)| on(ART_BEAM, s, t)));
                }
            }
        }
        // Brilhos que acendem e apagam no pano.
        for i in 0..8 {
            let n = f64::from(i);
            let beat = clock * (0.55 + 0.25 * hash(n, 1.0)) + hash(n, 2.0);
            let turn = beat.floor();
            let r = 1.5 * (PI * (beat - turn)).sin() * (0.6 + 0.6 * hash(n, turn + 5.0));
            let u = 0.08 + 0.7 * hash(n + 9.0, turn);
            let v = 0.08 + 0.84 * hash(n + 31.0, turn);
            let (x, y) = (rest(u, v, 0), rest(u, v, 1));
            let k = self.belly(u, v) + if i % 2 == 0 { -0.4 } else { 0.4 };
            let corners = [(-r, -r), (r, -r), (r, r), (-r, r)]
                .map(|(dx, dy)| self.at(u, [x + dx, y + dy], k));
            let uv = [(0.0, 1.0), (1.0, 1.0), (1.0, 0.0), (0.0, 0.0)];
            self.quad(Some(1.0), corners, uv.map(|(s, t)| on(ART_STAR, s, t)));
        }
        // Pó de luz caindo da borda de baixo.
        for i in 0..7 {
            let n = f64::from(i);
            let beat = clock * (0.3 + 0.12 * hash(n, 11.0)) + hash(n, 12.0);
            let turn = beat.floor();
            let life = beat - turn;
            let u = 0.12 + 0.8 * hash(n + 3.0, turn + 1.0);
            let r = 0.62 * (1.0 - 0.6 * life) * smooth(life * 8.0);
            let from = self.at(u, [rest(u, 1.0, 0), rest(u, 1.0, 1)], self.belly(u, 1.0));
            let at = from
                + DVec3::new(
                    1.2 * (clock * 1.3 + n * 2.0).sin() * life,
                    -0.4 - 10.0 * life,
                    3.0 * life,
                );
            let corners = [
                at - DVec3::Y * r,
                at + DVec3::X * r,
                at + DVec3::Y * r,
                at - DVec3::X * r,
            ];
            let uv = [(0.1, 0.1), (0.9, 0.1), (0.9, 0.9), (0.1, 0.9)];
            let alpha = 0.95 * (1.0 - life * life);
            self.quad(Some(alpha), corners, uv.map(|(s, t)| on(ART_MOTE, s, t)));
        }
    }
}

/// A asa direita neste momento.
pub(super) fn build(gust: Gust) -> Vec<Lit> {
    let mut builder = Builder {
        gust,
        amp: lerp(8.0, 21.0, gust.air) + gust.walk * 4.0,
        columns: [Column::default(); COLS + 1],
        out: Vec::with_capacity(160),
    };
    builder.bend();
    let breath = 0.86 + 0.14 * (gust.clock * 2.1).sin();
    builder.sail();
    builder.halo(breath);
    builder.shards(0.6 * breath);
    builder.lights();
    builder.out
}
