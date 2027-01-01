//! A tela de cosméticos, passada do Java (`CosmeticsScreen` e `ScrollBar`): à esquerda o que está em uso em cada
//! lugar, no meio o palco com o seu personagem e à direita os itens.
//!
//! Uma regra só: clicou, usou; clicou de novo, tirou. Passar o mouse experimenta.

use std::f32::consts::{PI, TAU};
use std::time::Instant;

use mako_client_cosmetics::zetten_locker::{self as locker, Item, Loadout, SLOTS, Slot, sheet};
use mako_render::Ui;
use mako_render::zetten::emote::Emote;

use mako_inventory::text_edit::{Clipboard, EditKey};
use winit::keyboard::KeyCode;

use super::account::{self, AccountPanel, AccountRequest};
use crate::mod_preview::StageDoll;
use crate::widgets::Rect;
use crate::zetten_online::AccountView;
use crate::zetten_ui::{self as z, Curve, area, icons as art};

const PAD: f32 = 8.0;
const GAP: f32 = 6.0;
const HEADER: f32 = 17.0;
const NAME: f32 = 15.0;
/// Quanto o mouse precisa parar num item para experimentar: passar direto não troca nada.
const TRY: f64 = 0.12;
/// Depois disto sem mexer, o personagem volta a girar devagar.
const HOLD: f64 = 4.5;
const FLY: f64 = 0.42;
const BURST: f64 = 0.8;
const FLASH: f64 = 0.7;
/// "Nunca aconteceu".
const NEVER: f64 = -1.0e6;
/// A barra de rolagem: parada, com o mouse em cima, e o espaço que a lista deixa para ela.
const BAR_THIN: f32 = 2.5;
const BAR_WIDE: f32 = 4.0;
const BAR_ROOM: f32 = 7.0;
const BAR_LEAST: f32 = 18.0;
const DARK: u32 = 0xff0b_0b0b;

fn slot_icon(slot: Slot) -> &'static [u8] {
    match slot {
        Slot::Cape => art::SLOT_CAPE,
        Slot::Wings => art::SLOT_WINGS,
        Slot::Head => art::SLOT_HEAD,
        Slot::Headband => art::SLOT_HEADBAND,
        Slot::Pet => art::SLOT_PET,
        Slot::Aura => art::SLOT_AURA,
        Slot::Badge => art::SLOT_BADGE,
        Slot::Emote => art::EMOTES,
    }
}

fn row_of(slot: Option<Slot>) -> usize {
    slot.and_then(|slot| SLOTS.iter().position(|known| *known == slot))
        .map_or(0, |at| at + 1)
}

fn faded(color: u32, factor: f32) -> u32 {
    let alpha = (color >> 24) as f32 * factor.clamp(0.0, 1.0);
    z::with_alpha(color, alpha.round() as u32)
}

/// Quanto andar neste quadro para chegar suave ao alvo, igual a 30 ou 300 FPS.
fn ease(dt: f32, speed: f32) -> f32 {
    1.0 - (-dt * speed).exp()
}

/// Número de 0 a 1 sempre igual para o mesmo `i`: cada poeirinha tem o seu caminho.
fn hash(i: usize) -> f32 {
    let value = (i as f64 * 127.1 + 11.7).sin() * 43_758.545_3;
    (value - value.floor()) as f32
}

/// Um item na lista, na posição que teria sem rolagem.
#[derive(Debug, Clone, Copy)]
struct Card {
    item: &'static Item,
    x: f32,
    y: f32,
    hover: f32,
    worn: f32,
}

/// A imagem do item voando do cartão até o lugar dele na coluna da esquerda.
#[derive(Debug, Clone, Copy)]
struct Fly {
    item: &'static Item,
    x: f32,
    y: f32,
    size: f32,
    at: f64,
}

/// As medidas da janela, refeitas quando o tamanho da tela muda.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
struct Sizes {
    panel: Rect,
    top: f32,
    bottom: f32,
    rows_x: f32,
    rows_w: f32,
    row_h: f32,
    stage_x: f32,
    stage_w: f32,
    grid_x: f32,
    grid_w: f32,
    columns: usize,
    card_w: f32,
    card_h: f32,
    back: Rect,
}

impl Sizes {
    fn new((w, h): (f32, f32)) -> Self {
        let (pw, ph) = ((w - 16.0).min(620.0), (h - 16.0).min(350.0));
        let panel = area(((w - pw) / 2.0).round(), ((h - ph) / 2.0).round(), pw, ph);
        let head = if ph < 250.0 { 30.0 } else { 38.0 };
        let (top, bottom) = (panel.y + head, panel.y + ph - PAD);
        let rows_x = panel.x + PAD;
        let rows_w = (pw * 0.24).clamp(100.0, 130.0).round();
        let stage_x = rows_x + rows_w + PAD;
        let stage_w = (pw * 0.3).clamp(112.0, 190.0).round();
        let grid_x = stage_x + stage_w + PAD;
        let grid_w = panel.x + pw - PAD - grid_x;
        let columns = (((grid_w + GAP) / (78.0 + GAP)) as usize).max(2);
        let gaps = GAP * (columns as f32 - 1.0);
        let card_w = (grid_w - BAR_ROOM - gaps) / columns as f32;
        let back = head - 12.0;
        Self {
            panel,
            top,
            bottom,
            rows_x,
            rows_w,
            row_h: (bottom - top) / (SLOTS.len() + 1) as f32,
            stage_x,
            stage_w,
            grid_x,
            grid_w,
            columns,
            card_w,
            card_h: (card_w * 0.78).min(74.0).round() + NAME + 4.0,
            back: area(panel.x + PAD, panel.y + 6.0, back, back),
        }
    }

    fn row_at(&self, (x, y): (f32, f32)) -> Option<usize> {
        let inside =
            x >= self.rows_x && x < self.rows_x + self.rows_w && y >= self.top && y < self.bottom;
        inside.then(|| (((y - self.top) / self.row_h) as usize).min(SLOTS.len()))
    }

    fn in_grid(&self, (x, y): (f32, f32)) -> bool {
        x >= self.grid_x && x < self.grid_x + self.grid_w && y >= self.top && y < self.bottom
    }

    fn in_stage(&self, (x, y): (f32, f32)) -> bool {
        x >= self.stage_x && x < self.stage_x + self.stage_w && y >= self.top && y < self.bottom
    }
}

/// O que um clique fez.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Pressed {
    Nothing,
    Click,
    Back,
}

