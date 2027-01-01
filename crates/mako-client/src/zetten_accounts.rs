//! As contas dentro do jogo (`AccountBridge`, `SkinFaces` e `AccountsScreen` do ZETTEN em Java): a lista do launcher com o
//! rosto de cada uma, trocar de conta sem fechar o jogo, adicionar e remover.
//!
//! Quem guarda as contas é o launcher. O jogo conversa com ele só dentro deste PC (127.0.0.1), com uma chave que vale
//! para esta abertura e chega por variável de ambiente. A sessão recebida nunca é gravada nem vai para o log.

use std::collections::{HashMap, HashSet};
use std::io::Read;
use std::sync::mpsc::{Receiver, Sender, channel};
use std::time::{Duration, Instant};

use mako_auth::{GameSession, Secret};
use mako_inventory::text_edit::{Clipboard, EditKey, TextEdit};
use mako_render::Ui;
use mako_world::SkinModel;
use reqwest::blocking::Client;
use serde::Deserialize;
use serde_json::{Value, json};
use winit::keyboard::KeyCode;

use crate::heads;
use crate::widgets::Rect;
use crate::zetten_packs::Column;
use crate::zetten_ui::{self as z, area, icons as art};

const NAME_MAX: usize = 16;
const MAX_REPLY: u64 = 4 * 1024 * 1024;
const QUICK: Duration = Duration::from_secs(8);
const SKIN: Duration = Duration::from_secs(15);
const SIGN_IN: Duration = Duration::from_secs(30);
/// Enquanto a janela da Microsoft está aberta, a lista é conferida de tempos em tempos.
const MS_EVERY: Duration = Duration::from_secs(2);
const MS_LIMIT: Duration = Duration::from_secs(5 * 60);

const ROW: f32 = 34.0;
const GAP: f32 = 4.0;
const FORM: f32 = 70.0;
const OFFLINE: &str = "accounts.bridge_offline";
const NO_BRIDGE: &str = "Abra o jogo pelo ZETTEN Launcher para gerenciar contas aqui.";
const BAD_NAME: &str = "Nick inválido: 3 a 16 letras, números ou _";

/// O que cada erro do launcher quer dizer, com as palavras do Java.
fn explain(code: &str) -> &'static str {
    match code {
        OFFLINE => "O launcher não respondeu: ele precisa estar aberto.",
        "accounts.bridge_denied" => {
            "O launcher recusou o pedido. Abra o jogo pelo launcher de novo."
        }
        "accounts.invalid_name" => BAD_NAME,
        "launch.no_account" => "Essa conta não existe mais no launcher.",
        "auth.failed" => "A Microsoft recusou a conta. Entre com ela de novo pelo launcher.",
        "auth.offline" => "Sem conexão com a Microsoft.",
        "auth.no_secure_storage" => "O Windows não liberou o cofre de senhas para o launcher.",
        _ => "Algo deu errado. Tente de novo.",
    }
}

/// Uma conta como o launcher mostra, sem segredo nenhum.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Account {
    id: String,
    name: String,
    /// Sem os traços.
    uuid: String,
    /// Conta da Microsoft; as outras são piratas.
    original: bool,
}

/// A conta que passou a jogar; sem sessão, é pirata.
#[derive(Debug)]
pub struct Signed {
    pub name: String,
    pub session: Option<GameSession>,
}

fn plain(uuid: &str) -> String {
    uuid.replace('-', "").to_ascii_lowercase()
}

fn valid_name(name: &str) -> bool {
    (3..=NAME_MAX).contains(&name.len())
        && name.bytes().all(|c| c.is_ascii_alphanumeric() || c == b'_')
}

// ---- a conversa com o launcher

type Answer<T> = Result<T, String>;

enum Job {
    List,
    Add(String),
    Remove(String),
    Session(String),
    Microsoft,
    Skin(String),
    Server(String),
}

enum News {
    List(Answer<Vec<Account>>),
    Added(String, Answer<Vec<Account>>),
    Session(Answer<Signed>),
    Microsoft(Answer<()>),
    Skin(String, Option<Vec<u8>>),
}

struct Bridge {
    base: String,
    key: Secret,
    client: Client,
}

impl Bridge {
    /// Só aceita este PC: a chave nunca vai para outro endereço.
    fn new(base: &str, key: &str) -> Option<Self> {
        let port = base.strip_prefix("http://127.0.0.1:")?;
        let digits = (1..=5).contains(&port.len()) && port.bytes().all(|c| c.is_ascii_digit());
        if !digits || key.len() < 32 || !key.bytes().all(|c| c.is_ascii_alphanumeric()) {
            return None;
        }
        let client = Client::builder()
            .no_proxy()
            .redirect(reqwest::redirect::Policy::none())
            .connect_timeout(Duration::from_secs(3))
            .build()
            .ok()?;
        Some(Self {
            base: base.to_owned(),
            key: Secret::new(key.to_owned()),
            client,
        })
    }

