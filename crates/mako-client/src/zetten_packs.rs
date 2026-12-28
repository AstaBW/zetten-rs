//! A tela "Pacotes de textura", passada do Java (`PacksScreen`): à esquerda os que existem, com busca e ordem, e à
//! direita os que estão em uso, com setas para subir e descer. Clicar num pacote troca ele de lado.
//!
//! O coração marca um favorito: eles ficam no topo dos disponíveis.
//!
//! Parar o mouse num pacote mostra os itens dele.

use std::sync::Arc;
use std::time::Instant;

use mako_assets::{Image, resized};
use mako_inventory::text_edit::{Clipboard, EditKey, TextEdit};
use mako_render::Ui;
use winit::keyboard::KeyCode;

use crate::chat::{self, Span};
use crate::importer::PACK_ICON_BASE;
use crate::widgets::{self, Rect};
use crate::zetten_pack_favorites::Favorites;
use crate::zetten_pack_items::{ACROSS, ITEMS, Preview};
use crate::zetten_shelf::Shelved;
use crate::zetten_ui::{self as z, Curve, Glide, area, icons as art};

const CARD: f32 = 36.0;
const GAP: f32 = 3.0;
const HEADER: f32 = 30.0;
const FOOTER: f32 = 32.0;
const PAD: f32 = 8.0;
const PHOTO: f32 = CARD - 8.0;
const SORT_W: f32 = 40.0;
const MAX_SEARCH: usize = 40;
/// Quanto a rolagem anda por segundo: 35% por quadro a 60 FPS, como no Java.
const GLIDE: f32 = 25.8;
/// A barra de rolagem: parada, com o mouse em cima, e o espaço que a lista deixa para ela.
const BAR_THIN: f32 = 2.5;
const BAR_WIDE: f32 = 4.0;
const BAR_ROOM: f32 = 7.0;
const BAR_LEAST: f32 = 18.0;
/// Os lugares das fotos na placa de vídeo: os cartões à vista nas duas colunas e, depois, os itens da prévia.
const CARD_SLOTS: usize = 24;
const ITEM: f32 = 16.0;
const ITEM_STEP: f32 = 20.0;
const CELL: u32 = 128;

const _: () = assert!(CARD_SLOTS + ITEMS <= crate::importer::PACK_ICON_SLOTS as usize);

/// O que a pessoa pediu.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Ask {
    Nothing,
    Click,
    /// Os pacotes em uso mudaram.
    Changed,
    OpenFolder,
    Close,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Sort {
    Up,
    Down,
    Recent,
}

impl Sort {
    fn next(self) -> Self {
        match self {
            Self::Up => Self::Down,
            Self::Down => Self::Recent,
            Self::Recent => Self::Up,
        }
    }

    fn label(self) -> &'static str {
        match self {
            Self::Up => "A-Z",
            Self::Down => "Z-A",
            Self::Recent => "Novos",
        }
    }
}

/// Texto sem os códigos de cor.
fn plain(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut chars = text.chars();
    while let Some(c) = chars.next() {
        if c != '§' {
            out.push(c);
        } else if chars.next().is_none() {
            out.push(c);
        }
    }
    out
}

/// Uma linha com as cores dela, cortada com "..." no que passa de `max`.
fn colored(ui: &mut Ui, (x, y): (f32, f32), text: &str, base: u32, max: f32) {
    let spans = chat::legacy(text, z::argb(base));
    let whole: f32 = spans.iter().map(|span| z::width(ui, &span.text)).sum();
    let mut left = if whole <= max {
        f32::INFINITY
    } else {
        (max - z::width(ui, "...")).max(0.0)
    };
    let mut x = x.round();
    let mut last = z::argb(base);
    for Span {
        text: mut part,
        color,
        ..
    } in spans
    {
        let mut wide = z::width(ui, &part);
        let cut = wide > left;
        while wide > left && part.pop().is_some() {
            wide = z::width(ui, &part);
        }
        ui.label((x, y.round()), &part, 1.0, 0.0, color);
        (x, left, last) = (x + wide, left - wide, color);
        if cut {
            break;
        }
    }
    if whole > max {
        ui.label((x, y.round()), "...", 1.0, 0.0, last);
    }
}

#[derive(Debug, Clone, Copy)]
struct Places {
    window: Rect,
    columns: [Rect; 2],
    search: Rect,
    sort: Rect,
    close: Rect,
    folder: Rect,
    done: Rect,
}