pub(super) struct Wardrobe {
    epoch: Instant,
    last: f64,
    list_at: f64,
    burst_at: f64,
    denied_at: f64,
    focus_at: f64,
    last_drag: f64,
    sizes: Sizes,
    /// Lugar escolhido (`None` = tudo).
    category: Option<Slot>,
    cards: Vec<Card>,
    headers: Vec<(Slot, f32)>,
    content_h: f32,
    scroll: f32,
    target: f32,
    shown: Option<&'static Item>,
    candidate: Option<&'static Item>,
    /// Acabou de ser tirado com o mouse em cima: não é experimentado de novo na hora.
    muted: Option<&'static Item>,
    candidate_at: f64,
    yaw: f32,
    target_yaw: f32,
    look: (f32, f32),
    /// O tamanho dele no palco: 1 = o normal.
    zoom: f32,
    focus: Option<Slot>,
    turning: Option<f32>,
    /// Onde a barra de rolagem foi segurada.
    grab: Option<f32>,
    grow: z::Glide,
    marker: z::Glide,
    flying: Vec<Fly>,
    flashes: [f64; SLOTS.len()],
    accent: u32,
    pictures: bool,
    account: AccountView,
    account_button: Rect,
    /// A lista do que a conta tem que está na tela.
    listed: u32,
    panel: Option<AccountPanel>,
    request: Option<AccountRequest>,
}

impl Wardrobe {
    // ---- a conta ZETTEN

    pub(super) fn set_account(&mut self, account: &AccountView) {
        if self.account != *account {
            self.account.clone_from(account);
        }
    }

    pub(super) fn open_account(&mut self) {
        locker::try_on(None);
        self.panel = Some(AccountPanel::new());
    }

    pub(super) fn account_open(&self) -> bool {
        self.panel.is_some()
    }

    pub(super) fn take_request(&mut self) -> Option<AccountRequest> {
        self.request.take()
    }

    pub(super) fn account_key(&mut self, code: KeyCode, text: Option<&str>) {
        if code == KeyCode::Escape {
            self.panel = None;
        } else if let Some(panel) = &mut self.panel {
            let enter = matches!(code, KeyCode::Enter | KeyCode::NumpadEnter);
            self.request = panel.key(enter, text, &self.account);
        }
    }

    pub(super) fn account_edit(
        &mut self,
        key: EditKey,
        word: bool,
        select: bool,
        clipboard: &mut dyn Clipboard,
    ) {
        if let Some(panel) = &mut self.panel {
            panel.edit(key, word, select, clipboard);
        }
    }

    pub(super) fn draw_account(
        &mut self,
        ui: &mut Ui,
        size: (f32, f32),
        mouse: (f32, f32),
        accent: u32,
    ) {
        if let Some(panel) = &mut self.panel {
            panel.draw(ui, size, mouse, accent, &self.account);
        }
    }

    fn press_account(&mut self, point: (f32, f32)) -> Option<Pressed> {
        let panel = self.panel.as_mut()?;
        let (pressed, request) = panel.press(point, &self.account);
        self.request = request;
        Some(match pressed {
            account::Pressed::Nothing => Pressed::Nothing,
            account::Pressed::Click => Pressed::Click,
            account::Pressed::Close => {
                self.panel = None;
                Pressed::Click
            }
        })
    }

    pub(super) fn new() -> Self {
        let mut wardrobe = Self {
            epoch: Instant::now(),
            last: 0.0,
            list_at: 0.0,
            burst_at: NEVER,
            denied_at: NEVER,
            focus_at: NEVER,
            last_drag: NEVER,
            sizes: Sizes::default(),
            category: None,
            cards: Vec::new(),
            headers: Vec::new(),
            content_h: 0.0,
            scroll: 0.0,
            target: 0.0,
            shown: None,
            candidate: None,
            muted: None,
            candidate_at: 0.0,
            yaw: 200.0,
            target_yaw: 200.0,
            look: (0.0, 0.0),
            zoom: 1.0,
            focus: None,
            turning: None,
            grab: None,
            grow: z::Glide::new(0.0),
            marker: z::Glide::new(0.0),
            flying: Vec::new(),
            flashes: [NEVER; SLOTS.len()],
            accent: 0xffff_ffff,
            pictures: false,
            account: AccountView::default(),
            account_button: Rect::default(),
            listed: 0,
            panel: None,
            request: None,
        };
        locker::try_on(None);
        wardrobe.layout();
        wardrobe
    }

    fn now(&self) -> f64 {
        if z::is_moving() {
            self.epoch.elapsed().as_secs_f64()
        } else {
            // Nas fotos tudo já acabou de entrar.
            10.0
        }
    }

    /// As fotos dos itens já estão na placa de vídeo?
    pub(super) fn set_pictures(&mut self, ready: bool) {
        self.pictures = ready;
    }

    /// Põe os itens na lista: tudo separado por título, ou só o lugar escolhido.
    fn layout(&mut self) {
        let worn = locker::worn();
        self.listed = locker::version();
        let Sizes {
            columns,
            card_w,
            card_h,
            ..
        } = self.sizes;
        let columns = columns.max(1);
        self.cards.clear();
        self.headers.clear();
        let mut y = 0.0;
        for slot in SLOTS {
            if self.category.is_some_and(|only| only != slot) {
                continue;
            }
            let have = locker::owned_of(slot);
            if have.is_empty() {
                continue;
            }
            if y > 0.0 {
                y += 6.0;
            }
            self.headers.push((slot, y));
            y += HEADER;
            let mut count = 0;
            for item in have {
                self.cards.push(Card {
                    item,
                    x: (count % columns) as f32 * (card_w + GAP),
                    y: y + (count / columns) as f32 * (card_h + GAP),
                    hover: 0.0,
                    worn: if worn.uses(item) { 1.0 } else { 0.0 },
                });
                count += 1;
            }
            y += count.div_ceil(columns) as f32 * (card_h + GAP) - GAP;
        }
        self.content_h = y;
        self.target = self.target.clamp(0.0, self.max_scroll());
        self.scroll = self.scroll.clamp(0.0, self.max_scroll());
    }

    fn max_scroll(&self) -> f32 {
        (self.content_h + 2.0 - (self.sizes.bottom - self.sizes.top)).max(0.0)
    }

    fn open(&mut self, slot: Option<Slot>) {
        if let Some(slot) = slot {
            self.look_at(slot);
        }
        if self.category == slot {
            return;
        }
        self.category = slot;
        (self.scroll, self.target) = (0.0, 0.0);
        self.list_at = self.now();
        self.layout();
    }

    /// O personagem vira o lado onde este lugar aparece.
    fn look_at(&mut self, slot: Slot) {
        self.focus = Some(slot);
        self.focus_at = self.now();
    }

    /// Para as fotos: o palco já virado para este item, como se o mouse estivesse nele faz tempo.
    pub(super) fn hold(&mut self, item: &'static Item) {
        self.show(Some(item));
        self.candidate = Some(item);
        if let Some(emote) = self.danced() {
            self.target_yaw = emote.camera_yaw();
            self.yaw = self.target_yaw;
        }
    }