    fn ask(&self, path: &str, body: Option<&Value>, wait: Duration) -> Answer<Vec<u8>> {
        let url = format!("{}{path}", self.base);
        let request = match body {
            Some(body) => self
                .client
                .post(url)
                .header("Content-Type", "application/json")
                .body(body.to_string()),
            None => self.client.get(url),
        };
        let reply = request
            .header("Authorization", format!("Bearer {}", self.key.expose()))
            .timeout(wait)
            .send()
            .map_err(|_| OFFLINE.to_owned())?;
        let status = reply.status();
        let mut bytes = Vec::new();
        reply
            .take(MAX_REPLY)
            .read_to_end(&mut bytes)
            .map_err(|_| OFFLINE.to_owned())?;
        if status.is_success() {
            return Ok(bytes);
        }
        let code = serde_json::from_slice::<Value>(&bytes)
            .ok()
            .and_then(|value| Some(value.get("error")?.as_str()?.to_owned()));
        Err(code.unwrap_or_else(|| "error.generic".to_owned()))
    }

    fn list(&self, path: &str, body: Option<&Value>) -> Answer<Vec<Account>> {
        read_accounts(&self.ask(path, body, QUICK)?)
    }

    fn session(&self, id: &str) -> Answer<Signed> {
        read_session(&self.ask("/session", Some(&json!({ "id": id })), SIGN_IN)?)
    }

    /// O id vem do launcher; o que não for letra ou número vai escrito em código.
    fn skin(&self, id: &str) -> Option<Vec<u8>> {
        let mut path = String::from("/skin?id=");
        for byte in id.bytes() {
            if byte.is_ascii_alphanumeric() || b"-_.".contains(&byte) {
                path.push(char::from(byte));
            } else {
                path.push_str(&format!("%{byte:02X}"));
            }
        }
        self.ask(&path, None, SKIN)
            .ok()
            .filter(|png| !png.is_empty())
    }

    fn work(&self, jobs: &Receiver<Job>, news: &Sender<News>) {
        while let Ok(job) = jobs.recv() {
            let done = match job {
                Job::List => News::List(self.list("/accounts", None)),
                Job::Add(name) => {
                    let done = self.list("/accounts/offline", Some(&json!({ "name": name })));
                    News::Added(name, done)
                }
                Job::Remove(id) => {
                    News::List(self.list("/accounts/remove", Some(&json!({ "id": id }))))
                }
                Job::Session(id) => News::Session(self.session(&id)),
                Job::Microsoft => {
                    let done = self.ask("/accounts/microsoft", Some(&json!({})), QUICK);
                    News::Microsoft(done.map(|_| ()))
                }
                Job::Server(address) => {
                    // Só enfeita o cartão do Discord: um launcher antigo não conhece e tudo bem.
                    let _ = self.ask("/server", Some(&json!({ "address": address })), QUICK);
                    continue;
                }
                Job::Skin(id) => {
                    let png = self.skin(&id);
                    News::Skin(id, png)
                }
            };
            if news.send(done).is_err() {
                return;
            }
        }
    }
}

fn read_accounts(json: &[u8]) -> Answer<Vec<Account>> {
    let value: Value = serde_json::from_slice(json).map_err(|_| "error.generic".to_owned())?;
    let list = value.get("accounts").and_then(Value::as_array);
    let text = |account: &Value, key: &str| account.get(key)?.as_str().map(str::to_owned);
    let accounts = list.into_iter().flatten().filter_map(|account| {
        Some(Account {
            id: text(account, "id")?,
            name: text(account, "name").unwrap_or_default(),
            uuid: plain(&text(account, "uuid").unwrap_or_default()),
            original: text(account, "type").as_deref() == Some("msa"),
        })
    });
    Ok(accounts.collect())
}

fn read_session(json: &[u8]) -> Answer<Signed> {
    #[derive(Deserialize)]
    struct Raw {
        name: String,
        uuid: String,
        #[serde(rename = "accessToken")]
        token: Secret,
        #[serde(rename = "type")]
        kind: String,
    }
    let failed = || "auth.failed".to_owned();
    let raw: Raw = serde_json::from_slice(json).map_err(|_| failed())?;
    if raw.kind != "msa" {
        let name = Some(raw.name).filter(|name| valid_name(name));
        let name = name.ok_or("accounts.invalid_name")?;
        return Ok(Signed {
            name,
            session: None,
        });
    }
    let session = GameSession {
        name: raw.name,
        uuid: plain(&raw.uuid),
        access_token: raw.token,
    };
    if !session.is_valid() {
        return Err(failed());
    }
    Ok(Signed {
        name: session.name.clone(),
        session: Some(session),
    })
}

// ---- a tela

/// O rosto de uma conta: a figura da skin e onde ela está na placa de vídeo.
#[derive(Default)]
struct Face {
    /// Muda quando a figura muda, para a placa receber a nova.
    key: String,
    png: Vec<u8>,
    slot: Option<u16>,
}

/// O rosto que vai no cartão da tela inicial.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Own {
    pub slot: Option<u16>,
    /// Conta original ainda sem a figura: aparece a inicial do nome.
    pub letter: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Ask {
    Nothing,
    Click,
    Close,
}

