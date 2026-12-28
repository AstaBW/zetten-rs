//! O mod Música: acompanha o tocador numa thread própria. O jogo só lê o último resultado, nunca espera.
//!
//! No Windows a música vem do próprio sistema: é a mesma lista do painel de volume, onde o Spotify (e o
//! navegador, o Deezer...) dizem o que está tocando. Por isso não precisa de login nem de Premium.

use std::sync::mpsc::{Receiver, RecvTimeoutError, SyncSender, sync_channel};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::time::{Duration, Instant};

use mako_assets::Image;
use mako_client_base::music::{Command, NowPlaying};

const READ: Duration = Duration::from_millis(500);
const IDLE: Duration = Duration::from_secs(3);
const IDLE_AFTER: Duration = Duration::from_secs(5);
/// O tempo para o tocador obedecer antes de ler de novo.
const SETTLE: Duration = Duration::from_millis(150);
/// Por quanto tempo o clique vale mais que a leitura: o tocador demora a avisar que pausou.
const HOLD: Duration = Duration::from_millis(1500);
/// A capa às vezes chega depois do nome: olha de novo nestes tempos depois da troca de música.
const COVER_AT_MS: [u64; 3] = [0, 700, 2500];
const MAX_FAILURES: u32 = 5;
const MAX_QUEUE: usize = 3;
const RETRY: Duration = Duration::from_secs(2);

pub const COVER_SIZE: u32 = 128;
/// O raio dos cantos da capa, em fração do lado.
const COVER_RADIUS: f32 = 0.09;
const MAX_COVER_PIXELS: u64 = 16_000_000;

/// Este computador consegue?
pub const SUPPORTED: bool = cfg!(windows);

type Failure = Box<dyn std::error::Error>;

trait Source {
    fn read(&mut self, only_spotify: bool) -> Result<Option<NowPlaying>, Failure>;
    fn cover(&mut self, only_spotify: bool) -> Result<Option<Vec<u8>>, Failure>;
    fn control(&mut self, command: Command, only_spotify: bool) -> Result<(), Failure>;
}

type Opener = fn() -> Result<Box<dyn Source>, Failure>;

#[derive(Default)]
struct Shared {
    now: Option<Arc<NowPlaying>>,
    /// A capa, e quantas vezes ela já mudou.
    cover: (u64, Option<Arc<Image>>),
    only_spotify: bool,
    used_at: Option<Instant>,
    hold_until: Option<Instant>,
}

struct Running {
    shared: Arc<Mutex<Shared>>,
    commands: SyncSender<Command>,
}

pub struct Player {
    opener: Opener,
    running: Option<Running>,
}

fn lock(shared: &Mutex<Shared>) -> MutexGuard<'_, Shared> {
    shared.lock().unwrap_or_else(PoisonError::into_inner)
}

impl Default for Player {
    fn default() -> Self {
        Self {
            opener: open_system,
            running: None,
        }
    }
}

impl Player {
    pub fn start(&mut self) {
        if self.running.is_some() || !SUPPORTED {
            return;
        }
        let shared = Arc::new(Mutex::new(Shared {
            only_spotify: true,
            used_at: Some(Instant::now()),
            ..Shared::default()
        }));
        let (commands, asked) = sync_channel(MAX_QUEUE);
        let (opener, seen) = (self.opener, shared.clone());
        let started = std::thread::Builder::new()
            .name("zetten-musica".into())
            .spawn(move || follow(opener, &seen, &asked));
        match started {
            Ok(_) => self.running = Some(Running { shared, commands }),
            Err(error) => log::warn!("cannot follow the music: {error}"),
        }
    }

    /// A thread percebe sozinha que ninguém mais manda pedidos, e acaba.
    pub fn stop(&mut self) {
        self.running = None;
    }

    /// A música de agora; pode ser chamado a cada quadro.
    pub fn now(&self, only_spotify: bool) -> Option<Arc<NowPlaying>> {
        let mut shared = lock(&self.running.as_ref()?.shared);
        shared.used_at = Some(Instant::now());
        shared.only_spotify = only_spotify;
        shared.now.clone()
    }

