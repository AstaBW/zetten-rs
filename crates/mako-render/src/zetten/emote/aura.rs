//! O Monstro da Aura (`AuraLayer` do Java): a escada sem fim, o gigante com a skin do jogador no fundo, os riscos e as
//! luzinhas. Tudo fica de pé e no chão, mesmo com o jogador inclinado e na escada.

use std::f64::consts::PI;

use glam::{Mat4, Vec3};

use super::emotes::{self, Emotes};
use super::{Emote, PIXEL, Paint, Way};

const GROUND: f64 = 1.5078 * 16.0;
const GIANT: f32 = 3.0;
const SIDE: f64 = 25.0;
const BACK: f64 = 5.0;
const NECK: f64 = 41.0;
const TURN: f32 = 48.0;
const RISE: f64 = emotes::STAIR_RISE;
const RUN: f64 = emotes::STAIR_RUN;
/// Meia largura da escada.
const HALF: f64 = 14.0;

type Point = [f64; 3];
type Rgb = [f64; 3];

fn smooth(x: f64) -> f64 {
    Emotes::smooth(x)
}

fn rnd(i: i32, salt: i32) -> f64 {
    let v = (f64::from(i) * 12.9898 + f64::from(salt) * 78.233).sin() * 43758.5453;
    f64::from((v - v.floor()) as f32)
}

/// Uma face com uma transparência em cada canto, pelos dois lados.
fn quad(out: &mut Vec<Paint>, way: Way, corners: [Point; 4], alpha: [f64; 4], color: Rgb) {
    let [r, g, b] = color.map(|c| c.clamp(0.0, 1.0) as f32);
    out.push(Paint {
        way,
        still: true,
        corners: corners.map(|[x, y, z]| Vec3::new(x as f32, y as f32, z as f32) * PIXEL),
        colors: alpha.map(|a| [r, g, b, a.clamp(0.0, 1.0) as f32]),
        uv: None,
    });
}

fn rect(out: &mut Vec<Paint>, way: Way, corners: [Point; 4], alpha: f64, color: Rgb) {
    quad(out, way, corners, [alpha; 4], color);
}

fn spark(out: &mut Vec<Paint>, way: Way, [x, y, z]: Point, s: f64, alpha: f64, color: Rgb) {
    if alpha <= 0.01 || s <= 0.02 {
        return;
    }
    let (up, low) = ([x, y - s * 1.6, z], [x, y + s * 1.6, z]);
    rect(
        out,
        way,
        [[x - s, y, z], up, [x + s, y, z], low],
        alpha,
        color,
    );
    rect(
        out,
        way,
        [[x, y, z - s], up, [x, y, z + s], low],
        alpha,
        color,
    );
}

/// Monta tudo e devolve a força do contorno aceso do corpo.
pub(super) fn build(out: &mut Vec<Paint>, t: f64, weight: f64, slim: bool, front: f64) -> f32 {
    let flash = Emotes::flash_at(t) * weight;
    let mut giant = [0.0; emotes::G_SIZE as usize];
    Emotes::giant_at(t, &mut giant);
    giant[emotes::G_SHOW as usize] *= weight;
    let mut stairs = [0.0; 3];
    Emotes::stairs_at(t, &mut stairs);
    stairs[2] *= weight;
    let show = giant[emotes::G_SHOW as usize];
    if show > 0.01 {
        draw_giant(out, &giant, flash, slim);
    }
    if stairs[2] > 0.01 {
        draw_stairs(out, t, stairs, flash, front);
    }
    lines(out, t, show, flash);
    (show * 0.55 + flash * 0.4) as f32
}

// ------------------------------------------------------------------ o gigante