struct Places {
    panel: Rect,
    back: Rect,
    again: Rect,
    list: Rect,
    field: Rect,
    add: Rect,
    microsoft: Rect,
}

impl Places {
    fn new((w, h): (f32, f32)) -> Self {
        // A tela do Minecraft tem um tamanho inteiro.
        let (w, h) = (w.ceil(), h.ceil());
        let (pw, ph) = ((w - 24.0).min(380.0), (h - 24.0).min(320.0));
        let (px, py) = ((w - pw) / 2.0, (h - ph) / 2.0);
        let top = py + 40.0;
        let form = py + ph - FORM - 6.0;
        let tall = (py + ph - 12.0 - FORM - 16.0 - top).max(30.0);
        Self {
            panel: area(px, py, pw, ph),
            back: area(px + 10.0, py + 10.0, 20.0, 20.0),
            again: area(px + pw - 30.0, py + 10.0, 20.0, 20.0),
            list: area(px + 10.0, top, pw - 16.0, tall),
            field: area(px + 10.0, form, pw - 112.0, 22.0),
            add: area(px + pw - 98.0, form, 88.0, 22.0),
            microsoft: area(px + 10.0, form + 28.0, pw - 20.0, 22.0),
        }
    }
}

fn use_button(row: Rect) -> Rect {
    area(row.x + row.w - 90.0, row.y + 8.0, 60.0, row.h - 16.0)
}

fn remove_button(row: Rect) -> Rect {
    area(row.x + row.w - 24.0, row.y + 9.0, 16.0, row.h - 18.0)
}

pub struct Accounts {
    link: Option<(Sender<Job>, Receiver<News>)>,
    list: Vec<Account>,
    faces: HashMap<String, Face>,
    /// Quantas figuras já chegaram, para cada uma ter um nome só dela.
    pictures: u32,
    /// Quem está jogando: o nome e, com conta original, o UUID.
    me: (String, Option<String>),
    in_world: bool,
    /// O servidor que o launcher já sabe.
    server: String,

    open: bool,
    loading: bool,
    busy: bool,
    status: Option<(String, bool)>,
    /// O login da Microsoft: quem já existia, quando desistir e quando olhar de novo.
    microsoft: Option<(HashSet<String>, Instant, Instant)>,
    field: TextEdit,
    focused: bool,
    column: Column,
    cursor: (f32, f32),
    opened: Instant,
    stepped: Option<Instant>,
}

impl Accounts {
    /// Liga com o launcher que abriu o jogo; sem ele, a tela diz como fazer.
    pub fn start() -> Self {
        let given = |name: &str| std::env::var(name).unwrap_or_default();
        Self::linked(&given("ZETTEN_BRIDGE"), &given("ZETTEN_BRIDGE_TOKEN"))
    }

    fn linked(base: &str, key: &str) -> Self {
        let link = Bridge::new(base, key).and_then(|bridge| {
            let (jobs, todo) = channel();
            let (tell, news) = channel();
            std::thread::Builder::new()
                .name("ZETTEN-Contas".into())
                .spawn(move || bridge.work(&todo, &tell))
                .ok()
                .map(|_| (jobs, news))
        });
        let accounts = Self {
            link,
            ..Self::default()
        };
        accounts.send(Job::List);
        accounts
    }

    fn send(&self, job: Job) {
        if let Some((jobs, _)) = &self.link {
            let _ = jobs.send(job);
        }
    }

    /// Conta ao launcher em que servidor o jogo está (vazio = nenhum), para o cartão do Discord.
    pub fn playing(&mut self, server: &str) {
        if self.server != server {
            self.server = server.to_owned();
            self.send(Job::Server(server.to_owned()));
        }
    }

    pub fn is_open(&self) -> bool {
        self.open
    }

    pub fn close(&mut self) {
        self.open = false;
        self.focused = false;
        self.column.let_go();
    }

    pub fn open(&mut self) {
        self.open = true;
        self.opened = Instant::now();
        self.stepped = None;
        self.cursor = (-1.0, -1.0);
        self.status = None;
        self.field.clear();
        self.reload();
    }

    /// Lê a lista de novo e confere se alguma skin mudou.
    fn reload(&mut self) {
        if self.link.is_none() {
            self.say(NO_BRIDGE, true);
            return;
        }
        self.loading = self.list.is_empty();
        self.send(Job::List);
        for id in self.faces.keys() {
            self.send(Job::Skin(id.clone()));
        }
    }

    fn say(&mut self, text: impl Into<String>, error: bool) {
        self.status = Some((text.into(), error));
    }

    fn is_me(&self, account: &Account) -> bool {
        match &self.me.1 {
            Some(uuid) => account.original && *uuid == account.uuid,
            None => !account.original && self.me.0.eq_ignore_ascii_case(&account.name),
        }
    }

    // ---- as respostas do launcher