    /// A capa de agora com o número dela, que muda junto com a imagem.
    pub fn cover(&self) -> (u64, Option<Arc<Image>>) {
        self.running
            .as_ref()
            .map_or((0, None), |running| lock(&running.shared).cover.clone())
    }

    pub fn press(&self, command: Command) {
        let Some(running) = &self.running else {
            return;
        };
        if running.commands.try_send(command).is_err() || command != Command::PlayPause {
            return;
        }
        let mut shared = lock(&running.shared);
        let now = Instant::now();
        if let Some(song) = &shared.now {
            shared.now = Some(Arc::new(song.toggled(now)));
            shared.hold_until = Some(now + HOLD);
        }
    }
}

fn publish(shared: &Mutex<Shared>, song: Option<&NowPlaying>, now: Instant) {
    let mut shared = lock(shared);
    let late = song.zip(shared.now.as_deref()).is_some_and(|(new, old)| {
        new.playing != old.playing
            && new.same_track(old)
            && shared.hold_until.is_some_and(|until| now < until)
    });
    if !late {
        shared.now = song.map(|song| Arc::new(song.clone()));
    }
}

/// A capa de uma música: quando olhar e o que já foi mostrado.
#[derive(Default)]
struct CoverWatch {
    track: Option<NowPlaying>,
    changed: Option<Instant>,
    tries: usize,
    shown: Vec<u8>,
}

impl CoverWatch {
    /// A capa nova a mostrar, quando mudou.
    fn follow(
        &mut self,
        source: &mut dyn Source,
        song: Option<&NowPlaying>,
        only_spotify: bool,
        now: Instant,
    ) -> Result<Option<Option<Image>>, Failure> {
        let Some(song) = song else {
            let had = self.track.is_some();
            *self = Self::default();
            return Ok(had.then_some(None));
        };
        if !self.track.as_ref().is_some_and(|old| old.same_track(song)) {
            self.track = Some(song.clone());
            self.changed = Some(now);
            self.tries = 0;
        }
        let passed = self
            .changed
            .map_or(0, |at| now.saturating_duration_since(at).as_millis() as u64);
        if COVER_AT_MS.get(self.tries).is_none_or(|&at| passed < at) {
            return Ok(None);
        }
        self.tries += 1;
        let bytes = source.cover(only_spotify)?.unwrap_or_default();
        // Sem imagem na primeira olhada: a capa antiga fica mais um instante, em vez de piscar.
        if bytes == self.shown || bytes.is_empty() && self.tries == 1 {
            return Ok(None);
        }
        let image = decode_cover(&bytes);
        self.shown = bytes;
        Ok(Some(image))
    }
}

fn follow(opener: Opener, shared: &Mutex<Shared>, asked: &Receiver<Command>) {
    let mut source: Option<Box<dyn Source>> = None;
    let mut watch = CoverWatch::default();
    let mut command = None;
    let mut failures = 0;
    loop {
        let only_spotify = lock(shared).only_spotify;
        let mut round = || -> Result<(), Failure> {
            let source = match &mut source {
                Some(source) => source,
                slot => slot.insert(opener()?),
            };
            if let Some(command) = command.take() {
                source.control(command, only_spotify)?;
                std::thread::sleep(SETTLE);
            }
            let song = source.read(only_spotify)?;
            let now = Instant::now();
            publish(shared, song.as_ref(), now);
            if let Some(image) = watch.follow(source.as_mut(), song.as_ref(), only_spotify, now)? {
                let mut shared = lock(shared);
                shared.cover = (shared.cover.0 + 1, image.map(Arc::new));
            }
            Ok(())
        };
        let wait = match round() {
            Ok(()) => {
                failures = 0;
                let used = lock(shared).used_at;
                if used.is_some_and(|at| at.elapsed() > IDLE_AFTER) {
                    IDLE
                } else {
                    READ
                }
            }
            Err(error) => {
                source = None;
                failures += 1;
                // Uma falha solta é normal (o tocador fechou no meio); repetida, este computador não tem como.
                if failures == MAX_FAILURES {
                    log::warn!("the music player does not answer; the Music mod stops: {error}");
                    publish(shared, None, Instant::now());
                    return;
                }
                if failures == 1 { READ } else { RETRY }
            }
        };
        match asked.recv_timeout(wait) {
            Ok(next) => command = Some(next),
            Err(RecvTimeoutError::Timeout) => command = None,
            Err(RecvTimeoutError::Disconnected) => return,
        }
    }
}

