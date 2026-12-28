//! 3D skin layers built by a Peakstone mod (`player_skin_mesh` permission).
//!
//! The mod turns a skin's pixels into small boxes, once per skin. Here they become faces in each part's model space,
//! with the faces nobody can see removed: a face pressed against another box's opposite face, and a face pointing
//! into the part's base box. Each face shows one skin pixel, so the mesh uses the skin's own texture slot and the
//! normal entity pipeline. A part with at least one box draws the mesh instead of its flat outer layer.

use std::collections::HashMap;

use glam::Vec3;

use mako_world::SkinModel;

use crate::player_model::{PartKind, skin_boxes};

/// Sixteenths of a skin pixel per pixel, the unit of the mod's boxes.
pub const SUBPIXELS: i32 = 16;
/// Players farther than this from the camera, in blocks, show the flat outer layer instead.
pub const MESH_DISTANCE: f32 = 24.0;
/// Most boxes one skin may have.
pub const MAX_BOXES: usize = 4096;

/// One box from the mod: part, minimum corner and size in sixteenths of a pixel, and the skin pixel it shows.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MeshBox {
    pub part: PartKind,
    pub min: [i32; 3],
    pub size: [u32; 3],
    pub texel: [u8; 2],
}

/// One visible face, in the part's model space (pixels).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct MeshFace {
    pub part: PartKind,
    pub corners: [Vec3; 4],
    pub normal: Vec3,
    /// O primeiro pixel da skin que a face mostra.
    pub texel: [u8; 2],
    /// O lugar da skin em cada canto, em pixels.
    pub uv: [[f32; 2]; 4],
}

/// Quanto a imagem para antes da borda de uma face juntada, para nunca pegar o pixel vizinho.
const UV_INSET: f32 = 0.05;
/// Quanto uma face juntada passa da própria borda, em pixels: fecha a fresta com as vizinhas menores.
const SEAM: f32 = 0.01;

/// Um pedaço liso da malha: um ou mais pixels da skin em fila, no mesmo plano e virados para o mesmo lado.
#[derive(Debug, Clone, Copy)]
struct Patch {
    part: u8,
    axis: u8,
    positive: bool,
    plane: i32,
    /// Começo e fim em cada um dos dois eixos do plano.
    span: [[i32; 2]; 2],
    cells: [i32; 2],
    texel: [i32; 2],
    /// Para onde a imagem anda a cada pixel, em cada eixo; zero quando o pedaço tem um pixel só ali.
    step: [[i32; 2]; 2],
}

impl Patch {
    fn side(&self) -> (u8, u8, bool, i32) {
        (self.part, self.axis, self.positive, self.plane)
    }

    /// Junta `next` no fim deste pedaço, se a imagem continuar certinha de um para o outro.
    fn join(&mut self, next: &Patch, along: usize) -> bool {
        let across = 1 - along;
        let cell = (self.span[along][1] - self.span[along][0]) / self.cells[along];
        let last = |k: usize| self.texel[k] + self.step[along][k] * (self.cells[along] - 1);
        let step = [next.texel[0] - last(0), next.texel[1] - last(1)];
        let fits = self.side() == next.side()
            && self.span[across] == next.span[across]
            && self.span[along][1] == next.span[along][0]
            && next.cells[along] == 1
            && next.span[along][1] - next.span[along][0] == cell
            && self.cells[across] == next.cells[across]
            && self.step[across] == next.step[across]
            && step[0].abs() + step[1].abs() == 1
            && (self.cells[along] == 1 || step == self.step[along])
            && step[0] * self.step[across][0] + step[1] * self.step[across][1] == 0;
        if fits {
            self.span[along][1] = next.span[along][1];
            self.cells[along] += 1;
            self.step[along] = step;
        }
        fits
    }