impl Places {
    fn new((w, h): (f32, f32), title: f32) -> Self {
        // A tela do Minecraft tem um tamanho inteiro.
        let (w, h) = (w.ceil(), h.ceil());
        let (pw, ph) = ((w - 16.0).min(620.0), (h - 16.0).min(460.0));
        let (px, py) = (((w - pw) / 2.0).round(), ((h - ph) / 2.0).round());
        let wide = (pw - PAD * 3.0) / 2.0;
        let left = px + PAD;
        let head = py + HEADER;
        let top = head + 22.0;
        let tall = (py + ph - FOOTER - top).max(0.0);
        let (bw, bh) = (112.0, 20.0);
        let foot = py + ph - FOOTER + (FOOTER - bh) / 2.0;
        let first = px + pw / 2.0 - (bw * 2.0 + 6.0) / 2.0;
        Self {
            window: area(px, py, pw, ph),
            columns: [
                area(left, top, wide, tall),
                area(left + wide + PAD, top, wide, tall),
            ],
            search: area(
                left + title,
                head,
                (wide - title - SORT_W - 4.0).max(40.0),
                16.0,
            ),
            sort: area(left + wide - SORT_W, head, SORT_W, 16.0),
            close: area(px + pw - 24.0, py + 6.0, 18.0, 18.0),
            folder: area(first, foot, bw, bh),
            done: area(first + bw + 6.0, foot, bw, bh),
        }
    }
}

/// Uma coluna: a rolagem e a barra dela.
#[derive(Debug, Clone, Copy)]
pub struct Column {
    /// A altura de um cartão e o espaço até o próximo.
    card: f32,
    gap: f32,
    pub at: Rect,
    pub count: usize,
    target: f32,
    scroll: f32,
    /// Onde a barra foi pega.
    grab: Option<f32>,
    grow: Glide,
}

impl Column {
    pub const fn new(card: f32, gap: f32) -> Self {
        Self {
            card,
            gap,
            at: Rect {
                x: 0.0,
                y: 0.0,
                w: 0.0,
                h: 0.0,
            },
            count: 0,
            target: 0.0,
            scroll: 0.0,
            grab: None,
            grow: Glide::new(0.0),
        }
    }

    fn step_height(&self) -> f32 {
        self.card + self.gap
    }

    fn max(&self) -> f32 {
        (self.count as f32 * self.step_height() - self.gap - self.at.h).max(0.0)
    }

    pub fn wheel(&mut self, notches: i32) {
        self.target -= notches as f32 * self.step_height() * 1.5;
    }

    pub fn let_go(&mut self) {
        self.grab = None;
    }

    fn settle(&mut self) {
        self.target = self.target.clamp(0.0, self.max());
        self.scroll = self.scroll.clamp(0.0, self.max());
    }

    pub fn step(&mut self, seconds: f32) {
        self.settle();
        self.scroll += (self.target - self.scroll) * (1.0 - (-seconds * GLIDE).exp());
        if (self.target - self.scroll).abs() < 0.3 || !z::is_moving() {
            self.scroll = self.target;
        }
    }

    fn card_width(&self) -> f32 {
        self.at.w - if self.max() > 0.0 { BAR_ROOM } else { 0.0 }
    }

    pub fn card(&self, row: usize) -> Rect {
        let y = self.at.y + row as f32 * self.step_height() - self.scroll;
        area(self.at.x, y, self.card_width(), self.card)
    }

    pub fn visible(&self) -> std::ops::Range<usize> {
        let step = self.step_height();
        let first = ((self.scroll - self.card) / step).ceil().max(0.0) as usize;
        let end = ((self.scroll + self.at.h) / step).ceil().max(0.0) as usize;
        first.min(self.count)..end.min(self.count)
    }

    pub fn row_at(&self, point: (f32, f32)) -> Option<usize> {
        if !self.at.contains(point) || self.grab.is_some() || self.over_bar(point) {
            return None;
        }
        self.visible().find(|&row| self.card(row).contains(point))
    }

    fn thumb(&self) -> f32 {
        let h = self.at.h;
        (h * h / (h + self.max())).max(BAR_LEAST).min(h)
    }

    fn thumb_y(&self) -> f32 {
        let max = self.max();
        if max <= 0.0 {
            return self.at.y;
        }
        self.at.y + (self.at.h - self.thumb()) * (self.scroll / max).clamp(0.0, 1.0)
    }

    /// Mais larga que o desenho, para o mouse acertar.
    fn over_bar(&self, (x, y): (f32, f32)) -> bool {
        let right = self.at.x + self.at.w;
        self.max() > 0.0
            && (self.at.y..self.at.y + self.at.h).contains(&y)
            && (right - BAR_ROOM..right + 4.0).contains(&x)
    }

    pub fn press_bar(&mut self, point: (f32, f32)) -> bool {
        if !self.over_bar(point) {
            return false;
        }
        let (top, tall) = (self.thumb_y(), self.thumb());
        // No trilho a barra pula para o mouse.
        self.grab = Some(if (top..=top + tall).contains(&point.1) {
            point.1 - top
        } else {
            tall / 2.0
        });
        self.drag(point.1);
        true
    }

    pub fn drag(&mut self, y: f32) {
        let Some(grab) = self.grab else { return };
        let free = self.at.h - self.thumb();
        let part = if free > 0.0 {
            ((y - grab - self.at.y) / free).clamp(0.0, 1.0)
        } else {
            0.0
        };
        self.target = part * self.max();
        self.scroll = self.target;
    }