/// A capa pronta para a placa de vídeo: quadrada, pequena e com os cantos já redondos.
fn decode_cover(bytes: &[u8]) -> Option<Image> {
    let size = image::ImageReader::new(std::io::Cursor::new(bytes))
        .with_guessed_format()
        .ok()?
        .into_dimensions()
        .ok()?;
    if u64::from(size.0) * u64::from(size.1) > MAX_COVER_PIXELS {
        return None;
    }
    let picture = image::load_from_memory(bytes).ok()?.into_rgb8();
    Some(square_cover(&picture))
}

/// Corta o meio (o vídeo do navegador é deitado) e diminui fazendo a média: sem serrilhado.
fn square_cover(picture: &image::RgbImage) -> Image {
    let (w, h) = picture.dimensions();
    let side = w.min(h).max(1);
    let (left, top) = ((w - side.min(w)) / 2, (h - side.min(h)) / 2);
    let radius = COVER_SIZE as f32 * COVER_RADIUS;
    let mut rgba = Vec::with_capacity((COVER_SIZE * COVER_SIZE * 4) as usize);
    let span = |at: u32| {
        let from = at * side / COVER_SIZE;
        from..((at + 1) * side / COVER_SIZE).max(from + 1)
    };
    let corner = |at: u32| {
        let at = at as f32;
        (radius - (at + 0.5).min(COVER_SIZE as f32 - at - 0.5)).max(0.0)
    };
    for y in 0..COVER_SIZE {
        for x in 0..COVER_SIZE {
            let mut sum = [0_u64; 3];
            let mut count = 0;
            for sy in span(y) {
                for sx in span(x) {
                    let pixel = picture.get_pixel(left + sx, top + sy);
                    for (sum, part) in sum.iter_mut().zip(pixel.0) {
                        *sum += u64::from(part);
                    }
                    count += 1;
                }
            }
            let inside = (radius + 0.5 - corner(x).hypot(corner(y))).clamp(0.0, 1.0);
            rgba.extend(sum.map(|sum| (sum / count) as u8));
            rgba.push((255.0 * inside).round() as u8);
        }
    }
    Image {
        width: COVER_SIZE,
        height: COVER_SIZE,
        rgba,
    }
}

#[cfg(not(windows))]
fn open_system() -> Result<Box<dyn Source>, Failure> {
    Err("this system has no music list".into())
}

#[cfg(windows)]
fn open_system() -> Result<Box<dyn Source>, Failure> {
    Ok(Box::new(system::Media::new()?))
}

#[cfg(windows)]
mod system {
    use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

    use windows::Media::Control::{
        GlobalSystemMediaTransportControlsSession as Session,
        GlobalSystemMediaTransportControlsSessionManager as Manager,
        GlobalSystemMediaTransportControlsSessionPlaybackStatus as Status,
    };
    use windows::Storage::Streams::DataReader;

    use super::{Command, Failure, NowPlaying, Source};
    use mako_client_base::music::clean;

    const TIMEOUT: Duration = Duration::from_secs(2);
    const MAX_COVER: u64 = 4 << 20;
    const WANTED: &str = "spotify";
    /// Do ano 1601 (relógio do Windows) até 1970, em ms.
    const EPOCH_1601: i64 = 11_644_473_600_000;

