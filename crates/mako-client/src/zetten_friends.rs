//! Os amigos (`Friends`, `FriendImages` e `FriendToast` do ZETTEN em Java): a lista, a conversa, a ligação ao vivo e as
//! imagens. Nada aqui espera a rede: cada pedido vai para uma thread e a resposta entra no próximo `tick`.

use std::collections::{HashMap, HashSet};
use std::io::Cursor;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::mpsc::{Receiver, Sender, channel};
use std::time::{Duration, Instant};

use base64::Engine;
use base64::engine::general_purpose::STANDARD;
use image::imageops::FilterType;
use image::{DynamicImage, ImageFormat, ImageReader, Limits, RgbImage, RgbaImage};
use mako_auth::{CloudError, LiveSocket, Player, ZettenCloud};
use mako_render::Ui;
use mako_world::SkinModel;
use serde_json::{Map, Value};

use crate::heads;
use crate::zetten_ui::{self as z, area};

const STEP: Duration = Duration::from_secs(1);
/// A primeira busca espera o jogo abrir.
const CALM: Duration = Duration::from_secs(6);
const PING: Duration = Duration::from_secs(50);
const RETRY: Duration = Duration::from_secs(15);
const RETRY_MAX: Duration = Duration::from_secs(15 * 60);
/// Uma ligação que durou isto zera a conta de falhas.
const STEADY: Duration = Duration::from_secs(60);
const TOAST: f32 = 5.0;
/// Quantas imagens ficam na memória.
const MAX_PICTURES: usize = 32;
const MAX_SIDE: u32 = 16_384;
const SEND_BYTES: usize = 700 * 1024;
const SEND_WIDTH: u32 = 1920;
const SEND_SIDE: u32 = 4096;
/// O lado da folha onde as fotos vão para a placa de vídeo.
pub const SHEET: u32 = 2048;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Where {
    #[default]
    Offline,
    Game,
    Launcher,
}

impl Where {
    fn read(text: &str) -> Self {
        match text {
            "" => Self::Offline,
            "game" => Self::Game,
            _ => Self::Launcher,
        }
    }

    pub fn text(self) -> &'static str {
        match self {
            Self::Offline => "Offline",
            Self::Game => "No jogo",
            Self::Launcher => "No launcher",
        }
    }
}

/// O resumo da última mensagem de uma conversa.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Last {
    text: String,
    mine: bool,
}