    pub fn draw_bar(&mut self, ui: &mut Ui, mouse: (f32, f32), accent: u32) {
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
        let thumb = area(x, self.thumb_y(), w, self.thumb());
        z::rounded(ui, thumb, w / 2.0, color);
    }
}

pub struct PacksScreen {
    /// Todos os que não estão em uso, sem ordem.
    available: Vec<Arc<Shelved>>,
    /// Os da coluna da esquerda, depois da busca e da ordem.
    shown: Vec<Arc<Shelved>>,
    /// Em uso, do que vale mais para o que vale menos.
    active: Vec<Arc<Shelved>>,
    /// Os nomes em uso, enquanto a pasta ainda não foi lida.
    waiting: Option<Vec<String>>,
    sort: Sort,
    search: TextEdit,
    focused: bool,
    opened: Instant,
    columns: [Column; 2],
    cursor: (f32, f32),
    title: f32,
    stepped: Option<Instant>,
    /// O pacote e o tamanho da foto em cada lugar da placa de vídeo.
    slots: [Option<(usize, u32)>; CARD_SLOTS],
    side: u32,
    preview: Preview,
    favorites: Favorites,
}

impl PacksScreen {
    /// `names` são os pacotes em uso, do que vale mais para o que vale menos.
    pub fn new(names: &[String], list: Option<&[Arc<Shelved>]>, favorites: Favorites) -> Self {
        let mut screen = Self {
            available: Vec::new(),
            shown: Vec::new(),
            active: Vec::new(),
            waiting: Some(names.to_vec()),
            sort: Sort::Up,
            search: TextEdit::new(MAX_SEARCH),
            focused: false,
            opened: Instant::now(),
            columns: [Column::new(CARD, GAP); 2],
            cursor: (-1.0, -1.0),
            title: 60.0,
            stepped: None,
            slots: [None; CARD_SLOTS],
            side: 0,
            preview: Preview::default(),
            favorites,
        };
        if let Some(list) = list {
            screen.set_list(list);
        }
        screen
    }

    /// A pasta foi lida: os em uso continuam em uso, e os que sumiram dela saem.
    pub fn set_list(&mut self, list: &[Arc<Shelved>]) {
        let names = self
            .waiting
            .take()
            .unwrap_or_else(|| self.active.iter().map(|pack| pack.name.clone()).collect());
        let find = |name: &String| list.iter().find(|pack| pack.name == *name).cloned();
        self.active = names.iter().filter_map(find).collect();
        let used = |pack: &&Arc<Shelved>| !names.contains(&pack.name);
        self.available = list.iter().filter(used).cloned().collect();
        // Os endereços podem ser de outros pacotes agora.
        self.slots = [None; CARD_SLOTS];
        self.arrange();
    }

    /// Os nomes em uso; nada enquanto a pasta não foi lida.
    pub fn selected(&self) -> Option<Vec<String>> {
        self.waiting
            .is_none()
            .then(|| self.active.iter().map(|pack| pack.name.clone()).collect())
    }

    fn arrange(&mut self) {
        let wanted = self.search.text().trim().to_lowercase();
        let has = |text: &str| plain(text).to_lowercase().contains(&wanted);
        let mut shown: Vec<_> = self
            .available
            .iter()
            .filter(|pack| wanted.is_empty() || has(&pack.name) || has(&pack.description))
            .cloned()
            .collect();
        let name = |pack: &Arc<Shelved>| plain(&pack.name).trim().to_lowercase();
        match self.sort {
            Sort::Up => shown.sort_by_cached_key(name),
            Sort::Down => shown.sort_by_cached_key(|pack| std::cmp::Reverse(name(pack))),
            Sort::Recent => shown.sort_by_key(|pack| std::cmp::Reverse(pack.modified)),
        }
        // Favoritos em cima, cada parte na ordem escolhida.
        shown.sort_by_key(|pack| !self.favorites.has(&pack.name));
        self.shown = shown;
        self.columns[0].count = self.shown.len();
        self.columns[1].count = self.active.len();
    }

    fn back_to_top(&mut self) {
        self.columns[0].target = 0.0;
        self.columns[0].scroll = 0.0;
    }

    fn list(&self, column: usize) -> &[Arc<Shelved>] {
        if column == 0 {
            &self.shown
        } else {
            &self.active
        }
    }

    /// O pacote debaixo do mouse.
    fn hovered(&self) -> Option<&Arc<Shelved>> {
        (0..2).find_map(|column| {
            let row = self.columns[column].row_at(self.cursor)?;
            self.list(column).get(row)
        })
    }

    // ---- entrada

    pub fn set_cursor(&mut self, cursor: (f32, f32)) {
        self.cursor = cursor;
        for column in &mut self.columns {
            column.drag(cursor.1);
        }
    }

    pub fn release(&mut self) {
        for column in &mut self.columns {
            column.grab = None;
        }
    }

