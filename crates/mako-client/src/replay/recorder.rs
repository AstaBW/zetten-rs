//! Grava enquanto você joga (`ReplayRecorder` do Java). A thread da rede e a do jogo só deixam as coisas numa fila; quem
//! comprime e escreve no disco é uma thread própria, para não custar FPS nem ping.
//!
//! Cada mundo (lobby, partida) vira um arquivo provisório. Quando o servidor manda você para outro lugar, ele é guardado
//! se alguém disse que valia ([`Job::Keep`]); senão, apagado.

use std::io;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::mpsc::{self, Receiver, Sender};
use std::thread::JoinHandle;
use std::time::{Duration, Instant};

use super::file::{Me, Record, Stats, Writer};
use super::info::Info;
use super::library;
use super::mirror::WorldMirror;
use super::packets;

/// Mais do que isto parado na fila: o disco não dá conta.
const MAX_PENDING: usize = 96 * 1024 * 1024;
/// Sem espaço no disco não grava.
const MIN_FREE: u64 = 700 * 1024 * 1024;
/// Um lobby em que ninguém faz nada não precisa crescer para sempre; e uma gravação também tem limite.
const IDLE_TICKS: i32 = 45 * 60 * 20;
const MAX_TICKS: i32 = 3 * 60 * 60 * 20;
/// Menos do que isto não é replay.
const MIN_TICKS: i32 = 10 * 20;
const ITEMS: usize = 40;

#[derive(Debug)]
pub enum Job {
    /// Conexão nova com um servidor.
    Connected {
        server: String,
        player: String,
    },
    Packet(Vec<u8>),
    /// Pacote que só atualiza o que se sabe (o gravador foi ligado com você já no servidor).
    Seed(Vec<u8>),
    /// Um quadro, um item, a vida, quem você é ou um momento.
    Write(Record),
    /// A gravação de agora vale: guarda quando acabar.
    Keep,
    Describe {
        mode: String,
        map: String,
        size: String,
    },
    Won(Option<bool>),
    /// Saiu do servidor.
    Disconnected,
    Drop,
    Close,
}

/// O lado de fora: qualquer thread deixa trabalho aqui.
#[derive(Debug)]
pub struct Recorder {
    jobs: Sender<Job>,
    pending: Arc<AtomicUsize>,
    choked: Arc<AtomicBool>,
    /// Quantos replays ficam na pasta.
    max: Arc<AtomicUsize>,
    /// O nome de cada replay guardado.
    saved: Receiver<String>,
    thread: Option<JoinHandle<()>>,
}

impl Recorder {
    /// `mend` conserta antes o que ficou pela metade de outra vez.
    pub fn start(dir: PathBuf, max: usize, mend: bool) -> io::Result<Self> {
        let (jobs, todo) = mpsc::channel();
        let (say, saved) = mpsc::channel();
        let pending = Arc::new(AtomicUsize::new(0));
        let choked = Arc::new(AtomicBool::new(false));
        let max = Arc::new(AtomicUsize::new(max));
        let mut desk = Desk {
            dir,
            pending: Arc::clone(&pending),
            choked: Arc::clone(&choked),
            max: Arc::clone(&max),
            saved: say,
            mirror: WorldMirror::default(),
            writer: None,
            template: Info::default(),
            me: None,
            stats: None,
            items: std::array::from_fn(|_| None),
        };
        let thread = std::thread::Builder::new()
            .name("zetten-replay".into())
            .spawn(move || {
                mako_sysmem::background::lower_current_thread();
                if mend {
                    library::recover(&desk.dir);
                }
                desk.run(&todo);
            })?;
        Ok(Self {
            jobs,
            pending,
            choked,
            max,
            saved,
            thread: Some(thread),
        })
    }

    pub fn send(&self, job: Job) {
        // Só falha depois de fechado.
        let _ = self.jobs.send(job);
    }

    pub fn packet(&self, raw: &[u8]) {
        if raw.is_empty() {
            return;
        }
        if self.pending.fetch_add(raw.len(), Ordering::Relaxed) + raw.len() > MAX_PENDING {
            self.pending.fetch_sub(raw.len(), Ordering::Relaxed);
            // Um pedaço faltando estragaria o resto: larga esta gravação inteira.
            if !self.choked.swap(true, Ordering::Relaxed) {
                log::info!("Replay: o disco não acompanhou, gravação largada");
                self.send(Job::Drop);
            }
            return;
        }
        self.send(Job::Packet(raw.to_vec()));
    }

    pub fn set_max(&self, max: usize) {
        self.max.store(max, Ordering::Relaxed);
    }