    fn face(&self, part: PartKind) -> MeshFace {
        let axis = usize::from(self.axis);
        let [a, b] = plane_axes(axis);
        let grow = if self.cells == [1, 1] { 0.0 } else { SEAM };
        let at = |units: i32| units as f32 / SUBPIXELS as f32;
        let (mut lo, mut hi) = (Vec3::splat(at(self.plane)), Vec3::splat(at(self.plane)));
        for (k, axis) in [a, b].into_iter().enumerate() {
            lo[axis] = at(self.span[k][0]) - grow;
            hi[axis] = at(self.span[k][1]) + grow;
        }
        let order = match axis {
            2 => 0,
            0 => 2,
            _ => 4,
        };
        let corners = box_corners(lo, hi)[order + usize::from(self.positive)];
        let uv = corners.map(|corner| {
            let far = [corner[a] == hi[a], corner[b] == hi[b]];
            let walk = [0, 1].map(|k| {
                if far[k] {
                    self.cells[k] as f32 - 0.5 - UV_INSET
                } else {
                    UV_INSET - 0.5
                }
            });
            [0, 1].map(|c| {
                self.texel[c] as f32
                    + 0.5
                    + self.step[0][c] as f32 * walk[0]
                    + self.step[1][c] as f32 * walk[1]
            })
        });
        let mut normal = Vec3::ZERO;
        normal[axis] = if self.positive { 1.0 } else { -1.0 };
        MeshFace {
            part,
            corners,
            normal,
            texel: self.texel.map(|t| t as u8),
            uv,
        }
    }
}

/// Junta os pixels vizinhos: a aparência é a mesma com muito menos faces por jogador.
fn merge(mut patches: Vec<Patch>) -> Vec<Patch> {
    for along in [0, 1] {
        let across = 1 - along;
        patches.sort_by_key(|p| (p.side(), p.span[across], p.span[along]));
        let mut out: Vec<Patch> = Vec::with_capacity(patches.len());
        for patch in patches {
            if !out.last_mut().is_some_and(|last| last.join(&patch, along)) {
                out.push(patch);
            }
        }
        patches = out;
    }
    patches
}

/// The faces of one skin for one model (classic or slim).
#[derive(Debug, Clone, Default, PartialEq)]
pub struct SkinMesh {
    faces: Vec<MeshFace>,
    /// Onde começam as faces de cada parte, na ordem de `PARTS`, e o fim da última.
    starts: [usize; 7],
    parts: u8,
}

fn part_bit(part: PartKind) -> u8 {
    1 << match part {
        PartKind::Head => 0,
        PartKind::Body => 1,
        PartKind::RightArm => 2,
        PartKind::LeftArm => 3,
        PartKind::RightLeg => 4,
        PartKind::LeftLeg => 5,
    }
}

/// As partes na ordem dos números que `keys` dá a elas.
pub(crate) const PARTS: [PartKind; 6] = [
    PartKind::Head,
    PartKind::Body,
    PartKind::RightArm,
    PartKind::LeftArm,
    PartKind::RightLeg,
    PartKind::LeftLeg,
];

/// Os dois eixos de um plano virado para `axis`.
fn plane_axes(axis: usize) -> [usize; 2] {
    match axis {
        0 => [1, 2],
        1 => [0, 2],
        _ => [0, 1],
    }
}

/// A face as integers, to find pairs that cover each other: part, axis, plane, the two ranges on the other axes.
type FaceKey = (u8, u8, i32, [i32; 4]);

impl SkinMesh {
    /// Builds the visible faces of `boxes` (at most [`MAX_BOXES`]) for `model`.
    pub fn new(model: SkinModel, boxes: &[MeshBox]) -> SkinMesh {
        let boxes = &boxes[..boxes.len().min(MAX_BOXES)];
        let bases: Vec<_> = skin_boxes(model).into_iter().filter(|b| !b.outer).collect();
        let base_of = |part: PartKind| {
            bases
                .iter()
                .find(|b| b.part == part)
                .map(|b| (b.origin, b.origin + b.size))
        };
        // Count each face's key per direction: a key seen in both directions is shared by two boxes and hidden.
        let mut seen: HashMap<FaceKey, [bool; 2]> = HashMap::new();
        for b in boxes {
            for (_, positive, key) in keys(b) {
                seen.entry(key).or_default()[usize::from(positive)] = true;
            }
        }
        let mut patches = Vec::new();
        let mut parts = 0;
        for b in boxes {
            parts |= part_bit(b.part);
            let lo =
                Vec3::new(b.min[0] as f32, b.min[1] as f32, b.min[2] as f32) / SUBPIXELS as f32;
            let size =
                Vec3::new(b.size[0] as f32, b.size[1] as f32, b.size[2] as f32) / SUBPIXELS as f32;
            let hi = lo + size;
            for ((axis, positive, key), corners) in keys(b).into_iter().zip(box_corners(lo, hi)) {
                if seen.get(&key).is_some_and(|d| d[0] && d[1]) {
                    continue;
                }
                let mut normal = Vec3::ZERO;
                normal[usize::from(axis)] = if positive { 1.0 } else { -1.0 };
                let center = (corners[0] + corners[2]) * 0.5;
                if let Some((base_lo, base_hi)) = base_of(b.part) {
                    let probe = center + normal * 0.01;
                    if probe.cmpgt(base_lo).all() && probe.cmplt(base_hi).all() {
                        continue;
                    }
                }
                let (part, _, plane, [a0, a1, b0, b1]) = key;
                patches.push(Patch {
                    part,
                    axis,
                    positive,
                    plane,
                    span: [[a0, a1], [b0, b1]],
                    cells: [1, 1],
                    texel: b.texel.map(i32::from),
                    step: [[0, 0]; 2],
                });
            }
        }
        let patches = merge(patches);
        let starts =
            std::array::from_fn(|part| patches.partition_point(|p| usize::from(p.part) < part));
        let faces = patches
            .iter()
            .map(|patch| patch.face(PARTS[usize::from(patch.part)]))
            .collect();
        SkinMesh {
            faces,
            starts,
            parts,
        }
    }

