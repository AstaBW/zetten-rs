//! A tela de amigos (`FriendsScreen` do ZETTEN em Java): pedidos e amigos à esquerda, a conversa à direita.

use std::collections::HashMap;
use std::path::PathBuf;
use std::time::Instant;

use jiff::tz::TimeZone;
use jiff::{Timestamp, ToSpan, Zoned};
use mako_inventory::text_edit::{Clipboard, EditKey, TextEdit};
use mako_render::Ui;
use winit::keyboard::KeyCode;

use crate::widgets::Rect;
use crate::zetten_friends::{Event, Friends, Key, Message, Person, View, Where, explain};
use crate::zetten_ui::{self as z, Button, Curve, Glide, Style, area, icons as art};

const SIDE: f32 = 148.0;
const LINE: f32 = 10.0;
const ROW: f32 = 28.0;
const NEED: &str = "Entre com uma conta original (Microsoft) ou ZETTEN para ter amigos.";
const NONE: &str = "Nenhum amigo ainda. Escreva um nick em cima e mande o pedido.";
const HI: &str = "Diga oi! As mensagens ficam guardadas por 30 dias e as imagens por 7.";
const PICK: &str = "Escolha uma print ou cole uma imagem com Ctrl+V";
const NO_SHOTS: &str = "Nenhuma print ainda. Aperte F2 no jogo para tirar uma.";

const GLIDE: f32 = 25.8;
const BAR_THIN: f32 = 2.5;
const BAR_WIDE: f32 = 4.0;
const BAR_ROOM: f32 = 7.0;
const BAR_LEAST: f32 = 18.0;

/// Uma lista que rola, com linhas de qualquer altura.
struct Scroller {
    at: Rect,
    content: f32,
    target: f32,
    scroll: f32,
    grab: Option<f32>,
    grow: Glide,
}

impl Scroller {
    fn new() -> Self {
        Self {
            at: area(0.0, 0.0, 0.0, 0.0),
            content: 0.0,
            target: 0.0,
            scroll: 0.0,
            grab: None,
            grow: Glide::new(0.0),
        }
    }

    fn max(&self) -> f32 {
        (self.content - self.at.h).max(0.0)
    }

    fn room(&self) -> f32 {
        self.at.w - if self.max() > 0.0 { BAR_ROOM } else { 0.0 }
    }

    fn place(&mut self, at: Rect, content: f32, seconds: f32) {
        self.at = at;
        self.content = content;
        let max = self.max();
        self.target = self.target.clamp(0.0, max);
        self.scroll = self.scroll.clamp(0.0, max);
        self.scroll += (self.target - self.scroll) * (1.0 - (-seconds * GLIDE).exp());
        if (self.target - self.scroll).abs() < 0.3 || !z::is_moving() {
            self.scroll = self.target;
        }
    }

    fn jump(&mut self, to: f32) {
        self.target = to;
        self.scroll = to;
    }

    fn thumb(&self) -> (f32, f32) {
        let h = self.at.h;
        let tall = (h * h / (h + self.max())).max(BAR_LEAST).min(h);
        let part = (self.scroll / self.max().max(1.0)).clamp(0.0, 1.0);
        (self.at.y + (h - tall) * part, tall)
    }

    /// Mais larga que o desenho, para o mouse acertar.
    fn over_bar(&self, (x, y): (f32, f32)) -> bool {
        let right = self.at.x + self.at.w;
        self.max() > 0.0
            && (self.at.y..self.at.y + self.at.h).contains(&y)
            && (right - BAR_ROOM..right + 4.0).contains(&x)
    }

    fn press_bar(&mut self, point: (f32, f32)) -> bool {
        if !self.over_bar(point) {
            return false;
        }
        let (top, tall) = self.thumb();
        // No trilho a barra pula para o mouse.
        self.grab = Some(if (top..=top + tall).contains(&point.1) {
            point.1 - top
        } else {
            tall / 2.0
        });
        self.drag(point.1);
        true
    }

    fn drag(&mut self, y: f32) {
        let Some(grab) = self.grab else { return };
        let free = self.at.h - self.thumb().1;
        if free > 0.0 {
            let part = ((y - grab - self.at.y) / free).clamp(0.0, 1.0);
            self.jump(part * self.max());
        }
    }

    fn draw_bar(&mut self, ui: &mut Ui, mouse: (f32, f32), accent: u32) {
        if self.max() <= 0.0 {
            return;
        }
        let held = self.grab.is_some();
        let wide = f32::from(u8::from(held || self.over_bar(mouse)));
        let k = self
            .grow
            .toward(wide, Instant::now(), z::FAST, Curve::Cubic);
        let w = BAR_THIN + (BAR_WIDE - BAR_THIN) * k;
        let x = self.at.x + self.at.w - w;
        if k > 0.0 {
            let track = area(x, self.at.y, w, self.at.h);
            let color = z::with_alpha(z::TEXT, (22.0 * k).round() as u32);
            z::rounded(ui, track, w / 2.0, color);
        }
        let color = if held {
            accent
        } else {
            z::with_alpha(z::TEXT, (80.0 + 48.0 * k).round() as u32)
        };
        let (y, tall) = self.thumb();
        z::rounded(ui, area(x, y, w, tall), w / 2.0, color);
    }
}

