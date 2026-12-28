//! Modelos de caixas e malhas dos pets e dos itens de cabeça (`PetModel` do Java), lidos dos mesmos arquivos.
//!
//! Cada grupo (cabeça, rabo, orelha...) gira no seu ponto e leva junto o que está pendurado nele. Peça `glow` fica acesa
//! no escuro.

use std::collections::BTreeMap;

use glam::{Mat4, Vec3};
use serde::Deserialize;

use super::{Light, Piece, PieceKind};

#[derive(Deserialize)]
struct File {
    texture: Texture,
    groups: BTreeMap<String, GroupFile>,
    parts: Vec<PartFile>,
}

#[derive(Deserialize)]
struct Texture {
    size: [f32; 2],
}

#[derive(Deserialize)]
#[serde(untagged)]
enum GroupFile {
    Alone([f32; 3]),
    Child {
        pivot: [f32; 3],
        parent: Option<String>,
    },
}

impl GroupFile {
    fn pivot(&self) -> Vec3 {
        match self {
            Self::Alone(pivot) | Self::Child { pivot, .. } => Vec3::from(*pivot),
        }
    }

    fn parent(&self) -> Option<&str> {
        match self {
            Self::Child {
                parent: Some(parent),
                ..
            } => Some(parent),
            _ => None,
        }
    }
}

#[derive(Deserialize)]
struct PartFile {
    group: String,
    pivot: Option<[f32; 3]>,
    rot: Option<[f32; 3]>,
    #[serde(default)]
    glow: bool,
    /// Faces de quatro pontos: x, y, z, u, v de cada um.
    mesh: Option<Vec<Vec<f32>>>,
    from: Option<[f32; 3]>,
    size: Option<[f32; 3]>,
    uv: Option<[f32; 2]>,
}

#[derive(Debug, Clone)]
struct Group {
    name: String,
    /// Até o ponto do pai.
    offset: Vec3,
    parent: Option<usize>,
}

#[derive(Debug, Clone)]
struct Face {
    group: usize,
    glow: bool,
    corners: [Vec3; 4],
    normal: Vec3,
    /// De 0 a 1 na textura do modelo.
    uv: [[f32; 2]; 4],
}

#[derive(Debug, Clone)]
pub struct PetModel {
    /// Os pais vêm antes dos filhos.
    groups: Vec<Group>,
    faces: Vec<Face>,
    turns: Vec<Vec3>,
    hidden: Vec<bool>,
}

/// Rz·Ry·Rx, em graus.
pub(super) fn turned(degrees: Vec3) -> Mat4 {
    Mat4::from_rotation_z(degrees.z.to_radians())
        * Mat4::from_rotation_y(degrees.y.to_radians())
        * Mat4::from_rotation_x(degrees.x.to_radians())
}

/// Uma caixa com a textura no molde do jogo, a partir de `uv`.
fn box_faces(from: Vec3, size: Vec3, [u, v]: [f32; 2]) -> [([Vec3; 4], Vec3, [f32; 4]); 6] {
    let to = from + size;
    let p = |i: usize| {
        let right = [1, 2, 5, 6].contains(&i);
        let low = [2, 3, 6, 7].contains(&i);
        Vec3::new(
            if right { to.x } else { from.x },
            if low { to.y } else { from.y },
            if i > 3 { to.z } else { from.z },
        )
    };
    let quad = |ids: [usize; 4]| ids.map(p);
    let (dx, dy, dz) = (size.x, size.y, size.z);
    let (side, end) = (v + dz, v + dz + dy);
    [
        (
            quad([5, 1, 2, 6]),
            Vec3::X,
            [u + dz + dx, side, u + dz + dx + dz, end],
        ),
        (quad([0, 4, 7, 3]), Vec3::NEG_X, [u, side, u + dz, end]),
        (
            quad([5, 4, 0, 1]),
            Vec3::NEG_Y,
            [u + dz, v, u + dz + dx, side],
        ),
        (
            quad([2, 3, 7, 6]),
            Vec3::Y,
            [u + dz + dx, side, u + dz + dx + dx, v],
        ),
        (
            quad([1, 0, 3, 2]),
            Vec3::NEG_Z,
            [u + dz, side, u + dz + dx, end],
        ),
        (
            quad([4, 5, 6, 7]),
            Vec3::Z,
            [u + dz + dx + dz, side, u + dz + dx + dz + dx, end],
        ),
    ]
}