impl Last {
    pub fn line(&self) -> String {
        let text = if self.text.is_empty() {
            "Imagem".to_owned()
        } else {
            self.text.replace('\n', " ")
        };
        if self.mine {
            format!("Você: {text}")
        } else {
            text
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Person {
    pub id: String,
    pub name: String,
    /// Conta da Microsoft; senão, conta ZETTEN.
    pub original: bool,
    pub online: Where,
    pub unread: u32,
    pub last: Option<Last>,
}

impl Person {
    fn read(value: &Value) -> Option<Self> {
        let id = value.get("id")?.as_str()?.to_owned();
        let text = |key: &str| value.get(key).and_then(Value::as_str).unwrap_or_default();
        let last = value.get("last").filter(|last| last.is_object());
        Some(Self {
            name: text("name").to_owned(),
            original: value
                .get("original")
                .and_then(Value::as_bool)
                .unwrap_or(!id.starts_with('z')),
            online: Where::read(text("online")),
            unread: value.get("unread").and_then(Value::as_u64).unwrap_or(0) as u32,
            last: last.map(|last| Last {
                text: last
                    .get("text")
                    .and_then(Value::as_str)
                    .unwrap_or_default()
                    .to_owned(),
                mine: last.get("mine").and_then(Value::as_bool).unwrap_or(false),
            }),
            id,
        })
    }

    fn list(reply: &Map<String, Value>, key: &str) -> Vec<Self> {
        let list = reply.get(key).and_then(Value::as_array);
        list.into_iter().flatten().filter_map(Self::read).collect()
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Message {
    pub id: i64,
    pub mine: bool,
    pub text: String,
    /// O código da imagem, ou vazio.
    pub image: String,
    pub size: (u32, u32),
    pub at: i64,
}

impl Message {
    fn read(value: &Value) -> Option<Self> {
        let text = |key: &str| {
            let text = value.get(key).and_then(Value::as_str);
            text.unwrap_or_default().to_owned()
        };
        let side = |key: &str| {
            let side = value.get(key).and_then(Value::as_u64).unwrap_or(0);
            side.min(u64::from(MAX_SIDE)) as u32
        };
        Some(Self {
            id: value.get("id")?.as_i64()?,
            mine: value.get("mine").and_then(Value::as_bool).unwrap_or(false),
            text: text("text"),
            image: text("image"),
            size: (side("w"), side("h")),
            at: value.get("at").and_then(Value::as_i64).unwrap_or(0),
        })
    }

    fn summary(&self) -> Last {
        Last {
            text: self.text.clone(),
            mine: self.mine,
        }
    }
}

/// O que cada erro do serviço quer dizer, com as palavras do Java.
pub fn explain(code: &str) -> &'static str {
    match code {
        "no_player" => "Ninguém com esse nick usa o ZETTEN ainda.",
        "bad_nick" => "Nick inválido.",
        "yourself" => "Esse é o seu nick.",
        "friends_full" => "Sua lista está cheia (100 amigos).",
        "other_full" => "A lista dessa pessoa está cheia.",
        "too_many_requests" => "Muitos pedidos hoje. Tente amanhã.",
        "no_request" => "Esse pedido não existe mais.",
        "not_friends" => "Vocês não são mais amigos.",
        "too_fast" => "Calma! Espere um pouco para mandar mais.",
        "bad_image" => "Não deu para abrir essa imagem.",
        "too_big" => "A imagem é grande demais.",
        "too_many_pictures" => "Você já mandou 40 imagens hoje.",
        "offline" => "Entre com uma conta para usar os amigos.",
        "disabled" => "Esta conta está desativada.",
        "network" => "Sem conexão. Tente de novo.",
        _ => "Algo deu errado. Tente de novo.",
    }
}

// ---- imagens

/// Uma imagem em RGBA, já no tamanho de mostrar.
#[derive(Debug)]
pub struct Pixels {
    pub size: (u32, u32),
    pub rgba: Vec<u8>,
}

impl From<RgbaImage> for Pixels {
    fn from(image: RgbaImage) -> Self {
        Self {
            size: image.dimensions(),
            rgba: image.into_raw(),
        }
    }
}

fn open_image(bytes: &[u8]) -> Option<DynamicImage> {
    let mut reader = ImageReader::new(Cursor::new(bytes))
        .with_guessed_format()
        .ok()?;
    if !matches!(reader.format(), Some(ImageFormat::Png | ImageFormat::Jpeg)) {
        return None;
    }
    let mut limits = Limits::default();
    limits.max_image_width = Some(MAX_SIDE);
    limits.max_image_height = Some(MAX_SIDE);
    reader.limits(limits);
    reader.decode().ok()
}

fn shrink(image: &DynamicImage, (w, h): (u32, u32)) -> Pixels {
    let small = if image.width() > w || image.height() > h {
        image.resize(w, h, FilterType::Triangle).into_rgba8()
    } else {
        image.to_rgba8()
    };
    small.into()
}

/// Sem transparência: por cima de preto, como o Java faz.
fn flatten(image: &DynamicImage) -> RgbImage {
    if !image.color().has_alpha() {
        return image.to_rgb8();
    }
    let image = image.to_rgba8();
    RgbImage::from_fn(image.width(), image.height(), |x, y| {
        let [r, g, b, a] = image.get_pixel(x, y).0;
        image::Rgb([r, g, b].map(|c| (u16::from(c) * u16::from(a) / 255) as u8))
    })
}

/// A imagem em JPEG dentro do limite do serviço: primeiro cai a qualidade, depois o tamanho.
fn jpeg(image: &RgbImage) -> Result<Vec<u8>, &'static str> {
    let (w, h) = image.dimensions();
    if w == 0 || h == 0 {
        return Err("bad_image");
    }
    let tall = (u64::from(SEND_SIDE) * u64::from(w) / u64::from(h)) as u32;
    let mut width = w.min(SEND_WIDTH).min(tall);
    while width >= 64 {
        let height = (u64::from(h) * u64::from(width)).div_ceil(u64::from(w)) as u32;
        let height = height.clamp(1, SEND_SIDE);
        let small;
        let image = if width == w {
            image
        } else {
            small = image::imageops::resize(image, width, height, FilterType::Triangle);
            &small
        };
        for quality in [90, 78, 66, 54] {
            let mut out = Vec::new();
            image::codecs::jpeg::JpegEncoder::new_with_quality(&mut out, quality)
                .encode_image(image)
                .map_err(|_| "bad_image")?;
            if out.len() <= SEND_BYTES {
                return Ok(out);
            }
        }
        width = width * 3 / 4;
    }
    Err("too_big")
}

/// As prints mais novas desta pasta.
fn screenshots(folder: &Path, most: usize) -> Vec<PathBuf> {
    let files = std::fs::read_dir(folder).into_iter().flatten().flatten();
    let mut list: Vec<_> = files
        .filter_map(|file| {
            let path = file.path();
            let png = path.extension()?.eq_ignore_ascii_case("png");
            let info = file.metadata().ok().filter(|info| png && info.is_file())?;
            Some((info.modified().ok()?, path))
        })
        .collect();
    list.sort_by(|a, b| b.cmp(a));
    list.truncate(most);
    list.into_iter().map(|(_, path)| path).collect()
}

/// Qual imagem.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum Key {
    /// Da conversa.
    Chat(String),
    /// Uma print deste PC.
    Shot(PathBuf),
    /// Da conversa, no tamanho de ver em tela cheia.
    Zoom(String),
}

impl Key {
    /// O tamanho do lugar dela na folha.
    fn cell(&self) -> (u32, u32) {
        match self {
            Self::Chat(_) => (682, 512),
            Self::Shot(_) => (341, 256),
            Self::Zoom(_) => (SHEET, SHEET),
        }
    }
}

enum Loaded {
    Waiting,
    Gone,
    Ready(Arc<Pixels>),
}

struct Picture {
    loaded: Loaded,
    /// O arquivo recebido, para abrir maior depois.
    file: Option<Arc<Vec<u8>>>,
    used: u64,
}

/// O que desenhar no lugar de uma imagem.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum View {
    Waiting,
    Gone,
    /// O pedaço da folha e a largura dividida pela altura.
    Shown([f32; 4], f32),
}

/// Um pedaço da folha que mudou.
pub struct Patch {
    pub at: (u32, u32),
    pub pixels: Arc<Pixels>,
}

/// As fotos à vista, lado a lado na imagem grande da interface.
#[derive(Default)]
struct Sheet {
    cell: (u32, u32),
    cells: Vec<Option<(Key, u64)>>,
    patches: Vec<Patch>,
}

impl Sheet {
    fn place(&mut self, key: &Key, pixels: &Arc<Pixels>, now: u64) -> View {
        let cell = key.cell();
        if self.cell != cell {
            self.cell = cell;
            self.patches.clear();
            self.cells.clear();
            let count = (SHEET / cell.0) * (SHEET / cell.1);
            self.cells.resize(count as usize, None);
        }
        let held = self
            .cells
            .iter()
            .position(|cell| cell.as_ref().is_some_and(|(held, _)| held == key));
        let columns = SHEET / cell.0;
        let corner = |index: usize| {
            (
                index as u32 % columns * cell.0,
                index as u32 / columns * cell.1,
            )
        };
        let index = match held {
            Some(index) => index,
            None => {
                // O lugar vazio, ou o de quem não aparece há mais tempo.
                let used = |index: &usize| self.cells[*index].as_ref().map(|(_, used)| *used);
                let Some(index) = (0..self.cells.len()).min_by_key(used) else {
                    return View::Waiting;
                };
                if used(&index) == Some(now) {
                    return View::Waiting;
                }
                let at = corner(index);
                self.patches.retain(|patch| patch.at != at);
                self.patches.push(Patch {
                    at,
                    pixels: pixels.clone(),
                });
                index
            }
        };
        self.cells[index] = Some((key.clone(), now));
        let (x, y) = corner(index);
        let (w, h) = pixels.size;
        let at = |pixel: u32, inside: f32| (pixel as f32 + inside) / SHEET as f32;
        let region = [at(x, 0.5), at(y, 0.5), at(x + w, -0.5), at(y + h, -0.5)];
        View::Shown(region, w as f32 / h.max(1) as f32)
    }
}

/// A imagem escolhida para mandar.
#[derive(Clone)]
pub struct Attachment {
    pub name: String,
    image: Arc<DynamicImage>,
}

// ---- threads

enum Job {
    Call {
        path: &'static str,
        body: Map<String, Value>,
        what: What,
    },
    SendImage {
        to: String,
        text: String,
        image: Arc<DynamicImage>,
    },
    Picture(Key, Option<Arc<Vec<u8>>>),
    Face(Person),
    Shots(PathBuf),
    Attach(PathBuf),
    Paste,
}

/// Para que foi o pedido.
#[derive(Debug, Clone, PartialEq, Eq)]
enum What {
    List,
    Add,
    /// Responder, desfazer ou bloquear.
    Change,
    Chat(String),
    /// A conversa aberta de novo, para achar o que chegou antes de a ligação abrir.
    Newest(String),
    Older(String),
    Sent(String),
    Seen,
}

enum News {
    Reply(What, Result<Map<String, Value>, CloudError>),
    Picture(Key, Option<(Pixels, Option<Arc<Vec<u8>>>)>),
    Face(String, Option<Vec<u8>>),
    Shots(Vec<PathBuf>),
    Attached(Attachment),
    /// A imagem do PC não abriu.
    NotAttached,
    Live(Result<LiveSocket, CloudError>),
}

type Post = Sender<(u32, News)>;

fn run(cloud: &ZettenCloud, player: &Player, job: Job) -> Option<News> {
    Some(match job {
        Job::Call { path, body, what } => News::Reply(what, cloud.authed(player, path, body)),
        Job::SendImage { to, text, image } => {
            let what = What::Sent(to.clone());
            match jpeg(&flatten(&image)) {
                Err(code) => News::Reply(what, Err(CloudError(code.into()))),
                Ok(file) => {
                    let mut body = Map::new();
                    body.insert("id".into(), to.into());
                    body.insert("text".into(), text.into());
                    body.insert("jpeg".into(), STANDARD.encode(file).into());
                    News::Reply(what, cloud.authed(player, "/chat/image", body))
                }
            }
        }
        Job::Picture(key, file) => {
            let picture = load_picture(cloud, player, &key, file);
            News::Picture(key, picture)
        }
        Job::Face(person) => {
            let uuid = person.original.then_some(person.id.as_str());
            let skin = cloud.skin(uuid, &person.name);
            News::Face(person.id, skin)
        }
        Job::Shots(folder) => News::Shots(screenshots(&folder, 30)),
        Job::Attach(path) => {
            let image = std::fs::read(&path)
                .ok()
                .and_then(|bytes| open_image(&bytes));
            match image {
                None => News::NotAttached,
                Some(image) => News::Attached(Attachment {
                    name: path
                        .file_name()
                        .map(|name| name.to_string_lossy().into_owned())
                        .unwrap_or_default(),
                    image: Arc::new(image),
                }),
            }
        }
        Job::Paste => {
            let (size, rgba) = crate::image_clipboard::read()?;
            if size.0.max(size.1) > MAX_SIDE {
                return None;
            }
            let image = RgbaImage::from_raw(size.0, size.1, rgba)?;
            News::Attached(Attachment {
                name: "copiada".into(),
                image: Arc::new(DynamicImage::ImageRgba8(image)),
            })
        }
    })
}

fn load_picture(
    cloud: &ZettenCloud,
    player: &Player,
    key: &Key,
    file: Option<Arc<Vec<u8>>>,
) -> Option<(Pixels, Option<Arc<Vec<u8>>>)> {
    let id = match key {
        Key::Shot(path) => {
            let image = open_image(&std::fs::read(path).ok()?)?;
            return Some((shrink(&image, key.cell()), None));
        }
        Key::Chat(id) | Key::Zoom(id) => id,
    };
    let file = match file {
        Some(file) => file,
        None => {
            let mut body = Map::new();
            body.insert("image".into(), id.as_str().into());
            let reply = cloud.authed(player, "/chat/picture", body).ok()?;
            Arc::new(STANDARD.decode(reply.get("jpeg")?.as_str()?).ok()?)
        }
    };
    let image = open_image(&file)?;
    Some((shrink(&image, key.cell()), Some(file)))
}

/// Conversas, envio de imagens e downloads não esperam uns pelos outros.
struct Lanes {
    calls: Sender<(u32, Player, Job)>,
    sends: Sender<(u32, Player, Job)>,
    pictures: Sender<(u32, Player, Job)>,
    faces: Sender<(u32, Player, Job)>,
    post: Post,
    news: Receiver<(u32, News)>,
}

impl Lanes {
    fn start(cloud: &ZettenCloud) -> Option<Self> {
        let (post, news) = channel();
        let lane = |name: &str| {
            let (sender, jobs) = channel::<(u32, Player, Job)>();
            let (cloud, post) = (cloud.clone(), post.clone());
            std::thread::Builder::new()
                .name(format!("zetten-friends-{name}"))
                .spawn(move || {
                    for (turn, player, job) in jobs {
                        if let Some(news) = run(&cloud, &player, job)
                            && post.send((turn, news)).is_err()
                        {
                            return;
                        }
                    }
                })
                .map_err(|error| log::warn!("amigos desligados: {error}"))
                .ok()
                .map(|_| sender)
        };
        Some(Self {
            calls: lane("calls")?,
            sends: lane("sends")?,
            pictures: lane("pictures")?,
            faces: lane("faces")?,
            post,
            news,
        })
    }
}

/// O rosto de alguém: a skin baixada e o lugar dela na placa de vídeo.
struct Face {
    /// `None` enquanto baixa; vazia se não tem.
    png: Option<Vec<u8>>,
    slot: Option<u16>,
    /// Apareceu desde a última vez que os rostos foram postos.
    seen: bool,
}

struct Toast {
    who: Person,
    text: String,
    since: Instant,
}

/// O que a tela precisa saber que aconteceu.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Event {
    Error(String),
    /// O pedido foi aceito pelo serviço: já são amigos ou ele ficou esperando.
    Added {
        friends: bool,
    },
    Sent {
        to: String,
    },
    Attached,
}