    /// Espera uma operação do Windows, no máximo dois segundos.
    macro_rules! wait {
        ($operation:expr) => {{
            let operation = $operation;
            let limit = Instant::now() + TIMEOUT;
            while operation.Status()?.0 == 0 {
                if Instant::now() > limit {
                    let _ = operation.Cancel();
                    return Err("Windows took too long to answer".into());
                }
                std::thread::sleep(Duration::from_millis(2));
            }
            operation.GetResults()?
        }};
    }

    pub struct Media {
        manager: Manager,
    }

    fn playing(session: &Session) -> bool {
        session
            .GetPlaybackInfo()
            .and_then(|info| info.PlaybackStatus())
            .is_ok_and(|status| status == Status::Playing)
    }

    fn app(session: &Session) -> String {
        session
            .SourceAppUserModelId()
            .map(|name| name.to_string_lossy())
            .unwrap_or_default()
    }

    impl Media {
        pub fn new() -> Result<Self, Failure> {
            let manager = wait!(Manager::RequestAsync()?);
            Ok(Self { manager })
        }

        /// O Spotify; sem ele tocando, e se puder, o que o Windows considera o atual.
        fn session(&self, only_spotify: bool) -> Result<Option<Session>, Failure> {
            let list = self.manager.GetSessions()?;
            // A lista pode mudar no meio: o que sumiu fica de fora.
            let spotify = (0..list.Size()?)
                .filter_map(|at| list.GetAt(at).ok())
                .find(|session| app(session).to_lowercase().contains(WANTED));
            if only_spotify || spotify.as_ref().is_some_and(playing) {
                return Ok(spotify);
            }
            // Sem nenhum tocador o Windows responde vazio, que aqui chega como erro.
            let current = self.manager.GetCurrentSession().ok();
            Ok(match (spotify, current) {
                (None, current) => current,
                (Some(_), Some(current)) if playing(&current) => Some(current),
                (spotify, _) => spotify,
            })
        }
    }

    impl Source for Media {
        fn read(&mut self, only_spotify: bool) -> Result<Option<NowPlaying>, Failure> {
            let Some(session) = self.session(only_spotify)? else {
                return Ok(None);
            };
            let playing = playing(&session);
            let about = wait!(session.TryGetMediaPropertiesAsync()?);
            let title = clean(&about.Title()?.to_string_lossy());
            let mut artist = clean(&about.Artist()?.to_string_lossy());
            if artist.is_empty() {
                artist = clean(&about.AlbumArtist()?.to_string_lossy());
            }
            if title.is_empty() && artist.is_empty() {
                // Aberto, mas sem nada tocado ainda.
                return Ok(None);
            }
            let read_at = Instant::now();
            let (mut position, mut duration) = (0, 0);
            if let Ok(line) = session.GetTimelineProperties() {
                duration = (line.EndTime()?.Duration / 10_000).max(0);
                position = (line.Position()?.Duration / 10_000).max(0);
                // A posição é a do último aviso do tocador: soma o que já passou desde ele.
                let told = line.LastUpdatedTime()?.UniversalTime / 10_000 - EPOCH_1601;
                let clock = SystemTime::now().duration_since(UNIX_EPOCH)?.as_millis() as i64;
                let age = clock.saturating_sub(told);
                if playing && age > 0 && age < duration.max(1) {
                    position += age;
                }
            }
            Ok(Some(NowPlaying {
                title,
                artist,
                album: clean(&about.AlbumTitle()?.to_string_lossy()),
                app: app(&session),
                playing,
                duration: duration as u64,
                position: position as u64,
                read_at,
            }))
        }

        fn cover(&mut self, only_spotify: bool) -> Result<Option<Vec<u8>>, Failure> {
            let Some(session) = self.session(only_spotify)? else {
                return Ok(None);
            };
            let about = wait!(session.TryGetMediaPropertiesAsync()?);
            let Ok(picture) = about.Thumbnail() else {
                return Ok(None);
            };
            let stream = wait!(picture.OpenReadAsync()?);
            let size = stream.Size()?.min(MAX_COVER) as u32;
            let reader = DataReader::CreateDataReader(&stream.GetInputStreamAt(0)?)?;
            let read = wait!(reader.LoadAsync(size)?);
            let mut bytes = vec![0; read as usize];
            reader.ReadBytes(&mut bytes)?;
            let _ = reader.Close();
            Ok(Some(bytes).filter(|bytes| !bytes.is_empty()))
        }