impl PetModel {
    /// Lê o modelo; `None` se o arquivo estiver quebrado.
    pub fn read(json: &str) -> Option<Self> {
        let file: File = serde_json::from_str(json)
            .inspect_err(|error| log::warn!("modelo de cosmético quebrado: {error}"))
            .ok()?;
        let mut names: Vec<&String> = Vec::with_capacity(file.groups.len());
        while names.len() < file.groups.len() {
            let before = names.len();
            for (name, group) in &file.groups {
                let ready = group
                    .parent()
                    .is_none_or(|parent| names.iter().any(|known| *known == parent));
                if ready && !names.contains(&name) {
                    names.push(name);
                }
            }
            if names.len() == before {
                return None;
            }
        }
        let place = |name: &str| names.iter().position(|known| *known == name);
        let groups: Vec<Group> = names
            .iter()
            .map(|name| {
                let group = &file.groups[*name];
                let parent = group.parent().and_then(place);
                let from = parent.map_or(Vec3::ZERO, |at| file.groups[names[at]].pivot());
                Group {
                    name: (*name).clone(),
                    offset: group.pivot() - from,
                    parent,
                }
            })
            .collect();
        let [width, height] = file.texture.size;
        let mut faces = Vec::new();
        for part in &file.parts {
            let group = place(&part.group)?;
            let base = file.groups[&part.group].pivot();
            let pivot = part.pivot.map_or(base, Vec3::from);
            let matrix = Mat4::from_translation(pivot - base)
                * turned(part.rot.map_or(Vec3::ZERO, Vec3::from))
                * Mat4::from_translation(-pivot);
            let mut push = |corners: [Vec3; 4], normal: Vec3, uv: [[f32; 2]; 4]| {
                faces.push(Face {
                    group,
                    glow: part.glow,
                    corners: corners.map(|corner| matrix.transform_point3(corner)),
                    normal: matrix.transform_vector3(normal).normalize_or_zero(),
                    uv: uv.map(|[u, v]| [u / width, v / height]),
                });
            };
            if let Some(mesh) = &part.mesh {
                for quad in mesh.iter().filter(|quad| quad.len() >= 20) {
                    let point = |i: usize| Vec3::from_slice(&quad[i * 5..]);
                    let corners = [point(0), point(1), point(2), point(3)];
                    let normal = (corners[2] - corners[0]).cross(corners[3] - corners[1]);
                    let uv = std::array::from_fn(|i| [quad[i * 5 + 3], quad[i * 5 + 4]]);
                    push(corners, normal.normalize_or_zero(), uv);
                }
            } else {
                let (from, size) = (Vec3::from(part.from?), Vec3::from(part.size?));
                for (corners, normal, [u1, v1, u2, v2]) in box_faces(from, size, part.uv?) {
                    push(corners, normal, [[u2, v1], [u1, v1], [u1, v2], [u2, v2]]);
                }
            }
        }
        Some(Self {
            turns: vec![Vec3::ZERO; groups.len()],
            hidden: vec![false; groups.len()],
            groups,
            faces,
        })
    }

    /// Volta à pose do arquivo.
    pub(super) fn reset(&mut self) {
        self.turns.fill(Vec3::ZERO);
        self.hidden.fill(false);
    }

    fn at(&self, name: &str) -> Option<usize> {
        self.groups.iter().position(|group| group.name == name)
    }

    /// Gira um grupo (graus). Grupo que não existe: nada.
    pub(super) fn rotate(&mut self, name: &str, x: f64, y: f64, z: f64) {
        if let Some(at) = self.at(name) {
            self.turns[at] = Vec3::new(x as f32, y as f32, z as f32);
        }
    }

    pub(super) fn show(&mut self, name: &str, shown: bool) {
        if let Some(at) = self.at(name) {
            self.hidden[at] = !shown;
        }
    }

    /// As faces na pose de agora; `matrix` leva da unidade do modelo para o espaço da peça.
    pub(super) fn draw(&self, out: &mut Vec<Piece>, kind: PieceKind, matrix: Mat4, art: [u32; 4]) {
        let mut placed: Vec<Option<Mat4>> = Vec::with_capacity(self.groups.len());
        for (at, group) in self.groups.iter().enumerate() {
            let parent = group.parent.map_or(Some(matrix), |parent| placed[parent]);
            placed.push(
                parent
                    .filter(|_| !self.hidden[at])
                    .map(|m| m * Mat4::from_translation(group.offset) * turned(self.turns[at])),
            );
        }
        for face in &self.faces {
            let Some(m) = placed[face.group] else {
                continue;
            };
            out.push(Piece {
                corners: face.corners.map(|corner| m.transform_point3(corner)),
                normal: m.transform_vector3(face.normal).normalize_or_zero(),
                uv: face.uv.map(|uv| super::on_sheet(art, uv)),
                light: if face.glow {
                    Light::Bright
                } else {
                    Light::Shaded
                },
                ..Piece::new(kind)
            });
        }
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;

    const MODEL: &str = r#"{"texture": {"size": [64, 32]},
        "groups": {"a_tip": {"pivot": [0, -10, 0], "parent": "base"}, "base": [0, 0, 0]},
        "parts": [{"group": "a_tip", "from": [-1, -14, -1], "size": [2, 4, 2], "uv": [0, 0], "glow": true}]}"#;

    fn top(model: &PetModel) -> Vec3 {
        let mut out = Vec::new();
        model.draw(&mut out, PieceKind::Head, Mat4::IDENTITY, [0, 0, 64, 32]);
        assert_eq!(out.len(), 6);
        out[2].corners.iter().sum::<Vec3>() / 4.0
    }

    #[test]
    fn zetten_a_child_group_turns_with_its_parent() {
        let mut model = PetModel::read(MODEL).unwrap();
        assert!((top(&model) - Vec3::new(0.0, -14.0, 0.0)).length() < 1e-4);
        model.rotate("base", 0.0, 0.0, 90.0);
        assert!((top(&model) - Vec3::new(14.0, 0.0, 0.0)).length() < 1e-4);
        model.show("base", false);
        let mut out = Vec::new();
        model.draw(&mut out, PieceKind::Head, Mat4::IDENTITY, [0, 0, 64, 32]);
        assert!(out.is_empty());
    }
}