#[derive(Default)]
pub struct Friends {
    cloud: Option<ZettenCloud>,
    lanes: Option<Lanes>,
    player: Option<Player>,
    /// Sobe a cada troca de conta: respostas da outra não entram.
    turn: u32,
    looked: Option<Instant>,
    /// A tela está aberta.
    pub screen: bool,
    pub friends: Vec<Person>,
    pub requests: Vec<Person>,
    pub sent: Vec<Person>,
    pub blocked: Vec<Person>,
    /// Duas contas com o mesmo nick.
    pub choices: Vec<Person>,
    pub loaded: bool,
    pub problem: Option<String>,
    loading: bool,
    first_at: Option<Instant>,
    /// A conversa aberta.
    open: Option<String>,
    messages: Option<Vec<Message>>,
    pub more: bool,
    older: bool,
    pub sending: bool,
    pub image: Option<Attachment>,
    pub drafts: HashMap<String, String>,
    shots: Option<Vec<PathBuf>>,
    live: Option<LiveSocket>,
    live_since: Option<Instant>,
    connecting: bool,
    pinged: Option<Instant>,
    failures: u32,
    retry_at: Option<Instant>,
    toast: Option<Toast>,
    /// Mostrar o aviso de mensagem.
    pub notices: bool,
    pictures: HashMap<Key, Picture>,
    frame: u64,
    sheet: Sheet,
    faces: HashMap<String, Face>,
    events: Vec<Event>,
}

