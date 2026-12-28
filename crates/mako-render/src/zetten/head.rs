//! Bandanas, chifres, auréola e orelhas (`HeadbandLayer` do Java).

use glam::{Mat4, Vec3};

use super::{Dice, Mover3, PIXEL, PetModel, Piece, PieceKind, art, on_sheet, wrapped};

/// Metade da largura da faixa: por fora da segunda camada da skin.
const HALF: f32 = 4.65;
const TOP: f32 = -7.3;
const BOTTOM: f32 = -5.1;

/// Cada chifre é uma fileira de blocos que diminuem: x, y, z e tamanho, do lado esquerdo do jogador.
const HORN: [[f32; 4]; 8] = [
    [3.0, -8.4, -1.0, 2.0],
    [3.8, -9.4, -1.0, 1.8],
    [4.5, -10.5, -0.8, 1.55],
    [4.9, -11.7, -0.6, 1.3],
    [4.8, -12.9, -0.4, 1.05],
    [4.3, -13.9, -0.2, 0.85],
    [3.7, -14.6, 0.0, 0.65],
    [3.1, -15.1, 0.1, 0.45],
];

/// Uma caixa com um pedaço de textura (u0, u1, v0, v1) por lado: frente, direita, trás, esquerda, cima e baixo.
fn cube(
    out: &mut Vec<Piece>,
    from: Vec3,
    to: Vec3,
    sides: [[f32; 4]; 6],
    image: impl Fn([f32; 2]) -> [f32; 2],
) {
    let (a, b) = (from, to);
    let p = Vec3::new;
    let faces = [
        (
            [
                p(b.x, a.y, a.z),
                p(a.x, a.y, a.z),
                p(a.x, b.y, a.z),
                p(b.x, b.y, a.z),
            ],
            Vec3::NEG_Z,
        ),
        (
            [
                p(a.x, a.y, a.z),
                p(a.x, a.y, b.z),
                p(a.x, b.y, b.z),
                p(a.x, b.y, a.z),
            ],
            Vec3::NEG_X,
        ),
        (
            [
                p(a.x, a.y, b.z),
                p(b.x, a.y, b.z),
                p(b.x, b.y, b.z),
                p(a.x, b.y, b.z),
            ],
            Vec3::Z,
        ),
        (
            [
                p(b.x, a.y, b.z),
                p(b.x, a.y, a.z),
                p(b.x, b.y, a.z),
                p(b.x, b.y, b.z),
            ],
            Vec3::X,
        ),
        (
            [
                p(b.x, a.y, b.z),
                p(a.x, a.y, b.z),
                p(a.x, a.y, a.z),
                p(b.x, a.y, a.z),
            ],
            Vec3::NEG_Y,
        ),
        (
            [
                p(b.x, b.y, a.z),
                p(a.x, b.y, a.z),
                p(a.x, b.y, b.z),
                p(b.x, b.y, b.z),
            ],
            Vec3::Y,
        ),
    ];
    for ((corners, normal), [u0, u1, v0, v1]) in faces.into_iter().zip(sides) {
        out.push(Piece {
            corners: corners.map(|corner| corner * PIXEL),
            normal,
            uv: [[u1, v0], [u0, v0], [u0, v1], [u1, v1]].map(&image),
            ..Piece::new(PieceKind::Head)
        });
    }
}

/// O lugar da bandana na folha, o tamanho de um quadro e a largura de cada lado, em pixels.
fn band(id: &str) -> Option<([u32; 4], [u32; 2], f32, bool)> {
    match id {
        "headband_jesus" => Some((art::HEADBAND, [1296, 80], 320.0, false)),
        "headband_zetten" => Some((art::HEADBAND_ZETTEN, [1296, 80], 320.0, false)),
        "headband_akuma" => Some((art::HEADBAND_AKUMA, [1040, 64], 256.0, true)),
        _ => None,
    }
}

/// Uma faixa em volta da testa, com as duas pontas do nó caindo atrás.
pub(super) fn headband(out: &mut Vec<Piece>, id: &str) {
    let Some((place, [width, height], face, animated)) = band(id) else {
        return;
    };
    let image = |[u, v]: [f32; 2]| on_sheet(place, if art::lies(place) { [v, u] } else { [u, v] });
    let (w, h) = (width as f32, height as f32);
    let inside = if animated { 0.5 } else { 0.0 };
    let (v0, v1) = (inside / h, (h - inside) / h);
    let side = |n: f32| {
        [
            (face * n + inside) / w,
            (face * (n + 1.0) - inside) / w,
            v0,
            v1,
        ]
    };
    let cloth = [(face * 4.0 + 2.0) / w, (w - 2.0) / w, v0, v1];
    let sides = [side(0.0), side(1.0), side(2.0), side(3.0), cloth, cloth];
    let (from, to) = (Vec3::new(-HALF, TOP, -HALF), Vec3::new(HALF, BOTTOM, HALF));
    cube(out, from, to, sides, image);
    for side in [-1.0, 1.0] {
        let (top, bottom, half) = (side * 0.9, side * 2.1, 0.65);
        let (near, far) = (HALF + 0.05, HALF + 1.1);
        let corners = [
            Vec3::new(top - half, -6.6, near),
            Vec3::new(top + half, -6.6, near),
            Vec3::new(bottom + half, -2.2, far),
            Vec3::new(bottom - half, -2.2, far),
        ];
        let [u0, u1, ..] = cloth;
        out.push(Piece {
            corners: corners.map(|corner| corner * PIXEL),
            normal: Vec3::Z,
            uv: [[u0, v0], [u1, v0], [u1, v1], [u0, v1]].map(image),
            ..Piece::new(PieceKind::Head)
        });
    }
}

