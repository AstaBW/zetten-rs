//! Mede quanto cada parte de montar o quadro custa e o que há no mundo. Só existe na versão de
//! desenvolvimento, para os testes de FPS num servidor cheio (`ZETTEN_MEDIDA=0` desliga). Fica só no computador, em
//! `medida.txt`, ao lado das configurações; a da vez anterior vira `medida-antes.txt`.

use std::fmt::Write as _;
use std::io::Write as _;
use std::path::PathBuf;
use std::time::Instant;

pub const PARTS: [&str; 12] = [
    "logica",
    "antes",
    "listas",
    "jogadores",
    "mobs",
    "objetos",
    "blocos",
    "mao",
    "sombras",
    "particulas",
    "tela",
    "entrega",
];
const EVERY: f32 = 2.0;
const MAX_BYTES: usize = 1024 * 1024;

pub struct Medida {
    path: PathBuf,
    written: usize,
    since: Instant,
    last: Instant,
    frames: u32,
    longest: f32,
    sums: [f32; PARTS.len()],
    peaks: [f32; PARTS.len()],
    /// `ZETTEN_MEDIDA=parado`: a câmera do teste fica parada olhando para os bonecos.
    pub still: bool,
}

impl Medida {
    pub fn from_env() -> Option<Box<Self>> {
        let asked = std::env::var_os("ZETTEN_MEDIDA").unwrap_or_default();
        if !cfg!(feature = "dev") || cfg!(test) || asked == "0" {
            return None;
        }
        let path = mako_mods::config_dir()?.join("medida.txt");
        let _ = std::fs::rename(&path, path.with_file_name("medida-antes.txt"));
        let now = Instant::now();
        Some(Box::new(Self {
            path,
            written: 0,
            since: now,
            last: now,
            frames: 0,
            longest: 0.0,
            sums: [0.0; PARTS.len()],
            peaks: [0.0; PARTS.len()],
            still: asked == "parado",
        }))
    }

    pub fn begin(&mut self, now: Instant) {
        self.last = now;
    }

    /// Fecha a parte `index`: conta o tempo desde a marca anterior.
    pub fn mark(&mut self, index: usize) {
        let now = Instant::now();
        let spent = now.duration_since(self.last).as_secs_f32() * 1000.0;
        self.last = now;
        self.sums[index] += spent;
        self.peaks[index] = self.peaks[index].max(spent);
    }

    /// Fim do quadro. A cada dois segundos escreve uma linha, com o que `scene` contar do mundo.
    pub fn end(&mut self, elapsed: f32, scene: impl FnOnce() -> String) {
        self.frames += 1;
        self.longest = self.longest.max(elapsed * 1000.0);
        let seconds = self.since.elapsed().as_secs_f32();
        if seconds < EVERY {
            return;
        }
        let frames = self.frames as f32;
        let mut line = format!(
            "{:.0} fps, pior quadro {:.1} ms | {}\n   ",
            frames / seconds,
            self.longest,
            scene()
        );
        for ((name, sum), peak) in PARTS.iter().zip(self.sums).zip(self.peaks) {
            let _ = write!(line, " {name} {:.3} ({peak:.1})", sum / frames);
        }
        line.push('\n');
        if self.written < MAX_BYTES
            && let Ok(mut file) = std::fs::OpenOptions::new()
                .create(true)
                .append(true)
                .open(&self.path)
            && file.write_all(line.as_bytes()).is_ok()
        {
            self.written += line.len();
        }
        self.since = Instant::now();
        self.frames = 0;
        self.longest = 0.0;
        self.sums = [0.0; PARTS.len()];
        self.peaks = [0.0; PARTS.len()];
    }
}
