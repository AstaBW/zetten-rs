//! Anota por que o jogador prendeu num bloco andando de costas ou tomando hit. Fica só no computador, em
//! `travadas.txt`, ao lado das configurações. É para os testes: sai antes de o jogo ir para outra pessoa.

use std::collections::VecDeque;
use std::fmt::Write as _;
use std::io::Write;
use std::path::PathBuf;

use mako_physics::{Aabb, Input, Player, TickOutput, collision_boxes, floor_double};
use mako_world::World;

const MAX_BYTES: usize = 512 * 1024;
/// Por quantos tiques um hit ainda conta como a causa do movimento.
const HIT_TICKS: u64 = 20;
/// Por quantos tiques um bloco em que se bateu é vigiado: um que some logo depois só existia aqui.
const WATCH_TICKS: u64 = 60;
const MAX_WATCHED: usize = 32;
/// Andando de costas no chão a pessoa anda uns 0,2 por tique; abaixo disto está parada.
const STILL: f64 = 0.03;
const STILL_TICKS: u32 = 4;
/// Mais longe do que isto é um teleporte de verdade, não um puxão.
const PULL_BLOCKS: f64 = 8.0;
/// Quantos tiques antes e depois de um puxão são anotados por inteiro.
const TICKS_BEFORE: usize = 25;
const TICKS_AFTER: u32 = 6;

#[derive(Default)]
pub struct StuckLog {
    path: Option<PathBuf>,
    file: Option<std::fs::File>,
    written: usize,
    clock: u64,
    hit: Option<u64>,
    before: Option<[f64; 3]>,
    touching: bool,
    still: u32,
    watched: Vec<([i32; 3], u16, u64)>,
    /// O que chegou do servidor e o que o jogador fez desde o último tique, na ordem.
    notes: String,
    recent: VecDeque<String>,
    follow: u32,
}

fn keys(input: &Input) -> String {
    let held = [
        (input.forward, 'W'),
        (input.left, 'A'),
        (input.back, 'S'),
        (input.right, 'D'),
        (input.jump, '^'),
        (input.sneak, 'v'),
        (input.sprint, '+'),
        (input.using_item, 'u'),
    ];
    held.iter().filter(|k| k.0).map(|k| k.1).collect()
}

/// Os blocos que encostam no corpo pelos lados.
fn walls(player: &Player, world: &World) -> Vec<([i32; 3], u16, u8)> {
    let around = player.bb.expand(0.05, -0.001, 0.05);
    let mut boxes = Vec::new();
    let mut found = Vec::new();
    for x in floor_double(around.min_x)..=floor_double(around.max_x) {
        for z in floor_double(around.min_z)..=floor_double(around.max_z) {
            for y in floor_double(around.min_y) - 1..=floor_double(around.max_y) {
                let state = world.block(x, y, z);
                if state.is_air() {
                    continue;
                }
                boxes.clear();
                collision_boxes(world, x, y, z, state, &around, &mut boxes);
                if boxes.iter().any(|b: &Aabb| b.intersects(&around)) {
                    found.push(([x, y, z], state.id(), state.meta()));
                }
            }
        }
    }
    found
}

impl StuckLog {
    pub fn new(folder: Option<PathBuf>) -> Self {
        Self {
            path: folder.map(|folder| folder.join("travadas.txt")),
            ..Self::default()
        }
    }

    fn line(&mut self, text: &str) {
        let Some(path) = &self.path else {
            return;
        };
        if self.written > MAX_BYTES {
            return;
        }
        if self.file.is_none() {
            match std::fs::File::create(path) {
                Ok(file) => self.file = Some(file),
                Err(error) => {
                    log::warn!("não deu para anotar as travadas: {error}");
                    self.path = None;
                    return;
                }
            }
        }
        let text = format!("{:>7} {text}\n", self.clock);
        self.written += text.len();
        if let Some(file) = &mut self.file {
            let _ = file.write_all(text.as_bytes());
        }
    }

    /// Montado, morto ou espectador: o que vier depois não se compara com antes.
    pub fn rest(&mut self) {
        self.clock += 1;
        self.before = None;
        self.touching = false;
        self.still = 0;
        self.watched.clear();
        self.notes.clear();
        self.recent.clear();
        self.follow = 0;
    }

    pub fn note(&mut self, what: std::fmt::Arguments) {
        let _ = write!(self.notes, " {what};");
    }

    /// O servidor trocou um bloco; só interessa o que fica perto do jogador.
    pub fn block(&mut self, player: &Player, at: [i32; 3], id: u16) {
        let near = [player.x, player.y, player.z]
            .iter()
            .zip(at)
            .all(|(p, b)| (p - f64::from(b) - 0.5).abs() < 4.0);
        if near && self.notes.len() < 2000 {
            self.note(format_args!("bloco {at:?} vira {id}"));
        }
    }

    /// Escreve na hora, sem esperar um puxão.
    pub fn mark(&mut self, what: std::fmt::Arguments) {
        self.line(&what.to_string());
    }

    fn remember(&mut self, input: &Input, player: &Player, output: &TickOutput) {
        let mut text = format!(
            "   . {} [{:.4}, {:.4}, {:.4}] vai [{:.4}, {:.4}, {:.4}] teclas {} chao {} parede {} corre {} yaw {:.1}",
            self.clock,
            player.x,
            player.y,
            player.z,
            player.motion_x,
            player.motion_y,
            player.motion_z,
            keys(input),
            player.on_ground,
            player.collided_horizontally,
            player.sprinting,
            player.yaw,
        );
        if let Some(action) = output.sprint_action {
            let _ = write!(text, " manda {action:?}");
        }
        if !self.notes.is_empty() {
            let _ = write!(text, " |{}", self.notes);
            self.notes.clear();
        }
        if self.follow > 0 {
            self.follow -= 1;
            self.line(&text);
            return;
        }
        if self.recent.len() == TICKS_BEFORE {
            self.recent.pop_front();
        }
        self.recent.push_back(text);
    }