pub(super) fn horns(out: &mut Vec<Piece>) {
    let image = |uv| on_sheet(art::HORNS, uv);
    let third = |n: f32| [n / 3.0, (n + 1.0) / 3.0, 0.0, 1.0];
    let sides = [
        third(1.0),
        third(1.0),
        third(1.0),
        third(1.0),
        third(0.0),
        third(2.0),
    ];
    for side in [-1.0, 1.0] {
        for [x, y, z, size] in HORN {
            let (at, half) = (Vec3::new(side * x, y, z), Vec3::splat(size / 2.0));
            cube(out, at - half, at + half, sides, image);
        }
    }
}

/// Os modelos de cabeça usam meio pixel por unidade.
fn half_size() -> Mat4 {
    Mat4::from_scale(Vec3::splat(0.5 * PIXEL))
}

/// Flutua subindo e descendo devagar, levemente inclinada.
pub(super) fn halo(out: &mut Vec<Piece>, model: Option<&mut PetModel>, age: f64) {
    let Some(model) = model else { return };
    model.reset();
    model.rotate(
        "halo",
        7.0 + (age * 0.05).sin() * 3.0,
        0.0,
        (age * 0.037).sin() * 3.0,
    );
    let up = (age * 0.08).sin() as f32 * 0.35 * PIXEL;
    let matrix = Mat4::from_translation(Vec3::new(0.0, up, 0.0)) * half_size();
    model.draw(out, PieceKind::Head, matrix, art::HALO);
}

/// As orelhas de coelho: uma mola que reage ao dono andar, pular e virar a cabeça.
#[derive(Debug, Clone, Default)]
pub(super) struct Ears {
    dice: Dice,
    born: bool,
    front: f32,
    front_speed: f32,
    side: f32,
    side_speed: f32,
    pitch: f32,
    yaw: f32,
    next_twitch: f64,
    twitch_at: f64,
    twitch_left: bool,
}

impl Ears {
    pub(super) fn step(&mut self, ticks: f64, age: f64, mover: &Mover3) {
        let head = mover.body_yaw + mover.head_yaw;
        if !self.born {
            self.born = true;
            (self.pitch, self.yaw) = (mover.head_pitch, head);
            (self.next_twitch, self.twitch_at) = (age + 60.0, age - 100.0);
        }
        if ticks <= 0.0 {
            return;
        }
        let (_, forward) = mover.flow();
        let up = mover.velocity.y as f32 * 16.0;
        let pitch = mover.head_pitch - self.pitch;
        let yaw = wrapped(head - self.yaw);
        (self.pitch, self.yaw) = (mover.head_pitch, head);
        self.front_speed += (-pitch * 0.35).clamp(-8.0, 8.0);
        self.side_speed += (-yaw * 0.25).clamp(-8.0, 8.0);
        let wanted = (-forward as f32 * 4.0 - up * 5.0).clamp(-30.0, 20.0);
        let mut left = ticks as f32;
        while left > 0.0 {
            let h = left.min(1.0);
            self.front_speed += ((wanted - self.front) * 0.12 - self.front_speed * 0.22) * h;
            self.side_speed += (-self.side * 0.12 - self.side_speed * 0.22) * h;
            self.front += self.front_speed * h;
            self.side += self.side_speed * h;
            left -= 1.0;
        }
        self.front = self.front.clamp(-40.0, 35.0);
        self.side = self.side.clamp(-30.0, 30.0);
        if age >= self.next_twitch {
            self.twitch_at = age;
            self.twitch_left = self.dice.roll() < 0.5;
            self.next_twitch = age + 60.0 + f64::from(self.dice.roll()) * 80.0;
        }
    }

    pub(super) fn draw(&self, out: &mut Vec<Piece>, model: Option<&mut PetModel>, age: f64) {
        let Some(model) = model else { return };
        let since = (age - self.twitch_at) / 7.0;
        let twitch = if (0.0..1.0).contains(&since) {
            (since * std::f64::consts::PI).sin() * 16.0
        } else {
            0.0
        };
        let (left, right) = if self.twitch_left {
            (twitch, 0.0)
        } else {
            (0.0, twitch)
        };
        let breath = (age * 0.06).sin() * 2.0;
        let (a, b) = (f64::from(self.front), f64::from(self.side));
        model.reset();
        model.rotate(
            "ear_l1",
            -8.0 + a * 0.4 + breath,
            0.0,
            12.0 + b * 0.4 + left,
        );
        model.rotate("ear_l2", -6.0 + a * 0.7, 0.0, b * 0.5);
        model.rotate("ear_l3", a * 0.6, 0.0, b * 0.4);
        model.rotate(
            "ear_r1",
            -8.0 + a * 0.4 + breath,
            0.0,
            -14.0 + b * 0.4 - right,
        );
        model.rotate("ear_r2", 38.0 + a * 0.5, 0.0, -6.0 + b * 0.5);
        model.rotate("ear_r3", a * 0.6, 0.0, b * 0.4);
        model.draw(out, PieceKind::Head, half_size(), art::EARS);
    }
}