    /// O personagem experimenta o item; `None` = só o que você usa.
    fn show(&mut self, item: Option<&'static Item>) {
        self.shown = item;
        locker::try_on(item);
        if let Some(item) = item {
            self.look_at(item.slot);
        }
    }

    /// Clicou num item: usa, ou tira se já estava usando.
    fn toggle(&mut self, card: Card) {
        let item = card.item;
        let now = self.now();
        let worn = locker::worn();
        self.look_at(item.slot);
        if worn.uses(item) {
            locker::change(|worn| worn.unequip(item));
            self.muted = Some(item);
            self.show(None);
            return;
        }
        if item.slot == Slot::Emote && locker::chosen().wheel_full() {
            self.denied_at = now;
            self.show(Some(item));
            return;
        }
        locker::change(|worn| worn.equip(item));
        self.muted = None;
        self.show(Some(item));
        if item.slot != Slot::Emote {
            self.burst_at = now;
        }
        let s = &self.sizes;
        self.flying.push(Fly {
            item,
            x: s.grid_x + card.x + s.card_w / 2.0,
            y: s.top + card.y - self.scroll + (s.card_h - NAME) / 2.0,
            size: s.card_h - NAME - 8.0,
            at: now,
        });
    }

    /// Tira tudo de um lugar (o X da coluna da esquerda).
    fn clear(&mut self, slot: Slot) {
        locker::change(|worn| {
            for item in worn.worn(slot) {
                worn.unequip(item);
            }
        });
        self.look_at(slot);
        self.show(None);
    }

    fn card_at(&self, point: (f32, f32)) -> Option<usize> {
        if !self.sizes.in_grid(point) {
            return None;
        }
        let (x, y) = (
            point.0 - self.sizes.grid_x,
            point.1 - self.sizes.top + self.scroll,
        );
        let (w, h) = (self.sizes.card_w, self.sizes.card_h);
        self.cards
            .iter()
            .position(|card| x >= card.x && x < card.x + w && y >= card.y && y < card.y + h)
    }

    /// Mouse parado num item: experimenta; saiu: volta ao que você usa.
    fn hover_try(&mut self, over: Option<usize>, now: f64) {
        let mut item = over.map(|at| self.cards[at].item);
        if item != self.muted {
            self.muted = None;
        }
        if item == self.muted {
            item = None;
        }
        if item != self.candidate {
            self.candidate = item;
            self.candidate_at = now;
        }
        if self.candidate != self.shown && now - self.candidate_at >= TRY {
            self.show(self.candidate);
        }
        if self.candidate.is_some() {
            self.focus_at = now;
        }
    }

    // ---- mouse

    pub(super) fn press(&mut self, point: (f32, f32)) -> Pressed {
        if let Some(pressed) = self.press_account(point) {
            return pressed;
        }
        if self.account.can_sign_in && self.account_button.contains(point) {
            self.open_account();
            return Pressed::Click;
        }
        if self.sizes.back.contains(point) {
            return Pressed::Back;
        }
        if let Some(row) = self.sizes.row_at(point) {
            let slot = row.checked_sub(1).map(|at| SLOTS[at]);
            let cross = point.0 >= self.sizes.rows_x + self.sizes.rows_w - 18.0;
            match slot {
                Some(slot)
                    if cross && slot != Slot::Emote && !locker::worn().worn(slot).is_empty() =>
                {
                    self.clear(slot);
                }
                _ => self.open(slot),
            }
            return Pressed::Click;
        }
        if self.sizes.in_stage(point) {
            self.turning = Some(point.0);
            return Pressed::Nothing;
        }
        if self.over_bar(point) {
            let (y, h) = (self.thumb_y(), self.thumb());
            let held = point.1 >= y && point.1 <= y + h;
            self.grab = Some(if held { point.1 - y } else { h / 2.0 });
            self.drag_bar(point.1);
            return Pressed::Nothing;
        }
        match self.card_at(point) {
            Some(at) => {
                self.toggle(self.cards[at]);
                Pressed::Click
            }
            None => Pressed::Nothing,
        }
    }

    pub(super) fn release(&mut self) {
        if self.turning.take().is_some() {
            self.last_drag = self.now();
        }
        self.grab = None;
    }

    pub(super) fn wheel(&mut self, point: (f32, f32), lines: f32) {
        if self.sizes.in_grid(point) {
            self.target = (self.target - lines * 30.0).clamp(0.0, self.max_scroll());
        }
    }

    // ---- barra de rolagem

    fn thumb(&self) -> f32 {
        let h = self.sizes.bottom - self.sizes.top;
        (h * h / (h + self.max_scroll())).max(BAR_LEAST).min(h)
    }

    fn thumb_y(&self) -> f32 {
        let max = self.max_scroll();
        if max <= 0.0 {
            return self.sizes.top;
        }
        let free = self.sizes.bottom - self.sizes.top - self.thumb();
        self.sizes.top + free * (self.scroll / max).clamp(0.0, 1.0)
    }

    /// Mais larga que o desenho, para o mouse acertar.
    fn over_bar(&self, (x, y): (f32, f32)) -> bool {
        let right = self.sizes.grid_x + self.sizes.grid_w;
        self.max_scroll() > 0.0
            && y >= self.sizes.top
            && y < self.sizes.bottom
            && x >= right - BAR_ROOM
            && x < right + 4.0
    }

    fn drag_bar(&mut self, y: f32) {
        let Some(grab) = self.grab else { return };
        let free = self.sizes.bottom - self.sizes.top - self.thumb();
        if free > 0.0 {
            self.scroll = ((y - grab - self.sizes.top) / free).clamp(0.0, 1.0) * self.max_scroll();
            self.target = self.scroll;
        }
    }

    fn draw_bar(&mut self, ui: &mut Ui, mouse: (f32, f32)) {
        if self.max_scroll() <= 0.0 {
            return;
        }
        let held = self.grab.is_some();
        let wide = if held || self.over_bar(mouse) {
            1.0
        } else {
            0.0
        };
        let k = self
            .grow
            .toward(wide, Instant::now(), z::FAST, Curve::Cubic);
        let w = BAR_THIN + (BAR_WIDE - BAR_THIN) * k;
        let (right, top) = (self.sizes.grid_x + self.sizes.grid_w, self.sizes.top);
        if k > 0.0 {
            let track = area(right - w, top, w, self.sizes.bottom - top);
            z::rounded(
                ui,
                track,
                w / 2.0,
                z::with_alpha(z::TEXT, (22.0 * k) as u32),
            );
        }
        let color = if held {
            self.accent
        } else {
            z::with_alpha(z::TEXT, (80.0 + 48.0 * k) as u32)
        };
        let thumb = area(right - w, self.thumb_y(), w, self.thumb());
        z::rounded(ui, thumb, w / 2.0, color);
    }