        fn control(&mut self, command: Command, only_spotify: bool) -> Result<(), Failure> {
            let Some(session) = self.session(only_spotify)? else {
                return Ok(());
            };
            let asked = match command {
                Command::Previous => session.TrySkipPreviousAsync()?,
                Command::PlayPause => session.TryTogglePlayPauseAsync()?,
                Command::Next => session.TrySkipNextAsync()?,
            };
            wait!(asked);
            Ok(())
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn song(title: &str, playing: bool) -> NowPlaying {
        NowPlaying {
            title: title.into(),
            artist: String::new(),
            album: String::new(),
            app: "Spotify.exe".into(),
            playing,
            duration: 9000,
            position: 0,
            read_at: Instant::now(),
        }
    }

    #[test]
    fn zetten_music_click_wins_over_a_late_reading() {
        let now = Instant::now();
        let shared = Mutex::new(Shared {
            now: Some(Arc::new(song("a", false))),
            hold_until: Some(now + HOLD),
            ..Shared::default()
        });
        publish(&shared, Some(&song("a", true)), now);
        assert!(!lock(&shared).now.as_ref().unwrap().playing);
        publish(&shared, Some(&song("b", true)), now);
        assert!(lock(&shared).now.as_ref().unwrap().playing);
        publish(&shared, None, now);
        assert!(lock(&shared).now.is_none());
    }

    struct Fake(Vec<Option<Vec<u8>>>);

    impl Source for Fake {
        fn read(&mut self, _: bool) -> Result<Option<NowPlaying>, Failure> {
            Ok(None)
        }
        fn cover(&mut self, _: bool) -> Result<Option<Vec<u8>>, Failure> {
            Ok(self.0.remove(0))
        }
        fn control(&mut self, _: Command, _: bool) -> Result<(), Failure> {
            Ok(())
        }
    }

    fn png(w: u32, h: u32) -> Vec<u8> {
        let picture = image::RgbImage::from_pixel(w, h, image::Rgb([200, 40, 10]));
        let mut out = std::io::Cursor::new(Vec::new());
        picture.write_to(&mut out, image::ImageFormat::Png).unwrap();
        out.into_inner()
    }

    #[test]
    fn zetten_music_cover_is_looked_for_again_after_the_name_changes() {
        let start = Instant::now();
        let after = |ms| start + Duration::from_millis(ms);
        let mut source = Fake(vec![None, Some(png(8, 8)), Some(png(8, 8))]);
        let mut watch = CoverWatch::default();
        let track = song("a", true);
        let mut look = |ms, song| {
            watch
                .follow(&mut source, song, true, after(ms))
                .unwrap()
                .map(|image| image.is_some())
        };
        assert_eq!(look(0, Some(&track)), None);
        assert_eq!(look(500, Some(&track)), None);
        assert_eq!(look(800, Some(&track)), Some(true));
        assert_eq!(look(2600, Some(&track)), None);
        assert_eq!(look(9000, Some(&track)), None);
        assert_eq!(look(9500, None), Some(false));
        assert_eq!(look(9600, None), None);
    }

    #[test]
    fn zetten_music_cover_is_square_with_round_corners() {
        let cover = decode_cover(&png(300, 200)).unwrap();
        assert_eq!((cover.width, cover.height), (COVER_SIZE, COVER_SIZE));
        assert_eq!(cover.rgba[3], 0);
        let middle = ((COVER_SIZE / 2 * COVER_SIZE + COVER_SIZE / 2) * 4) as usize;
        assert_eq!(cover.rgba[middle..middle + 4], [200, 40, 10, 255]);
        assert!(decode_cover(b"not a picture").is_none());
    }
}