fn draw_giant(out: &mut Vec<Paint>, g: &[f64], flash: f64, slim: bool) {
    let show = g[emotes::G_SHOW as usize];
    let up = GROUND - NECK - g[emotes::G_BOB as usize] + (1.0 - show) * 10.0;
    let place = Mat4::from_translation(Vec3::new(SIDE as f32, up as f32, BACK as f32) * PIXEL);
    // De frente para a câmera do emote.
    let facing = place * Mat4::from_rotation_y((180.0 + Emote::Aura.camera_yaw()).to_radians());
    let from = out.len();
    disc(
        out,
        23.0,
        58.0 + 6.0 * flash,
        [0.03, 0.2, 0.13],
        show * 0.72,
    );
    let bright = [0.14 + 0.06 * flash, 0.8 + 0.2 * flash, 0.25];
    disc(
        out,
        22.5,
        46.0 + 14.0 * flash,
        bright,
        show * (0.5 + 0.5 * flash),
    );
    for paint in &mut out[from..] {
        paint.corners = paint.corners.map(|c| facing.transform_point3(c));
    }
    let body =
        place * Mat4::from_rotation_y(TURN.to_radians()) * Mat4::from_scale(Vec3::splat(GIANT));
    let glow = [0.36, 1.0, 0.3];
    // O contorno aceso e, por cima, o corpo na luz verde do fundo.
    bust(
        out,
        body,
        g,
        (0.42, show * (0.75 + 0.25 * flash)),
        glow,
        None,
        slim,
    );
    let clothes = [0.36 + 0.2 * flash, 0.82 + 0.18 * flash, 0.42 + 0.1 * flash];
    bust(
        out,
        body,
        g,
        (0.0, show),
        clothes,
        Some([0.86, 1.0, 0.66]),
        slim,
    );
}

fn bust(
    out: &mut Vec<Paint>,
    root: Mat4,
    g: &[f64],
    (inflate, alpha): (f64, f64),
    body: Rgb,
    head: Option<Rgb>,
    slim: bool,
) {
    let clothed = head.is_some();
    let of = |index: i32| g[index as usize];
    let arm = if slim { 3.0 } else { 4.0 };
    let torso = |uv, inflate| Cube {
        at: [-4.0, 0.0, -2.0],
        size: [8.0, 12.0, 4.0],
        uv,
        inflate,
        clothed,
    };
    torso([16.0, 16.0], inflate).fading(out, root, alpha, body);
    if clothed {
        torso([16.0, 32.0], 0.25).fading(out, root, alpha, body);
    }
    for side in [-1.0, 1.0] {
        let right = side < 0.0;
        let shoulder = if slim { 2.5 } else { 2.0 };
        let m = root
            * Mat4::from_translation(Vec3::new(side as f32 * 5.0, shoulder, 0.0) * PIXEL)
            * Mat4::from_rotation_z((-side * 0.16) as f32)
            * Mat4::from_rotation_x((side * of(emotes::G_ARM)) as f32);
        let limb = |uv, inflate| Cube {
            at: [if right { 1.0 - arm } else { -1.0 }, -2.0, -2.0],
            size: [arm, 12.0, 4.0],
            uv,
            inflate,
            clothed,
        };
        let skin = if right { [40.0, 16.0] } else { [32.0, 48.0] };
        limb(skin, inflate).fading(out, m, alpha, body);
        if clothed {
            let sleeve = if right { [40.0, 32.0] } else { [48.0, 48.0] };
            limb(sleeve, 0.25).fading(out, m, alpha, body);
        }
    }
    let m = root
        * Mat4::from_translation(Vec3::NEG_Z * PIXEL)
        * Mat4::from_rotation_z(of(emotes::G_HEAD_Z) as f32)
        * Mat4::from_rotation_y(of(emotes::G_HEAD_Y) as f32)
        * Mat4::from_rotation_x(of(emotes::G_HEAD_X) as f32);
    let skull = |uv, inflate| Cube {
        at: [-4.0, -8.0, -4.0],
        size: [8.0; 3],
        uv,
        inflate,
        clothed,
    };
    // O contorno da cabeça passa por fora do cabelo.
    let grow = if clothed { inflate } else { inflate + 0.3 };
    let color = head.unwrap_or(body);
    skull([0.0, 0.0], grow).draw(out, m, (0.0, 8.0), [alpha; 2], color);
    if clothed {
        skull([32.0, 0.0], 0.5).draw(out, m, (0.0, 8.0), [alpha; 2], color);
    }
}

/// Uma caixa da skin, com cor em cada canto.
struct Cube {
    at: Point,
    size: Point,
    uv: [f64; 2],
    inflate: f64,
    /// Com a skin; sem ela é o contorno.
    clothed: bool,
}