impl Friends {
    pub fn new(cloud: Option<ZettenCloud>) -> Self {
        Self {
            cloud,
            notices: true,
            ..Self::default()
        }
    }

    /// Há uma conta que o serviço conhece.
    pub fn usable(&self) -> bool {
        let known = |player: &Player| player.session.is_some() || player.zetten.is_some();
        self.cloud.is_some() && self.player.as_ref().is_some_and(known)
    }

    /// Pedidos e mensagens esperando, para o número nos botões.
    pub fn waiting(&self) -> u32 {
        let unread: u32 = self.friends.iter().map(|person| person.unread).sum();
        self.requests.len() as u32 + unread
    }

    pub fn current(&self) -> Option<&Person> {
        let open = self.open.as_ref()?;
        self.friends.iter().find(|person| person.id == *open)
    }

    pub fn messages(&self) -> Option<&[Message]> {
        self.messages.as_deref()
    }

    pub fn take_events(&mut self) -> Vec<Event> {
        std::mem::take(&mut self.events)
    }

    fn fail(&mut self, code: impl Into<String>) {
        self.events.push(Event::Error(code.into()));
    }

    fn post(&mut self, job: Job) -> bool {
        if self.lanes.is_none()
            && let Some(cloud) = &self.cloud
        {
            self.lanes = Lanes::start(cloud);
        }
        let (Some(lanes), Some(player)) = (&self.lanes, &self.player) else {
            return false;
        };
        let lane = match job {
            Job::Call { .. } => &lanes.calls,
            Job::SendImage { .. } | Job::Attach(_) | Job::Paste => &lanes.sends,
            Job::Picture(..) | Job::Shots(_) => &lanes.pictures,
            Job::Face(_) => &lanes.faces,
        };
        lane.send((self.turn, player.clone(), job)).is_ok()
    }

    fn call<const N: usize>(
        &mut self,
        path: &'static str,
        body: [(&str, Value); N],
        what: What,
    ) -> bool {
        let body = body.map(|(key, value)| (key.to_owned(), value));
        self.post(Job::Call {
            path,
            body: body.into_iter().collect(),
            what,
        })
    }

    /// Uma vez por quadro.
    pub fn tick(&mut self, now: Instant, player: Option<&Player>) {
        if self.cloud.is_none() {
            return;
        }
        self.frame += 1;
        if self.player.as_ref() != player {
            self.forget();
            self.player = player.cloned();
            self.first_at = Some(now + CALM);
        }
        self.hear();
        if self
            .looked
            .is_some_and(|at| now.saturating_duration_since(at) < STEP)
        {
            return;
        }
        self.looked = Some(now);
        if !self.usable() {
            return;
        }
        if self.first_at.is_some_and(|at| now >= at) {
            self.first_at = None;
            self.load();
        }
        self.keep_live(now);
    }

    /// Outra conta: nada da anterior fica.
    fn forget(&mut self) {
        *self = Self {
            cloud: self.cloud.take(),
            lanes: self.lanes.take(),
            turn: self.turn.wrapping_add(1),
            looked: self.looked,
            screen: self.screen,
            notices: self.notices,
            frame: self.frame,
            ..Self::default()
        };
    }

    // ---- ao vivo

    fn keep_live(&mut self, now: Instant) {
        let company =
            !self.friends.is_empty() || !self.requests.is_empty() || !self.sent.is_empty();
        let needed = self.screen || company;
        if let Some(live) = &self.live {
            if !needed {
                self.live = None;
            } else if self
                .pinged
                .is_none_or(|at| now.saturating_duration_since(at) >= PING)
            {
                self.pinged = Some(now);
                live.send("ping".into());
            }
            return;
        }
        let early = self.retry_at.is_some_and(|at| now < at);
        if !needed || !self.loaded || self.connecting || early {
            return;
        }
        let (Some(cloud), Some(player), Some(lanes)) = (&self.cloud, &self.player, &self.lanes)
        else {
            return;
        };
        let (cloud, player) = (cloud.clone(), player.clone());
        let (post, turn) = (lanes.post.clone(), self.turn);
        // Ligar pode demorar, e acontece poucas vezes: uma thread só para isso.
        let spawned = std::thread::Builder::new()
            .name("zetten-friends-live".into())
            .spawn(move || {
                let live = cloud.pass(&player).and_then(|pass| {
                    LiveSocket::open(cloud.base(), "/friends/live?app=game", &pass)
                });
                let _ = post.send((turn, News::Live(live)));
            });
        self.connecting = spawned.is_ok();
    }

