//! As skins 3D na memória da placa. A malha de cada skin sobe uma vez; por quadro vai só um registro por parte do
//! corpo (`SkinInstance`), que `vs_skin` em gpu_skins.wgsl junta com ela.

use std::collections::HashMap;
use std::sync::Arc;

use bytemuck::{Pod, Zeroable};
use glam::{Mat4, Vec3, Vec4};
use wgpu::util::DeviceExt;

use crate::player_model::PIXEL;
use crate::skin_mesh::SkinMesh;
use crate::ui::Color;

/// Por quantos quadros sem uso uma malha continua na placa.
const KEPT_FRAMES: u32 = 600;

#[repr(C)]
#[derive(Debug, Clone, Copy, Pod, Zeroable)]
struct SkinVertex {
    pos: [f32; 3],
    uv: [f32; 2],
    /// Qual das seis luzes vale: -x, +x, -y, +y, -z, +z.
    side: u32,
}

/// Uma parte do corpo de um jogador neste quadro.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Pod, Zeroable)]
pub(crate) struct SkinInstance {
    rows: [[f32; 4]; 3],
    color: Color,
    /// O canto da skin na folha, em pixels, e o `extra` dos vértices.
    origin_extra: [f32; 4],
    /// As luzes 0 a 3.
    light_low: [f32; 4],
    /// As luzes 4 e 5, depois o vermelho e o verde da lâmpada.
    light_high_lamp: [f32; 4],
    lamp_blue: f32,
}

pub(crate) const INSTANCE_SIZE: usize = size_of::<SkinInstance>();

const VERTEX_ATTRIBUTES: [wgpu::VertexAttribute; 3] =
    wgpu::vertex_attr_array![0 => Float32x3, 1 => Float32x2, 2 => Uint32];
const INSTANCE_ATTRIBUTES: [wgpu::VertexAttribute; 8] = wgpu::vertex_attr_array![
    3 => Float32x4, 4 => Float32x4, 5 => Float32x4, 6 => Float32x4,
    7 => Float32x4, 8 => Float32x4, 9 => Float32x4, 10 => Float32
];

pub(crate) const LAYOUTS: [wgpu::VertexBufferLayout<'static>; 2] = [
    wgpu::VertexBufferLayout {
        array_stride: size_of::<SkinVertex>() as u64,
        step_mode: wgpu::VertexStepMode::Vertex,
        attributes: &VERTEX_ATTRIBUTES,
    },
    wgpu::VertexBufferLayout {
        array_stride: INSTANCE_SIZE as u64,
        step_mode: wgpu::VertexStepMode::Instance,
        attributes: &INSTANCE_ATTRIBUTES,
    },
];

fn side(normal: Vec3) -> u32 {
    let axis = if normal.x != 0.0 {
        0
    } else if normal.y != 0.0 {
        2
    } else {
        4
    };
    axis + u32::from(normal.x + normal.y + normal.z > 0.0)
}

fn vertices(mesh: &SkinMesh) -> Vec<SkinVertex> {
    let mut out = Vec::with_capacity(mesh.faces().len() * 4);
    for face in mesh.faces() {
        let side = side(face.normal);
        for (corner, uv) in face.corners.iter().zip(face.uv) {
            out.push(SkinVertex {
                pos: (*corner * PIXEL).to_array(),
                uv,
                side,
            });
        }
    }
    out
}

impl SkinInstance {
    pub(crate) fn new(
        m: Mat4,
        color: Color,
        origin: (u32, u32),
        extra: [f32; 2],
        light: [f32; 6],
        [red, green, blue]: [f32; 3],
    ) -> Self {
        let rows = m.transpose();
        Self {
            rows: [rows.x_axis, rows.y_axis, rows.z_axis].map(|row: Vec4| row.to_array()),
            color,
            origin_extra: [origin.0 as f32, origin.1 as f32, extra[0], extra[1]],
            light_low: [light[0], light[1], light[2], light[3]],
            light_high_lamp: [light[4], light[5], red, green],
            lamp_blue: blue,
        }
    }