impl Cube {
    /// Peça que some para baixo (o corpo e os braços do gigante).
    fn fading(&self, out: &mut Vec<Paint>, m: Mat4, alpha: f64, color: Rgb) {
        self.draw(out, m, (0.0, 4.0), [alpha; 2], color);
        self.draw(out, m, (4.0, 11.0), [alpha, 0.0], color);
    }

    /// As linhas de `rows` da caixa, com a transparência indo da primeira para a última.
    fn draw(
        &self,
        out: &mut Vec<Paint>,
        m: Mat4,
        (y0, y1): (f64, f64),
        [a0, a1]: [f64; 2],
        color: Rgb,
    ) {
        let ([x, y, z], [w, h, d], [u, v], grow) = (self.at, self.size, self.uv, self.inflate);
        let (xa, xb) = (x - grow, x + w + grow);
        let (za, zb) = (z - grow, z + d + grow);
        let row = |at: f64| y - grow + (h + 2.0 * grow) * at / h;
        let (ya, yb) = (row(y0), row(y1));
        let (va, vb) = (v + d + y0, v + d + y1);
        let way = match (self.clothed, a0 == a1) {
            (false, _) => Way::Halo,
            (true, true) => Way::Skin,
            (true, false) => Way::Fading,
        };
        let mut face = |corners: [Point; 4], uv: [[f64; 2]; 4], alpha: [f64; 4], light: f64| {
            let [r, g, b] = color.map(|c| (c * light).clamp(0.0, 1.0) as f32);
            out.push(Paint {
                way,
                still: true,
                corners: corners.map(|[x, y, z]| {
                    m.transform_point3(Vec3::new(x as f32, y as f32, z as f32) * PIXEL)
                }),
                colors: alpha.map(|a| [r, g, b, a.clamp(0.0, 1.0) as f32]),
                uv: self.clothed.then(|| uv.map(|[u, v]| [u as f32, v as f32])),
            });
        };
        let fade = [a0, a1, a1, a0];
        for ([x0, z0], [x1, z1], u0, u1, light) in [
            ([xa, za], [xb, za], u + d, u + d + w, 1.0),
            (
                [xb, zb],
                [xa, zb],
                u + 2.0 * d + w,
                u + 2.0 * d + 2.0 * w,
                0.7,
            ),
            ([xa, zb], [xa, za], u, u + d, 0.8),
            ([xb, za], [xb, zb], u + d + w, u + 2.0 * d + w, 0.8),
        ] {
            face(
                [[x0, ya, z0], [x0, yb, z0], [x1, yb, z1], [x1, ya, z1]],
                [[u0, va], [u0, vb], [u1, vb], [u1, va]],
                fade,
                light,
            );
        }
        if y0 == 0.0 {
            face(
                [[xa, ya, zb], [xa, ya, za], [xb, ya, za], [xb, ya, zb]],
                [
                    [u + d, v],
                    [u + d, v + d],
                    [u + d + w, v + d],
                    [u + d + w, v],
                ],
                [a0; 4],
                1.0,
            );
        }
        if y1 == h {
            let (left, right) = (u + d + w, u + d + 2.0 * w);
            face(
                [[xa, yb, za], [xa, yb, zb], [xb, yb, zb], [xb, yb, za]],
                [[left, v + d], [left, v], [right, v], [right, v + d]],
                [a1; 4],
                0.6,
            );
        }
    }
}

/// Um clarão redondo atrás do gigante, cortado no chão.
fn disc(out: &mut Vec<Paint>, z: f64, radius: f64, color: Rgb, alpha: f64) {
    const CENTRE: f64 = -8.0;
    const SLICES: i32 = 32;
    const MID: f64 = 0.55;
    let at = |i: i32, k: f64| {
        let (sin, cos) = (f64::from(i) * PI * 2.0 / f64::from(SLICES)).sin_cos();
        [
            cos * radius * k,
            (CENTRE + sin * radius * 1.05 * k).min(NECK - 1.0),
            z,
        ]
    };
    let near = alpha * 0.8;
    for i in 0..SLICES {
        let (a, b) = (at(i, MID), at(i + 1, MID));
        let middle = [0.0, CENTRE, z];
        quad(
            out,
            Way::Soft,
            [middle, a, b, b],
            [alpha, near, near, near],
            color,
        );
        quad(
            out,
            Way::Soft,
            [a, at(i, 1.0), at(i + 1, 1.0), b],
            [near, 0.0, 0.0, near],
            color,
        );
    }
}