    fn dropped(&mut self) {
        let now = Instant::now();
        let steady = self
            .live_since
            .take()
            .is_some_and(|at| now.saturating_duration_since(at) > STEADY);
        self.live = None;
        self.failures = if steady { 0 } else { self.failures };
        let wait = (RETRY * (1 << self.failures.min(6))).min(RETRY_MAX);
        // Quem caiu junto não volta junto.
        let mut noise = [0; 2];
        let _ = getrandom::fill(&mut noise);
        let spread = Duration::from_millis(u64::from(u16::from_le_bytes(noise)) % 5000);
        self.failures += 1;
        self.retry_at = Some(now + wait + spread);
    }

    fn listen(&mut self) {
        loop {
            let next = match &self.live {
                Some(live) => live.next(),
                None => return,
            };
            match next {
                Ok(None) => return,
                Ok(Some(text)) => self.told(&text),
                Err(_) => return self.dropped(),
            }
        }
    }

    /// Uma notícia da ligação ao vivo.
    fn told(&mut self, text: &str) {
        let Ok(news) = serde_json::from_str::<Value>(text) else {
            return;
        };
        let of = |key: &str| news.get(key).and_then(Value::as_str).unwrap_or_default();
        let who = of("u").to_owned();
        let at = self.friends.iter().position(|person| person.id == who);
        match (of("t"), at) {
            ("friends", _) | ("msg", None) => self.load(),
            ("on", Some(at)) => self.friends[at].online = Where::read(of("app")),
            ("off", Some(at)) => self.friends[at].online = Where::Offline,
            ("read", Some(at)) => self.friends[at].unread = 0,
            ("msg", Some(_)) => {
                let Some(message) = news.get("m").and_then(Message::read) else {
                    return;
                };
                self.put(&who, message.clone());
                if message.mine {
                    return;
                }
                let Some(person) = self.friends.iter_mut().find(|person| person.id == who) else {
                    return;
                };
                person.unread += 1;
                if self.screen && self.open.as_deref() == Some(who.as_str()) {
                    self.seen();
                } else if self.notices {
                    self.toast = Some(Toast {
                        who: person.clone(),
                        text: message.summary().line(),
                        since: Instant::now(),
                    });
                }
            }
            _ => {}
        }
    }

    // ---- respostas

    fn hear(&mut self) {
        loop {
            let Some((turn, news)) = self
                .lanes
                .as_ref()
                .and_then(|lanes| lanes.news.try_recv().ok())
            else {
                break;
            };
            if turn == self.turn {
                self.take(news);
            }
        }
        self.listen();
    }

    fn take(&mut self, news: News) {
        match news {
            News::Reply(what, reply) => self.replied(what, reply),
            News::Picture(key, loaded) => {
                let Some(picture) = self.pictures.get_mut(&key) else {
                    return;
                };
                match loaded {
                    None => picture.loaded = Loaded::Gone,
                    Some((pixels, file)) => {
                        picture.loaded = Loaded::Ready(Arc::new(pixels));
                        picture.file = file;
                    }
                }
            }
            News::Face(id, png) => {
                if let Some(face) = self.faces.get_mut(&id) {
                    face.png = Some(png.unwrap_or_default());
                }
            }
            News::Shots(list) => self.shots = Some(list),
            News::Attached(image) => {
                if self.open.is_some() {
                    self.image = Some(image);
                    self.events.push(Event::Attached);
                }
            }
            News::NotAttached => self.fail("bad_image"),
            News::Live(Ok(live)) => {
                self.connecting = false;
                let now = Instant::now();
                self.live = Some(live);
                self.live_since = Some(now);
                self.pinged = Some(now);
                // O que chegou antes de a ligação abrir.
                self.load();
                if let Some(id) = self.open.clone().filter(|_| self.messages.is_some()) {
                    self.call("/chat/list", [("id", id.as_str().into())], What::Newest(id));
                }
            }
            News::Live(Err(error)) => {
                self.connecting = false;
                log::debug!("amigos sem ligação ao vivo: {error}");
                self.dropped();
            }
        }
    }

    fn replied(&mut self, what: What, reply: Result<Map<String, Value>, CloudError>) {
        match (what, reply) {
            (What::List, Ok(reply)) => {
                self.loading = false;
                self.apply(&reply);
            }
            (What::List, Err(error)) => {
                self.loading = false;
                self.problem = Some(error.0);
            }
            (What::Add, Ok(reply)) => {
                let choices = Person::list(&reply, "choices");
                if choices.is_empty() {
                    self.choices.clear();
                    let state = reply.get("state").and_then(Value::as_str);
                    let friends = state == Some("friend");
                    self.events.push(Event::Added { friends });
                    self.load();
                } else {
                    self.choices = choices;
                }
            }
            (What::Change, reply) => {
                if let Err(error) = reply {
                    self.fail(error.0);
                }
                self.load();
            }
            (What::Chat(id), reply) if self.open.as_deref() == Some(id.as_str()) => {
                let (messages, more) = match reply {
                    Ok(reply) => page(&reply),
                    Err(error) => {
                        self.fail(error.0);
                        (Vec::new(), false)
                    }
                };
                self.more = more;
                self.messages = Some(messages);
                self.seen();
            }
            (What::Newest(id), Ok(reply)) if self.open.as_deref() == Some(id.as_str()) => {
                let (fresh, more) = page(&reply);
                let now = self.messages.take().unwrap_or_default();
                let (messages, kept) = joined(now, fresh);
                self.messages = Some(messages);
                self.more = if kept { self.more } else { more };
            }
            (What::Older(id), reply) if self.open.as_deref() == Some(id.as_str()) => {
                self.older = false;
                if let Ok(reply) = reply {
                    let (mut before, more) = page(&reply);
                    self.more = more;
                    let now = self.messages.get_or_insert_default();
                    before.retain(|old| now.iter().all(|message| message.id != old.id));
                    before.append(now);
                    *now = before;
                } else {
                    // Não insiste a cada quadro.
                    self.more = false;
                }
            }
            (What::Sent(to), Ok(reply)) => {
                self.sending = false;
                if let Some(message) = reply.get("message").and_then(Message::read) {
                    self.put(&to, message);
                }
                self.drafts.remove(&to);
                if self.open.as_deref() == Some(to.as_str()) {
                    self.image = None;
                }
                self.events.push(Event::Sent { to });
            }
            (What::Sent(_), Err(error)) => {
                self.sending = false;
                self.fail(error.0);
            }
            (What::Add, Err(error)) => self.fail(error.0),
            (What::Chat(_) | What::Newest(_) | What::Older(_) | What::Seen, _) => {}
        }
    }