    /// Um passo por quadro. Devolve a conta que passou a jogar, se uma troca terminou agora.
    pub fn poll(
        &mut self,
        name: &str,
        session: Option<&GameSession>,
        in_world: bool,
    ) -> Option<Signed> {
        self.link.as_ref()?;
        self.in_world = in_world;
        let same = self.me.0 == name
            && match (&self.me.1, session) {
                (Some(known), Some(session)) => known.eq_ignore_ascii_case(&session.uuid),
                (known, session) => known.is_none() && session.is_none(),
            };
        if !same {
            self.me = (name.to_owned(), session.map(|session| plain(&session.uuid)));
        }
        let mut signed = None;
        while let Some(news) = self
            .link
            .as_ref()
            .and_then(|(_, news)| news.try_recv().ok())
        {
            if let Some(done) = self.hear(news) {
                signed = Some(done);
            }
        }
        self.watch_microsoft(Instant::now());
        signed
    }

    fn hear(&mut self, news: News) -> Option<Signed> {
        if !matches!(news, News::Skin(..)) {
            self.busy = false;
            self.loading = false;
        }
        let failed = match news {
            News::Skin(id, png) => {
                self.keep_face(id, png);
                return None;
            }
            News::List(Ok(list)) => {
                self.set_list(list);
                return None;
            }
            News::Added(name, Ok(list)) => {
                self.field.clear();
                self.say(format!("Conta {name} adicionada"), false);
                self.set_list(list);
                return None;
            }
            News::Microsoft(Ok(())) => {
                let known = self.list.iter().map(|account| account.id.clone());
                let now = Instant::now();
                self.microsoft = Some((known.collect(), now + MS_LIMIT, now + MS_EVERY));
                self.say("Conclua o login na janela da Microsoft (Alt+Tab).", false);
                return None;
            }
            News::Session(Ok(_)) if self.in_world => {
                self.say("Saia do mundo/servidor para trocar de conta.", true);
                return None;
            }
            News::Session(Ok(signed)) => {
                self.status = None;
                self.send(Job::List);
                return Some(signed);
            }
            News::List(Err(code))
            | News::Added(_, Err(code))
            | News::Session(Err(code))
            | News::Microsoft(Err(code)) => code,
        };
        log::warn!(
            "Contas: o launcher respondeu {}",
            mako_auth::redact(&failed)
        );
        if self.open {
            self.say(explain(&failed), true);
        }
        None
    }

    fn set_list(&mut self, list: Vec<Account>) {
        if let Some((known, ..)) = &self.microsoft
            && let Some(new) = list.iter().find(|a| a.original && !known.contains(&a.id))
        {
            let text = format!("Conta {} adicionada", new.name);
            self.microsoft = None;
            self.say(text, false);
        }
        self.faces.retain(|id, _| list.iter().any(|a| a.id == *id));
        for account in &list {
            if !self.faces.contains_key(&account.id) {
                self.faces.insert(account.id.clone(), Face::default());
                self.send(Job::Skin(account.id.clone()));
            }
        }
        self.list = list;
    }

    fn keep_face(&mut self, id: String, png: Option<Vec<u8>>) {
        let (Some(face), Some(png)) = (self.faces.get_mut(&id), png) else {
            return;
        };
        if face.png != png {
            self.pictures += 1;
            face.key = format!("conta-{}", self.pictures);
            face.png = png;
        }
    }

    fn watch_microsoft(&mut self, now: Instant) {
        let Some((_, limit, next)) = &mut self.microsoft else {
            return;
        };
        if now > *limit {
            self.microsoft = None;
            self.say("O login da Microsoft não foi concluído.", true);
        } else if now >= *next && !self.busy {
            *next = now + MS_EVERY;
            self.send(Job::List);
        }
    }

    /// Acha na placa de vídeo o rosto de cada conta; `find` manda a figura para lá se ela ainda não está.
    pub fn place_faces(&mut self, find: impl Fn(&str, &[u8]) -> Option<u16>) {
        for face in self.faces.values_mut().filter(|face| !face.png.is_empty()) {
            face.slot = find(&face.key, &face.png);
        }
    }

    /// O rosto de quem está jogando, se o launcher conhece a conta.
    pub fn own(&self) -> Option<Own> {
        let account = self.list.iter().find(|account| self.is_me(account))?;
        let slot = self.faces.get(&account.id).and_then(|face| face.slot);
        Some(Own {
            slot,
            letter: slot.is_none() && account.original,
        })
    }

    // ---- mouse e teclado

    pub fn set_cursor(&mut self, cursor: (f32, f32)) {
        self.cursor = cursor;
        self.column.drag(cursor.1);
    }

    pub fn wheel(&mut self, notches: i32) {
        self.column.wheel(notches);
    }

    pub fn release(&mut self) {
        self.column.let_go();
    }