// ------------------------------------------------------------------ a escada

fn since_step(t: f64, step: i32) -> f64 {
    let at = emotes::FIRST_STEP + f64::from(step) * emotes::STEP_TIME;
    if step >= 0 && at < emotes::CLIMB_END {
        t - at
    } else {
        -1.0
    }
}

fn draw_stairs(out: &mut Vec<Paint>, t: f64, s: [f64; 3], flash: f64, front: f64) {
    let first = (s[0].floor() as i32 - 2).max(0);
    let last = s[0].floor() as i32 + 7;
    // Primeiro os degraus escuros; depois as bordas e a luz de quem acabou de ser pisado.
    for pass in 0..2 {
        for k in first..=last {
            let d = f64::from(k) - s[0]; // degraus à frente do jogador
            let mut a = s[2] * (1.0 - smooth((d - 3.4) / 2.2)) * smooth((d + 2.3) / 0.8);
            a *= 1.0 - 0.88 * front * smooth((d - 0.4) / 0.8);
            if a <= 0.01 {
                continue;
            }
            let fall = (-0.75 - d).max(0.0); // ficou para trás: solta e cai
            let ahead = (d - 3.0).max(0.0); // lá na frente ainda está chegando
            let top = GROUND - s[1] - d * RISE + fall * fall * 7.0 - ahead * ahead * 1.2;
            let (z, age) = (-d * RUN, since_step(t, k));
            let hot = if age < 0.0 { 0.0 } else { (-age * 4.5).exp() };
            if pass == 0 {
                stair(out, top, z, a, hot, flash);
            } else {
                edges(out, top, z, a, hot, flash);
                if (0.0..0.5).contains(&age) {
                    burst(out, k, top, z, age, s[2]);
                }
            }
        }
    }
}

fn stair(out: &mut Vec<Paint>, top: f64, z: f64, a: f64, hot: f64, flash: f64) {
    let bottom = top + RISE + 1.0;
    let (za, zb) = (z - RUN / 2.0, z + RUN / 2.0);
    let glow = (hot * 0.75 + flash * 0.25).min(1.0);
    let sg = 0.05 + 0.12 * flash;
    let (l, r) = (-HALF, HALF);
    let tread = [0.03 + 0.15 * glow, 0.09 + 0.8 * glow, 0.07 + 0.3 * glow];
    let (riser, wall) = ([0.02, sg, 0.04], [0.015, sg * 0.8, 0.03]);
    let faces = [
        (
            [[l, top, za], [r, top, za], [r, top, zb], [l, top, zb]],
            tread,
        ),
        (
            [[l, top, zb], [r, top, zb], [r, bottom, zb], [l, bottom, zb]],
            riser,
        ),
        (
            [[l, top, za], [l, top, zb], [l, bottom, zb], [l, bottom, za]],
            wall,
        ),
        (
            [[r, top, za], [r, top, zb], [r, bottom, zb], [r, bottom, za]],
            wall,
        ),
        (
            [[l, top, za], [r, top, za], [r, bottom, za], [l, bottom, za]],
            riser,
        ),
        (
            [
                [l, bottom, za],
                [r, bottom, za],
                [r, bottom, zb],
                [l, bottom, zb],
            ],
            [0.01, 0.03, 0.02],
        ),
    ];
    for (corners, color) in faces {
        rect(out, Way::Solid, corners, a, color);
    }
}