    fn apply(&mut self, reply: &Map<String, Value>) {
        self.friends = Person::list(reply, "friends");
        self.requests = Person::list(reply, "requests");
        self.sent = Person::list(reply, "sent");
        self.blocked = Person::list(reply, "blocked");
        self.loaded = true;
        self.problem = None;
        if self.current().is_none() {
            self.close_chat();
        } else if self.screen && self.messages.is_some() {
            self.seen();
        }
    }

    /// Uma mensagem nova: entra na conversa aberta e a pessoa sobe na lista.
    fn put(&mut self, id: &str, message: Message) {
        if let Some(at) = self.friends.iter().position(|person| person.id == id) {
            self.friends[at].last = Some(message.summary());
            self.friends[..=at].rotate_right(1);
        }
        if self.open.as_deref() == Some(id)
            && let Some(messages) = &mut self.messages
            && messages.iter().all(|old| old.id != message.id)
        {
            messages.push(message);
        }
    }

    // ---- pedidos

    pub fn load(&mut self) {
        if !self.loading && self.usable() {
            self.loading = self.call("/friends/list", [], What::List);
        }
    }

    pub fn show(&mut self) {
        self.screen = true;
        self.first_at = None;
        self.load();
    }

    pub fn hide(&mut self) {
        self.screen = false;
        self.choices.clear();
        self.shots = None;
        self.close_chat();
        // A folha volta a ser de quem precisa dela.
        self.sheet = Sheet::default();
    }

    pub fn add(&mut self, nick: &str) {
        self.call("/friends/add", [("nick", nick.into())], What::Add);
    }

    pub fn add_id(&mut self, id: &str) {
        self.call("/friends/add", [("id", id.into())], What::Add);
    }

    pub fn answer(&mut self, id: &str, accept: bool) {
        let body = [("id", id.into()), ("accept", accept.into())];
        self.call("/friends/answer", body, What::Change);
    }

    pub fn remove(&mut self, id: &str) {
        self.call("/friends/remove", [("id", id.into())], What::Change);
    }

    pub fn block(&mut self, id: &str) {
        self.call("/friends/block", [("id", id.into())], What::Change);
    }

    pub fn open_chat(&mut self, id: &str) {
        self.open = Some(id.to_owned());
        self.messages = None;
        self.more = false;
        self.older = false;
        self.image = None;
        self.call("/chat/list", [("id", id.into())], What::Chat(id.into()));
    }

    fn close_chat(&mut self) {
        self.open = None;
        self.messages = None;
        self.more = false;
        self.image = None;
    }

    pub fn open_id(&self) -> Option<&str> {
        self.open.as_deref()
    }

    pub fn load_older(&mut self) {
        let first = self.messages.as_ref().and_then(|list| list.first());
        let (Some(id), Some(first)) = (self.open.clone(), first.map(|message| message.id)) else {
            return;
        };
        if self.more && !self.older {
            let body = [("id", id.as_str().into()), ("before", first.into())];
            self.older = self.call("/chat/list", body, What::Older(id));
        }
    }

    /// Manda o texto e a imagem escolhida; a resposta chega em `Event::Sent`.
    pub fn send(&mut self, text: &str) {
        let text = text.trim();
        let Some(to) = self.open.clone() else { return };
        if self.sending || (text.is_empty() && self.image.is_none()) {
            return;
        }
        self.sending = match &self.image {
            Some(attached) => {
                let image = attached.image.clone();
                let text = text.to_owned();
                self.post(Job::SendImage { to, text, image })
            }
            None => {
                let body = [("id", to.as_str().into()), ("text", text.into())];
                self.call("/chat/send", body, What::Sent(to))
            }
        };
    }

    fn seen(&mut self) {
        let open = self.open.clone();
        let current = self
            .friends
            .iter_mut()
            .find(|person| Some(&person.id) == open.as_ref() && person.unread > 0);
        if let Some(person) = current {
            person.unread = 0;
            let id = person.id.clone();
            self.call("/chat/read", [("id", id.into())], What::Seen);
        }
    }

    // ---- imagens

    pub fn look_for_shots(&mut self, folder: PathBuf) {
        self.shots = None;
        self.post(Job::Shots(folder));
    }

    pub fn shots(&self) -> Option<&[PathBuf]> {
        self.shots.as_deref()
    }

    pub fn attach(&mut self, path: PathBuf) {
        self.post(Job::Attach(path));
    }

    pub fn paste_image(&mut self) {
        self.post(Job::Paste);
    }

    /// A imagem para desenhar agora; na primeira vez ela começa a carregar.
    pub fn picture(&mut self, key: &Key) -> View {
        let now = self.frame;
        if let Some(picture) = self.pictures.get_mut(key) {
            picture.used = now;
            return match &picture.loaded {
                Loaded::Waiting => View::Waiting,
                Loaded::Gone => View::Gone,
                Loaded::Ready(pixels) => self.sheet.place(key, pixels, now),
            };
        }
        let file = match key {
            Key::Zoom(id) => self
                .pictures
                .get(&Key::Chat(id.clone()))
                .and_then(|picture| picture.file.clone()),
            _ => None,
        };
        if self.post(Job::Picture(key.clone(), file)) {
            self.pictures.insert(
                key.clone(),
                Picture {
                    loaded: Loaded::Waiting,
                    file: None,
                    used: now,
                },
            );
        }
        while self.pictures.len() > MAX_PICTURES {
            let old = |(_, picture): &(&Key, &Picture)| picture.used;
            let Some(key) = self.pictures.iter().min_by_key(old).map(|(key, _)| key) else {
                break;
            };
            let key = key.clone();
            self.pictures.remove(&key);
        }
        View::Waiting
    }