    pub fn press(&mut self, size: (f32, f32)) -> Ask {
        let at = Places::new(size);
        let mouse = self.cursor;
        let linked = self.link.is_some();
        self.focused = linked && at.field.contains(mouse);
        if at.back.contains(mouse) {
            return Ask::Close;
        }
        if at.again.contains(mouse) {
            self.status = None;
            self.reload();
            return Ask::Click;
        }
        if linked && at.add.contains(mouse) {
            self.add();
            return Ask::Click;
        }
        if linked && at.microsoft.contains(mouse) {
            if !self.busy && self.microsoft.is_none() {
                self.busy = true;
                self.send(Job::Microsoft);
            }
            return Ask::Click;
        }
        if self.column.press_bar(mouse) {
            return Ask::Nothing;
        }
        let Some(index) = self.column.row_at(mouse) else {
            return Ask::Nothing;
        };
        let row = self.row(index);
        let Some(account) = self.list.get(index).cloned() else {
            return Ask::Nothing;
        };
        if remove_button(row).contains(mouse) {
            self.remove(&account);
            Ask::Click
        } else if use_button(row).contains(mouse) && !self.is_me(&account) {
            self.wear(&account);
            Ask::Click
        } else {
            Ask::Nothing
        }
    }

    fn wear(&mut self, account: &Account) {
        if self.busy {
            return;
        }
        if self.in_world {
            self.say("Saia do mundo/servidor para trocar de conta.", true);
            return;
        }
        self.busy = true;
        self.say(format!("Entrando como {}...", account.name), false);
        self.send(Job::Session(account.id.clone()));
    }

    fn remove(&mut self, account: &Account) {
        if self.busy {
            return;
        }
        if self.is_me(account) {
            let text = "Troque para outra conta antes de remover a que está em uso.";
            self.say(text, true);
            return;
        }
        self.busy = true;
        self.send(Job::Remove(account.id.clone()));
    }

    fn add(&mut self) {
        let name = self.field.text().trim().to_owned();
        if !valid_name(&name) {
            self.say(BAD_NAME, true);
        } else if !self.busy {
            self.busy = true;
            self.send(Job::Add(name));
        }
    }

    pub fn key(
        &mut self,
        code: KeyCode,
        text: Option<&str>,
        (ctrl, shift): (bool, bool),
        clipboard: &mut dyn Clipboard,
    ) -> Ask {
        if code == KeyCode::Escape {
            // Digitando, o ESC só sai do campo.
            return if std::mem::take(&mut self.focused) {
                Ask::Nothing
            } else {
                Ask::Close
            };
        }
        if !self.focused {
            return Ask::Nothing;
        }
        if matches!(code, KeyCode::Enter | KeyCode::NumpadEnter) {
            self.add();
            return Ask::Nothing;
        }
        let edit = if code == KeyCode::Backspace {
            Some(EditKey::Backspace)
        } else {
            crate::text_field::edit_key(code, ctrl)
        };
        match (edit, text) {
            (Some(edit), _) => {
                self.field.apply(edit, ctrl, shift, clipboard);
            }
            (None, Some(text)) if !ctrl => {
                self.field.insert(text);
            }
            _ => {}
        }
        Ask::Nothing
    }

    // ---- desenho

    fn row(&self, index: usize) -> Rect {
        Rect {
            w: self.column.at.w - 6.0,
            ..self.column.card(index)
        }
    }

    pub fn draw(&mut self, ui: &mut Ui, accent: u32) {
        let now = Instant::now();
        let passed = self.stepped.replace(now).map_or(0.0, |before| {
            now.saturating_duration_since(before).as_secs_f32()
        });
        let at = Places::new(ui.size());
        self.column.at = at.list;
        self.column.count = self.list.len();
        self.column.step(passed);
        let (mouse, p) = (self.cursor, at.panel);
        z::shadow(ui, p, z::RADIUS_LG, 10.0, 0xff00_0000);
        z::rounded(ui, p, z::RADIUS_LG, z::PANEL);
        z::outline(ui, p, z::RADIUS_LG, 0.5, z::BORDER);
        z::icon(ui, art::ACCOUNTS, p.x + 38.0, p.y + 15.0, 10.0, accent);
        let title = ((p.x + 53.0).round(), (p.y + 13.0).round());
        z::text(ui, title.0, title.1, "Contas", z::TEXT);
        let mut button = |r: Rect, label: &str, icon, style| {
            let button = z::Button {
                label,
                icon: Some(icon),
                style,
                active: false,
                accent,
            };
            let hover = z::glow(r, r.contains(mouse));
            z::button(ui, r, &button, hover);
        };
        button(at.back, "", art::BACK, z::Style::Secondary);
        button(at.again, "", art::RESET, z::Style::Secondary);
        let linked = self.link.is_some();
        if linked {
            button(at.add, "Adicionar", art::PLUS, z::Style::Secondary);
            let label = if self.microsoft.is_some() {
                "Aguardando login da Microsoft..."
            } else {
                "Adicionar conta Microsoft (original)"
            };
            button(at.microsoft, label, art::MULTIPLAYER, z::Style::Primary);
            self.draw_field(ui, at.field, accent);
        }
        let middle = (p.x + p.w / 2.0, p.y + 60.0);
        if self.loading {
            let text = "Carregando contas...";
            z::text_centered(ui, middle.0, middle.1, text, z::TEXT_MUTED);
        } else if self.list.is_empty() && linked {
            let text = "Nenhuma conta ainda: adicione abaixo";
            z::text_centered(ui, middle.0, middle.1, text, z::TEXT_MUTED);
        }
        let over = self.column.row_at(mouse);
        let l = at.list;
        ui.set_clip(Some((l.x, l.y, l.w, l.h)));
        for index in self.column.visible() {
            self.draw_row(ui, index, over == Some(index), accent);
        }
        ui.set_clip(None);
        self.column.draw_bar(ui, mouse, accent);
        if let Some((text, error)) = &self.status {
            let text = z::ellipsize(ui, text, (p.w - 24.0).round());
            let (x, y) = ((p.x + 12.0).round(), (p.y + p.h - FORM - 20.0).round());
            let ink = if *error { z::DANGER } else { z::TEXT_MUTED };
            z::text(ui, x, y, &text, ink);
        }
    }

