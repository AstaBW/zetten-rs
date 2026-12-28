//! O Skin 3D do ZETTEN: cada pixel da segunda camada da skin vira um cubinho em cima do corpo.

use std::sync::Arc;
use std::sync::mpsc::{Receiver, Sender, channel};

use glam::Vec3;
use mako_assets::Image;
use mako_render::player_model::{SkinBox, box_faces, skin_boxes};
use mako_render::skin_mesh::{MeshBox, SUBPIXELS, SkinMesh};
use mako_world::SkinModel;
use rustc_hash::FxHashMap;

/// As malhas de uma skin: braço normal e braço fino.
pub type Meshes = [Option<Arc<SkinMesh>>; 2];

struct Job {
    slot: u16,
    ticket: u64,
    image: Image,
    thickness: f32,
}

/// Monta as malhas fora do quadro: num lobby chega skin nova toda hora e cada uma levava mais de 1 ms.
pub struct Builder {
    jobs: Option<Sender<Job>>,
    done: Receiver<(u16, u64, Meshes)>,
    /// O último pedido de cada lugar; um resultado de pedido antigo é jogado fora.
    asked: FxHashMap<u16, u64>,
    next: u64,
}

impl Default for Builder {
    fn default() -> Self {
        let (jobs, todo) = channel::<Job>();
        let (finished, done) = channel();
        let spawned = std::thread::Builder::new()
            .name("zetten-skin-3d".into())
            .spawn(move || {
                for job in todo {
                    let built = [SkinModel::Classic, SkinModel::Slim]
                        .map(|model| mesh(&job.image.rgba, model, job.thickness).map(Arc::new));
                    if finished.send((job.slot, job.ticket, built)).is_err() {
                        break;
                    }
                }
            });
        Self {
            jobs: spawned.is_ok().then_some(jobs),
            done,
            asked: FxHashMap::default(),
            next: 0,
        }
    }
}

impl Builder {
    pub fn ask(&mut self, slot: u16, image: Image, thickness: f32) {
        self.next += 1;
        let job = Job {
            slot,
            ticket: self.next,
            image,
            thickness,
        };
        if self
            .jobs
            .as_ref()
            .is_some_and(|jobs| jobs.send(job).is_ok())
        {
            self.asked.insert(slot, self.next);
        }
    }

    /// O lugar passou a ter outra coisa.
    pub fn forget(&mut self, slot: u16) {
        self.asked.remove(&slot);
    }

    pub fn clear(&mut self) {
        self.asked.clear();
    }

    /// Uma malha pronta que ainda vale.
    pub fn ready(&mut self) -> Option<(u16, Meshes)> {
        while let Ok((slot, ticket, meshes)) = self.done.try_recv() {
            if self.asked.get(&slot) == Some(&ticket) {
                self.asked.remove(&slot);
                return Some((slot, meshes));
            }
        }
        None
    }
}

const SKIN: usize = 64;

/// O pixel da skin aparece? Fora da imagem conta como vazio.
fn solid(rgba: &[u8], x: usize, y: usize) -> bool {
    x < SKIN
        && y < SKIN
        && rgba
            .get((y * SKIN + x) * 4 + 3)
            .is_some_and(|alpha| *alpha >= 128)
}

fn units(pixels: f32) -> i32 {
    (pixels * SUBPIXELS as f32).round() as i32
}

/// Os cubinhos de uma parte do corpo. O lugar de cada um sai dos cantos da própria face, então vale
/// para qualquer lado e para os braços finos.
fn part_boxes(rgba: &[u8], part: &SkinBox, depth: f32, out: &mut Vec<MeshBox>) {
    let flat = SkinBox {
        inflate: 0.0,
        ..*part
    };
    for face in box_faces(&flat) {
        let [u0, v0, u1, v1] = face.uv;
        let (across, down) = (
            face.corners[1] - face.corners[0],
            face.corners[3] - face.corners[0],
        );
        for v in v0.min(v1) as usize..v0.max(v1) as usize {
            for u in u0.min(u1) as usize..u0.max(u1) as usize {
                if !solid(rgba, u, v) {
                    continue;
                }
                let along = (u as f32 + 0.5 - u0) / (u1 - u0);
                let below = (v as f32 + 0.5 - v0) / (v1 - v0);
                let center =
                    face.corners[0] + across * along + down * below + face.normal * (depth / 2.0);
                let size = Vec3::ONE + face.normal.abs() * (depth - 1.0);
                let min = center - size / 2.0;
                out.push(MeshBox {
                    part: part.part,
                    min: min.to_array().map(units),
                    size: size.to_array().map(|side| units(side).max(1) as u32),
                    texel: [u as u8, v as u8],
                });
            }
        }
    }
}