    /// A imagem de tela cheia é grande: sai da memória ao fechar.
    pub fn drop_zoom(&mut self) {
        self.pictures.retain(|key, _| !matches!(key, Key::Zoom(_)));
    }

    pub fn has_patches(&self) -> bool {
        !self.sheet.patches.is_empty()
    }

    pub fn take_patches(&mut self) -> Vec<Patch> {
        std::mem::take(&mut self.sheet.patches)
    }

    /// A folha saiu da placa de vídeo: as fotos entram de novo.
    pub fn sheet_lost(&mut self) {
        self.sheet = Sheet::default();
    }

    /// Leva as skins baixadas de quem está à vista para a placa de vídeo.
    pub fn place_faces(&mut self, find: impl Fn(&str, &[u8]) -> Option<u16>) {
        for (id, face) in &mut self.faces {
            if !std::mem::take(&mut face.seen) {
                continue;
            }
            if let Some(png) = face.png.as_ref().filter(|png| !png.is_empty()) {
                face.slot = find(&format!("zetten-friend-{id}"), png);
            }
        }
    }

    pub fn draw_face(&mut self, ui: &mut Ui, person: &Person, x: f32, y: f32, size: f32) {
        if !self.faces.contains_key(&person.id) && self.post(Job::Face(person.clone())) {
            let face = Face {
                png: None,
                slot: None,
                seen: true,
            };
            self.faces.insert(person.id.clone(), face);
        }
        let (x, y) = (x.round(), y.round());
        let face = self.faces.get_mut(&person.id);
        let (slot, gone) = face.map_or((None, false), |face| {
            face.seen = true;
            (face.slot, face.png.as_ref().is_some_and(Vec::is_empty))
        });
        if slot.is_some() || gone {
            heads::draw_sized(ui, x, y, size, SkinModel::Classic, slot);
            return;
        }
        z::rounded(ui, area(x, y, size, size), 3.0, z::SURFACE_ACTIVE);
        let letter = person.name.chars().next().unwrap_or('?').to_uppercase();
        let at = (x + size / 2.0, y + (size - 8.0) / 2.0);
        z::text_centered(ui, at.0, at.1, &letter.to_string(), z::TEXT);
    }

    /// O aviso de mensagem nova, no canto de cima.
    pub fn draw_toast(&mut self, ui: &mut Ui) {
        const W: f32 = 150.0;
        const H: f32 = 30.0;
        let Some(toast) = &self.toast else { return };
        let age = toast.since.elapsed().as_secs_f32();
        if age > TOAST || !self.notices {
            self.toast = None;
            return;
        }
        let (who, text) = (toast.who.clone(), toast.text.clone());
        let shown = (age / 0.2).min((TOAST - age) / 0.3).min(1.0);
        let start = ui.vertex_count();
        let r = area(ui.size().0 - W - 8.0 + (1.0 - shown) * 12.0, 8.0, W, H);
        z::rounded(ui, r, z::RADIUS, z::with_alpha(z::PANEL, 0xf2));
        z::outline(ui, r, z::RADIUS, 0.5, z::with_alpha(z::TEXT, 0x40));
        self.draw_face(ui, &who, r.x + 6.0, r.y + 6.0, 18.0);
        let x = (r.x + 30.0).round();
        let name = z::ellipsize(ui, &who.name, W - 36.0);
        z::text(ui, x, r.y + 6.0, &name, z::TEXT);
        let text = z::ellipsize(ui, &text, W - 36.0);
        z::text(ui, x, r.y + 17.0, &text, z::TEXT_MUTED);
        ui.fade_since(start, shown);
    }

    /// Para as fotos: deixa as respostas chegarem.
    #[cfg(feature = "dev")]
    pub fn wait(&mut self, player: &Player, done: impl Fn(&Self) -> bool) {
        let limit = Instant::now() + Duration::from_secs(8);
        while Instant::now() < limit && !done(self) {
            self.tick(Instant::now(), Some(player));
            std::thread::sleep(Duration::from_millis(15));
        }
    }

    /// Nada mais está baixando.
    #[cfg(feature = "dev")]
    pub fn settled(&self) -> bool {
        let waiting = |picture: &Picture| matches!(picture.loaded, Loaded::Waiting);
        !self.pictures.values().any(waiting) && self.faces.values().all(|face| face.png.is_some())
    }

    /// Para as fotos: o aviso de uma mensagem.
    #[cfg(feature = "dev")]
    pub fn show_toast(&mut self, text: &str) {
        self.toast = self.friends.first().map(|person| Toast {
            who: person.clone(),
            text: text.to_owned(),
            since: Instant::now() - Duration::from_secs(1),
        });
    }
}

/// As mensagens já na tela com a página mais nova; falso se havia um buraco entre as duas e só a página ficou.
fn joined(mut now: Vec<Message>, page: Vec<Message>) -> (Vec<Message>, bool) {
    let (Some(first), Some(last)) = (page.first().map(|m| m.id), now.last().map(|m| m.id)) else {
        return if page.is_empty() {
            (now, true)
        } else {
            (page, false)
        };
    };
    let end = page.last().map_or(first, |message| message.id);
    let kept = last >= first;
    now.retain(|old| (kept && old.id < first) || old.id > end);
    let at = now.partition_point(|old| old.id < first);
    now.splice(at..at, page);
    (now, kept)
}