    fn draw_row(&self, ui: &mut Ui, index: usize, hover: bool, accent: u32) {
        let account = &self.list[index];
        let (r, mouse, me) = (self.row(index), self.cursor, self.is_me(account));
        let fill = if me {
            z::with_alpha(accent, 0x1e)
        } else {
            z::lerp(z::SURFACE, z::SURFACE_HOVER, z::glow(r, hover))
        };
        z::rounded(ui, r, z::RADIUS, fill);
        if me {
            z::outline(ui, r, z::RADIUS, 0.5, z::with_alpha(accent, 0x90));
        }
        self.draw_face(ui, account, (r.x + 7.0, r.y + 7.0), accent);
        let name = z::ellipsize(ui, &account.name, (r.w - 134.0).round());
        let (x, y) = ((r.x + 34.0).round(), (r.y + 7.0).round());
        z::text(ui, x, y, &name, z::TEXT);
        let (kind, icon, ink) = if account.original {
            ("Microsoft (original)", art::CHECK, accent)
        } else {
            ("Offline (pirata)", art::ACCOUNTS, z::TEXT_FAINT)
        };
        z::icon(ui, icon, r.x + 34.0, r.y + 19.0, 8.0, ink);
        let (x, y) = ((r.x + 45.0).round(), (r.y + 19.0).round());
        z::text(ui, x, y, kind, z::TEXT_MUTED);
        let y = (r.y + 13.0).round();
        if me {
            z::text_right(ui, r.x + r.w - 30.0, y, "Em uso", accent);
        } else {
            let b = use_button(r);
            let lit = hover && b.contains(mouse);
            let fill = if lit {
                z::lerp(z::SURFACE_ACTIVE, accent, 0.25)
            } else {
                z::SURFACE_ACTIVE
            };
            z::rounded(ui, b, z::RADIUS_SM, fill);
            z::text_centered(ui, b.x + b.w / 2.0, y, "Usar", z::TEXT);
        }
        let lit = hover && remove_button(r).contains(mouse);
        let ink = if lit { z::DANGER } else { z::TEXT_FAINT };
        z::icon(ui, art::TRASH, r.x + r.w - 21.0, r.y + 12.0, 10.0, ink);
    }

    /// O rosto da skin; pirata sem skin é o Steve, e original sem a figura mostra a inicial.
    fn draw_face(&self, ui: &mut Ui, account: &Account, (x, y): (f32, f32), accent: u32) {
        const SIZE: f32 = 20.0;
        let slot = self.faces.get(&account.id).and_then(|face| face.slot);
        if slot.is_some() || !account.original {
            heads::draw_sized(ui, x.round(), y.round(), SIZE, SkinModel::Classic, slot);
        } else {
            draw_letter(ui, area(x, y, SIZE, SIZE), 3.0, &account.name, accent);
        }
    }

    fn draw_field(&self, ui: &mut Ui, r: Rect, accent: u32) {
        let hover = z::glow(r, r.contains(self.cursor));
        let fill = z::lerp(z::SURFACE, z::SURFACE_HOVER, hover * 0.6);
        z::rounded(ui, r, z::RADIUS, fill);
        let (width, border, icon) = if self.focused {
            (1.0, z::with_alpha(accent, 0xcc), accent)
        } else {
            (0.5, z::lerp(z::BORDER, 0xff3a_3a3a, hover), z::TEXT_FAINT)
        };
        z::outline(ui, r, z::RADIUS, width, border);
        let middle = r.y + (r.h - 9.0) / 2.0;
        z::icon(ui, art::PLUS, r.x + 6.0, middle, 9.0, icon);
        let x = (r.x + 19.0).round();
        let y = (r.y + (r.h - 8.0) / 2.0).round();
        let room = (r.x + r.w - 6.0 - x).round();
        if self.field.is_empty() && !self.focused {
            let hint = z::ellipsize(ui, "Nick da conta offline", room);
            z::text(ui, x, y, &hint, z::TEXT_FAINT);
            return;
        }
        let before = z::width(ui, &self.field.before_cursor());
        // Rola o texto para manter o cursor visível.
        let scroll = (before - room + 2.0).max(0.0);
        ui.set_clip(Some((x, r.y, room, r.h)));
        if let Some((from, to)) = self.field.selection() {
            let left = z::width(ui, &self.field.slice(0, from));
            let right = z::width(ui, &self.field.slice(0, to));
            let mark = area(x - scroll + left, y - 1.0, right - left, 10.0);
            z::rounded(ui, mark, 0.0, z::with_alpha(accent, 0x55));
        }
        z::text(ui, x - scroll, y, &self.field.text(), z::TEXT);
        if self.focused && (self.opened.elapsed().as_millis() / 530).is_multiple_of(2) {
            let caret = area(x - scroll + before, y - 1.0, 1.0, 10.0);
            z::rounded(ui, caret, 0.0, accent);
        }
        ui.set_clip(None);
    }