    pub fn wheel(&mut self, notches: i32) {
        let over = |column: &&mut Column| column.at.contains(self.cursor);
        if let Some(column) = self.columns.iter_mut().find(over) {
            column.wheel(notches);
        }
    }

    pub fn press(&mut self, size: (f32, f32)) -> Ask {
        let at = Places::new(size, self.title);
        self.focused = at.search.contains(self.cursor);
        if self.focused {
            return Ask::Nothing;
        }
        if at.sort.contains(self.cursor) {
            self.sort = self.sort.next();
            self.back_to_top();
            self.arrange();
            return Ask::Click;
        }
        if at.close.contains(self.cursor) || at.done.contains(self.cursor) {
            return Ask::Close;
        }
        if at.folder.contains(self.cursor) {
            return Ask::OpenFolder;
        }
        let cursor = self.cursor;
        if self
            .columns
            .iter_mut()
            .any(|column| column.press_bar(cursor))
        {
            return Ask::Nothing;
        }
        let heart = (0..2).find_map(|column| {
            let row = self.columns[column].row_at(cursor)?;
            let card = self.columns[column].card(row);
            heart(card, column == 1)
                .1
                .contains(cursor)
                .then(|| self.list(column)[row].name.clone())
        });
        if let Some(name) = heart {
            self.favorites.toggle(&name);
            self.arrange();
            return Ask::Click;
        }
        if let Some(row) = self.columns[0].row_at(cursor) {
            let pack = self.shown[row].clone();
            self.available.retain(|other| !Arc::ptr_eq(other, &pack));
            self.active.insert(0, pack);
            self.columns[1].target = 0.0;
        } else if let Some(row) = self.columns[1].row_at(cursor) {
            let card = self.columns[1].card(row);
            if cursor.0 < card.x + card.w - 15.0 {
                let pack = self.active.remove(row);
                self.available.push(pack);
            } else {
                let up = cursor.1 < card.y + CARD / 2.0;
                let other = if up {
                    row.checked_sub(1)
                } else {
                    Some(row + 1)
                };
                let Some(other) = other.filter(|&other| other < self.active.len()) else {
                    return Ask::Click;
                };
                self.active.swap(row, other);
            }
        } else {
            return Ask::Nothing;
        }
        self.arrange();
        Ask::Changed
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
        let edit = if code == KeyCode::Backspace {
            Some(EditKey::Backspace)
        } else {
            crate::text_field::edit_key(code, ctrl)
        };
        let changed = match (edit, text) {
            (Some(edit), _) => self.search.apply(edit, ctrl, shift, clipboard),
            (None, Some(text)) if !ctrl => self.search.insert(text),
            _ => false,
        };
        if changed {
            self.back_to_top();
            self.arrange();
        }
        Ask::Nothing
    }

    // ---- fotos

    /// As fotos da placa de vídeo foram trocadas por outras: manda todas de novo.
    pub fn forget_photos(&mut self) {
        self.slots = [None; CARD_SLOTS];
        self.preview.forget_photos();
    }

    /// Antes do desenho: anda a rolagem e devolve as fotos que faltam na placa de vídeo, cada uma já no tamanho em que
    /// aparece.
    pub fn prepare(&mut self, size: (f32, f32), scale: f32) -> Vec<(u16, Image)> {
        let now = Instant::now();
        let seconds = self
            .stepped
            .replace(now)
            .map_or(0.0, |before| now.duration_since(before).as_secs_f32());
        let at = Places::new(size, self.title);
        for (column, place) in self.columns.iter_mut().zip(at.columns) {
            column.at = place;
            column.step(seconds);
        }
        self.side = (PHOTO * scale).round().clamp(1.0, CELL as f32) as u32;
        let wanted: Vec<_> = (0..2)
            .flat_map(|column| &self.list(column)[self.columns[column].visible()])
            .filter(|pack| pack.icon.is_some())
            .take(CARD_SLOTS)
            .cloned()
            .collect();
        let keys: Vec<_> = wanted.iter().map(|pack| self.photo_key(pack)).collect();
        let mut photos = Vec::new();
        for (pack, key) in wanted.iter().zip(&keys) {
            if self.slots.contains(&Some(*key)) {
                continue;
            }
            let free = |slot: &Option<(usize, u32)>| slot.is_none_or(|used| !keys.contains(&used));
            if let Some(slot) = self.slots.iter().position(free)
                && let Some(icon) = &pack.icon
            {
                self.slots[slot] = Some(*key);
                photos.push((PACK_ICON_BASE + slot as u16, cell(icon, self.side)));
            }
        }
        let hovered = self.hovered().map(|pack| pack.path.clone());
        let side = (ITEM * scale).round().clamp(1.0, CELL as f32) as u32;
        let items = self.preview.prepare(hovered.as_deref(), side);
        let first = PACK_ICON_BASE + CARD_SLOTS as u16;
        photos.extend(
            items
                .into_iter()
                .zip(first..)
                .map(|(item, slot)| (slot, cell(&item, side))),
        );
        photos
    }