fn edges(out: &mut Vec<Paint>, top: f64, z: f64, a: f64, hot: f64, flash: f64) {
    const GREEN: Rgb = [0.3, 1.0, 0.35];
    let (za, zb) = (z - RUN / 2.0, z + RUN / 2.0);
    let e = 0.45 + 0.35 * hot;
    let l = a * (0.75 + 0.5 * hot + 0.4 * flash).min(1.0);
    let (low, lip, out_z) = (top + RISE, top - 0.05, zb + 0.05);
    let mut line = |corners| rect(out, Way::Add, corners, l, GREEN);
    for side in [-1.0, 1.0] {
        let x = side * (HALF + 0.06);
        line([
            [x, top, za],
            [x, top, zb],
            [x, top + e, zb],
            [x, top + e, za],
        ]);
        line([
            [x, top, zb],
            [x, low, zb],
            [x, low, zb - e],
            [x, top, zb - e],
        ]);
    }
    line([
        [-HALF, lip, zb],
        [HALF, lip, zb],
        [HALF, lip, zb - e],
        [-HALF, lip, zb - e],
    ]);
    line([
        [-HALF, top, out_z],
        [HALF, top, out_z],
        [HALF, top + e, out_z],
        [-HALF, top + e, out_z],
    ]);
}

fn burst(out: &mut Vec<Paint>, step: i32, top: f64, z: f64, age: f64, show: f64) {
    let k = age / 0.5;
    let away = 1.0 - (1.0 - k) * (1.0 - k);
    let foot = if step % 2 == 0 { -2.0 } else { 2.0 };
    for i in 0..14 {
        let id = i + step * 14;
        let (sin, cos) = (rnd(id, 1) * PI * 2.0).sin_cos();
        let reach = 3.0 + 11.0 * rnd(id, 2);
        let up = 2.0 + 9.0 * rnd(id, 3);
        let at = [
            foot + cos * reach * away,
            top - 0.6 - up * (PI * (k * 0.8 + 0.1).min(1.0)).sin(),
            z + sin * reach * away,
        ];
        let size = (0.5 + 0.7 * rnd(i, 4)) * (1.0 - k);
        spark(
            out,
            Way::Add,
            at,
            size,
            show * (1.0 - k * k),
            [0.2, 1.0, 0.4],
        );
    }
}

// ------------------------------------------------------------------ riscos e luzinhas

fn lines(out: &mut Vec<Paint>, t: f64, show: f64, flash: f64) {
    if show <= 0.01 {
        return;
    }
    for pass in 0..2 {
        for i in 0..40 {
            let black = i % 4 == 0;
            if black != (pass == 0) {
                continue;
            }
            let life = 0.45 + 0.5 * rnd(i, 1);
            let turn = t / life + rnd(i, 2);
            let k = turn - turn.floor();
            let id = i + turn.floor() as i32 * 41; // cada volta nasce em outro lugar
            let (sin, cos) = (rnd(id, 3) * PI * 2.0).sin_cos();
            let r = 9.0 + 34.0 * rnd(id, 4);
            let (x, z) = (cos * r + 6.0, sin * r - 4.0);
            let y = GROUND - 66.0 + 46.0 * rnd(id, 6) + 26.0 * k;
            let bottom = GROUND.min(y + 14.0 + 34.0 * rnd(id, 5));
            if bottom <= y {
                continue;
            }
            let strong = if black { 0.55 } else { 0.75 + 0.25 * flash };
            let a = show * (PI * k).sin() * strong;
            let color = if black {
                [0.01, 0.05, 0.03]
            } else {
                [0.45, 1.0, 0.4]
            };
            let tip = [x, y, z];
            for [dx, dz] in [[0.22, 0.0], [0.0, 0.22]] {
                let feet = [[x - dx, bottom, z - dz], [x + dx, bottom, z + dz]];
                quad(
                    out,
                    Way::Soft,
                    [feet[0], feet[1], tip, tip],
                    [a, a, 0.0, 0.0],
                    color,
                );
            }
        }
    }
    for i in 0..24 {
        let turn = t / (1.3 + rnd(i, 7)) + rnd(i, 8);
        let k = turn - turn.floor();
        let (sin, cos) = (rnd(i, 9) * PI * 2.0 + k * 0.8).sin_cos();
        let r = 10.0 + 24.0 * rnd(i, 10);
        let up = GROUND - 1.0 - k * (34.0 + 20.0 * rnd(i, 11));
        let size = (0.4 + 0.5 * rnd(i, 12)) * (1.0 - k);
        let alpha = show * (k * 6.0).min(1.0) * 0.9;
        spark(
            out,
            Way::Soft,
            [cos * r + 4.0, up, sin * r],
            size,
            alpha,
            [0.45, 1.0, 0.35],
        );
    }
}