    /// Para as fotos: espera o launcher responder e as skins chegarem.
    #[cfg(feature = "dev")]
    pub fn wait(&mut self, name: &str) {
        let limit = Instant::now() + Duration::from_secs(5);
        while Instant::now() < limit {
            self.poll(name, None, false);
            std::thread::sleep(Duration::from_millis(20));
            let ready = |account: &Account| {
                let face = self.faces.get(&account.id);
                face.is_some_and(|face| !face.png.is_empty())
            };
            if !self.list.is_empty() && self.list.iter().all(ready) {
                break;
            }
        }
    }
}

impl Default for Accounts {
    fn default() -> Self {
        Self {
            link: None,
            list: Vec::new(),
            faces: HashMap::new(),
            pictures: 0,
            me: (String::new(), None),
            in_world: false,
            server: String::new(),
            open: false,
            loading: false,
            busy: false,
            status: None,
            microsoft: None,
            field: TextEdit::new(NAME_MAX),
            focused: false,
            column: Column::new(ROW, GAP),
            cursor: (-1.0, -1.0),
            opened: Instant::now(),
            stepped: None,
        }
    }
}

/// A inicial do nome num quadrado da cor de destaque.
pub fn draw_letter(ui: &mut Ui, r: Rect, radius: f32, name: &str, accent: u32) {
    z::rounded(ui, r, radius, accent);
    let letter = name.chars().next().unwrap_or('?').to_uppercase();
    let at = (r.x + r.w / 2.0, r.y + (r.h - 8.0) / 2.0);
    let ink = z::on_accent(accent);
    z::text_centered(ui, at.0, at.1, &letter.to_string(), ink);
}

#[cfg(test)]
mod tests {
    use std::io::Write;
    use std::net::TcpListener;

    use super::*;