/// As mensagens de uma página e se há mais antes dela.
fn page(reply: &Map<String, Value>) -> (Vec<Message>, bool) {
    let list = reply.get("messages").and_then(Value::as_array);
    let mut ids = HashSet::new();
    let messages = list
        .into_iter()
        .flatten()
        .filter_map(Message::read)
        .filter(|message| ids.insert(message.id))
        .collect();
    let more = reply.get("more").and_then(Value::as_bool).unwrap_or(false);
    (messages, more)
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    fn with(people: &[&str]) -> Friends {
        let list: Vec<_> = people
            .iter()
            .map(|id| json!({ "id": id, "name": id, "online": "", "unread": 0 }))
            .collect();
        let mut friends = Friends::new(None);
        let reply = json!({ "friends": list });
        friends.apply(reply.as_object().unwrap());
        friends
    }

    fn message(id: i64, mine: bool) -> Value {
        json!({ "id": id, "mine": mine, "text": "oi", "image": "", "w": 0, "h": 0, "at": 5 })
    }

    fn names(friends: &Friends) -> Vec<&str> {
        friends.friends.iter().map(|p| p.id.as_str()).collect()
    }

    #[test]
    fn zetten_a_message_raises_the_friend_and_counts() {
        let mut friends = with(&["a", "b", "c"]);
        friends.told(&json!({ "t": "msg", "u": "c", "m": message(1, false) }).to_string());
        assert_eq!(names(&friends), ["c", "a", "b"]);
        assert_eq!(friends.waiting(), 1);
        assert_eq!(friends.friends[0].last.as_ref().unwrap().line(), "oi");
        assert_eq!(friends.toast.as_ref().unwrap().who.id, "c");
        friends.told(&json!({ "t": "read", "u": "c" }).to_string());
        assert_eq!(friends.waiting(), 0);
    }

    #[test]
    fn zetten_my_own_message_from_the_launcher_makes_no_notice() {
        let mut friends = with(&["a"]);
        friends.told(&json!({ "t": "msg", "u": "a", "m": message(1, true) }).to_string());
        assert_eq!(friends.waiting(), 0);
        assert!(friends.toast.is_none());
        assert_eq!(friends.friends[0].last.as_ref().unwrap().line(), "Você: oi");
    }

    #[test]
    fn zetten_the_open_chat_gets_each_message_once() {
        let mut friends = with(&["a", "b"]);
        friends.screen = true;
        friends.open = Some("b".into());
        friends.messages = Some(Vec::new());
        for id in [7, 7, 8] {
            let news = json!({ "t": "msg", "u": "b", "m": message(id, false) });
            friends.told(&news.to_string());
        }
        let ids: Vec<_> = friends.messages().unwrap().iter().map(|m| m.id).collect();
        assert_eq!(ids, [7, 8]);
        assert_eq!(friends.waiting(), 0);
        assert!(friends.toast.is_none());
    }

    #[test]
    fn zetten_older_messages_come_before_and_never_twice() {
        let mut friends = with(&["a"]);
        friends.open = Some("a".into());
        friends.messages = page(
            json!({ "messages": [message(5, false)] })
                .as_object()
                .unwrap(),
        )
        .0
        .into();
        let reply = json!({ "messages": [message(3, false), message(5, false)], "more": true });
        friends.replied(
            What::Older("a".into()),
            Ok(reply.as_object().unwrap().clone()),
        );
        let ids: Vec<_> = friends.messages().unwrap().iter().map(|m| m.id).collect();
        assert_eq!((ids, friends.more), (vec![3, 5], true));
    }

    #[test]
    fn zetten_what_came_before_the_connection_is_never_lost_or_doubled() {
        let list = |ids: &[i64]| -> Vec<Message> {
            let read = |&id| Message::read(&message(id, false)).unwrap();
            ids.iter().map(read).collect()
        };
        let ids = |(list, kept): (Vec<Message>, bool)| -> (Vec<i64>, bool) {
            (list.iter().map(|message| message.id).collect(), kept)
        };
        let join = |now, page| ids(joined(list(now), list(page)));
        assert_eq!(join(&[1, 2, 3, 5], &[3, 4]), (vec![1, 2, 3, 4, 5], true));
        // Um buraco no meio: só a página nova, e o resto volta rolando.
        assert_eq!(join(&[1, 2], &[8, 9]), (vec![8, 9], false));
        assert_eq!(join(&[1, 2], &[]), (vec![1, 2], true));
        assert_eq!(join(&[], &[1, 2]), (vec![1, 2], false));
    }

    #[test]
    fn zetten_a_removed_friend_closes_the_chat() {
        let mut friends = with(&["a", "b"]);
        friends.open = Some("a".into());
        friends.messages = Some(Vec::new());
        friends.apply(json!({ "friends": [] }).as_object().unwrap());
        assert!(friends.open_id().is_none() && friends.messages().is_none());
    }

    #[test]
    fn zetten_pictures_to_send_fit_the_service() {
        // Ruído é o pior caso do JPEG.
        let mut seed = 1_u32;
        let noise = RgbImage::from_fn(2600, 1400, |_, _| {
            seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
            image::Rgb([(seed >> 24) as u8, (seed >> 16) as u8, (seed >> 8) as u8])
        });
        let file = jpeg(&noise).unwrap();
        assert!(file.len() <= SEND_BYTES);
        let back = open_image(&file).unwrap();
        assert!(back.width() <= SEND_WIDTH);
        let ratio = back.width() as f32 / back.height() as f32;
        assert!((ratio - 2600.0 / 1400.0).abs() < 0.01, "{ratio}");
        let tall = RgbImage::new(300, 9000);
        assert!(open_image(&jpeg(&tall).unwrap()).unwrap().height() <= SEND_SIDE);
        assert!(open_image(b"GIF89a nada").is_none());
    }

    #[test]
    fn zetten_the_sheet_gives_each_picture_its_own_place() {
        let mut sheet = Sheet::default();
        let pixels = Arc::new(Pixels {
            size: (100, 50),
            rgba: vec![0; 100 * 50 * 4],
        });
        let key = |n: usize| Key::Chat(n.to_string());
        let mut places = Vec::new();
        for n in 0..12 {
            let View::Shown(region, aspect) = sheet.place(&key(n), &pixels, 1) else {
                panic!("sem lugar para {n}");
            };
            assert_eq!(aspect, 2.0);
            places.push((region[0].to_bits(), region[1].to_bits()));
        }
        places.sort_unstable();
        places.dedup();
        assert_eq!(places.len(), 12);
        // Cheia neste quadro; no próximo entra no lugar de quem saiu.
        assert_eq!(sheet.place(&key(12), &pixels, 1), View::Waiting);
        for n in 1..12 {
            sheet.place(&key(n), &pixels, 2);
        }
        assert!(matches!(sheet.place(&key(12), &pixels, 2), View::Shown(..)));
        assert_eq!(sheet.patches.len(), 12);
    }
}