    pub fn faces(&self) -> &[MeshFace] {
        &self.faces
    }

    /// As faces de uma parte, pelo número dela em `PARTS`.
    pub(crate) fn part_faces(&self, part: usize) -> std::ops::Range<usize> {
        self.starts[part]..self.starts[part + 1]
    }

    /// Whether the mesh replaces `part`'s flat outer layer.
    pub fn covers(&self, part: PartKind) -> bool {
        self.parts & part_bit(part) != 0
    }

    pub fn is_empty(&self) -> bool {
        self.parts == 0
    }
}

/// The six faces of a box as keys, in the order of [`box_corners`]: -z, +z, -x, +x, -y, +y.
fn keys(b: &MeshBox) -> [(u8, bool, FaceKey); 6] {
    let part = match b.part {
        PartKind::Head => 0,
        PartKind::Body => 1,
        PartKind::RightArm => 2,
        PartKind::LeftArm => 3,
        PartKind::RightLeg => 4,
        PartKind::LeftLeg => 5,
    };
    let lo = b.min;
    let hi = [
        lo[0] + b.size[0] as i32,
        lo[1] + b.size[1] as i32,
        lo[2] + b.size[2] as i32,
    ];
    let key = |axis: usize, plane: i32| -> FaceKey {
        let [a, c] = plane_axes(axis);
        (part, axis as u8, plane, [lo[a], hi[a], lo[c], hi[c]])
    };
    [
        (2, false, key(2, lo[2])),
        (2, true, key(2, hi[2])),
        (0, false, key(0, lo[0])),
        (0, true, key(0, hi[0])),
        (1, false, key(1, lo[1])),
        (1, true, key(1, hi[1])),
    ]
}