    // ---- desenho

    /// Desenha a janela e diz onde fica o personagem. `t` é a entrada da tela, de 0 a 1.
    pub(super) fn draw(
        &mut self,
        ui: &mut Ui,
        size: (f32, f32),
        mouse: (f32, f32),
        (accent, name): (u32, &str),
        t: f32,
    ) -> StageDoll {
        self.accent = accent;
        let sizes = Sizes::new(size);
        if sizes != self.sizes {
            self.sizes = sizes;
            self.layout();
        }
        let now = self.now();
        let dt = if z::is_moving() {
            ((now - self.last) as f32).clamp(0.0, 0.1)
        } else {
            10.0
        };
        self.last = now;
        if self.listed != locker::version() {
            self.layout();
        }
        if self.grab.is_some() {
            self.drag_bar(mouse.1);
        }
        self.scroll += (self.target - self.scroll) * ease(dt, 18.0);
        let busy = self.grab.is_some() || self.over_bar(mouse) || self.turning.is_some();
        let over = if busy { None } else { self.card_at(mouse) };
        self.hover_try(over, now);

        let worn = locker::worn();
        let panel = self.sizes.panel;
        z::shadow(ui, panel, z::RADIUS_LG, 4.0, 0xff00_0000);
        z::rounded(ui, panel, z::RADIUS_LG, z::PANEL);
        z::outline(ui, panel, z::RADIUS_LG, 0.5, z::BORDER);
        self.draw_header(ui, mouse);
        self.draw_rows(ui, mouse, now, &worn);
        let doll = self.draw_stage(ui, mouse, dt, now, &worn, name, t);
        self.draw_grid(ui, over, dt, now, &worn);
        self.draw_bar(ui, mouse);
        self.draw_flying(ui, now);
        doll
    }

    /// O botão da conta, no canto de cima. Diz onde o texto ao lado tem que acabar.
    fn draw_account_button(&mut self, ui: &mut Ui, mouse: (f32, f32)) -> f32 {
        let panel = self.sizes.panel;
        let right = panel.x + panel.w - PAD;
        if !self.account.can_sign_in {
            self.account_button = Rect::default();
            return right - 2.0;
        }
        let (label, style) = if self.account.signed_in {
            (self.account.nick.as_str(), z::Style::Secondary)
        } else {
            ("Entrar na conta", z::Style::Primary)
        };
        let w = z::width(ui, label) + 26.0;
        let r = area(right - w, panel.y + 6.0, w, self.sizes.back.h);
        let button = z::Button {
            label,
            icon: Some(art::ACCOUNTS),
            style,
            active: false,
            accent: self.accent,
        };
        let hover = z::glow(r, r.contains(mouse));
        z::button(ui, r, &button, hover);
        self.account_button = r;
        r.x - 10.0
    }

    fn draw_header(&mut self, ui: &mut Ui, mouse: (f32, f32)) {
        let right = self.draw_account_button(ui, mouse);
        let s = &self.sizes;
        let button = z::Button {
            label: "",
            icon: Some(art::BACK),
            style: z::Style::Secondary,
            active: false,
            accent: self.accent,
        };
        let hover = z::glow(s.back, s.back.contains(mouse));
        z::button(ui, s.back, &button, hover);
        let middle = s.panel.y + (s.top - s.panel.y) / 2.0;
        let x = s.back.x + s.back.w + 8.0;
        z::icon(ui, art::COSMETICS, x, middle - 5.0, 10.0, self.accent);
        let title = "Cosméticos";
        let at = ((x + 15.0).round(), (middle - 4.0).round());
        let end = at.0 + z::text(ui, at.0, at.1, title, z::TEXT);
        let hint = "Passe o mouse para experimentar, clique para usar";
        if z::width(ui, hint) <= right - end - 12.0 {
            z::text_right(ui, right, at.1, hint, z::TEXT_MUTED);
        }
    }

    fn part(&self, ui: &mut Ui, part: sheet::Part, r: Rect, color: u32) {
        self.region(ui, sheet::region(part), r, color);
    }

    fn region(&self, ui: &mut Ui, region: [f32; 4], r: Rect, color: u32) {
        if self.pictures && r.w > 0.0 && r.h > 0.0 {
            let (aspect, tint) = (r.w / r.h, z::argb(color));
            ui.rounded_image_region(r.x, r.y, r.w, r.h, aspect, region, tint, 0.0);
        }
    }

    fn oval(&self, ui: &mut Ui, part: sheet::Part, at: (f32, f32), r: (f32, f32), color: u32) {
        let r = area(at.0 - r.0, at.1 - r.1, r.0 * 2.0, r.1 * 2.0);
        self.part(ui, part, r, color);
    }

    /// Imagem do item dentro da caixa, sem esticar; `zoom` (0 a 1) aproxima um pouco.
    fn thumb_of(&self, ui: &mut Ui, item: &Item, r: Rect, zoom: f32) {
        if r.w <= 0.0 || r.h <= 0.0 {
            return;
        }
        if item.slot == Slot::Emote {
            // A cena do emote cobre a caixa inteira.
            let Some([x, y, w, _]) = sheet::picture(item, false) else {
                return;
            };
            let side = w as f32 * (1.0 - 0.12 * zoom);
            let (rw, rh) = if r.w >= r.h {
                (side, side * r.h / r.w)
            } else {
                (side * r.w / r.h, side)
            };
            let u = x as f32 + (w as f32 - rw) / 2.0;
            let v = y as f32 + (w as f32 - rh) * 0.55;
            let (width, height) = (sheet::WIDTH as f32, sheet::HEIGHT as f32);
            let region = [u / width, v / height, (u + rw) / width, (v + rh) / height];
            self.region(ui, region, r, 0xffff_ffff);
            return;
        }
        let half = if item.slot == Slot::Badge { 0.5 } else { 1.0 };
        let side = r.w.min(r.h) * half * (1.0 + 0.08 * zoom);
        let small = side * ui.scale() < 96.0;
        if let Some(part) = sheet::picture(item, small) {
            let at = area(
                r.x + (r.w - side) / 2.0,
                r.y + (r.h - side) / 2.0,
                side,
                side,
            );
            self.part(ui, part, at, 0xffff_ffff);
        }
    }

    /// Brilho do lugar que acabou de receber um item (1 a 0).
    fn flash(&self, slot: Option<Slot>, now: f64) -> f32 {
        let since = row_of(slot)
            .checked_sub(1)
            .map_or(FLASH, |at| now - self.flashes[at]);
        (1.0 - since / FLASH).clamp(0.0, 1.0) as f32
    }

    fn arriving(&self, slot: Slot) -> bool {
        self.flying.iter().any(|fly| fly.item.slot == slot)
    }