    fn photo_key(&self, pack: &Arc<Shelved>) -> (usize, u32) {
        (Arc::as_ptr(pack) as usize, self.side)
    }

    // ---- desenho

    /// O que fica atrás da janela; `shown` é o quanto a tela já entrou.
    pub fn draw_back(ui: &mut Ui, in_world: bool, shown: f32) {
        let (w, h) = ui.size();
        if in_world {
            let dark = z::with_alpha(0x06_0606, (96.0 * shown).round() as u32);
            z::rounded(ui, area(0.0, 0.0, w, h), 0.0, dark);
        } else {
            widgets::background(ui);
        }
    }

    pub fn draw(&mut self, ui: &mut Ui, accent: u32) {
        let size = ui.size();
        self.title = z::width(ui, "Disponíveis") + 8.0;
        let at = Places::new(size, self.title);
        let mouse = self.cursor;
        let p = at.window;
        z::shadow(ui, Rect { y: p.y + 2.0, ..p }, 10.0, 14.0, 0x9000_0000);
        z::rounded(ui, p, 10.0, 0xe00c_0c0e);
        z::outline(ui, p, 10.0, 0.5, 0x26ff_ffff);
        z::icon(ui, art::PACKS, p.x + 10.0, p.y + 9.0, 12.0, 0xffff_ffff);
        let name = (p.x + 28.0, p.y + 10.0);
        ui.label(name, "Pacotes de textura", 1.25, 0.3, z::argb(0xffff_ffff));
        for y in [p.y + HEADER - 4.0, p.y + p.h - FOOTER] {
            let line = area(
                (p.x + PAD).round(),
                y.round(),
                (p.w - PAD * 2.0).round(),
                1.0,
            );
            z::rounded(ui, line, 0.0, 0x14ff_ffff);
        }
        self.draw_heads(ui, &at);
        self.draw_search(ui, at.search, accent);
        let mut button = |r: Rect, label: &str, icon, bright| {
            let hover = z::glow(r, r.contains(mouse));
            z::glass(ui, r, label, icon, hover, bright);
        };
        button(at.sort, self.sort.label(), None, false);
        button(at.close, "", Some(art::CLOSE), false);
        button(at.folder, "Abrir pasta", Some(art::FOLDER), false);
        button(at.done, "Concluído", Some(art::CHECK), true);
        let empty = if self.waiting.is_some() {
            "Lendo os pacotes..."
        } else if self.available.is_empty() {
            "Nenhum pacote na pasta"
        } else {
            "Nada encontrado"
        };
        self.draw_column(ui, 0, empty, accent);
        self.draw_column(ui, 1, "Clique num pacote para ativar", accent);
        self.draw_preview(ui);
    }

    fn draw_heads(&self, ui: &mut Ui, at: &Places) {
        let y = (at.window.y + HEADER + 4.0).round();
        let [left, right] = at.columns;
        z::text(ui, left.x.round(), y, "Disponíveis", 0xffff_ffff);
        let word = z::text(ui, right.x.round(), y, "Ativos", 0xffff_ffff);
        let count = self.columns[1].count.to_string();
        let x = (right.x + word + 5.0).round();
        let digits = z::text(ui, x, y, &count, 0x80ff_ffff);
        let hint = "o de cima vale mais";
        let wide = z::width(ui, hint);
        if word + digits + wide + 20.0 <= right.w {
            let x = (right.x + right.w - wide).round();
            z::text(ui, x, y, hint, 0x59ff_ffff);
        }
    }

    fn draw_search(&self, ui: &mut Ui, r: Rect, accent: u32) {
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
        z::icon(ui, art::SEARCH, r.x + 6.0, middle, 9.0, icon);
        let x = (r.x + 19.0).round();
        let y = (r.y + (r.h - 8.0) / 2.0).round();
        let room = (r.x + r.w - 6.0 - x).round();
        if self.search.is_empty() && !self.focused {
            let hint = z::ellipsize(ui, "Buscar...", room);
            z::text(ui, x, y, &hint, z::TEXT_FAINT);
            return;
        }
        let before = z::width(ui, &self.search.before_cursor());
        // Rola o texto para manter o cursor visível.
        let scroll = (before - room + 2.0).max(0.0);
        ui.set_clip(Some((x, r.y, room, r.h)));
        if let Some((from, to)) = self.search.selection() {
            let left = z::width(ui, &self.search.slice(0, from));
            let right = z::width(ui, &self.search.slice(0, to));
            let mark = area(x - scroll + left, y - 1.0, right - left, 10.0);
            z::rounded(ui, mark, 0.0, z::with_alpha(accent, 0x55));
        }
        z::text(ui, x - scroll, y, &self.search.text(), z::TEXT);
        if self.focused && (self.opened.elapsed().as_millis() / 530).is_multiple_of(2) {
            let caret = area(x - scroll + before, y - 1.0, 1.0, 10.0);
            z::rounded(ui, caret, 0.0, accent);
        }
        ui.set_clip(None);
    }

