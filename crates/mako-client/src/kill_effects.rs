//! O Kill Effects do ZETTEN: raio, fogos, explosão, chamas ou sangue onde o alvo caiu. Só na tela.

use std::sync::Arc;

use mako_protocol::nbt::{Nbt, write_root};
use mako_protocol::play::particle::Particle;

use crate::particles::ParticleEvent;

const FLAME: i32 = 26;
const EXPLODE: i32 = 1;
const BREAK_BLOCK: i32 = 2001;
const REDSTONE_BLOCK: i32 = 152;
/// Quantos efeitos o "Aleatório" sorteia.
const EFFECTS: u32 = 5;

/// O que tocar: as partículas, os sons e se cai um raio.
#[derive(Debug, Default)]
pub struct Show {
    pub particles: Vec<ParticleEvent>,
    pub sounds: Vec<(&'static str, f32, f32)>,
    pub lightning: bool,
}

fn burst(id: i32, at: [f64; 3], spread: [f32; 3], speed: f32, count: i32) -> ParticleEvent {
    ParticleEvent::Packet(Particle {
        id,
        long_distance: true,
        position: at.map(|v| v as f32),
        offset: spread,
        speed,
        count,
        data: [0; 2],
    })
}

fn fireworks() -> Arc<[u8]> {
    let explosion = Nbt::Compound(vec![
        ("Type".to_owned(), Nbt::Byte(0)),
        ("Flicker".to_owned(), Nbt::Byte(1)),
        (
            "Colors".to_owned(),
            Nbt::Ints(vec![0x5b_f29b, 0xff_ffff, 0x7f_d4ff]),
        ),
    ]);
    let root = Nbt::Compound(vec![(
        "Fireworks".to_owned(),
        Nbt::Compound(vec![("Explosions".to_owned(), Nbt::List(vec![explosion]))]),
    )]);
    let mut raw = Vec::new();
    write_root(&mut raw, Some(&root));
    Arc::from(raw)
}

/// `effect` é a opção do mod e `roll` um número qualquer, para o sorteio.
pub fn show(effect: usize, roll: u32, at: [f64; 3], sound: bool) -> Show {
    let effect = if effect >= EFFECTS as usize {
        (roll % EFFECTS) as usize
    } else {
        effect
    };
    let body = [at[0], at[1] + 0.9, at[2]];
    let mut show = Show::default();
    match effect {
        0 => {
            show.lightning = true;
            show.sounds = vec![
                ("ambient.weather.thunder", 1.0, 1.0),
                ("random.explode", 0.6, 0.7),
            ];
        }
        1 => show.particles.push(ParticleEvent::Firework {
            entity: -1,
            at: [at[0], at[1] + 1.4, at[2]],
            tag: Some(fireworks()),
        }),
        2 => {
            show.particles.push(ParticleEvent::Explosion {
                center: body.map(|v| v as f32),
                radius: 3.0,
                blocks: Vec::new(),
            });
            show.particles
                .push(burst(EXPLODE, body, [0.4, 0.6, 0.4], 0.05, 20));
            show.sounds = vec![("random.explode", 1.0, 1.0)];
        }
        3 => {
            show.particles
                .push(burst(FLAME, body, [0.3, 0.6, 0.3], 0.06, 60));
            show.sounds = vec![("mob.ghast.fireball", 0.7, 1.1)];
        }
        _ => {
            for rise in 0..2 {
                show.particles.push(ParticleEvent::World {
                    id: BREAK_BLOCK,
                    position: [
                        at[0].floor() as i32,
                        at[1].floor() as i32 + rise,
                        at[2].floor() as i32,
                    ],
                    data: REDSTONE_BLOCK,
                });
            }
            show.sounds = vec![("dig.stone", 0.8, 0.8)];
        }
    }
    if !sound {
        show.sounds.clear();
    }
    show
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn zetten_every_kill_effect_shows_something() {
        for effect in 0..EFFECTS as usize {
            let show = show(effect, 0, [0.5, 64.0, 0.5], true);
            assert!(show.lightning || !show.particles.is_empty(), "{effect}");
        }
        assert!(show(0, 0, [0.0; 3], false).sounds.is_empty());
    }

    #[test]
    fn zetten_random_effect_uses_the_roll() {
        assert!(show(5, 0, [0.0; 3], true).lightning);
        assert!(!show(5, 3, [0.0; 3], true).lightning);
    }
}