/// O que o clique pede ao jogo.
#[derive(Debug, PartialEq, Eq)]
pub enum Ask {
    Nothing,
    Click,
    Close,
    Accounts,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Field {
    Nick,
    Text,
}

#[derive(Debug, Clone, PartialEq, Eq)]
enum Hit {
    Back,
    Accounts,
    Field(Field),
    Add,
    /// Uma das duas contas de mesmo nick.
    Choose(String),
    Open(String),
    Answer(String, bool),
    Remove(String),
    Block(String),
    Manage,
    Images,
    Send,
    DropImage,
    Zoom(String),
    Shot(PathBuf),
}

/// Uma linha da coluna da esquerda.
enum Line {
    Title(&'static str),
    Note(String),
    Person(Person, Kind),
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Kind {
    Friend,
    Choice,
    Request,
    Sent,
    Blocked,
}

/// Uma mensagem já medida.
struct Laid {
    lines: Vec<String>,
    image: (f32, f32),
    width: f32,
    height: f32,
    day: String,
    time: String,
}

pub struct FriendsScreen {
    cursor: (f32, f32),
    opened: Instant,
    stepped: Option<Instant>,
    focus: Option<Field>,
    nick: TextEdit,
    text: TextEdit,
    /// A conversa que os campos mostram.
    chat_of: Option<String>,
    manage: bool,
    picking: bool,
    zoom: Option<String>,
    people: Scroller,
    chat: Scroller,
    to_end: bool,
    /// A primeira mensagem e a altura do último desenho, para não pular ao carregar as antigas.
    first: Option<(i64, f32)>,
    laid: HashMap<i64, Laid>,
    laid_width: f32,
    /// Onde cada coisa clicável ficou no último desenho.
    zones: Vec<(Rect, Hit)>,
    pub notice: Option<String>,
    screenshots: Option<PathBuf>,
}

/// Quebra em linhas que cabem em `max`; palavra grande demais é cortada no meio.
fn wrap(text: &str, max: f32, width: &mut dyn FnMut(&str) -> f32) -> Vec<String> {
    let mut out = Vec::new();
    for part in text.split('\n') {
        let mut line = String::new();
        for word in part.split(' ') {
            let next = if line.is_empty() {
                word.to_owned()
            } else {
                format!("{line} {word}")
            };
            if width(&next) <= max {
                line = next;
                continue;
            }
            if !line.is_empty() {
                out.push(std::mem::take(&mut line));
            }
            for c in word.chars() {
                line.push(c);
                if width(&line) > max && line.chars().nth(1).is_some() {
                    line.pop();
                    out.push(std::mem::take(&mut line));
                    line.push(c);
                }
            }
        }
        out.push(line);
    }
    out
}

fn lines(ui: &mut Ui, text: &str, max: f32) -> Vec<String> {
    wrap(text, max, &mut |text| z::width(ui, text))
}

/// O dia de uma mensagem, como o Java escreve.
fn day(at: &Zoned, now: &Zoned) -> String {
    const MONTHS: [&str; 12] = [
        "janeiro",
        "fevereiro",
        "março",
        "abril",
        "maio",
        "junho",
        "julho",
        "agosto",
        "setembro",
        "outubro",
        "novembro",
        "dezembro",
    ];
    let date = at.date();
    if date == now.date() {
        return "Hoje".into();
    }
    if now.date().checked_sub(1.day()).is_ok_and(|day| day == date) {
        return "Ontem".into();
    }
    let month = MONTHS[usize::from(date.month().unsigned_abs().clamp(1, 12)) - 1];
    format!("{} de {month} de {}", date.day(), date.year())
}

fn lay(ui: &mut Ui, message: &Message, width: f32, now: &Zoned) -> Laid {
    let max = (width * 0.72).min(240.0).round();
    let lines = if message.text.is_empty() {
        Vec::new()
    } else {
        lines(ui, &message.text, max - 14.0)
    };
    let text = lines
        .iter()
        .map(|line| z::width(ui, line))
        .fold(0.0, f32::max);
    let image = if message.image.is_empty() {
        (0.0, 0.0)
    } else {
        let (w, h) = (message.size.0 as f32, message.size.1 as f32);
        let k = if w > 0.0 && h > 0.0 {
            ((max - 8.0) / w).min(130.0 / h).min(1.0)
        } else {
            0.0
        };
        ((w * k).round().max(40.0), (h * k).round().max(24.0))
    };
    let with_image = image.0 > 0.0;
    let at = Timestamp::from_millisecond(message.at).unwrap_or_default();
    let at = at.to_zoned(now.time_zone().clone());
    Laid {
        width: (text + 14.0).max(if with_image { image.0 + 8.0 } else { 0.0 }),
        height: 4.0
            + if with_image { image.1 + 4.0 } else { 0.0 }
            + if lines.is_empty() {
                4.0
            } else {
                lines.len() as f32 * LINE + 7.0
            },
        lines,
        image,
        day: day(&at, now),
        time: at.strftime("%H:%M").to_string(),
    }
}

struct Places {
    panel: Rect,
    /// A coluna da conversa.
    cx: f32,
    cw: f32,
}

impl Places {
    fn new((w, h): (f32, f32)) -> Self {
        let (w, h) = (w.ceil(), h.ceil());
        let (pw, ph) = ((w - 16.0).min(480.0), (h - 16.0).min(310.0));
        let panel = area(((w - pw) / 2.0).round(), ((h - ph) / 2.0).round(), pw, ph);
        Self {
            panel,
            cx: panel.x + SIDE + 12.0,
            cw: pw - SIDE - 20.0,
        }
    }
}

impl FriendsScreen {
    pub fn new(friends: &mut Friends, screenshots: Option<PathBuf>) -> Self {
        friends.show();
        Self {
            cursor: (-1.0, -1.0),
            opened: Instant::now(),
            stepped: None,
            focus: None,
            nick: TextEdit::new(16),
            text: TextEdit::new(500),
            chat_of: None,
            manage: false,
            picking: false,
            zoom: None,
            people: Scroller::new(),
            chat: Scroller::new(),
            to_end: false,
            first: None,
            laid: HashMap::new(),
            laid_width: 0.0,
            zones: Vec::new(),
            notice: None,
            screenshots,
        }
    }

    pub fn close(&mut self, friends: &mut Friends) {
        self.keep_draft(friends);
        friends.hide();
        friends.drop_zoom();
    }

    fn keep_draft(&mut self, friends: &mut Friends) {
        if let Some(id) = &self.chat_of {
            let text = self.text.text();
            if text.is_empty() {
                friends.drafts.remove(id);
            } else {
                friends.drafts.insert(id.clone(), text);
            }
        }
    }

    /// Acompanha o que mudou nos amigos desde o último quadro.
    pub fn poll(&mut self, friends: &mut Friends) {
        for event in friends.take_events() {
            match event {
                Event::Error(code) => self.notice = Some(explain(&code).into()),
                Event::Added { friends } => {
                    self.nick.clear();
                    self.notice = Some(if friends {
                        "Agora vocês são amigos!".into()
                    } else {
                        "Pedido enviado.".into()
                    });
                }
                Event::Sent { to } if self.chat_of.as_ref() == Some(&to) => {
                    self.text.clear();
                    self.picking = false;
                    self.to_end = true;
                }
                Event::Sent { .. } => {}
                Event::Attached => {
                    self.picking = false;
                    self.to_end = true;
                    self.focus = Some(Field::Text);
                }
            }
        }
        if friends.open_id() != self.chat_of.as_deref() {
            self.keep_draft(friends);
            self.chat_of = friends.open_id().map(str::to_owned);
            self.manage = false;
            self.picking = false;
            self.zoom = None;
            self.to_end = true;
            self.first = None;
            self.laid.clear();
            let draft = self.chat_of.as_ref().and_then(|id| friends.drafts.get(id));
            self.text.set(draft.map_or("", String::as_str));
            self.focus = self.chat_of.is_some().then_some(Field::Text);
        }
        if !self.picking && self.chat_of.is_some() && self.chat.scroll < 12.0 && !self.to_end {
            friends.load_older();
        }
    }

    pub fn set_cursor(&mut self, cursor: (f32, f32)) {
        self.cursor = cursor;
        self.people.drag(cursor.1);
        self.chat.drag(cursor.1);
    }

    pub fn wheel(&mut self, notches: i32) {
        let inside = |list: &Scroller| {
            let r = list.at;
            (r.x..r.x + r.w + 4.0).contains(&self.cursor.0)
        };
        let list = if inside(&self.chat) && self.chat_of.is_some() {
            &mut self.chat
        } else {
            &mut self.people
        };
        list.target -= notches as f32 * 42.0;
    }

    pub fn release(&mut self) {
        self.people.grab = None;
        self.chat.grab = None;
    }

    fn close_zoom(&mut self, friends: &mut Friends) -> bool {
        let open = self.zoom.take().is_some();
        if open {
            friends.drop_zoom();
        }
        open
    }

    pub fn press(&mut self, friends: &mut Friends) -> Ask {
        if self.close_zoom(friends) {
            return Ask::Click;
        }
        if self.people.press_bar(self.cursor)
            || self.chat_of.is_some() && self.chat.press_bar(self.cursor)
        {
            return Ask::Nothing;
        }
        let cursor = self.cursor;
        let hit = self.zones.iter().rev().find(|(r, _)| r.contains(cursor));
        let Some(hit) = hit.map(|(_, hit)| hit.clone()) else {
            self.focus = None;
            return Ask::Nothing;
        };
        if let Hit::Field(field) = hit {
            self.focus = Some(field);
            return Ask::Nothing;
        }
        match hit {
            Hit::Back => return Ask::Close,
            Hit::Accounts => return Ask::Accounts,
            Hit::Field(_) => {}
            Hit::Add => self.add(friends),
            Hit::Choose(id) => friends.add_id(&id),
            Hit::Open(id) => {
                if friends.open_id() != Some(id.as_str()) {
                    self.keep_draft(friends);
                    friends.open_chat(&id);
                }
            }
            Hit::Answer(id, accept) => friends.answer(&id, accept),
            Hit::Remove(id) => friends.remove(&id),
            Hit::Block(id) => friends.block(&id),
            Hit::Manage => self.manage = !self.manage,
            Hit::Images => {
                self.picking = !self.picking;
                self.to_end = !self.picking;
                self.chat.jump(0.0);
                if let Some(folder) = self.screenshots.clone().filter(|_| self.picking) {
                    friends.look_for_shots(folder);
                }
            }
            Hit::Send => friends.send(&self.text.text()),
            Hit::DropImage => friends.image = None,
            Hit::Zoom(id) => self.zoom = Some(id),
            Hit::Shot(path) => friends.attach(path),
        }
        Ask::Click
    }

    fn add(&mut self, friends: &mut Friends) {
        let nick = self.nick.text();
        if !nick.trim().is_empty() {
            friends.add(nick.trim());
        }
    }

    pub fn key(
        &mut self,
        friends: &mut Friends,
        code: KeyCode,
        text: Option<&str>,
        (ctrl, shift): (bool, bool),
        clipboard: &mut dyn Clipboard,
    ) -> Ask {
        if self.close_zoom(friends) {
            return Ask::Nothing;
        }
        if code == KeyCode::Escape {
            // Digitando, o ESC só sai do campo.
            return if self.focus.take().is_some() {
                Ask::Nothing
            } else {
                Ask::Close
            };
        }
        if ctrl
            && code == KeyCode::KeyV
            && self.chat_of.is_some()
            && self.focus != Some(Field::Nick)
            && clipboard.get().is_none_or(|text| text.is_empty())
        {
            friends.paste_image();
            return Ask::Nothing;
        }
        let Some(focus) = self.focus else {
            return Ask::Nothing;
        };
        if matches!(code, KeyCode::Enter | KeyCode::NumpadEnter) {
            match focus {
                Field::Nick => self.add(friends),
                Field::Text => friends.send(&self.text.text()),
            }
            return Ask::Nothing;
        }
        let field = match focus {
            Field::Nick => &mut self.nick,
            Field::Text => &mut self.text,
        };
        let edit = if code == KeyCode::Backspace {
            Some(EditKey::Backspace)
        } else {
            crate::text_field::edit_key(code, ctrl)
        };
        match (edit, text) {
            (Some(edit), _) => {
                field.apply(edit, ctrl, shift, clipboard);
            }
            (None, Some(text)) if !ctrl => {
                field.insert(text);
            }
            _ => {}
        }
        Ask::Nothing
    }

    // ---- desenho

    fn hover(&self, r: Rect) -> f32 {
        z::glow(r, r.contains(self.cursor) && self.zoom.is_none())
    }

    fn button(
        &mut self,
        ui: &mut Ui,
        r: Rect,
        (label, icon): (&str, Option<&'static [u8]>),
        (style, accent): (Style, u32),
        hit: Hit,
    ) {
        let hover = self.hover(r);
        let button = Button {
            label,
            icon,
            style,
            active: true,
            accent,
        };
        z::button(ui, r, &button, hover);
        self.zones.push((r, hit));
    }

    pub fn draw(&mut self, ui: &mut Ui, friends: &mut Friends, accent: u32) {
        let now = Instant::now();
        let passed = self.stepped.replace(now).map_or(0.0, |before| {
            now.saturating_duration_since(before).as_secs_f32().min(0.1)
        });
        self.zones.clear();
        let size = ui.size();
        let at = Places::new(size);
        let p = at.panel;
        z::shadow(ui, p, z::RADIUS_LG, 10.0, 0xff00_0000);
        z::rounded(ui, p, z::RADIUS_LG, z::PANEL);
        z::outline(ui, p, z::RADIUS_LG, 0.5, z::BORDER);
        let back = area(p.x + 8.0, p.y + 8.0, 20.0, 20.0);
        let look = ("", Some(art::BACK));
        self.button(ui, back, look, (Style::Secondary, accent), Hit::Back);
        z::icon(ui, art::FRIENDS, p.x + 35.0, p.y + 13.0, 10.0, accent);
        z::text(ui, p.x + 49.0, p.y + 14.0, "Amigos", z::TEXT);
        if !friends.usable() {
            let cx = p.x + p.w / 2.0;
            let mut y = p.y + (p.h / 2.0).round() - 24.0;
            for line in lines(ui, NEED, p.w - 80.0) {
                z::text_centered(ui, cx, y, &line, z::TEXT_MUTED);
                y += 11.0;
            }
            let r = area(
                (cx - 70.0).round(),
                p.y + (p.h / 2.0).round() + 18.0,
                140.0,
                22.0,
            );
            self.button(
                ui,
                r,
                ("Contas", None),
                (Style::Primary, accent),
                Hit::Accounts,
            );
            return;
        }
        self.draw_side(ui, friends, &at, passed, accent);
        let wall = area(p.x + SIDE + 4.0, p.y, 1.0, p.h);
        z::rounded(ui, wall, 0.0, z::BORDER);
        self.draw_chat(ui, friends, &at, passed, accent);
        if let Some(id) = self.zoom.clone() {
            self.zones.clear();
            z::rounded(ui, area(0.0, 0.0, size.0, size.1), 0.0, 0xe008_0808);
            if let View::Shown(region, aspect) = friends.picture(&Key::Zoom(id)) {
                let r = fit(area(12.0, 12.0, size.0 - 24.0, size.1 - 24.0), aspect);
                ui.rounded_image_region(r.x, r.y, r.w, r.h, aspect, region, white(), 5.0);
            }
        }
    }

    fn draw_side(
        &mut self,
        ui: &mut Ui,
        friends: &mut Friends,
        at: &Places,
        passed: f32,
        accent: u32,
    ) {
        let p = at.panel;
        let nick = area(p.x + 8.0, p.y + 34.0, SIDE - 34.0, 20.0);
        let look = ("Nick do amigo", Some(art::PLUS));
        self.draw_field(ui, nick, Field::Nick, look, accent);
        let add = area(p.x + SIDE - 22.0, p.y + 34.0, 20.0, 20.0);
        let look = ("", Some(art::CHECK));
        self.button(ui, add, look, (Style::Primary, accent), Hit::Add);
        if !friends.loaded {
            let why = friends.problem.as_deref().map_or("Carregando...", explain);
            let mut y = p.y + 66.0;
            for line in lines(ui, why, SIDE - 8.0) {
                z::text(ui, p.x + 10.0, y, &line, z::TEXT_MUTED);
                y += 11.0;
            }
            return;
        }
        let list = people(ui, friends);
        let height = |line: &Line| match line {
            Line::Title(_) => 16.0,
            Line::Note(_) => 14.0,
            Line::Person(..) => ROW,
        };
        let content = list.iter().map(|line| height(line) + 2.0).sum::<f32>() - 2.0;
        let view = area(p.x + 8.0, p.y + 59.0, SIDE - 6.0, p.h - 66.0);
        self.people.place(view, content, passed);
        let w = self.people.room();
        let mut y = view.y - self.people.scroll;
        ui.set_clip(Some((view.x, view.y, view.w, view.h)));
        for line in list {
            let r = area(view.x, y, w, height(&line));
            y += r.h + 2.0;
            if r.y + r.h < view.y || r.y > view.y + view.h {
                continue;
            }
            match line {
                Line::Title(title) => {
                    z::text(ui, r.x + 2.0, (r.y + 6.0).round(), title, z::TEXT_MUTED);
                }
                Line::Note(note) => draw_note(ui, r, &note),
                Line::Person(person, kind) => {
                    self.draw_person(ui, friends, (r, view), &person, kind, accent);
                }
            }
        }
        ui.set_clip(None);
        self.people.draw_bar(ui, self.cursor, accent);
    }

    fn draw_person(
        &mut self,
        ui: &mut Ui,
        friends: &mut Friends,
        (r, view): (Rect, Rect),
        person: &Person,
        kind: Kind,
        accent: u32,
    ) {
        let friend = kind == Kind::Friend;
        let over = r.contains(self.cursor) && view.contains(self.cursor) && self.zoom.is_none();
        let id = || person.id.clone();
        if friend {
            let hover = z::glow(r, over);
            if friends.open_id() == Some(person.id.as_str()) {
                z::rounded(ui, r, z::RADIUS, z::SURFACE_ACTIVE);
            } else if hover > 0.01 {
                let color = z::with_alpha(z::SURFACE_HOVER, (255.0 * hover).round() as u32);
                z::rounded(ui, r, z::RADIUS, color);
            }
        }
        friends.draw_face(ui, person, r.x + 5.0, r.y + 5.0, 18.0);
        if friend {
            let (x, y) = ((r.x + 5.0).round(), (r.y + 5.0).round());
            let hole = area(x + 13.0, y + 13.0, 7.0, 7.0);
            z::rounded(ui, hole, 3.5, z::PANEL | 0xff00_0000);
            draw_dot(ui, person.online, x + 14.0, y + 14.0, accent);
        }
        let (right, second) = match kind {
            Kind::Friend => (None, None),
            Kind::Choice => (Some((art::CHECK, Hit::Choose(id()))), None),
            Kind::Request => (
                Some((art::CLOSE, Hit::Answer(id(), false))),
                Some((art::CHECK, Hit::Answer(id(), true))),
            ),
            Kind::Sent => (Some((art::CLOSE, Hit::Remove(id()))), None),
            Kind::Blocked => (Some((art::RESET, Hit::Remove(id()))), None),
        };
        let taken = match (&right, &second) {
            (Some(_), Some(_)) => 40.0,
            (Some(_), None) => 22.0,
            _ if person.unread > 0 => 18.0,
            _ => 4.0,
        };
        let room = (r.w - 30.0 - taken).round();
        let (x, y) = ((r.x + 29.0).round(), r.y.round());
        let name = z::ellipsize(ui, &person.name, room);
        z::text(ui, x, y + 5.0, &name, z::TEXT);
        let under = match (&person.last, friend) {
            (_, false) if person.original => "Conta original".to_owned(),
            (_, false) => "Conta ZETTEN".to_owned(),
            (Some(last), true) => last.line(),
            (None, true) => person.online.text().to_owned(),
        };
        let under = z::ellipsize(ui, &under, room);
        z::text(ui, x, y + 16.0, &under, z::TEXT_MUTED);
        if friend {
            if person.unread > 0 {
                let count = if person.unread > 99 {
                    "99+".to_owned()
                } else {
                    person.unread.to_string()
                };
                let w = (z::width(ui, &count) + 7.0).max(12.0);
                let pill = area(r.x + r.w - w - 4.0, y + 8.0, w, 12.0);
                z::rounded(ui, pill, 6.0, accent);
                let ink = z::on_accent(accent);
                z::text_centered(ui, pill.x + w / 2.0, y + 10.0, &count, ink);
            }
            self.zone(r, view, Hit::Open(id()));
            return;
        }
        for (slot, button) in [right, second].into_iter().enumerate() {
            let Some((icon, hit)) = button else { continue };
            let zone = area(r.x + r.w - 18.0 * (slot + 1) as f32, r.y, 18.0, r.h);
            let color = if over && zone.contains(self.cursor) {
                accent
            } else {
                z::TEXT_MUTED
            };
            z::icon(ui, icon, zone.x + 3.0, r.y + 9.0, 10.0, color);
            self.zone(zone, view, hit);
        }
    }

    /// Só o pedaço à vista de uma linha recebe o clique.
    fn zone(&mut self, r: Rect, view: Rect, hit: Hit) {
        let (top, end) = (r.y.max(view.y), (r.y + r.h).min(view.y + view.h));
        if end > top {
            self.zones.push((area(r.x, top, r.w, end - top), hit));
        }
    }

    fn draw_chat(
        &mut self,
        ui: &mut Ui,
        friends: &mut Friends,
        at: &Places,
        passed: f32,
        accent: u32,
    ) {
        let (p, cx, cw) = (at.panel, at.cx, at.cw);
        let middle = (cx + cw / 2.0, p.y + (p.h / 2.0).round());
        let Some(person) = friends.current().cloned() else {
            z::logo(ui, (middle.0 - 22.0).round(), middle.1 - 34.0, 44.0);
            let text = "Escolha um amigo para conversar.";
            z::text_centered(ui, middle.0, middle.1 + 20.0, text, z::TEXT_MUTED);
            return;
        };
        friends.draw_face(ui, &person, cx, p.y + 9.0, 18.0);
        let room = (cw - if self.manage { 200.0 } else { 50.0 }).round();
        let name = z::ellipsize(ui, &person.name, room);
        z::text(ui, cx + 24.0, p.y + 9.0, &name, z::TEXT);
        draw_dot(ui, person.online, cx + 24.0, p.y + 20.5, accent);
        let place = z::ellipsize(ui, person.online.text(), room);
        z::text(ui, cx + 32.0, p.y + 19.0, &place, z::TEXT_MUTED);
        if self.manage {
            let r = area(p.x + p.w - 178.0, p.y + 9.0, 78.0, 18.0);
            let hit = Hit::Remove(person.id.clone());
            self.button(ui, r, ("Desfazer", None), (Style::Danger, accent), hit);
            let r = area(p.x + p.w - 96.0, p.y + 9.0, 64.0, 18.0);
            let hit = Hit::Block(person.id.clone());
            self.button(ui, r, ("Bloquear", None), (Style::Danger, accent), hit);
        }
        let r = area(p.x + p.w - 28.0, p.y + 8.0, 20.0, 20.0);
        let icon = if self.manage {
            art::CLOSE
        } else {
            art::SETTINGS
        };
        let style = (Style::Ghost, accent);
        self.button(ui, r, ("", Some(icon)), style, Hit::Manage);
        let line = area(p.x + SIDE + 5.0, p.y + 35.0, p.w - SIDE - 5.0, 1.0);
        z::rounded(ui, line, 0.0, z::BORDER);

        let foot = p.y + p.h - 28.0;
        let ready = friends.image.as_ref().map(|image| image.name.clone());
        let end = p.y + p.h - 32.0 - if ready.is_some() { 18.0 } else { 0.0 };
        let view = area(cx, p.y + 37.0, cw + 4.0, end - p.y - 37.0);
        if self.picking {
            self.draw_shots(ui, friends, view, passed, accent);
        } else if friends.messages().is_none() {
            z::text_centered(ui, middle.0, middle.1, "Carregando...", z::TEXT_MUTED);
        } else {
            self.draw_messages(ui, friends, view, passed, accent);
        }
        if let Some(name) = ready {
            z::icon(ui, art::IMAGE, cx + 2.0, end + 5.0, 9.0, accent);
            let text = format!("Imagem pronta: {name}");
            let text = z::ellipsize(ui, &text, (cw - 40.0).round());
            z::text(ui, cx + 16.0, end + 6.0, &text, z::TEXT);
            let r = area(cx + cw - 16.0, end + 1.0, 16.0, 16.0);
            let look = ("", Some(art::CLOSE));
            self.button(ui, r, look, (Style::Ghost, accent), Hit::DropImage);
        }
        let icon = if self.picking { art::CLOSE } else { art::IMAGE };
        let r = area(cx, foot, 20.0, 20.0);
        let style = (Style::Secondary, accent);
        self.button(ui, r, ("", Some(icon)), style, Hit::Images);
        let field = area(cx + 24.0, foot, cw - 78.0, 20.0);
        let look = ("Escreva uma mensagem", None);
        self.draw_field(ui, field, Field::Text, look, accent);
        let label = if friends.sending { "..." } else { "Enviar" };
        let r = area(cx + cw - 50.0, foot, 50.0, 20.0);
        self.button(ui, r, (label, None), (Style::Primary, accent), Hit::Send);
    }

    fn draw_messages(
        &mut self,
        ui: &mut Ui,
        friends: &mut Friends,
        view: Rect,
        passed: f32,
        accent: u32,
    ) {
        // A largura não muda quando a barra aparece: as linhas não pulam.
        let w = view.w - BAR_ROOM;
        if self.laid_width != w {
            self.laid_width = w;
            self.laid.clear();
        }
        let messages = friends.messages().unwrap_or_default().to_vec();
        let zone = TimeZone::system();
        let mut fresh = None;
        for message in &messages {
            if !self.laid.contains_key(&message.id) {
                let now = fresh.get_or_insert_with(|| Timestamp::now().to_zoned(zone.clone()));
                let laid = lay(ui, message, view.w - 4.0, now);
                self.laid.insert(message.id, laid);
            }
        }
        // Cada aviso e cada mensagem, de cima para baixo.
        let mut rows: Vec<(f32, Result<&Message, String>)> = Vec::new();
        let mut content = 0.0;
        if friends.more {
            rows.push((content, Err("Role para cima para ver mais".into())));
            content += 14.0;
        }
        let mut last = "";
        for message in &messages {
            let laid = &self.laid[&message.id];
            if laid.day != last {
                rows.push((content, Err(laid.day.clone())));
                content += 14.0;
                last = &laid.day;
            }
            rows.push((content, Ok(message)));
            content += laid.height;
        }
        if messages.is_empty() {
            for line in lines(ui, HI, view.w - 24.0) {
                rows.push((content, Err(line)));
                content += 14.0;
            }
        }
        let end = self.chat.max();
        let stayed = self.to_end || self.chat.target >= end - 2.0;
        let first = messages.first().map(|message| (message.id, content));
        if let (Some(before), Some(now)) = (self.first, first)
            && before.0 != now.0
            && !stayed
        {
            // As antigas entraram em cima: o que estava à vista fica no lugar.
            self.chat.target += now.1 - before.1;
            self.chat.scroll += now.1 - before.1;
        }
        self.first = first;
        if stayed {
            let end = (content - view.h).max(0.0);
            self.chat.content = content;
            self.chat.at = view;
            // Uma mensagem nova desliza; abrir a conversa já começa no fim.
            self.chat.target = end;
            if std::mem::take(&mut self.to_end) {
                self.chat.scroll = end;
            }
        }
        self.chat.place(view, content, passed);
        let scroll = self.chat.scroll;
        let (top, bottom) = (view.y, view.y + view.h);
        ui.set_clip(Some((view.x - 2.0, view.y, view.w + 2.0, view.h)));
        let mut zooms = Vec::new();
        for (y, row) in rows {
            let y = view.y + y - scroll;
            let message = match row {
                Err(note) => {
                    if y + 14.0 > top && y < bottom {
                        draw_note(ui, area(view.x, y, w, 14.0), &note);
                    }
                    continue;
                }
                Ok(message) => message,
            };
            let laid = &self.laid[&message.id];
            if y + laid.height <= top || y >= bottom {
                continue;
            }
            let (fill, ink) = if message.mine {
                (accent, z::on_accent(accent))
            } else {
                (z::SURFACE_ACTIVE, z::TEXT)
            };
            let x = if message.mine {
                view.x + w - laid.width - 2.0
            } else {
                view.x
            };
            let x = x.round();
            let bubble = area(x, y + 2.0, laid.width, laid.height - 2.0);
            z::rounded(ui, bubble, z::RADIUS, fill);
            let mut line_y = y + 6.0;
            let (iw, ih) = laid.image;
            if iw > 0.0 {
                let r = area(x + 4.0, line_y, iw, ih);
                let view = if self.zoom.is_some() {
                    View::Waiting
                } else {
                    friends.picture(&Key::Chat(message.image.clone()))
                };
                draw_picture(ui, r, view, 5.0);
                if view == View::Gone {
                    let text = z::ellipsize(ui, "Imagem indisponível", iw - 4.0);
                    let at = (r.x + iw / 2.0, (r.y + ih / 2.0 - 4.0).round());
                    z::text_centered(ui, at.0, at.1, &text, z::TEXT_MUTED);
                } else {
                    zooms.push((r, Hit::Zoom(message.image.clone())));
                }
                line_y += ih + 4.0;
            }
            for line in &laid.lines {
                z::text(ui, x + 7.0, line_y.round(), line, ink);
                line_y += LINE;
            }
            let time_x = if message.mine {
                x - z::width(ui, &laid.time) - 5.0
            } else {
                x + laid.width + 5.0
            };
            let time_y = (y + laid.height - 10.0).round();
            z::text(ui, time_x.round(), time_y, &laid.time, z::TEXT_FAINT);
        }
        ui.set_clip(None);
        for (r, hit) in zooms {
            self.zone(r, view, hit);
        }
        self.chat.draw_bar(ui, self.cursor, accent);
    }

    fn draw_shots(
        &mut self,
        ui: &mut Ui,
        friends: &mut Friends,
        view: Rect,
        passed: f32,
        accent: u32,
    ) {
        let files = friends.shots().map(<[PathBuf]>::to_vec);
        let note = match &files {
            None => "Carregando...",
            Some(files) if files.is_empty() => NO_SHOTS,
            Some(_) => PICK,
        };
        let files = files.unwrap_or_default();
        let w = view.w - BAR_ROOM;
        let cell = ((w - 8.0) / 3.0).floor();
        let tall = (cell * 0.5625).round();
        let content = 14.0 + files.len().div_ceil(3) as f32 * (tall + 5.0);
        self.chat.place(view, content, passed);
        let top = view.y - self.chat.scroll;
        ui.set_clip(Some((view.x - 2.0, view.y, view.w + 2.0, view.h)));
        draw_note(ui, area(view.x, top, w, 14.0), note);
        for (index, file) in files.into_iter().enumerate() {
            let (column, row) = ((index % 3) as f32, (index / 3) as f32);
            let r = area(
                (view.x + column * (cell + 4.0)).round(),
                top + 14.0 + row * (tall + 5.0),
                cell,
                tall,
            );
            if r.y + r.h <= view.y || r.y >= view.y + view.h {
                continue;
            }
            let shown = friends.picture(&Key::Shot(file.clone()));
            z::rounded(ui, r, 4.0, z::SURFACE);
            if let View::Shown(region, aspect) = shown {
                let r = fit(r, aspect);
                ui.rounded_image_region(r.x, r.y, r.w, r.h, aspect, region, white(), 4.0);
            }
            if r.contains(self.cursor) && view.contains(self.cursor) {
                z::outline(ui, r, 4.0, 1.0, accent);
            }
            self.zone(r, view, Hit::Shot(file));
        }
        ui.set_clip(None);
        self.chat.draw_bar(ui, self.cursor, accent);
    }

    fn draw_field(
        &mut self,
        ui: &mut Ui,
        r: Rect,
        which: Field,
        (hint, icon): (&str, Option<&'static [u8]>),
        accent: u32,
    ) {
        let hover = self.hover(r);
        self.zones.push((r, Hit::Field(which)));
        let focused = self.focus == Some(which);
        let field = match which {
            Field::Nick => &self.nick,
            Field::Text => &self.text,
        };
        let fill = z::lerp(z::SURFACE, z::SURFACE_HOVER, hover * 0.6);
        z::rounded(ui, r, z::RADIUS, fill);
        let (width, border, tint) = if focused {
            (1.0, z::with_alpha(accent, 0xcc), accent)
        } else {
            (0.5, z::lerp(z::BORDER, 0xff3a_3a3a, hover), z::TEXT_FAINT)
        };
        z::outline(ui, r, z::RADIUS, width, border);
        let mut left = 6.0;
        if let Some(icon) = icon {
            let middle = r.y + (r.h - 9.0) / 2.0;
            z::icon(ui, icon, r.x + 6.0, middle, 9.0, tint);
            left = 19.0;
        }
        let x = (r.x + left).round();
        let y = (r.y + (r.h - 8.0) / 2.0).round();
        let room = (r.x + r.w - 6.0 - x).round();
        if field.is_empty() && !focused {
            let hint = z::ellipsize(ui, hint, room);
            z::text(ui, x, y, &hint, z::TEXT_FAINT);
            return;
        }
        let before = z::width(ui, &field.before_cursor());
        // Rola o texto para manter o cursor visível.
        let scroll = (before - room + 2.0).max(0.0);
        ui.set_clip(Some((x, r.y, room, r.h)));
        if let Some((from, to)) = field.selection() {
            let left = z::width(ui, &field.slice(0, from));
            let right = z::width(ui, &field.slice(0, to));
            let mark = area(x - scroll + left, y - 1.0, right - left, 10.0);
            z::rounded(ui, mark, 0.0, z::with_alpha(accent, 0x55));
        }
        z::text(ui, x - scroll, y, &field.text(), z::TEXT);
        if focused && (self.opened.elapsed().as_millis() / 530).is_multiple_of(2) {
            let caret = area(x - scroll + before, y - 1.0, 1.0, 10.0);
            z::rounded(ui, caret, 0.0, accent);
        }
        ui.set_clip(None);
    }

    /// Escreve e manda, como quem digita e aperta Enter.
    #[cfg(feature = "dev")]
    pub fn say(&mut self, friends: &mut Friends, text: &str) {
        struct Empty;
        impl Clipboard for Empty {
            fn get(&mut self) -> Option<String> {
                None
            }
            fn set(&mut self, _: &str) {}
        }
        self.focus = Some(Field::Text);
        self.text.insert(text);
        self.key(friends, KeyCode::Enter, None, (false, false), &mut Empty);
    }

    /// Para as fotos.
    #[cfg(feature = "dev")]
    pub fn pose(&mut self, friends: &mut Friends, pose: &str) {
        match pose {
            "shots" => {
                self.picking = true;
                if let Some(folder) = self.screenshots.clone() {
                    friends.look_for_shots(folder);
                }
            }
            "zoom" => {
                let messages = friends.messages().unwrap_or_default();
                let image = messages.iter().rev().map(|message| &message.image);
                self.zoom = image.cloned().find(|image| !image.is_empty());
            }
            "manage" => self.manage = true,
            _ => {}
        }
    }
}

fn white() -> mako_render::Color {
    z::argb(0xffff_ffff)
}

/// O maior retângulo desta proporção dentro de `r`, no meio.
fn fit(r: Rect, aspect: f32) -> Rect {
    let w = r.w.min(r.h * aspect);
    let h = w / aspect.max(0.001);
    area(r.x + (r.w - w) / 2.0, r.y + (r.h - h) / 2.0, w, h)
}

fn draw_picture(ui: &mut Ui, r: Rect, view: View, radius: f32) {
    match view {
        View::Shown(region, aspect) => {
            ui.rounded_image_region(r.x, r.y, r.w, r.h, aspect, region, white(), radius);
        }
        View::Waiting | View::Gone => z::rounded(ui, r, radius, z::SURFACE),
    }
}

fn draw_note(ui: &mut Ui, r: Rect, note: &str) {
    let note = z::ellipsize(ui, note, r.w);
    let at = (r.x + r.w / 2.0, (r.y + 4.0).round());
    z::text_centered(ui, at.0, at.1, &note, z::TEXT_FAINT);
}

fn draw_dot(ui: &mut Ui, online: Where, x: f32, y: f32, accent: u32) {
    let r = area(x, y, 5.0, 5.0);
    if online == Where::Offline {
        z::outline(ui, r, 2.5, 1.0, z::TEXT_FAINT);
    } else {
        z::rounded(ui, r, 2.5, accent);
    }
}

fn people(ui: &mut Ui, friends: &Friends) -> Vec<Line> {
    let mut out = Vec::new();
    let mut group = |title, list: &[Person], kind| {
        if !list.is_empty() {
            out.push(Line::Title(title));
            let list = list.iter().cloned();
            out.extend(list.map(|person| Line::Person(person, kind)));
        }
    };
    group("Qual das duas contas?", &friends.choices, Kind::Choice);
    group("Pedidos de amizade", &friends.requests, Kind::Request);
    group("Seus amigos", &friends.friends, Kind::Friend);
    if friends.friends.is_empty() {
        out.push(Line::Title("Seus amigos"));
        out.extend(lines(ui, NONE, SIDE - 20.0).into_iter().map(Line::Note));
    }
    let mut group = |title, list: &[Person], kind| {
        if !list.is_empty() {
            out.push(Line::Title(title));
            let list = list.iter().cloned();
            out.extend(list.map(|person| Line::Person(person, kind)));
        }
    };
    group("Pedidos enviados", &friends.sent, Kind::Sent);
    group("Bloqueados", &friends.blocked, Kind::Blocked);
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn wrapped(text: &str, max: f32) -> Vec<String> {
        wrap(text, max, &mut |text| text.chars().count() as f32)
    }

    #[test]
    fn zetten_messages_break_like_in_java() {
        assert_eq!(wrapped("bora jogar hoje", 10.0), ["bora jogar", "hoje"]);
        assert_eq!(wrapped("um\n\ndois", 10.0), ["um", "", "dois"]);
        assert_eq!(
            wrapped("oi aaaaaaaaaaaa", 5.0),
            ["oi", "aaaaa", "aaaaa", "aa"]
        );
        assert_eq!(
            wrapped("ççççç é", 3.0),
            ["ççç", "çç", "é"].map(str::to_owned)[..].to_vec()
        );
    }

    #[test]
    fn zetten_days_are_written_like_in_java() {
        let at = |text: &str| -> Zoned { format!("{text}[America/Sao_Paulo]").parse().unwrap() };
        let now = at("2027-01-01T00:10");
        assert_eq!(day(&at("2027-01-01T00:01"), &now), "Hoje");
        assert_eq!(day(&at("2026-12-31T23:59"), &now), "Ontem");
        assert_eq!(day(&at("2026-03-02T12:00"), &now), "2 de março de 2026");
    }

    #[test]
    fn zetten_the_friends_panel_fits_every_window() {
        for size in [
            (320.0, 240.0),
            (427.0, 240.0),
            (960.0, 540.0),
            (480.5, 270.3),
        ] {
            let at = Places::new(size);
            let p = at.panel;
            assert!(p.x >= 0.0 && p.y >= 0.0, "{size:?}");
            assert!(p.x + p.w <= size.0.ceil() && p.y + p.h <= size.1.ceil());
            assert!(at.cw > 120.0, "{size:?}: {}", at.cw);
            assert!(at.cx + at.cw <= p.x + p.w);
        }
    }

    #[test]
    fn zetten_a_picture_keeps_its_shape() {
        let wide = fit(area(0.0, 0.0, 100.0, 100.0), 2.0);
        assert_eq!((wide.y, wide.w, wide.h), (25.0, 100.0, 50.0));
        let tall = fit(area(0.0, 0.0, 100.0, 50.0), 0.5);
        assert_eq!((tall.x, tall.w, tall.h), (37.5, 25.0, 50.0));
    }
}