    /// O nome do replay que acabou de ser guardado.
    pub fn take_saved(&self) -> Option<String> {
        self.saved.try_iter().last()
    }

    /// Fecha e espera o disco, no máximo este tempo.
    pub fn close(mut self, wait: Duration) {
        self.send(Job::Close);
        let until = Instant::now() + wait;
        let Some(thread) = self.thread.take() else {
            return;
        };
        while !thread.is_finished() && Instant::now() < until {
            std::thread::sleep(Duration::from_millis(5));
        }
    }
}

/// A mesa da thread de gravação.
struct Desk {
    dir: PathBuf,
    pending: Arc<AtomicUsize>,
    choked: Arc<AtomicBool>,
    max: Arc<AtomicUsize>,
    saved: Sender<String>,
    mirror: WorldMirror,
    writer: Option<Writer>,
    template: Info,
    me: Option<Me>,
    stats: Option<Stats>,
    items: [Option<Vec<u8>>; ITEMS],
}

impl Desk {
    fn run(&mut self, todo: &Receiver<Job>) {
        while let Ok(job) = todo.recv() {
            if matches!(job, Job::Close) {
                break;
            }
            if let Err(error) = self.handle(job) {
                // Um erro perde esta gravação, nunca o jogo.
                log::warn!("Replay: gravação interrompida: {error}");
                self.drop_it();
            }
        }
        if let Err(error) = self.end() {
            log::warn!("Replay: falha ao fechar a gravação: {error}");
        }
    }

    fn handle(&mut self, job: Job) -> io::Result<()> {
        match job {
            Job::Packet(raw) => {
                self.pending.fetch_sub(raw.len(), Ordering::Relaxed);
                self.packet(raw, false)?;
            }
            Job::Seed(raw) => self.packet(raw, true)?,
            Job::Write(record) => {
                match &record {
                    Record::Item(slot, stack) => {
                        if let Some(known) = self.items.get_mut(usize::from(*slot)) {
                            *known = Some(stack.clone());
                        }
                    }
                    Record::Stats(stats) => self.stats = Some(*stats),
                    Record::Me(me) => self.me = Some(me.clone()),
                    _ => {}
                }
                let Some(writer) = &mut self.writer else {
                    return Ok(());
                };
                writer.write(&record)?;
                let ticks = writer.info.ticks;
                if ticks >= MAX_TICKS || !writer.kept() && ticks >= IDLE_TICKS {
                    self.end()?;
                }
            }
            Job::Keep => {
                if let Some(writer) = &mut self.writer {
                    writer.write(&Record::Keep)?;
                }
            }
            Job::Describe { mode, map, size } => {
                if let Some(writer) = &mut self.writer {
                    writer.info.mode = mode;
                    writer.info.map = map;
                    writer.info.size = size;
                }
            }
            Job::Won(won) => {
                if let Some(writer) = &mut self.writer {
                    writer.info.won = won;
                }
            }
            Job::Connected { server, player } => {
                let ended = self.end();
                self.mirror = WorldMirror::default();
                self.me = None;
                self.stats = None;
                self.items = std::array::from_fn(|_| None);
                self.template = Info {
                    server,
                    player,
                    ..Info::default()
                };
                ended?;
            }
            Job::Disconnected => self.end()?,
            Job::Drop => {
                self.drop_it();
                self.choked.store(false, Ordering::Relaxed);
            }
            Job::Close => {}
        }
        Ok(())
    }

    fn packet(&mut self, raw: Vec<u8>, seed: bool) -> io::Result<()> {
        let Some(id) = packets::id(&raw).filter(|id| !packets::dropped(*id)) else {
            return Ok(());
        };
        let fresh = self.mirror.feed(id, &raw);
        if seed {
            return Ok(());
        }
        if fresh {
            self.end()?;
            return self.begin();
        }
        match &mut self.writer {
            Some(writer) if id != packets::JOIN && id != packets::RESPAWN => {
                writer.write(&Record::Packet(raw))
            }
            _ => Ok(()),
        }
    }

    fn begin(&mut self) -> io::Result<()> {
        std::fs::create_dir_all(&self.dir)?;
        if mako_sysmem::free_space(&self.dir).is_some_and(|free| free < MIN_FREE) {
            return Ok(());
        }
        let info = Info {
            at: jiff::Timestamp::now().as_millisecond(),
            ..self.template.clone()
        };
        let path = library::free(&self.dir, info.at, library::PART);
        let writer = self.writer.insert(Writer::create(path, info)?);
        for raw in self.mirror.snapshot() {
            writer.write(&Record::Packet(raw))?;
        }
        if let Some(me) = &self.me {
            writer.write(&Record::Me(me.clone()))?;
        }
        if let Some(stats) = self.stats {
            writer.write(&Record::Stats(stats))?;
        }
        for (slot, stack) in self.items.iter().enumerate() {
            if let Some(stack) = stack {
                writer.write(&Record::Item(slot as u8, stack.clone()))?;
            }
        }
        Ok(())
    }