    fn draw_column(&mut self, ui: &mut Ui, which: usize, empty: &str, accent: u32) {
        let column = self.columns[which];
        let Rect { x, y, w, h } = column.at;
        let back = area(x - 2.0, y - 2.0, w + 4.0, h + 4.0);
        z::rounded(ui, back, 7.0, 0x5500_0000);
        if column.count == 0 {
            z::text_centered(ui, x + w / 2.0, y + h / 2.0 - 4.0, empty, 0x66ff_ffff);
            return;
        }
        let hovered = column.row_at(self.cursor);
        ui.set_clip(Some((x - 2.0, y, w + 4.0, h)));
        for row in column.visible() {
            let Some(pack) = self.list(which).get(row) else {
                continue;
            };
            let card = column.card(row);
            self.draw_card(ui, pack, card, hovered == Some(row), accent);
            if which == 1 && hovered == Some(row) {
                self.draw_arrows(ui, card, row);
            }
        }
        ui.set_clip(None);
        self.columns[which].draw_bar(ui, self.cursor, accent);
    }

    fn draw_card(&self, ui: &mut Ui, pack: &Arc<Shelved>, card: Rect, hover: bool, accent: u32) {
        let active = self.active.iter().any(|other| Arc::ptr_eq(other, pack));
        let arrows = hover && active;
        let fill = if hover { 0xd01c_1c20 } else { 0xa013_1315 };
        z::rounded(ui, card, 6.0, fill);
        let border = if !pack.fits {
            0xa6ff_5a6a
        } else if hover {
            z::with_alpha(accent, 0x8c)
        } else {
            0x1aff_ffff
        };
        z::outline(ui, card, 6.0, 0.5, border);
        let photo = area((card.x + 4.0).round(), (card.y + 4.0).round(), PHOTO, PHOTO);
        let key = Some(self.photo_key(pack));
        if let Some(slot) = self.slots.iter().position(|slot| *slot == key) {
            let slot = PACK_ICON_BASE + slot as u16;
            ui.icon_part(photo.x, photo.y, slot, self.side);
        } else {
            z::rounded(ui, photo, 4.0, 0xff22_2226);
            let middle = PHOTO / 2.0 - 6.0;
            let (x, y) = (photo.x + middle, photo.y + middle);
            z::icon(ui, art::PACKS, x, y, 12.0, 0x66ff_ffff);
        }
        let x = card.x + PHOTO + 11.0;
        let used = if arrows { 18.0 } else { 6.0 } + if pack.fits { 0.0 } else { 12.0 };
        let wide = (card.w - (x - card.x) - used).round();
        let favorite = self.favorites.has(&pack.name);
        let (at, zone) = heart(card, active);
        colored(
            ui,
            (x, card.y + 5.0),
            &pack.name,
            0xffff_ffff,
            (at.x - 4.0 - x).round(),
        );
        let (png, ink) = match (favorite, hover && zone.contains(self.cursor)) {
            (true, _) => (art::HEART_FILL, 0xffff_ffff),
            (false, true) => (art::HEART, 0xffff_ffff),
            (false, false) => (art::HEART, 0x59ff_ffff),
        };
        z::icon(ui, png, at.x, at.y, at.w, ink);
        // De onde veio: os da pasta .minecraft ganham uma etiqueta no fim da última linha.
        let mut tag = 0.0;
        if pack.shared && wide >= 110.0 {
            let word = ".minecraft";
            tag = z::width(ui, word) + 6.0;
            let at = (x + wide - tag + 6.0).round();
            z::text(ui, at, (card.y + 24.0).round(), word, 0x59ff_ffff);
        }
        for (row, line) in pack.description.lines().take(2).enumerate() {
            let y = card.y + 15.0 + row as f32 * 9.0;
            let room = if row == 1 { wide - tag } else { wide };
            colored(ui, (x, y), line, z::TEXT_MUTED, room);
        }
        if !pack.fits {
            let left = card.x + card.w - if arrows { 30.0 } else { 15.0 };
            let ball = area(left, card.y + CARD - 15.0, 10.0, 10.0);
            z::rounded(ui, ball, 5.0, z::DANGER);
            let at = ((ball.x + 4.0).round(), (ball.y + 1.0).round());
            z::text(ui, at.0, at.1, "!", 0xff0c_0c0c);
        }
    }

    fn draw_arrows(&self, ui: &mut Ui, card: Rect, row: usize) {
        let x = card.x + card.w - 15.0;
        let (mx, my) = self.cursor;
        let upper = my < card.y + CARD / 2.0;
        let ink = |hot: bool| if hot { 0xffff_ffff } else { 0x80ff_ffff };
        if row > 0 {
            let color = ink(mx >= x && upper);
            z::icon(ui, art::ARROW_UP, x + 2.0, card.y + 6.0, 9.0, color);
        }
        if row + 1 < self.active.len() {
            let color = ink(mx >= x && !upper);
            let y = card.y + CARD - 15.0;
            z::icon(ui, art::ARROW_DOWN, x + 2.0, y, 9.0, color);
        }
    }