    const KEY: &str = "0123456789abcdef0123456789abcdef";
    const LIST: &str = r#"{"selected":"b","accounts":[
        {"id":"a","type":"msa","name":"Original","uuid":"069A79F4-44E9-4726-A5BE-FCA90E38AAF5"},
        {"id":"b","type":"offline","name":"Pirata_1","uuid":"x"},
        {"id":"c","type":"zetten","name":"Zetsuten","uuid":"y","email":"z"}]}"#;

    /// Um launcher de mentira: responde e guarda o que foi pedido.
    fn launcher() -> (String, Receiver<String>) {
        let server = TcpListener::bind("127.0.0.1:0").unwrap();
        let base = format!("http://127.0.0.1:{}", server.local_addr().unwrap().port());
        let (tell, asked) = channel();
        std::thread::spawn(move || {
            for stream in server.incoming() {
                let mut stream = stream.unwrap();
                let mut bytes = Vec::new();
                let mut part = [0; 4096];
                let (head, body) = loop {
                    let read = stream.read(&mut part).unwrap();
                    bytes.extend_from_slice(&part[..read]);
                    let text = String::from_utf8_lossy(&bytes).into_owned();
                    let Some((head, body)) = text.split_once("\r\n\r\n") else {
                        continue;
                    };
                    let lower = head.to_ascii_lowercase();
                    let size = lower.split("content-length: ").nth(1);
                    let size = size.and_then(|rest| rest.lines().next()?.parse().ok());
                    if body.len() >= size.unwrap_or(0) {
                        break (lower, body.to_owned());
                    }
                };
                assert!(head.contains(&format!("authorization: bearer {KEY}")));
                let line = head.lines().next().unwrap().to_owned();
                let (status, reply) = match line.split(' ').nth(1).unwrap() {
                    "/session" if body.contains("\"a\"") => (
                        "200 OK",
                        r#"{"name":"Original","uuid":"069A79F4-44E9-4726-A5BE-FCA90E38AAF5","accessToken":"SEGREDO","type":"msa"}"#,
                    ),
                    "/session" => (
                        "200 OK",
                        r#"{"name":"Zetsuten","uuid":"y","accessToken":"0","type":"zetten"}"#,
                    ),
                    path if path.starts_with("/skin") => ("200 OK", "figura"),
                    "/accounts/offline" => ("400 Bad", r#"{"error":"accounts.invalid_name"}"#),
                    _ => ("200 OK", LIST),
                };
                let size = reply.len();
                write!(
                    stream,
                    "HTTP/1.1 {status}\r\nContent-Length: {size}\r\nConnection: close\r\n\r\n{reply}"
                )
                .unwrap();
                let _ = tell.send(format!("{line} {body}"));
            }
        });
        (base, asked)
    }

    fn until(
        accounts: &mut Accounts,
        name: &str,
        done: impl Fn(&Accounts) -> bool,
    ) -> Option<Signed> {
        let limit = Instant::now() + Duration::from_secs(10);
        loop {
            if let Some(signed) = accounts.poll(name, None, false) {
                return Some(signed);
            }
            if done(accounts) {
                return None;
            }
            assert!(
                Instant::now() < limit,
                "o launcher de mentira não respondeu"
            );
            std::thread::sleep(Duration::from_millis(5));
        }
    }

    #[test]
    fn zetten_accounts_talk_only_to_this_pc() {
        assert!(Bridge::new("http://127.0.0.1:4000", KEY).is_some());
        for base in [
            "",
            "http://127.0.0.1:",
            "http://127.0.0.1:123456",
            "http://127.0.0.1:80@exemplo.com",
            "http://exemplo.com:80",
            "https://127.0.0.1:80",
        ] {
            assert!(Bridge::new(base, KEY).is_none(), "{base}");
        }
        assert!(Bridge::new("http://127.0.0.1:4000", "curta").is_none());
    }

    #[test]
    fn zetten_accounts_show_faces_and_switch() {
        let (base, asked) = launcher();
        let mut accounts = Accounts::linked(&base, KEY);
        let faces =
            |a: &Accounts| a.faces.len() == 3 && a.faces.values().all(|face| !face.png.is_empty());
        assert!(until(&mut accounts, "Pirata_1", faces).is_none());
        assert_eq!(accounts.own().map(|own| own.letter), Some(false));
        accounts.place_faces(|key, png| (png == b"figura").then_some(key.len() as u16));
        assert!(accounts.own().unwrap().slot.is_some());
        let row = |a: &Accounts, id: &str| a.list.iter().find(|x| x.id == id).unwrap().clone();

        // A pirata troca sem sessão; a original traz a dela.
        let other = row(&accounts, "c");
        accounts.wear(&other);
        let signed = until(&mut accounts, "Pirata_1", |_| false).unwrap();
        assert_eq!(
            (signed.name.as_str(), signed.session.is_none()),
            ("Zetsuten", true)
        );
        let original = row(&accounts, "a");
        accounts.wear(&original);
        let signed = until(&mut accounts, "Zetsuten", |_| false).unwrap();
        let session = signed.session.unwrap();
        assert_eq!(session.uuid, "069a79f444e94726a5befca90e38aaf5");
        assert_eq!(session.access_token.expose(), "SEGREDO");
        accounts.poll("Original", Some(&session), false);
        assert!(accounts.is_me(&original) && !accounts.is_me(&other));
        assert!(asked.try_iter().any(|line| line.contains("post /session")));
    }

    #[test]
    fn zetten_accounts_refuse_what_java_refuses() {
        let (base, asked) = launcher();
        let mut accounts = Accounts::linked(&base, KEY);
        until(&mut accounts, "Pirata_1", |a| !a.list.is_empty());
        accounts.open();
        let error = |a: &Accounts| a.status.clone().filter(|(_, error)| *error).map(|(t, _)| t);
        accounts.field.insert("a b");
        accounts.add();
        assert_eq!(error(&accounts).as_deref(), Some(BAD_NAME));
        // Um nick que o launcher recusa: a frase é a mesma do Java.
        accounts.status = None;
        accounts.field.set("Nick_bom");
        accounts.add();
        until(&mut accounts, "Pirata_1", |a| a.status.is_some());
        assert_eq!(error(&accounts).as_deref(), Some(BAD_NAME));
        // A conta em uso não sai, e dentro de um mundo ninguém troca.
        let me = accounts.list.iter().find(|a| a.id == "b").unwrap().clone();
        accounts.remove(&me);
        assert!(error(&accounts).unwrap().starts_with("Troque para outra"));
        accounts.in_world = true;
        let other = accounts.list[0].clone();
        accounts.wear(&other);
        assert!(error(&accounts).unwrap().starts_with("Saia do mundo"));
        let lines: Vec<_> = asked.try_iter().collect();
        assert!(
            lines
                .iter()
                .all(|line| !line.contains("remove") && !line.contains("session"))
        );
    }

    #[test]
    fn zetten_accounts_say_how_to_open_without_the_launcher() {
        let mut accounts = Accounts::linked("", "");
        accounts.open();
        assert_eq!(accounts.status.as_ref().unwrap().0, NO_BRIDGE);
        assert!(accounts.own().is_none());
        assert_eq!(accounts.press((640.0, 360.0)), Ask::Nothing);
    }
}