/// A malha da segunda camada; `thickness` é quanto ela sai do corpo, em pixels da skin.
pub fn mesh(rgba: &[u8], model: SkinModel, thickness: f32) -> Option<SkinMesh> {
    if rgba.len() != SKIN * SKIN * 4 {
        return None;
    }
    let mut boxes = Vec::new();
    for part in skin_boxes(model).iter().filter(|part| part.outer) {
        part_boxes(rgba, part, thickness.clamp(0.1, 4.0), &mut boxes);
    }
    let mesh = SkinMesh::new(model, &boxes);
    (!mesh.is_empty()).then_some(mesh)
}

#[cfg(test)]
mod tests {
    use mako_render::player_model::PartKind;

    use super::*;

    fn skin(pixels: &[(usize, usize)]) -> Vec<u8> {
        let mut rgba = vec![0; SKIN * SKIN * 4];
        for (x, y) in pixels {
            rgba[(y * SKIN + x) * 4 + 3] = 255;
        }
        rgba
    }

    #[test]
    fn zetten_the_builder_answers_only_the_last_request_of_a_slot() {
        let image = |rgba| Image {
            width: 64,
            height: 64,
            rgba,
        };
        let mut builder = Builder::default();
        builder.ask(1, image(skin(&[(40, 8)])), 1.0);
        builder.ask(1, image(skin(&[(40, 8), (41, 8)])), 1.0);
        builder.ask(2, image(skin(&[(40, 8)])), 1.0);
        builder.forget(2);
        builder.ask(3, image(skin(&[])), 1.0);
        let mut got = Vec::new();
        for _ in 0..500 {
            got.extend(std::iter::from_fn(|| builder.ready()));
            if got.len() == 2 {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(10));
        }
        let slots: Vec<_> = got.iter().map(|(slot, _)| *slot).collect();
        assert_eq!(slots, [1, 3]);
        // O segundo pedido do lugar 1 tem dois pixels lado a lado.
        let wide = got[0].1[0].as_ref().expect("mesh");
        let (lo, hi) = wide
            .faces()
            .iter()
            .flat_map(|face| face.corners)
            .fold((f32::MAX, f32::MIN), |(lo, hi), corner| {
                (lo.min(corner.x), hi.max(corner.x))
            });
        assert!((hi - lo - 2.0).abs() < 0.1);
        assert!(got[1].1.iter().all(Option::is_none));
    }

    #[test]
    fn zetten_a_plain_skin_has_no_3d_layer() {
        assert!(mesh(&skin(&[(8, 8)]), SkinModel::Classic, 1.0).is_none());
        assert!(mesh(&[0; 16], SkinModel::Classic, 1.0).is_none());
    }

    #[test]
    fn zetten_a_hat_pixel_becomes_a_cube_outside_the_head() {
        // O canto de cima da testa: a face da frente do chapéu começa em (40, 8).
        let mesh = mesh(&skin(&[(40, 8)]), SkinModel::Classic, 0.5).expect("mesh");
        assert!(mesh.covers(PartKind::Head) && !mesh.covers(PartKind::Body));
        let corners: Vec<_> = mesh.faces().iter().flat_map(|face| face.corners).collect();
        let lo = corners.iter().copied().reduce(Vec3::min).unwrap();
        let hi = corners.iter().copied().reduce(Vec3::max).unwrap();
        assert_eq!((lo.y, hi.y), (-8.0, -7.0));
        assert_eq!((lo.z, hi.z), (-4.5, -4.0));
        assert_eq!(hi.x - lo.x, 1.0);
        assert!(lo.x == -4.0 || hi.x == 4.0);
    }

    #[test]
    fn zetten_both_arm_widths_stay_on_the_arm() {
        let full = vec![255; SKIN * SKIN * 4];
        for model in [SkinModel::Classic, SkinModel::Slim] {
            let mesh = mesh(&full, model, 1.0).expect("mesh");
            for part in skin_boxes(model).iter().filter(|part| part.outer) {
                // As faces juntadas passam um fio do lugar, para não abrir fresta entre elas.
                let edge = 1.011;
                let (lo, hi) = (part.origin - edge, part.origin + part.size + edge);
                for face in mesh.faces().iter().filter(|face| face.part == part.part) {
                    for corner in face.corners {
                        assert!(corner.cmpge(lo).all() && corner.cmple(hi).all());
                    }
                }
            }
        }
    }
}