    /// O que `vs_skin` faz com cada vértice, passo a passo.
    #[cfg(test)]
    pub(crate) fn corners(&self, mesh: &SkinMesh, part: usize) -> Vec<([f32; 3], [f32; 2], Color)> {
        let range = mesh.part_faces(part);
        let all = vertices(mesh);
        let lights = [
            self.light_low[0],
            self.light_low[1],
            self.light_low[2],
            self.light_low[3],
            self.light_high_lamp[0],
            self.light_high_lamp[1],
        ];
        let lamp = [
            self.light_high_lamp[2],
            self.light_high_lamp[3],
            self.lamp_blue,
        ];
        all[range.start * 4..range.end * 4]
            .iter()
            .map(|v| {
                let at = Vec3::from(v.pos).extend(1.0);
                let pos = self.rows.map(|row| Vec4::from(row).dot(at));
                let uv = [
                    (self.origin_extra[0] + v.uv[0]) / crate::entities::SHEET_WIDTH as f32,
                    (self.origin_extra[1] + v.uv[1]) / crate::entities::SHEET_HEIGHT as f32,
                ];
                let light = lights[v.side as usize];
                let lit = |c: usize| (self.color[c] * light).min(1.0) * lamp[c];
                (pos, uv, [lit(0), lit(1), lit(2), self.color[3]])
            })
            .collect()
    }
}

/// As partes 3D de um jogador: a malha da skin e um registro por parte, na ordem das partes.
#[derive(Debug, Clone)]
pub(crate) struct SkinRun {
    pub mesh: Arc<SkinMesh>,
    /// Um bit por parte.
    pub parts: u8,
}

impl SkinRun {
    pub fn parts(&self) -> impl Iterator<Item = usize> + use<> {
        let parts = self.parts;
        (0..6).filter(move |part| parts & (1 << part) != 0)
    }
}

/// Uma chamada de desenho: as faces de uma parte e o registro dela.
#[derive(Debug, Clone)]
pub(crate) struct SkinDraw {
    buffer: wgpu::Buffer,
    first_vertex: i32,
    quads: u32,
    instance: u32,
}

#[derive(Debug, Clone)]
struct Kept {
    /// Guardada para o endereço dela, que é a chave, não ser usado de novo.
    _mesh: Arc<SkinMesh>,
    buffer: wgpu::Buffer,
    unused: u32,
}

/// As malhas que já estão na placa.
#[derive(Debug, Clone, Default)]
pub(crate) struct SkinBuffers {
    kept: HashMap<usize, Kept>,
}

impl SkinBuffers {
    /// Um quadro começou: solta as malhas que ninguém usa há tempo.
    pub fn next_frame(&mut self) {
        self.kept.retain(|_, kept| {
            kept.unused += 1;
            kept.unused < KEPT_FRAMES
        });
    }

    /// Junta em `draws` as chamadas de um jogador; `instance` é o registro da primeira parte dele. Devolve o maior
    /// número de faces de uma chamada.
    pub fn draws(
        &mut self,
        device: &wgpu::Device,
        run: &SkinRun,
        instance: u32,
        draws: &mut Vec<SkinDraw>,
    ) -> u32 {
        let key = Arc::as_ptr(&run.mesh) as usize;
        let kept = self.kept.entry(key).or_insert_with(|| Kept {
            _mesh: Arc::clone(&run.mesh),
            buffer: device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
                label: Some("skin 3d"),
                contents: bytemuck::cast_slice(&vertices(&run.mesh)),
                usage: wgpu::BufferUsages::VERTEX,
            }),
            unused: 0,
        });
        kept.unused = 0;
        let mut most = 0;
        for (at, part) in run.parts().enumerate() {
            let faces = run.mesh.part_faces(part);
            let quads = faces.len() as u32;
            most = most.max(quads);
            draws.push(SkinDraw {
                buffer: kept.buffer.clone(),
                first_vertex: faces.start as i32 * 4,
                quads,
                instance: instance + at as u32,
            });
        }
        most
    }
}

/// O pipeline, o índice das faces e o buffer dos registros já estão no lugar.
pub(crate) fn draw(draws: &[SkinDraw], pass: &mut wgpu::RenderPass<'_>) {
    let mut bound: Option<&wgpu::Buffer> = None;
    for draw in draws {
        if bound != Some(&draw.buffer) {
            pass.set_vertex_buffer(0, draw.buffer.slice(..));
            bound = Some(&draw.buffer);
        }
        pass.draw_indexed(
            0..draw.quads * 6,
            draw.first_vertex,
            draw.instance..draw.instance + 1,
        );
    }
}
