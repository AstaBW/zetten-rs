//! Cotovelo e joelho: dobra no meio uma peça reta do boneco, cortada no plano do meio da dobra como dois canos em
//! esquadria. A mesma conta do `Joint` do ZETTEN em Java.
//!
//! Entra e sai uma lista de quadriláteros de [`STRIDE`] números: 4 vértices (x, y, z, u, v) e a normal.

use glam::Vec3;

use crate::player_model::SkinBox;

pub const STRIDE: usize = 23;
/// Dobra máxima (radianos): mais que isso o corte passaria da ponta da peça.
const MAX: f64 = 2.2;
/// De que ponto da textura sai a sobra do lado de fora: um quarto de pixel antes do meio.
const EDGE: f64 = 0.25;

type Corner = [f64; 5];

#[derive(Debug, Clone, Default)]
pub struct Joint {
    pub out: Vec<f64>,
    centre: [f64; 3],
    axis: [f64; 2],
    cos: f64,
    sin: f64,
    /// Altura do corte: y = slope[0]·x + slope[1]·z na metade de cima (o contrário na de baixo).
    slope: [f64; 2],
}

impl Joint {
    /// Começa um braço ou perna do jogador.
    pub(crate) fn start(&mut self, limb: SkinBox, [x, z]: [f32; 2]) {
        let middle = (limb.origin + limb.size / 2.0).as_dvec3();
        self.begin(middle.x, middle.y, middle.z, f64::from(x), f64::from(z));
    }

    /// Junta uma face do jogador, com os cantos e a imagem em pixels.
    pub(crate) fn face(&mut self, corners: [Vec3; 4], uv: [[f32; 2]; 4], normal: Vec3) {
        let mut quad = [0.0; STRIDE];
        for (i, (corner, [u, v])) in corners.iter().zip(uv).enumerate() {
            let point = [corner.x, corner.y, corner.z, u, v].map(f64::from);
            quad[i * 5..i * 5 + 5].copy_from_slice(&point);
        }
        quad[20..].copy_from_slice(&normal.as_dvec3().to_array());
        self.add(&quad, 0);
    }

    /// Começa uma peça: o meio dela e quanto dobra (vetor de rotação, em X e em Z).
    pub fn begin(&mut self, x: f64, y: f64, z: f64, bend_x: f64, bend_z: f64) {
        self.out.clear();
        self.centre = [x, y, z];
        let angle = bend_x.hypot(bend_z);
        self.axis = if angle < 1e-6 {
            [1.0, 0.0]
        } else {
            [bend_x / angle, bend_z / angle]
        };
        let angle = angle.min(MAX);
        (self.sin, self.cos) = angle.sin_cos();
        let half = (angle / 2.0).tan();
        self.slope = [self.axis[1] * half, -self.axis[0] * half];
    }

    /// Junta à peça um quadrilátero da lista `q`, a partir da posição `at`.
    pub fn add(&mut self, q: &[f64], at: i32) {
        let q = &q[at as usize..];
        let corners = self.corners(q);
        let top = corners.iter().fold(f64::MAX, |v, c| v.min(c[1]));
        let bottom = corners.iter().fold(f64::MIN, |v, c| v.max(c[1]));
        let normal = [q[20], q[21], q[22]];
        self.half(&corners, normal, 1.0, top, bottom);
        self.half(&corners, normal, -1.0, -bottom, -top);
    }

    /// Só a sobra do lado de fora da junta, para uma face que já vem cortada em pixels. A face vai do meio da peça até a
    /// ponta do outro lado; `side` 1 = sobra da metade de cima, -1 = da de baixo.
    pub fn fill(&mut self, q: &[f64], side: f64) {
        let corners = self.corners(q);
        let cut = clip(&clip(&corners, -side, [0.0; 2]), side, self.slope);
        self.emit(&cut, [q[20], q[21], q[22]], side);
    }