/// Corners of the six faces, counter-clockwise from outside, in the order of [`keys`].
fn box_corners(lo: Vec3, hi: Vec3) -> [[Vec3; 4]; 6] {
    let (x0, y0, z0) = (lo.x, lo.y, lo.z);
    let (x1, y1, z1) = (hi.x, hi.y, hi.z);
    let p = Vec3::new;
    [
        [p(x0, y0, z0), p(x1, y0, z0), p(x1, y1, z0), p(x0, y1, z0)],
        [p(x1, y0, z1), p(x0, y0, z1), p(x0, y1, z1), p(x1, y1, z1)],
        [p(x0, y0, z1), p(x0, y0, z0), p(x0, y1, z0), p(x0, y1, z1)],
        [p(x1, y0, z0), p(x1, y0, z1), p(x1, y1, z1), p(x1, y1, z0)],
        [p(x0, y0, z1), p(x1, y0, z1), p(x1, y0, z0), p(x0, y0, z0)],
        [p(x0, y1, z0), p(x1, y1, z0), p(x1, y1, z1), p(x0, y1, z1)],
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    fn voxel(part: PartKind, x: i32, y: i32, z: i32) -> MeshBox {
        MeshBox {
            part,
            min: [x * 16, y * 16, z * 16],
            size: [16, 16, 8],
            texel: [40, 8],
        }
    }

    #[test]
    fn a_lone_box_on_the_head_hides_only_its_inner_face() {
        // The head's base box is x -4..4, y -8..0, z -4..4; this box sits in front of it (z -4.5..-4).
        let b = MeshBox {
            part: PartKind::Head,
            min: [0, -128, -72],
            size: [16, 16, 8],
            texel: [40, 8],
        };
        let mesh = SkinMesh::new(SkinModel::Classic, &[b]);
        assert_eq!(mesh.faces().len(), 5);
        assert!(mesh.faces().iter().all(|f| f.normal != Vec3::Z));
        assert!(mesh.covers(PartKind::Head) && !mesh.covers(PartKind::Body));
    }

    /// Os pixels que uma malha mostra: lugar no espaço (centro de cada pixel) e pixel da skin.
    fn shown(mesh: &SkinMesh) -> Vec<([i32; 3], [i32; 3], [i32; 2])> {
        let mut out = Vec::new();
        for face in mesh.faces() {
            let [c0, c1, _, c3] = face.corners;
            let (right, down) = (c1 - c0, c3 - c0);
            let count = |side: Vec3| (side.length().round() as i32).max(1);
            let (w, h) = (count(right), count(down));
            for y in 0..h {
                for x in 0..w {
                    let (s, t) = ((x as f32 + 0.5) / w as f32, (y as f32 + 0.5) / h as f32);
                    let at = c0 + right * s + down * t;
                    let uv = [0, 1].map(|c| {
                        let across = (face.uv[1][c] - face.uv[0][c]) * s;
                        (face.uv[0][c] + across + (face.uv[3][c] - face.uv[0][c]) * t).floor()
                            as i32
                    });
                    out.push((
                        (at * 32.0).round().as_ivec3().to_array(),
                        face.normal.as_ivec3().to_array(),
                        uv,
                    ));
                }
            }
        }
        out.sort_unstable();
        out
    }

    #[test]
    fn zetten_joined_faces_show_the_same_pixels_in_the_same_places() {
        // A frente do casaco com um buraco no meio: 8 por 12 pixels, cada um com o seu lugar na skin.
        let mut boxes = Vec::new();
        for y in 0..12 {
            for x in 0..8 {
                if (x, y) == (3, 5) {
                    continue;
                }
                boxes.push(MeshBox {
                    part: PartKind::Body,
                    min: [(x - 4) * 16, y * 16, -40],
                    size: [16, 16, 8],
                    texel: [(20 + x) as u8, (36 + y) as u8],
                });
            }
        }
        let whole = SkinMesh::new(SkinModel::Classic, &boxes);
        let mut single = Vec::new();
        for face in shown(&whole) {
            single.push(face);
        }
        // Cada pixel da frente aparece uma vez, com a cor certa.
        let front: Vec<_> = single.iter().filter(|(_, n, _)| *n == [0, 0, -1]).collect();
        assert_eq!(front.len(), 95);
        for (at, _, uv) in front {
            let (x, y) = ((at[0] + 128 - 16) / 32, (at[1] - 16) / 32);
            assert_eq!(*uv, [20 + x, 36 + y], "{at:?}");
        }
        // Lados: o contorno de fora (40) e o do buraco (4), cada um com a cor do cubinho dele.
        assert_eq!(single.len(), 95 + 40 + 4);
        assert!(whole.faces().len() <= 14, "{}", whole.faces().len());
    }

    #[test]
    fn neighbours_hide_the_faces_between_them() {
        let a = voxel(PartKind::Body, 0, 0, -10);
        let b = voxel(PartKind::Body, 1, 0, -10);
        let mesh = SkinMesh::new(SkinModel::Classic, &[a, b]);
        // Each box has 6 faces; the two between them go.
        assert_eq!(mesh.faces().len(), 10);
        // The same boxes on different parts do not hide each other.
        let c = voxel(PartKind::Head, 1, 0, -10);
        assert_eq!(SkinMesh::new(SkinModel::Classic, &[a, c]).faces().len(), 12);
    }

    #[test]
    fn faces_show_their_box_texel_and_the_box_count_is_capped() {
        let b = voxel(PartKind::LeftLeg, 5, 5, 5);
        let mesh = SkinMesh::new(SkinModel::Slim, &[b]);
        assert!(mesh.faces().iter().all(|f| f.texel == [40, 8]));
        let many = vec![b; MAX_BOXES + 10];
        // Identical boxes cover each other's faces in pairs; only the cap matters here.
        assert!(SkinMesh::new(SkinModel::Slim, &many).faces().len() <= MAX_BOXES * 6);
        assert!(SkinMesh::new(SkinModel::Classic, &[]).is_empty());
    }
}