    fn end(&mut self) -> io::Result<()> {
        let Some(writer) = self.writer.take() else {
            return Ok(());
        };
        let path = writer.path().to_path_buf();
        if !writer.kept() || writer.info.ticks < MIN_TICKS {
            drop(writer);
            return remove(&path);
        }
        let (at, name) = (writer.info.at, writer.info.name());
        writer.finish()?;
        std::fs::rename(&path, library::free(&self.dir, at, library::EXT))?;
        library::prune(&self.dir, self.max.load(Ordering::Relaxed));
        let _ = self.saved.send(name);
        Ok(())
    }

    /// Erro no meio: fecha e deixa o que deu para a recuperação da próxima abertura.
    fn drop_it(&mut self) {
        let Some(writer) = self.writer.take() else {
            return;
        };
        let (path, kept) = (writer.path().to_path_buf(), writer.kept());
        drop(writer);
        if !kept && let Err(error) = remove(&path) {
            log::warn!("Replay: {} ficou: {error}", path.display());
        }
    }
}

fn remove(path: &Path) -> io::Result<()> {
    match std::fs::remove_file(path) {
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(()),
        done => done,
    }
}

#[cfg(test)]
mod tests {
    use mako_protocol::Packet;
    use mako_protocol::play::clientbound::JoinGame;

    use super::super::file::{Frame, Reader};
    use super::super::info::Kind;
    use super::*;

    fn join(entity_id: i32) -> Vec<u8> {
        let join = JoinGame {
            entity_id,
            gamemode: 0,
            dimension: 0,
            difficulty: 1,
            max_players: 20,
            level_type: "default".into(),
            reduced_debug_info: false,
        };
        join.encode().unwrap()
    }

    fn ticks(recorder: &Recorder, count: i32) {
        for _ in 0..count {
            recorder.send(Job::Write(Record::Frame(Some(Frame::default()))));
        }
    }

    #[test]
    fn zetten_replay_recorder_keeps_only_what_is_worth() {
        let dir = tempfile::tempdir().unwrap();
        let recorder = Recorder::start(dir.path().to_path_buf(), 5, true).unwrap();
        recorder.send(Job::Connected {
            server: "teste".into(),
            player: "Eu".into(),
        });
        recorder.packet(&join(1));
        ticks(&recorder, 300);
        // O lobby não valia; a partida vale, e leva o que já se sabia.
        recorder.send(Job::Write(Record::Item(3, vec![255, 255])));
        recorder.packet(&join(2));
        recorder.packet(&[0x00, 1]);
        recorder.packet(&[0x03, 9]);
        recorder.send(Job::Write(Record::Mark(Kind::Start, String::new())));
        recorder.send(Job::Describe {
            mode: "BedWars".into(),
            map: "Geared".into(),
            size: "4v4".into(),
        });
        recorder.send(Job::Keep);
        ticks(&recorder, 250);
        recorder.send(Job::Won(Some(true)));
        recorder.send(Job::Disconnected);
        // Curta demais.
        recorder.packet(&join(3));
        recorder.send(Job::Keep);
        ticks(&recorder, 5);
        recorder.send(Job::Close);
        while !recorder.thread.as_ref().unwrap().is_finished() {
            std::thread::sleep(Duration::from_millis(2));
        }
        assert_eq!(
            recorder.take_saved().as_deref(),
            Some("BedWars 4v4 · Geared")
        );
        let saved = library::list(dir.path());
        assert_eq!(saved.len(), 1);
        assert_eq!(std::fs::read_dir(dir.path()).unwrap().count(), 1);
        let info = &saved[0].info;
        assert_eq!((info.ticks, info.won), (250, Some(true)));
        assert_eq!(
            (info.server.as_str(), info.player.as_str()),
            ("teste", "Eu")
        );
        let mut reader = Reader::open(&saved[0].path).unwrap();
        let mut first = Vec::new();
        while first.len() < 4 {
            first.push(reader.next().unwrap().unwrap());
        }
        assert_eq!(
            first,
            [
                Record::Packet(join(2)),
                Record::Item(3, vec![255, 255]),
                Record::Packet(vec![0x03, 9]),
                Record::Mark(Kind::Start, String::new()),
            ],
            "o ping da conexão fica de fora"
        );
    }
}