    fn corners(&self, q: &[f64]) -> Vec<Corner> {
        q[..20]
            .chunks_exact(5)
            .map(|c| {
                [
                    c[0] - self.centre[0],
                    c[1] - self.centre[1],
                    c[2] - self.centre[2],
                    c[3],
                    c[4],
                ]
            })
            .collect()
    }

    /// Uma metade: side 1 = de cima (y até o corte), -1 = de baixo. near/far = começo e fim da face nesse sentido.
    fn half(&mut self, face: &[Corner], normal: [f64; 3], side: f64, near: f64, far: f64) {
        if near >= -1e-4 {
            return; // a face inteira é da outra metade
        }
        let cut = clip(&clip(face, side, [0.0; 2]), side, self.slope);
        self.emit(&cut, normal, side);
        if far <= 1e-4 {
            return;
        }
        // Do meio até o corte (só do lado de fora da junta): repete a última linha
        let mut cut = clip(&clip(face, -side, [0.0; 2]), side, self.slope);
        if cut.len() < 3 {
            return;
        }
        // quanto a textura anda por pixel de altura: por uma quina em pé da face
        let mut step = [0.0; 2];
        for i in 0..4 {
            let (a, b) = (face[i], face[(i + 1) % 4]);
            let dy = b[1] - a[1];
            if dy.abs() < 1e-4 || (b[0] - a[0]).abs() > 1e-3 || (b[2] - a[2]).abs() > 1e-3 {
                continue;
            }
            step = [(b[3] - a[3]) / dy, (b[4] - a[4]) / dy];
            break;
        }
        for c in &mut cut {
            let back = c[1] + side * EDGE;
            c[3] -= step[0] * back;
            c[4] -= step[1] * back;
        }
        self.emit(&cut, normal, side);
    }

    fn emit(&mut self, face: &[Corner], normal: [f64; 3], side: f64) {
        if face.len() < 3 {
            return;
        }
        let turned = |v: [f64; 3]| if side < 0.0 { self.turn(v) } else { v };
        let normal = turned(normal);
        let points: Vec<Corner> = face
            .iter()
            .map(|c| {
                let [x, y, z] = turned([c[0], c[1], c[2]]);
                [
                    x + self.centre[0],
                    y + self.centre[1],
                    z + self.centre[2],
                    c[3],
                    c[4],
                ]
            })
            .collect();
        // leque de quadriláteros (o último repete um vértice quando sobra um triângulo)
        for i in (1..points.len() - 1).step_by(2) {
            for k in [0, i, i + 1, (i + 2).min(points.len() - 1)] {
                self.out.extend(points[k]);
            }
            self.out.extend(normal);
        }
    }

    /// Gira em volta do eixo da junta (Rodrigues; o eixo não tem Y).
    fn turn(&self, [x, y, z]: [f64; 3]) -> [f64; 3] {
        let [ax, az] = self.axis;
        let dot = (ax * x + az * z) * (1.0 - self.cos);
        [
            x * self.cos - az * y * self.sin + ax * dot,
            y * self.cos + (az * x - ax * z) * self.sin,
            z * self.cos + ax * y * self.sin + az * dot,
        ]
    }
}

/// Fica com o pedaço de `p` em que side·y <= k[0]·x + k[1]·z.
fn clip(p: &[Corner], side: f64, k: [f64; 2]) -> Vec<Corner> {
    let away = |c: &Corner| side * c[1] - k[0] * c[0] - k[1] * c[2];
    let mut out = Vec::with_capacity(8);
    for (i, a) in p.iter().enumerate() {
        let b = &p[(i + 1) % p.len()];
        let (d, e) = (away(a), away(b));
        if d <= 0.0 {
            out.push(*a);
        }
        if d < 0.0 && e > 0.0 || d > 0.0 && e < 0.0 {
            let t = d / (d - e);
            out.push(std::array::from_fn(|i| a[i] + (b[i] - a[i]) * t));
        }
    }
    out
}