    /// A coluna da esquerda: o que você está usando em cada lugar.
    fn draw_rows(&mut self, ui: &mut Ui, mouse: (f32, f32), now: f64, worn: &Loadout) {
        let s = self.sizes;
        let accent = self.accent;
        let at = row_of(self.category) as f32;
        let at = self
            .marker
            .toward(at, Instant::now(), z::NORMAL, Curve::Cubic);
        let mark = s.top + at * s.row_h;
        let inset = if s.row_h >= 22.0 { 1.0 } else { 0.0 };
        let r = area(s.rows_x, mark + inset, s.rows_w, s.row_h - 2.0 * inset);
        z::rounded(ui, r, z::RADIUS_SM, z::SURFACE_ACTIVE);
        let r = area(s.rows_x, mark + s.row_h * 0.28, 2.0, s.row_h * 0.44);
        z::rounded(ui, r, 1.0, accent);
        let hot = s.row_at(mouse);
        // Cabem duas linhas: o lugar e o que está nele.
        let two = s.row_h >= 20.0;
        for row in 0..=SLOTS.len() {
            let slot = row.checked_sub(1).map(|at| SLOTS[at]);
            let y = s.top + row as f32 * s.row_h;
            let side = (s.row_h - 5.0).min(26.0);
            let (bx, by) = (s.rows_x + 5.0, y + (s.row_h - side) / 2.0);
            let over = hot == Some(row);
            let whole = area(s.rows_x, y + 1.0, s.rows_w, s.row_h - 2.0);
            if over && self.category != slot {
                z::rounded(ui, whole, z::RADIUS_SM, 0x12ff_ffff);
            }
            let using = slot.map(|slot| worn.worn(slot)).unwrap_or_default();
            let filled = !using.is_empty();
            let pictured = filled && slot != Some(Slot::Emote);
            let flash = self.flash(slot, now);
            if flash > 0.0 {
                z::rounded(ui, whole, z::RADIUS_SM, faded(accent, 0.2 * flash));
            }
            if let Some(slot) = slot.filter(|_| pictured) {
                let back = z::lerp(0xff1d_1d1d, accent, 0.5 * flash);
                z::rounded(ui, area(bx, by, side, side), z::RADIUS_SM, back);
                if self.arriving(slot) {
                    // Ainda está voando para cá.
                } else if let [first, second, ..] = using[..] {
                    // A Bell e o Liebe.
                    let small = side * 0.72;
                    let y = by + side * 0.18;
                    let left = area(bx - side * 0.05, y, small, small);
                    self.thumb_of(ui, first, left, 0.0);
                    let right = area(bx + side * 0.33, y, small, small);
                    self.thumb_of(ui, second, right, 0.0);
                } else {
                    let big = (side - 2.0) * (1.0 + 0.25 * flash);
                    let inset = (side - big) / 2.0;
                    let r = area(bx + inset, by + inset, big, big);
                    self.thumb_of(ui, using[0], r, 0.0);
                }
            } else {
                let size = side.min(15.0);
                let ink = if self.category == slot || filled {
                    z::TEXT
                } else if over {
                    z::TEXT_MUTED
                } else {
                    0xff7a_7a7a
                };
                let png = slot.map_or(art::ALL, slot_icon);
                let inset = (side - size) / 2.0;
                z::icon(ui, png, bx + inset, by + inset, size, ink);
            }

            let tx = (bx + side + 5.0).round();
            let room = s.rows_x + s.rows_w - tx - if pictured { 14.0 } else { 3.0 };
            let place = slot.map_or("Todos", Slot::name);
            let what = match slot {
                None => {
                    let total: usize = SLOTS.map(|slot| locker::owned_of(slot).len()).iter().sum();
                    format!("{total} itens")
                }
                Some(Slot::Emote) => {
                    format!("{} de {} na roda", worn.wheel().len(), locker::WHEEL_SLOTS)
                }
                _ if filled => {
                    let names: Vec<_> = using.iter().map(|item| item.name).collect();
                    names.join(" + ")
                }
                _ => "Nada".to_owned(),
            };
            let strong = if self.category == slot {
                z::TEXT
            } else if filled {
                0xffda_dada
            } else {
                z::TEXT_MUTED
            };
            if two {
                let ty = (y + (s.row_h - 18.0) / 2.0).round();
                let place = z::ellipsize(ui, place, room);
                let what = z::ellipsize(ui, &what, room);
                let (first, second) = if filled {
                    (z::TEXT_MUTED, strong)
                } else {
                    (strong, z::TEXT_FAINT)
                };
                z::text(ui, tx, ty, &place, first);
                z::text(ui, tx, ty + 10.0, &what, second);
            } else {
                let only = z::ellipsize(ui, if pictured { &what } else { place }, room);
                z::text(ui, tx, (y + s.row_h / 2.0 - 4.0).round(), &only, strong);
            }
            if pictured {
                let right = s.rows_x + s.rows_w;
                let ink = if over && mouse.0 >= right - 18.0 {
                    z::TEXT
                } else {
                    z::TEXT_FAINT
                };
                let y = y + s.row_h / 2.0 - 3.5;
                z::icon(ui, art::CLOSE, right - 11.0, y, 7.0, ink);
            }
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn draw_stage(
        &mut self,
        ui: &mut Ui,
        mouse: (f32, f32),
        dt: f32,
        now: f64,
        worn: &Loadout,
        name: &str,
        t: f32,
    ) -> StageDoll {
        let s = self.sizes;
        let (x, y, w, h) = (s.stage_x, s.top, s.stage_w, s.bottom - s.top);
        let cx = x + w / 2.0;
        let r = (w * 0.42).min(h * 0.27);
        let flat = 0.3;
        let foot = y + h - 41.0 - r * flat;
        let scale = ((foot - y - 24.0) / 2.12).min(w / 2.05);
        let time = now as f32;
        let burst = ((now - self.burst_at) / BURST).clamp(0.0, 1.0) as f32;
        let after = 1.0 - burst;
        let accent = self.accent;
        self.turn(mouse, dt, now, (cx, foot - scale * 1.65));

        let stage = area(x, y, w, h);
        z::rounded(ui, stage, z::RADIUS, DARK);
        let inner = (
            (x + 1.0).round(),
            (y + 1.0).round(),
            (w - 2.0).round(),
            (h - 2.0).round(),
        );
        ui.set_clip(Some(inner));
        // Holofote que respira, e clareia quando você veste algo.
        let breath = 0.9 + 0.1 * (time * 1.3).sin();
        let beam = area(cx - w * 0.62, y, w * 1.24, foot - y + scale * 0.5);
        let light = |base: f32, more: f32| faded(accent, base + more * after);
        self.part(ui, sheet::BEAM, beam, light(0.17 * breath, 0.22));
        let round = (scale * 1.35, scale * 0.5);
        self.oval(
            ui,
            sheet::GLOW,
            (cx, foot),
            round,
            light(0.28 * breath, 0.4),
        );
        let base = (r, r * flat);
        self.oval(ui, sheet::DISC, (cx, foot + 5.0), base, 0xff10_1010);
        self.oval(ui, sheet::RING, (cx, foot + 5.0), base, faded(accent, 0.2));
        self.oval(ui, sheet::DISC, (cx, foot), base, 0xff1c_1c1c);
        self.oval(ui, sheet::RING, (cx, foot), base, light(0.55, 0.45));
        let small = (r * 0.72, r * 0.72 * flat);
        self.oval(ui, sheet::RING, (cx, foot), small, faded(accent, 0.12));
        if after > 0.0 {
            // A onda que sai do chão.
            let wide = r * (0.7 + 1.1 * Curve::Cubic.at(burst));
            let color = faded(accent, 0.8 * after);
            self.oval(ui, sheet::RING, (cx, foot), (wide, wide * flat), color);
        }
        dust(ui, (x, y, w, foot - y), time, accent);

        // O gigante e o vendaval precisam de mais espaço.
        let room = self.danced().map_or(1.0, Emote::preview_zoom);
        let speed = if z::is_moving() { ease(dt, 9.0) } else { 1.0 };
        self.zoom += (room - self.zoom) * speed;
        let pop = if after > 0.0 {
            0.06 * (PI * (burst * 2.4).min(1.0)).sin()
        } else {
            0.0
        };
        let doll = StageDoll {
            anchor: (cx, foot + (1.0 - t) * 10.0),
            scale: scale * self.zoom * (0.9 + 0.1 * t + pop),
            yaw: 180.0 - self.yaw,
            head: self.look,
            scissor: [inner.0, inner.1, inner.2, inner.3]
                .map(|side| (side * ui.scale()).max(0.0).round() as u32),
        };

        ui.split_for_models();
        if after > 0.0 {
            sparks(ui, (cx, foot - scale * 0.95), scale, burst, accent);
        }
        self.plate(ui, (cx, y + 7.0), w, worn, name);
        let fade = (inner.0, (y + h - 34.0).round(), inner.2, 32.0);
        let ends = (z::argb(z::with_alpha(DARK, 0)), z::argb(DARK));
        ui.gradient_rect(fade, ends, 0.0);
        ui.set_clip(None);
        let edge = z::lerp(z::BORDER, accent, 0.7 * after);
        z::outline(ui, stage, z::RADIUS, 0.5, edge);
        self.caption(ui, (cx, y + h - 26.0), w, now, worn);
        doll
    }

    /// O emote que ele está fazendo no palco.
    fn danced(&self) -> Option<Emote> {
        self.shown.and_then(|item| Emote::of(item.id))
    }

    /// Vira para o lado certo, segue o arrasto, gira sozinho quando ninguém mexe e olha para o mouse.
    fn turn(&mut self, mouse: (f32, f32), dt: f32, now: f64, head: (f32, f32)) {
        let danced = self.danced();
        let dancing = danced.is_some();
        if let Some(from) = self.turning {
            self.target_yaw += (mouse.0 - from) * 1.6;
            self.turning = Some(mouse.0);
            self.last_drag = now;
        } else if now - self.last_drag > 2.5 {
            match self.focus {
                Some(slot) if now - self.focus_at < HOLD => {
                    let side = match slot {
                        Slot::Cape | Slot::Wings => 24.0,
                        Slot::Aura => 208.0,
                        _ => danced.map_or(200.0, Emote::camera_yaw),
                    };
                    let sway = if z::is_moving() && !dancing {
                        14.0 * ((now % 100.0) * 0.9).sin() as f32
                    } else {
                        0.0
                    };
                    let side = side + sway;
                    // Pelo caminho mais curto.
                    self.target_yaw = side + 360.0 * ((self.target_yaw - side) / 360.0).round();
                }
                _ if z::is_moving() => self.target_yaw += dt * 26.0,
                _ => {}
            }
        }
        let speed = if self.turning.is_some() { 20.0 } else { 7.0 };
        self.yaw += (self.target_yaw - self.yaw) * ease(dt, speed);
        if self.target_yaw.abs() > 3600.0 {
            // Mantém os números pequenos sem dar salto.
            let wrap = 360.0 * (self.target_yaw / 360.0).trunc();
            self.target_yaw -= wrap;
            self.yaw -= wrap;
        }
        // 180 = de frente. De costas ou dançando, a cabeça fica reta.
        let body = 180.0 - self.yaw;
        let body = body - 360.0 * (body / 360.0).round();
        let wanted = if !dancing && body.abs() < 75.0 {
            let side = ((head.0 - mouse.0) / 90.0).atan().to_degrees() * 0.7 - body;
            let up = -((head.1 - mouse.1) / 90.0).atan().to_degrees() * 0.4;
            (side.clamp(-45.0, 45.0), up.clamp(-22.0, 22.0))
        } else {
            (0.0, 0.0)
        };
        self.look.0 += (wanted.0 - self.look.0) * ease(dt, 9.0);
        self.look.1 += (wanted.1 - self.look.1) * ease(dt, 9.0);
    }

    /// Plaquinha com o ícone e o nome, como os outros veem em cima da sua cabeça.
    fn plate(&self, ui: &mut Ui, (cx, y): (f32, f32), w: f32, worn: &Loadout, name: &str) {
        if name.is_empty() {
            return;
        }
        let badge = self
            .shown
            .filter(|item| item.slot == Slot::Badge)
            .or_else(|| worn.worn(Slot::Badge).first().copied());
        let name = z::ellipsize(ui, name, w - 40.0);
        let left = if badge.is_some() { 17.0 } else { 5.0 };
        let wide = z::width(ui, &name) + 5.0 + left;
        let x = (cx - wide / 2.0).round();
        z::rounded(ui, area(x, y, wide, 14.0), z::RADIUS_SM, 0x9000_0000);
        if let Some(part) = badge.and_then(|item| sheet::picture(item, true)) {
            self.part(ui, part, area(x + 5.0, y + 2.5, 9.0, 9.0), 0xffff_ffff);
        }
        z::text(ui, x + left, y + 3.0, &name, z::TEXT);
    }

    /// Embaixo do palco: o nome do item e o que o clique faz.
    fn caption(&self, ui: &mut Ui, (cx, y): (f32, f32), w: f32, now: f64, worn: &Loadout) {
        let mut color = z::TEXT_MUTED;
        let mut shake = 0.0;
        let (name, status) = match self.shown {
            Some(item) if worn.uses(item) => {
                color = self.accent;
                (item.name, "Clique para tirar")
            }
            Some(item) if item.slot == Slot::Emote && worn.wheel_full() => {
                color = z::DANGER;
                let since = (now - self.denied_at) as f32;
                if since < 0.4 {
                    shake = 3.0 * (since * 50.0).sin() * (1.0 - since / 0.4);
                }
                (item.name, "Roda cheia: tire um emote")
            }
            Some(item) => (item.name, "Clique para usar"),
            None => ("Seu visual", "Arraste para girar"),
        };
        let name = z::ellipsize(ui, name, w - 10.0);
        z::text_centered(ui, cx, y, &name, z::TEXT);
        let status = z::ellipsize(ui, status, w - 10.0);
        z::text_centered(ui, cx + shake, y + 11.0, &status, color);
    }

    fn draw_grid(&mut self, ui: &mut Ui, over: Option<usize>, dt: f32, now: f64, worn: &Loadout) {
        let s = self.sizes;
        if self.cards.is_empty() {
            let (cx, y) = (
                s.grid_x + s.grid_w / 2.0,
                s.top + (s.bottom - s.top) / 2.0 - 28.0,
            );
            let png = self.category.map_or(art::ALL, slot_icon);
            z::icon(ui, png, cx - 12.0, y, 24.0, 0xff3a_3a3a);
            let hint = if self.account.can_sign_in {
                "Comprou na loja? Entre na conta"
            } else {
                "Eles vão aparecer aqui"
            };
            let lines = [
                ("Nenhum cosmético aqui ainda", y + 32.0, z::TEXT_MUTED),
                (hint, y + 43.0, z::TEXT_FAINT),
            ];
            for (line, y, color) in lines {
                let line = z::ellipsize(ui, line, s.grid_w);
                z::text_centered(ui, cx, y, &line, color);
            }
            return;
        }
        let height = s.bottom - s.top;
        ui.set_clip(Some((
            s.grid_x.round(),
            s.top.round(),
            s.grid_w.round(),
            height.round(),
        )));
        for &(slot, at) in &self.headers {
            let y = s.top + at - self.scroll;
            if y + HEADER < s.top || y > s.bottom {
                continue;
            }
            let count = locker::owned_of(slot).len().to_string();
            let line = (y + 3.0).round();
            let wide = z::text(ui, (s.grid_x + 1.0).round(), line, slot.name(), z::TEXT);
            let from = s.grid_x + wide + 8.0;
            let to = s.grid_x + s.grid_w - BAR_ROOM - z::width(ui, &count) - 6.0;
            z::rounded(ui, area(from, y + 7.0, to - from, 0.5), 0.0, z::BORDER);
            z::text(ui, (to + 6.0).round(), line, &count, z::TEXT_FAINT);
        }
        for at in 0..self.cards.len() {
            let card = &mut self.cards[at];
            let hover = if over == Some(at) { 1.0 } else { 0.0 };
            let used = if worn.uses(card.item) { 1.0 } else { 0.0 };
            card.hover += (hover - card.hover) * ease(dt, 14.0);
            card.worn += (used - card.worn) * ease(dt, 12.0);
            let card = *card;
            let y = s.top + card.y - self.scroll;
            if y + s.card_h < s.top || y > s.bottom {
                continue;
            }
            // Entram um depois do outro.
            let since = now - self.list_at - at.min(12) as f64 * 0.026;
            let shown = Curve::Cubic.at((since / 0.26) as f32);
            let start = ui.vertex_count();
            self.draw_card(ui, card, (s.grid_x + card.x, y + 8.0 * (1.0 - shown)), now);
            ui.fade_since(start, shown);
        }
        ui.set_clip(None);
    }

    fn draw_card(&self, ui: &mut Ui, card: Card, (x, y): (f32, f32), now: f64) {
        let (hover, on, accent) = (card.hover, card.worn, self.accent);
        let (w, h) = (self.sizes.card_w, self.sizes.card_h);
        let y = y - 1.5 * hover;
        let whole = area(x, y, w, h);
        let back = z::lerp(z::SURFACE, z::SURFACE_HOVER, hover);
        z::rounded(ui, whole, z::RADIUS, z::lerp(back, z::SURFACE_ACTIVE, on));
        let inner = area(x + 4.0, y + 4.0, w - 8.0, h - NAME - 4.0);
        z::rounded(ui, inner, z::RADIUS_SM, DARK);
        let mut float = 0.0;
        if card.item.slot != Slot::Emote {
            let light = faded(accent, 0.09 + 0.2 * hover.max(on * 0.5));
            self.part(ui, sheet::GLOW, inner, light);
            float = 1.4 * hover * ((now % 100.0) / 0.26).sin() as f32;
        }
        let picture = Rect {
            y: inner.y + float,
            ..inner
        };
        self.thumb_of(ui, card.item, picture, hover);
        // Contorno só no que importa: o que você usa e o que está embaixo do mouse.
        if hover.max(on) > 0.03 {
            let wide = if on > 0.5 { 1.0 } else { 0.5 };
            let edge = z::lerp(faded(0xff7a_7a7a, hover), accent, on);
            z::outline(ui, whole, z::RADIUS, wide, edge);
        }
        let name = z::ellipsize(ui, card.item.name, w - 8.0);
        let ink = z::lerp(0xffbe_bebe, z::TEXT, hover.max(on));
        z::text_centered(ui, x + w / 2.0, (y + h - 12.0).round(), &name, ink);
        if on > 0.02 {
            // O selo de "usando".
            let r = 6.5 * on;
            let (cx, cy) = (x + w - 10.0, y + 10.0);
            let disc = |r: f32| area(cx - r, cy - r, r * 2.0, r * 2.0);
            z::rounded(ui, disc(r + 1.5), r + 1.5, DARK);
            z::rounded(ui, disc(r), r, accent);
            let (left, top) = (cx - r * 0.62, cy - r * 0.62);
            z::icon(ui, art::CHECK, left, top, r * 1.24, z::on_accent(accent));
        }
    }

    /// Por cima de tudo: os itens voando para o lugar deles.
    fn draw_flying(&mut self, ui: &mut Ui, now: f64) {
        let s = self.sizes;
        let mut landed = Vec::new();
        self.flying.retain(|fly| {
            let flying = now - fly.at < FLY;
            if !flying {
                landed.push(fly.item.slot);
            }
            flying
        });
        for slot in landed {
            self.flashes[row_of(Some(slot)) - 1] = now;
        }
        for fly in &self.flying {
            let p = ((now - fly.at) / FLY) as f32;
            let k = if p < 0.5 {
                4.0 * p.powi(3)
            } else {
                1.0 - (2.0 - 2.0 * p).powi(3) / 2.0
            };
            let side = (s.row_h - 5.0).min(26.0);
            let row = row_of(Some(fly.item.slot)) as f32 + 0.5;
            let x = fly.x + (s.rows_x + 6.0 + side / 2.0 - fly.x) * k;
            let y = fly.y + (s.top + row * s.row_h - fly.y) * k - 26.0 * (PI * p).sin();
            let size = fly.size + (side - fly.size) * k;
            let light = faded(self.accent, 0.35);
            self.oval(ui, sheet::GLOW, (x, y), (size * 0.8, size * 0.8), light);
            let r = area(x - size / 2.0, y - size / 2.0, size, size);
            self.thumb_of(ui, fly.item, r, 0.0);
        }
    }
}

/// Fechou: o personagem volta ao que você usa.
impl Drop for Wardrobe {
    fn drop(&mut self) {
        locker::try_on(None);
    }
}

/// Poeira subindo na luz.
fn dust(ui: &mut Ui, (x, y, w, h): (f32, f32, f32, f32), time: f32, color: u32) {
    for i in 0..16 {
        let p = (time * (0.045 + 0.05 * hash(i)) + hash(i + 40)).fract();
        let side = 0.7 + hash(i + 80);
        let dx = x + w * (0.14 + 0.72 * hash(i + 120)) + 5.0 * (time * 0.7 + i as f32).sin();
        let r = area(dx, y + h * (1.0 - p), side, side);
        z::rounded(ui, r, 0.0, faded(color, 0.45 * (PI * p).sin()));
    }
}

/// Faíscas de quando você veste algo.
fn sparks(ui: &mut Ui, (cx, cy): (f32, f32), scale: f32, p: f32, color: u32) {
    let far = Curve::Cubic.at(p);
    for i in 0..22 {
        let angle = i as f32 * TAU / 22.0 + hash(i) * 0.5;
        let away = scale * (0.35 + (0.45 + 0.5 * hash(i + 7)) * far);
        let side = (1.2 + 1.6 * hash(i + 19)) * (1.0 - p);
        let x = cx + angle.cos() * away - side / 2.0;
        let y = cy + angle.sin() * away * 1.1 + 14.0 * p * p - side / 2.0;
        z::rounded(ui, area(x, y, side, side), 0.0, faded(color, 1.0 - p));
    }
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use super::*;

    fn worn() -> Arc<Loadout> {
        locker::worn()
    }

    const SCREEN: (f32, f32) = (640.0, 360.0);

    fn opened() -> Wardrobe {
        let mut wardrobe = Wardrobe::new();
        wardrobe.sizes = Sizes::new(SCREEN);
        wardrobe.layout();
        wardrobe
    }

    fn center(wardrobe: &Wardrobe, id: &str) -> (f32, f32) {
        let card = wardrobe.cards.iter().find(|card| card.item.id == id);
        let card = card.copied().unwrap();
        let s = &wardrobe.sizes;
        (
            s.grid_x + card.x + s.card_w / 2.0,
            s.top + card.y - wardrobe.scroll + s.card_h / 2.0,
        )
    }

    #[test]
    fn zetten_the_columns_fit_side_by_side() {
        for size in [SCREEN, (427.0, 240.0), (960.0, 540.0)] {
            let s = Sizes::new(size);
            assert!(s.rows_x + s.rows_w < s.stage_x);
            assert!(s.stage_x + s.stage_w < s.grid_x);
            assert!(s.grid_x + s.grid_w <= s.panel.x + s.panel.w);
            let used = s.columns as f32 * (s.card_w + GAP) - GAP;
            assert!(used <= s.grid_w - BAR_ROOM + 0.01);
        }
    }

    /// Os testes daqui mexem no mesmo guarda-roupa: por isso é um só, em ordem.
    #[test]
    fn zetten_a_click_wears_and_a_second_click_takes_off() {
        locker::wear(&[]);
        the_bar_goes_to_the_end_of_the_list();
        let mut wardrobe = opened();
        assert_eq!(wardrobe.cards.len(), locker::ITEMS.len());
        let cape = center(&wardrobe, "cape_natsuki");
        assert_eq!(wardrobe.press(cape), Pressed::Click);
        assert_eq!(worn().id(Slot::Cape), "cape_natsuki");
        assert_eq!(wardrobe.flying.len(), 1);
        assert_eq!(wardrobe.press(cape), Pressed::Click);
        assert_eq!(worn().id(Slot::Cape), "");
        assert_eq!(locker::tried(), None);

        // O lugar escolhido mostra só os itens dele, e o X tira o que está lá.
        locker::wear(&["pet_bell", "pet_nix"]);
        let s = wardrobe.sizes;
        let row = |at: usize| s.top + (at as f32 + 0.5) * s.row_h;
        let pets = row_of(Some(Slot::Pet));
        wardrobe.press((s.rows_x + 20.0, row(pets)));
        assert!(wardrobe.cards.iter().all(|c| c.item.slot == Slot::Pet));
        assert_eq!(worn().worn(Slot::Pet).len(), 2);
        wardrobe.press((s.rows_x + s.rows_w - 6.0, row(pets)));
        assert!(worn().worn(Slot::Pet).is_empty());

        // Parar em cima experimenta sem usar; sair volta.
        wardrobe.press((s.rows_x + 20.0, row(0)));
        let at = wardrobe.card_at(center(&wardrobe, "cape_clover"));
        wardrobe.hover_try(at, 1.0);
        assert_eq!(locker::tried(), None);
        wardrobe.hover_try(at, 1.2);
        assert_eq!(locker::shown().id(Slot::Cape), "cape_clover");
        assert_eq!(worn().id(Slot::Cape), "");
        // O que a conta não tem não aparece na lista nem no corpo.
        locker::own(["cape_clover"]);
        assert!(locker::owned_of(Slot::Pet).is_empty());
        wardrobe.layout();
        assert!(
            wardrobe
                .cards
                .iter()
                .all(|c| ["cape_clover", "badge"].contains(&c.item.id))
        );
        locker::own(locker::ITEMS.iter().map(|item| item.id));
        wardrobe.layout();
        wardrobe.hover_try(None, 1.3);
        wardrobe.hover_try(None, 1.5);
        assert_eq!(locker::tried(), None);
        assert_eq!(
            wardrobe.press((s.back.x + 2.0, s.back.y + 2.0)),
            Pressed::Back
        );
    }

    fn the_bar_goes_to_the_end_of_the_list() {
        let mut wardrobe = opened();
        assert!(wardrobe.max_scroll() > 0.0);
        let s = wardrobe.sizes;
        let x = s.grid_x + s.grid_w - 1.0;
        wardrobe.press((x, s.top + 2.0));
        wardrobe.drag_bar(s.bottom + 50.0);
        assert!((wardrobe.scroll - wardrobe.max_scroll()).abs() < 0.01);
        wardrobe.release();
        assert!(wardrobe.grab.is_none());
        wardrobe.wheel((s.grid_x + 5.0, s.top + 5.0), 100.0);
        assert_eq!(wardrobe.target, 0.0);
    }
}