    /// O servidor empurrou o jogador.
    pub fn hit(&mut self) {
        self.hit = Some(self.clock);
    }

    /// O servidor pôs o jogador em outro lugar.
    pub fn moved(&mut self, from: [f64; 3], to: [f64; 3]) {
        let by = [to[0] - from[0], to[1] - from[1], to[2] - from[2]];
        let far = by.iter().map(|d| d * d).sum::<f64>().sqrt();
        self.before = None;
        if far < PULL_BLOCKS {
            let hit = self.since_hit();
            for text in std::mem::take(&mut self.recent) {
                self.line(&text);
            }
            self.follow = TICKS_AFTER;
            self.line(&format!(
                "PUXAO do servidor {far:.3} por {by:.3?} em {to:.2?} hit {hit}"
            ));
        }
    }

    fn since_hit(&self) -> String {
        self.hit
            .map(|at| self.clock - at)
            .filter(|ticks| *ticks <= HIT_TICKS)
            .map_or_else(|| "-".into(), |ticks| format!("ha {ticks}"))
    }

    pub fn tick(&mut self, input: &Input, player: &Player, world: &World, output: &TickOutput) {
        self.clock += 1;
        self.remember(input, player, output);
        let now = [player.x, player.y, player.z];
        let before = self.before.replace(now).unwrap_or(now);
        let clock = self.clock;
        let mut gone = Vec::new();
        self.watched.retain(|&([x, y, z], id, since)| {
            let same = world.block(x, y, z).id() == id;
            if !same {
                gone.push(([x, y, z], id, clock - since));
            }
            same && clock - since < WATCH_TICKS
        });
        for (at, id, ticks) in gone {
            self.line(&format!(
                "SUMIU o bloco {id} em {at:?}, {ticks} tiques depois"
            ));
        }
        let hit = self.since_hit();
        let pushed = hit != "-";
        let touching = player.collided_horizontally;
        if touching && !self.touching && (input.back || pushed) {
            let walls = walls(player, world);
            let list: Vec<String> = walls
                .iter()
                .map(|(at, id, meta)| format!("{id}:{meta}@{at:?}"))
                .collect();
            self.line(&format!(
                "BATEU teclas {} hit {hit} em {now:.2?} yaw {:.0} chao {} blocos {}",
                keys(input),
                player.yaw.rem_euclid(360.0),
                player.on_ground,
                list.join(" ")
            ));
            for (at, id, _) in walls {
                if self.watched.len() < MAX_WATCHED && !self.watched.iter().any(|w| w.0 == at) {
                    self.watched.push((at, id, clock));
                }
            }
        }
        self.touching = touching;
        let step = (now[0] - before[0]).hypot(now[2] - before[2]);
        let stuck = input.back && !input.forward && !touching && step < STILL;
        self.still = if stuck { self.still + 1 } else { 0 };
        if self.still == STILL_TICKS {
            self.line(&format!(
                "PARADO sem parede, teclas {} em {now:.2?} chao {} teia {} hit {hit}",
                keys(input),
                player.on_ground,
                player.in_web()
            ));
        }
    }
}

#[cfg(test)]
mod tests {
    use mako_world::{BlockState, Column, ColumnPos};

    use super::*;

    #[test]
    fn zetten_a_block_met_walking_backwards_is_written_down() {
        let folder = tempfile::tempdir().unwrap();
        let mut world = World::new();
        for x in -2..2 {
            for z in -2..2 {
                world.insert_column(ColumnPos { x, z }, Column::empty());
            }
        }
        for x in -8..8 {
            for z in -8..8 {
                world.set_block(x, 63, z, BlockState::new(1, 0));
            }
        }
        world.set_block(0, 64, -3, BlockState::new(35, 14));
        let mut log = StuckLog::new(Some(folder.path().to_owned()));
        let mut player = Player::new(0.5, 64.0, 0.5, 0.0, 0.0);
        let input = Input {
            back: true,
            ..Input::default()
        };
        for _ in 0..30 {
            let output = player.tick(&world, &input);
            log.tick(&input, &player, &world, &output);
        }
        world.set_block(0, 64, -3, BlockState::AIR);
        log.hit();
        log.mark(format_args!("servidor diz dano 0"));
        log.note(format_args!("bate em 7"));
        let output = player.tick(&world, &input);
        log.tick(&input, &player, &world, &output);
        log.moved([0.5, 64.0, 0.5], [0.5, 64.0, 1.5]);
        let text = std::fs::read_to_string(folder.path().join("travadas.txt")).unwrap();
        assert!(text.contains("BATEU teclas S hit -"), "{text}");
        assert!(text.contains("| bate em 7;"), "{text}");
        assert!(text.contains("servidor diz dano 0\n"), "{text}");
        assert!(text.contains("35:14@[0, 64, -3]"), "{text}");
        assert!(text.contains("PUXAO do servidor 1.000"), "{text}");
        assert!(text.contains("SUMIU o bloco 35"), "{text}");
        assert!(!text.contains("PARADO"), "{text}");
    }
}