    /// Os itens do pacote debaixo do mouse, num quadro ao lado dele.
    fn draw_preview(&mut self, ui: &mut Ui) {
        let Some((count, side, shown)) = self.preview.shown() else {
            return;
        };
        let (w, h) = ui.size();
        let empty = "Este pacote não muda os itens";
        let inner = if count == 0 {
            (z::width(ui, empty), 8.0)
        } else {
            let gap = ITEM_STEP - ITEM;
            let rows = count.div_ceil(ACROSS);
            (
                count.min(ACROSS) as f32 * ITEM_STEP - gap,
                rows as f32 * ITEM_STEP - gap,
            )
        };
        let (bw, bh) = (inner.0 + 14.0, inner.1 + 14.0);
        let (mx, my) = self.cursor;
        let x = (mx + 12.0).min(w - bw - 4.0).max(4.0).round();
        let below = my + 14.0;
        let y = if below + bh > h - 4.0 {
            my - bh - 8.0
        } else {
            below
        };
        let r = area(x, y.max(4.0).round(), bw.ceil(), bh);
        let start = ui.vertex_count();
        z::shadow(ui, r, 6.0, 10.0, 0x9000_0000);
        z::rounded(ui, r, 6.0, 0xf810_1012);
        z::outline(ui, r, 6.0, 0.5, 0x30ff_ffff);
        let (left, top) = (r.x + 7.0, r.y + 7.0);
        if count == 0 {
            z::text(ui, left, top, empty, z::TEXT_MUTED);
        }
        for item in 0..count {
            let x = left + (item % ACROSS) as f32 * ITEM_STEP;
            let y = top + (item / ACROSS) as f32 * ITEM_STEP;
            let cell = area(x - 1.0, y - 1.0, ITEM + 2.0, ITEM + 2.0);
            z::rounded(ui, cell, 3.0, 0x10ff_ffff);
            let slot = PACK_ICON_BASE + (CARD_SLOTS + item) as u16;
            ui.icon_part(x, y, slot, side);
        }
        ui.fade_since(start, shown);
    }
}

/// O coração de um cartão e onde ele aceita o clique. Nos ativos sobra lugar para as setas ao lado dele.
fn heart(card: Rect, active: bool) -> (Rect, Rect) {
    let x = card.x + card.w - if active { 28.0 } else { 15.0 };
    (
        area(x, card.y + 5.0, 8.0, 8.0),
        area(x - 5.0, card.y, 17.0, 17.0),
    )
}

/// A figura no canto de uma casa inteira da folha de ícones.
fn cell(image: &Image, side: u32) -> Image {
    let small = resized(image, side, side);
    let mut rgba = vec![0; (CELL * CELL * 4) as usize];
    let row = side as usize * 4;
    let lines = rgba.chunks_mut(CELL as usize * 4);
    for (to, from) in lines.zip(small.rgba.chunks(row)) {
        to[..row].copy_from_slice(from);
    }
    Image {
        width: CELL,
        height: CELL,
        rgba,
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;
    use crate::zetten_shelf::tests::shelved;

    const SIZE: (f32, f32) = (960.0, 504.0);

    fn screen(active: &[&str]) -> PacksScreen {
        let list: Vec<_> = [("b", 1), ("§5C", 3), ("a", 2), ("d", 4)]
            .map(|(name, age)| shelved(name, age))
            .into();
        let names: Vec<_> = active.iter().map(|name| name.to_string()).collect();
        let mut screen = PacksScreen::new(&names, Some(&list), Favorites::default());
        screen.prepare(SIZE, 2.0);
        screen
    }

    fn names(list: &[Arc<Shelved>]) -> Vec<&str> {
        list.iter().map(|pack| pack.name.as_str()).collect()
    }

    /// Clica no cartão, a `right` da borda direita dele e `down` abaixo do topo.
    fn click(screen: &mut PacksScreen, column: usize, row: usize, right: f32, down: f32) -> Ask {
        let card = screen.columns[column].card(row);
        screen.set_cursor((card.x + card.w - right, card.y + down));
        let ask = screen.press(SIZE);
        screen.release();
        screen.prepare(SIZE, 2.0);
        ask
    }

    #[test]
    fn zetten_a_click_moves_a_pack_to_the_other_side() {
        let mut screen = screen(&["d"]);
        assert_eq!(names(&screen.shown), ["a", "b", "§5C"]);
        assert_eq!(click(&mut screen, 0, 1, 50.0, 10.0), Ask::Changed);
        assert_eq!(screen.selected().unwrap(), ["b", "d"], "entra em cima");
        assert_eq!(names(&screen.shown), ["a", "§5C"]);
        assert_eq!(click(&mut screen, 1, 1, 50.0, 10.0), Ask::Changed);
        assert_eq!(screen.selected().unwrap(), ["b"]);
        assert_eq!(names(&screen.shown), ["a", "§5C", "d"]);
    }

    #[test]
    fn zetten_the_arrows_change_the_order() {
        let mut screen = screen(&["a", "b", "d"]);
        assert_eq!(click(&mut screen, 1, 2, 5.0, 5.0), Ask::Changed);
        assert_eq!(screen.selected().unwrap(), ["a", "d", "b"]);
        assert_eq!(click(&mut screen, 1, 0, 5.0, 30.0), Ask::Changed);
        assert_eq!(screen.selected().unwrap(), ["d", "a", "b"]);
        assert_eq!(click(&mut screen, 1, 0, 5.0, 5.0), Ask::Click);
        assert_eq!(click(&mut screen, 1, 2, 5.0, 30.0), Ask::Click);
        assert_eq!(screen.selected().unwrap(), ["d", "a", "b"]);
    }

    #[test]
    fn zetten_the_heart_keeps_a_pack_on_top() {
        let mut screen = screen(&["a", "d"]);
        assert_eq!(names(&screen.shown), ["b", "§5C"]);
        assert_eq!(click(&mut screen, 0, 1, 11.0, 8.0), Ask::Click);
        assert_eq!(names(&screen.shown), ["§5C", "b"], "sobe");
        assert_eq!(click(&mut screen, 1, 1, 24.0, 8.0), Ask::Click);
        assert_eq!(
            screen.selected().unwrap(),
            ["a", "d"],
            "não mexe nos ativos"
        );
        assert_eq!(click(&mut screen, 1, 1, 50.0, 10.0), Ask::Changed);
        assert_eq!(names(&screen.shown), ["§5C", "d", "b"]);
        assert_eq!(click(&mut screen, 0, 0, 11.0, 8.0), Ask::Click);
        assert_eq!(names(&screen.shown), ["d", "b", "§5C"]);
    }

    #[test]
    fn zetten_the_list_is_searched_and_sorted() {
        let mut screen = screen(&[]);
        let at = Places::new(SIZE, screen.title);
        let middle = |r: Rect| (r.x + r.w / 2.0, r.y + r.h / 2.0);
        screen.set_cursor(middle(at.sort));
        assert_eq!(screen.press(SIZE), Ask::Click);
        assert_eq!(names(&screen.shown), ["d", "§5C", "b", "a"]);
        screen.press(SIZE);
        assert_eq!(names(&screen.shown), ["d", "§5C", "a", "b"], "novos");

        struct Nothing;
        impl Clipboard for Nothing {
            fn get(&mut self) -> Option<String> {
                None
            }
            fn set(&mut self, _: &str) {}
        }
        let key = |screen: &mut PacksScreen, code, text| {
            screen.key(code, text, (false, false), &mut Nothing)
        };
        key(&mut screen, KeyCode::KeyC, Some("c"));
        assert_eq!(screen.shown.len(), 4, "o campo não está aberto");
        screen.set_cursor(middle(at.search));
        screen.press(SIZE);
        key(&mut screen, KeyCode::KeyC, Some("c"));
        assert_eq!(names(&screen.shown), ["§5C"]);
        key(&mut screen, KeyCode::Backspace, Some("\u{8}"));
        assert_eq!(screen.shown.len(), 4);
        assert_eq!(key(&mut screen, KeyCode::Escape, None), Ask::Nothing);
        assert_eq!(key(&mut screen, KeyCode::Escape, None), Ask::Close);
    }

    #[test]
    fn zetten_nothing_is_lost_before_the_folder_is_read() {
        let mut screen =
            PacksScreen::new(&["b".into(), "sumiu".into()], None, Favorites::default());
        assert!(screen.selected().is_none());
        screen.set_list(&[shelved("a", 1), shelved("b", 2)]);
        assert_eq!(screen.selected().unwrap(), ["b"]);
    }

    #[test]
    fn zetten_the_photos_go_up_once_and_at_their_size() {
        let mut pack = (*shelved("a", 1)).clone();
        let rgba = [200, 10, 10, 255].repeat(64 * 64);
        pack.icon = Some(Arc::new(Image {
            width: 64,
            height: 64,
            rgba,
        }));
        let mut screen = PacksScreen::new(&[], Some(&[Arc::new(pack)]), Favorites::default());
        let photos = screen.prepare(SIZE, 2.0);
        assert_eq!(photos.len(), 1);
        let (slot, photo) = &photos[0];
        assert_eq!((*slot, photo.width), (PACK_ICON_BASE, CELL));
        let solid = photo.rgba.chunks(4).filter(|pixel| pixel[3] > 0).count();
        assert_eq!(solid, 56 * 56);
        assert!(screen.prepare(SIZE, 2.0).is_empty());
        assert_eq!(screen.prepare(SIZE, 3.0).len(), 1);
        screen.forget_photos();
        assert_eq!(screen.prepare(SIZE, 3.0).len(), 1);
    }
}
