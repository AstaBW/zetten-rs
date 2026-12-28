//! Os controles de um replay aberto (`ReplayScreen` do ZETTEN em Java): a barra de tempo com os momentos da partida, tocar,
//! pular, velocidade e câmera. Clicar no mundo prende o mouse para mexer a câmera; ESC solta. Os controles só somem quando
//! a pessoa manda, e o botão de trazê-los de volta fica no mesmo lugar.

use std::time::Instant;

use mako_client_base::zetten_ui::{self as z, area, icons as art};
use mako_render::Ui;
use winit::event::MouseButton;
use winit::keyboard::KeyCode;

use crate::keybinds::Bind;
use crate::replay::info::{Kind, Mark, time};
use crate::widgets::Rect;

const SPEEDS: [f32; 7] = [0.1, 0.25, 0.5, 1.0, 2.0, 4.0, 8.0];
const SECOND: i32 = 20;
const TOP: f32 = 6.0;
const BTN: f32 = 18.0;
const PANEL_H: f32 = 52.0;
const HINT: f32 = 5.5;
const LEAVE: f32 = 3.0;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum View {
    Eyes,
    Follow,
    Free,
}

impl View {
    fn next(self) -> Self {
        match self {
            Self::Eyes => Self::Follow,
            Self::Follow => Self::Free,
            Self::Free => Self::Eyes,
        }
    }
}

/// O que um botão ou uma tecla pede.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Do {
    Seek(i32),
    Skip(i32),
    Pause,
    Speed(f32),
    View(View),
    Hud,
    Neighbour(i32),
    Grab(bool),
    /// Acompanhar quem está no meio da tela.
    Aim,
    Scroll(i32),
    Close,
}

/// Como o replay está agora.
#[derive(Debug, Clone)]
pub struct Shown {
    pub name: String,
    pub marks: Vec<Mark>,
    pub start: i32,
    pub ticks: i32,
    pub tick: i32,
    /// Menos de 1 enquanto pula na gravação.
    pub progress: f32,
    pub paused: bool,
    pub speed: f32,
    pub view: View,
    pub hud: bool,
    /// Quem dá para ver; você é o primeiro.
    pub players: Vec<String>,
    pub watching: String,
    pub grabbed: bool,
    /// A tecla de esconder os controles; vazio = sem tecla.
    pub key: String,
}

impl Shown {
    fn first(&self) -> i32 {
        self.start.max(1)
    }

    fn last(&self) -> i32 {
        self.ticks.max(self.first() + 1)
    }

    fn loading(&self) -> bool {
        self.progress < 1.0
    }

    /// "1:23" de um tick.
    fn time(&self, tick: i32) -> String {
        time((tick - self.first()) / SECOND)
    }

    /// O próximo momento da partida (ou o anterior), um pouco antes de ele acontecer.
    fn moment(&self, dir: i32) -> Option<Do> {
        let times = self
            .marks
            .iter()
            .map(|mark| (mark.tick - 3 * SECOND).max(self.first()));
        let found = if dir > 0 {
            times.filter(|&at| at > self.tick + 5).min()
        } else {
            times.filter(|&at| at < self.tick - 2 * SECOND).max()
        };
        found.map(Do::Seek)
    }
}

fn next_speed(now: f32, dir: i32) -> f32 {
    let away = |at: &usize| (SPEEDS[*at] - now).abs();
    let near = (0..SPEEDS.len())
        .min_by(|a, b| away(a).total_cmp(&away(b)))
        .unwrap_or(0);
    let last = SPEEDS.len() as i32 - 1;
    SPEEDS[(near as i32 + dir).clamp(0, last) as usize]
}

fn color(kind: Kind) -> u32 {
    match kind {
        Kind::Final => 0xffff_c857,
        Kind::Kill => 0xff4a_de80,
        Kind::Bed => 0xff60_a5fa,
        Kind::Death => 0xffff_5a6a,
        Kind::User => 0xffe8_79f9,
        Kind::Start | Kind::End => 0x80ff_ffff,
    }
}

fn label(mark: &Mark) -> String {
    let (alone, who) = match mark.kind {
        Kind::Kill => ("Abate", "Abate: "),
        Kind::Final => ("Abate final", "Abate final: "),
        Kind::Bed => ("Cama quebrada", "Cama quebrada: "),
        Kind::Death => ("Você morreu", "Você morreu para "),
        Kind::Start | Kind::End => ("Fim da partida", "Fim da partida: "),
        Kind::User => ("Momento marcado", "Momento marcado: "),
    };
    if mark.text.is_empty() {
        alone.into()
    } else {
        format!("{who}{}", mark.text)
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
enum Press {
    Do(Do),
    Hide,
    Nothing,
}

/// Um botão: onde está, o que diz ao passar o mouse e o que faz.
#[derive(Debug, Clone, Copy)]
struct Hot {
    at: Rect,
    tip: &'static str,
    press: Press,
}

#[derive(Debug, Clone, Copy)]
struct Places {
    size: (f32, f32),
    panel: Rect,
    bar: (f32, f32, f32),
}

impl Places {
    fn new((w, h): (f32, f32)) -> Self {
        // A tela do Minecraft tem um tamanho inteiro.
        let (w, h) = (w.ceil(), h.ceil());
        let pw = (w - 12.0).min(460.0);
        let (px, py) = (((w - pw) / 2.0).round(), h - PANEL_H - 6.0);
        Self {
            size: (w, h),
            panel: area(px, py, pw, PANEL_H),
            bar: (px + 10.0, py + 9.0, pw - 20.0),
        }
    }

    fn at(&self, shown: &Shown, tick: i32) -> f32 {
        let (first, last) = (shown.first(), shown.last());
        let part = (tick - first) as f32 / (last - first) as f32;
        self.bar.0 + self.bar.2 * part.clamp(0.0, 1.0)
    }

    fn tick_at(&self, shown: &Shown, x: f32) -> i32 {
        let part = f64::from((x - self.bar.0) / self.bar.2).clamp(0.0, 1.0);
        let whole = f64::from(shown.last() - shown.first());
        shown.first() + (part * whole).round() as i32
    }

    fn on_bar(&self, (x, y): (f32, f32)) -> bool {
        let (left, middle, wide) = self.bar;
        (left - 4.0..=left + wide + 4.0).contains(&x) && (y - middle).abs() <= 7.0
    }

    fn mark_at<'a>(&self, shown: &'a Shown, x: f32) -> Option<&'a Mark> {
        shown
            .marks
            .iter()
            .filter(|mark| mark.tick >= shown.first() && mark.kind != Kind::Start)
            .map(|mark| ((self.at(shown, mark.tick) - x).abs(), mark))
            .filter(|(away, _)| *away < 4.0)
            .min_by(|a, b| a.0.total_cmp(&b.0))
            .map(|(_, mark)| mark)
    }
}

pub struct Player {
    hots: Vec<Hot>,
    cursor: (f32, f32),
    hidden: bool,
    /// Arrastando a barra de tempo: para onde.
    scrub: Option<i32>,
    shown_at: Instant,
    /// Última vez que o mouse andou: com os controles escondidos, é o que traz o botão de volta.
    moved_at: Instant,
    leave_at: Option<Instant>,
    /// Explicou que pelos olhos de alguém não há câmera para mexer.
    said_at: Option<Instant>,
    buttons: Vec<Bind>,
    /// Um botão foi apertado: a tela faz o som.
    pub clicked: bool,
}

impl Default for Player {
    fn default() -> Self {
        let now = Instant::now();
        Self {
            hots: Vec::new(),
            cursor: (-1.0, -1.0),
            hidden: false,
            scrub: None,
            shown_at: now,
            moved_at: now,
            leave_at: None,
            said_at: None,
            buttons: Vec::new(),
            clicked: false,
        }
    }
}

fn since(at: Instant) -> f32 {
    at.elapsed().as_secs_f32()
}

impl Player {
    // ---- mouse e teclado

    pub fn set_cursor(&mut self, cursor: (f32, f32)) {
        if cursor != self.cursor {
            self.moved_at = Instant::now();
        }
        self.cursor = cursor;
    }

    /// Um botão do mouse que também pode ser tecla de voar.
    pub fn hold(&mut self, bind: Bind, down: bool) {
        self.buttons.retain(|held| *held != bind);
        if down {
            self.buttons.push(bind);
        }
    }

    pub fn holds(&self, bind: Bind) -> bool {
        self.buttons.contains(&bind)
    }

    fn panel(&self, shown: &Shown) -> bool {
        !self.hidden || shown.loading()
    }

    pub fn hide(&mut self) {
        self.hidden = !self.hidden;
        self.scrub = None;
        self.shown_at = Instant::now();
    }

    fn run(&mut self, press: Press) -> Option<Do> {
        self.clicked = true;
        match press {
            Press::Do(asked) => {
                if matches!(asked, Do::View(_)) {
                    self.shown_at = Instant::now();
                }
                Some(asked)
            }
            Press::Hide => {
                self.hide();
                None
            }
            Press::Nothing => None,
        }
    }

    pub fn press(&mut self, button: MouseButton, shown: &Shown, size: (f32, f32)) -> Option<Do> {
        if shown.loading() {
            return None;
        }
        if shown.grabbed {
            return match button {
                MouseButton::Right => Some(self.grab(false)),
                MouseButton::Left if shown.view == View::Free => Some(Do::Aim),
                _ => None,
            };
        }
        if button != MouseButton::Left {
            return None;
        }
        let at = Places::new(size);
        let cursor = self.cursor;
        let under = |hot: &&Hot| hot.at.contains(cursor);
        let corner = self.hots.iter().filter(|hot| hot.at.y <= TOP).find(under);
        if let Some(press) = corner.map(|hot| hot.press) {
            return self.run(press);
        }
        let (x, y) = cursor;
        let p = at.panel;
        if self.panel(shown) && y >= p.y - 2.0 && (p.x..p.x + p.w).contains(&x) {
            if at.on_bar(cursor) {
                // Em cima de um momento: um pouco antes dele.
                self.scrub = Some(at.mark_at(shown, x).map_or_else(
                    || at.tick_at(shown, x),
                    |mark| (mark.tick - 3 * SECOND).max(shown.first()),
                ));
                return None;
            }
            let press = self.hots.iter().find(under).map(|hot| hot.press);
            return press.and_then(|press| self.run(press));
        }
        if shown.view == View::Eyes {
            self.said_at = Some(Instant::now());
            return None;
        }
        Some(self.grab(true))
    }

    pub fn drag(&mut self, shown: &Shown, size: (f32, f32)) {
        if let Some(tick) = &mut self.scrub {
            *tick = Places::new(size).tick_at(shown, self.cursor.0);
        }
    }

    pub fn release(&mut self, button: MouseButton) -> Option<Do> {
        if button != MouseButton::Left {
            return None;
        }
        self.scrub.take().map(Do::Seek)
    }

    fn grab(&mut self, on: bool) -> Do {
        self.shown_at = Instant::now();
        Do::Grab(on)
    }

    /// `controls` = é a tecla de esconder os controles.
    pub fn key(
        &mut self,
        code: KeyCode,
        controls: bool,
        repeat: bool,
        shown: &Shown,
    ) -> Option<Do> {
        if code == KeyCode::Escape {
            return if repeat { None } else { self.escape(shown) };
        }
        if controls {
            self.hide();
            return None;
        }
        match code {
            KeyCode::ArrowLeft => Some(Do::Skip(-5)),
            KeyCode::ArrowRight => Some(Do::Skip(5)),
            KeyCode::ArrowUp => Some(Do::Speed(next_speed(shown.speed, 1))),
            KeyCode::ArrowDown => Some(Do::Speed(next_speed(shown.speed, -1))),
            KeyCode::Enter | KeyCode::KeyR if !repeat => Some(Do::Pause),
            KeyCode::KeyV if !repeat => {
                self.shown_at = Instant::now();
                Some(Do::View(shown.view.next()))
            }
            KeyCode::KeyB if !repeat => shown.moment(-1),
            KeyCode::KeyN if !repeat => shown.moment(1),
            _ => None,
        }
    }

    /// Um ESC por vez: solta o mouse, mostra os controles e só então sai (no segundo).
    fn escape(&mut self, shown: &Shown) -> Option<Do> {
        if shown.grabbed {
            return Some(self.grab(false));
        }
        if self.hidden {
            self.hide();
            return None;
        }
        if self.leave_at.is_some_and(|at| since(at) <= LEAVE) {
            return Some(Do::Close);
        }
        self.leave_at = Some(Instant::now());
        None
    }

    // ---- desenho

    pub fn draw(&mut self, ui: &mut Ui, shown: &Shown, accent: u32) {
        let at = Places::new(ui.size());
        self.hots.clear();
        let loading = shown.loading();
        if loading {
            draw_loading(ui, &at, shown, accent);
        }
        // Preso, o mouse está mexendo a câmera, não apontando.
        let mouse = if shown.grabbed {
            (-1.0, -1.0)
        } else {
            self.cursor
        };
        if !loading {
            self.corner(ui, &at, mouse, shown);
        }
        if !self.panel(shown) {
            if shown.grabbed {
                self.hint(ui, &at, shown, move_hint(shown), self.shown_at);
            }
            return;
        }
        if shown.grabbed && shown.view == View::Free {
            cross(ui, at.size);
        }
        let p = at.panel;
        z::shadow(ui, Rect { y: p.y + 1.0, ..p }, 9.0, 10.0, 0x9000_0000);
        z::rounded(ui, p, 9.0, 0xe00c_0c0e);
        z::outline(ui, p, 9.0, 0.5, 0x26ff_ffff);
        self.timeline(ui, &at, mouse, shown, accent);
        self.draw_buttons(ui, &at, mouse, shown, accent);
        let tip = self.tips(ui, &at, mouse, shown);
        if self.leave_at.is_some_and(|at| since(at) > LEAVE) {
            self.leave_at = None;
        }
        if self.leave_at.is_some() {
            self.banner(
                ui,
                &at,
                shown,
                "Aperte ESC de novo para sair do replay",
                1.0,
            );
        } else if shown.grabbed {
            self.banner(ui, &at, shown, move_hint(shown), 1.0);
        } else if tip {
        } else if let Some(said) = self.said_at.filter(|at| since(*at) < HINT) {
            let text = "Para mexer a câmera, escolha Seguir ou Livre embaixo";
            self.hint(ui, &at, shown, text, said);
        } else if shown.view != View::Eyes {
            let text = "Clique no mundo para mexer a câmera";
            self.hint(ui, &at, shown, text, self.shown_at.max(self.moved_at));
        }
    }

    /// No canto de cima, sempre no mesmo lugar: esconder ou mostrar os controles, e sair.
    fn corner(&mut self, ui: &mut Ui, at: &Places, mouse: (f32, f32), shown: &Shown) {
        let right = at.size.0 - 6.0;
        if !self.hidden {
            let key = if shown.grabbed { "" } else { "ESC" };
            let close = Press::Do(Do::Close);
            let right = self.chip(ui, (art::CLOSE, "Sair", key), right, mouse, close) - 4.0;
            let hide = (art::EYE_OFF, "Esconder controles", shown.key.as_str());
            self.chip(ui, hide, right, mouse, Press::Hide);
            return;
        }
        // Escondido: o botão volta quando o mouse anda, e some para não aparecer na gravação de tela.
        let still = since(self.shown_at.max(self.moved_at));
        let alpha = ((3.0 - still) / 0.4).clamp(0.0, 1.0);
        if shown.grabbed || alpha < 0.02 {
            return;
        }
        let start = ui.vertex_count();
        let show = (art::EYE, "Mostrar controles", shown.key.as_str());
        self.chip(ui, show, right, mouse, Press::Hide);
        ui.fade_since(start, alpha);
    }

    /// Devolve onde o botão começa.
    fn chip(
        &mut self,
        ui: &mut Ui,
        (icon, text, key): (&'static [u8], &str, &str),
        right: f32,
        mouse: (f32, f32),
        press: Press,
    ) -> f32 {
        let kw = if key.is_empty() {
            0.0
        } else {
            z::width(ui, key) + 8.0
        };
        let room = if kw > 0.0 { kw + 6.0 } else { 0.0 };
        let w = 22.0 + z::width(ui, text) + room + 6.0;
        let (x, y) = (right - w, TOP);
        let r = area(x, y, w, BTN);
        self.hots.push(Hot {
            at: r,
            tip: "",
            press,
        });
        let hover = r.contains(mouse);
        let (fill, line) = if hover {
            (0xf02a_2a2e, 0x60ff_ffff)
        } else {
            (0xe00c_0c0e, 0x26ff_ffff)
        };
        z::rounded(ui, r, 5.0, fill);
        z::outline(ui, r, 5.0, 0.5, line);
        z::icon(ui, icon, x + 6.0, y + 4.0, 10.0, 0xffff_ffff);
        z::text(ui, (x + 21.0).round(), y + 5.0, text, 0xffff_ffff);
        if kw > 0.0 {
            let plate = area(right - 5.0 - kw, y + 3.0, kw, 12.0);
            z::rounded(ui, plate, 3.0, 0x30ff_ffff);
            let x = (right - 1.0 - kw).round();
            z::text(ui, x, y + 5.0, key, 0xffe6_e6e6);
        }
        x
    }

    /// Dica curta que some alguns segundos depois.
    fn hint(&self, ui: &mut Ui, at: &Places, shown: &Shown, text: &str, from: Instant) {
        let alpha = ((HINT - since(from)) / 0.5).clamp(0.0, 1.0);
        if alpha > 0.02 {
            self.banner(ui, at, shown, text, alpha);
        }
    }

    fn banner(&self, ui: &mut Ui, at: &Places, shown: &Shown, text: &str, alpha: f32) {
        let start = ui.vertex_count();
        let w = z::width(ui, text) + 18.0;
        let x = (at.size.0 - w) / 2.0;
        let y = if self.panel(shown) {
            at.panel.y - 22.0
        } else {
            at.size.1 - 26.0
        };
        z::rounded(ui, area(x, y, w, 16.0), 5.0, 0xc00c_0c0e);
        z::text(ui, (x + 9.0).round(), (y + 4.0).round(), text, 0xffe6_e6e6);
        if alpha < 1.0 {
            ui.fade_since(start, alpha);
        }
    }

    fn timeline(&self, ui: &mut Ui, at: &Places, mouse: (f32, f32), shown: &Shown, accent: u32) {
        let (left, middle, wide) = at.bar;
        let over = self.scrub.is_some() || at.on_bar(mouse);
        let h = if over { 5.0 } else { 4.0 };
        let y = middle - h / 2.0;
        let x = at.at(shown, self.scrub.unwrap_or(shown.tick));
        z::rounded(ui, area(left, y, wide, h), h / 2.0, 0x30ff_ffff);
        if x - left > 1.0 {
            let done = area(left, y, (x - left).max(h), h);
            z::rounded(ui, done, h / 2.0, accent);
        }
        for mark in &shown.marks {
            if mark.tick < shown.first() || mark.kind == Kind::Start {
                continue;
            }
            let k = at.at(shown, mark.tick);
            let dark = area(k - 1.5, middle - 5.0, 3.0, 10.0);
            z::rounded(ui, dark, 1.5, 0xe00c_0c0e);
            let line = area(k - 0.75, middle - 4.0, 1.5, 8.0);
            z::rounded(ui, line, 0.75, color(mark.kind));
        }
        let r = if over { 4.5 } else { 3.5 };
        let knob = area(x - r, middle - r, r * 2.0, r * 2.0);
        z::rounded(ui, knob, r, 0xffff_ffff);
    }

    fn draw_buttons(
        &mut self,
        ui: &mut Ui,
        at: &Places,
        mouse: (f32, f32),
        shown: &Shown,
        accent: u32,
    ) {
        let p = at.panel;
        let (mut x, y) = (p.x + 8.0, p.y + 25.0);
        let ty = (y + 5.0).round();
        let moment = |dir| shown.moment(dir).map_or(Press::Nothing, Press::Do);
        let (play, play_tip) = if shown.paused {
            (art::MUSIC_PLAY, "Tocar")
        } else {
            (art::MUSIC_PAUSE, "Pausar")
        };
        for (icon, tip, press, lit) in [
            (art::MUSIC_PREVIOUS, "Momento anterior", moment(-1), false),
            (
                art::REPLAY_BACK,
                "Voltar 10 segundos",
                Press::Do(Do::Skip(-10)),
                false,
            ),
            (play, play_tip, Press::Do(Do::Pause), true),
            (
                art::REPLAY_FORWARD,
                "Avançar 10 segundos",
                Press::Do(Do::Skip(10)),
                false,
            ),
            (art::MUSIC_NEXT, "Próximo momento", moment(1), false),
        ] {
            self.icon(ui, icon, (x, y), mouse, tip, press, lit);
            x += BTN + 2.0;
        }
        x += 4.0;
        let speed = area(x, y, 32.0, BTN);
        let next = if shown.speed >= 8.0 {
            0.1
        } else {
            next_speed(shown.speed, 1)
        };
        self.hots.push(Hot {
            at: speed,
            tip: "Velocidade",
            press: Press::Do(Do::Speed(next)),
        });
        let fill = if speed.contains(mouse) {
            0x40ff_ffff
        } else {
            0x1eff_ffff
        };
        z::rounded(ui, speed, 5.0, fill);
        let ink = if shown.speed == 1.0 {
            0xffff_ffff
        } else {
            accent
        };
        z::text_centered(ui, x + 16.0, ty, &format!("{}x", shown.speed), ink);
        x += 38.0;
        if p.w >= 400.0 {
            let now = shown.time(self.scrub.unwrap_or(shown.tick));
            let wide = z::width(ui, &now);
            z::text(ui, x.round(), ty, &now, 0xffff_ffff);
            let all = format!(" / {}", shown.time(shown.last()));
            z::text(ui, (x + wide).round(), ty, &all, 0x80ff_ffff);
        }

        // Da direita para a esquerda.
        let mut right = p.x + p.w - 8.0;
        if shown.view == View::Eyes && shown.players.first() == Some(&shown.watching) {
            right -= BTN;
            let tip = if shown.hud {
                "Esconder vida e itens"
            } else {
                "Mostrar vida e itens"
            };
            let hud = Press::Do(Do::Hud);
            self.icon(ui, art::HUD, (right, y), mouse, tip, hud, shown.hud);
            right -= 6.0;
        }
        for (view, icon, name, tip) in [
            (View::Free, art::REPLAY_CAMERA, "Livre", "Câmera livre"),
            (View::Follow, art::PERSPECTIVE, "Seguir", "Seguir o jogador"),
            (View::Eyes, art::EYE, "Olhos", "Pelos olhos do jogador"),
        ] {
            right = self.camera(ui, (view, icon, name, tip), (right, y), mouse, shown) - 2.0;
        }
        if shown.view != View::Free {
            let left = p.x + if p.w >= 400.0 { 236.0 } else { 152.0 };
            self.chooser(ui, left, right + 2.0 - 6.0, y, mouse, shown);
        }
    }

    /// Um dos três jeitos de ver; o escolhido traz o nome escrito. Devolve onde o botão começa.
    fn camera(
        &mut self,
        ui: &mut Ui,
        (view, icon, name, tip): (View, &'static [u8], &str, &'static str),
        (right, y): (f32, f32),
        mouse: (f32, f32),
        shown: &Shown,
    ) -> f32 {
        let on = shown.view == view;
        let press = Press::Do(Do::View(view));
        if !on || ui.size().0.ceil() - 12.0 < 440.0 {
            self.icon(ui, icon, (right - BTN, y), mouse, tip, press, on);
            return right - BTN;
        }
        let w = BTN + z::width(ui, name) + 4.0;
        let x = right - w;
        let at = area(x, y, w, BTN);
        self.hots.push(Hot { at, tip, press });
        z::rounded(ui, at, 5.0, 0xf2f2_f2f2);
        z::icon(ui, icon, x + 4.0, y + 4.0, 10.0, 0xff0c_0c0c);
        let ink = z::argb(0xff0c_0c0c);
        let at = ((x + 17.0).round(), (y + 5.0).round());
        ui.label(at, name, 1.0, 0.0, ink);
        x
    }

    /// Quem a câmera acompanha: setas para os lados e o nome no meio.
    fn chooser(
        &mut self,
        ui: &mut Ui,
        left: f32,
        right: f32,
        y: f32,
        mouse: (f32, f32),
        shown: &Shown,
    ) {
        const ARROW: f32 = 12.0;
        let w = (right - left).min(92.0);
        if w < 44.0 {
            return;
        }
        let x = right - w;
        let ty = (y + 5.0).round();
        z::rounded(ui, area(x, y, w, BTN), 5.0, 0x1eff_ffff);
        let name = z::ellipsize(ui, &shown.watching, (w - ARROW * 2.0 - 2.0).round());
        z::text_centered(ui, x + w / 2.0, ty, &name, 0xffff_ffff);
        for (sign, x, step) in [("<", x, -1), (">", x + w - ARROW, 1)] {
            let at = area(x, y, ARROW, BTN);
            self.hots.push(Hot {
                at,
                tip: "Trocar de jogador",
                press: Press::Do(Do::Neighbour(step)),
            });
            let ink = if at.contains(mouse) {
                0xffff_ffff
            } else {
                0x80ff_ffff
            };
            z::text_centered(ui, x + ARROW / 2.0, ty, sign, ink);
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn icon(
        &mut self,
        ui: &mut Ui,
        icon: &'static [u8],
        (x, y): (f32, f32),
        mouse: (f32, f32),
        tip: &'static str,
        press: Press,
        lit: bool,
    ) {
        let at = area(x, y, BTN, BTN);
        self.hots.push(Hot { at, tip, press });
        let hover = at.contains(mouse);
        let (fill, ink) = match (lit, hover) {
            (true, _) => (0xf2f2_f2f2, 0xff0c_0c0c),
            (false, true) => (0x40ff_ffff, 0xffff_ffff),
            (false, false) => (0x1eff_ffff, 0xd0ff_ffff),
        };
        z::rounded(ui, at, 5.0, fill);
        z::icon(ui, icon, x + 4.0, y + 4.0, 10.0, ink);
    }

    /// Há uma dica na tela?
    fn tips(&self, ui: &mut Ui, at: &Places, mouse: (f32, f32), shown: &Shown) -> bool {
        if self.scrub.is_some() || at.on_bar(mouse) {
            let mark = match self.scrub {
                Some(_) => None,
                None => at.mark_at(shown, mouse.0),
            };
            let tick = self
                .scrub
                .or(mark.map(|mark| mark.tick))
                .unwrap_or_else(|| at.tick_at(shown, mouse.0));
            let mut text = shown.time(tick);
            if let Some(mark) = mark {
                text += "  ";
                text += &label(mark);
            }
            let ink = mark.map_or(0xffff_ffff, |mark| color(mark.kind));
            let x = at.at(shown, tick);
            draw_tip(ui, at.size.0, &text, (x, at.bar.1 - 9.0), ink);
            return true;
        }
        let under = |hot: &&Hot| !hot.tip.is_empty() && hot.at.contains(mouse);
        let Some(hot) = self.hots.iter().find(under) else {
            return false;
        };
        let middle = hot.at.x + hot.at.w / 2.0;
        let bottom = at.panel.y - 2.0;
        draw_tip(ui, at.size.0, hot.tip, (middle, bottom), 0xffff_ffff);
        true
    }
}

fn move_hint(shown: &Shown) -> &'static str {
    if shown.view == View::Free {
        "WASD, espaço e shift voam. Rodinha: velocidade. ESC: soltar o mouse"
    } else {
        "Mouse gira a câmera, rodinha aproxima, ESC solta o mouse"
    }
}

/// Uma plaquinha de dica com o meio em `cx`.
pub fn draw_tip(ui: &mut Ui, screen: f32, text: &str, (cx, bottom): (f32, f32), ink: u32) {
    let w = z::width(ui, text) + 12.0;
    let x = (cx - w / 2.0).min(screen - w - 2.0).max(2.0);
    let r = area(x, bottom - 16.0, w, 15.0);
    z::rounded(ui, r, 4.0, 0xf010_1012);
    z::outline(ui, r, 4.0, 0.5, 0x30ff_ffff);
    z::text(ui, (x + 6.0).round(), (r.y + 4.0).round(), text, ink);
}

fn draw_loading(ui: &mut Ui, at: &Places, shown: &Shown, accent: u32) {
    let (w, h) = at.size;
    let (cx, cy, wide) = (w / 2.0, h / 2.0 - 10.0, 150.0);
    z::rounded(ui, area(0.0, 0.0, w, h), 0.0, 0xf006_0608);
    z::icon(ui, art::REPLAY, cx - 12.0, cy - 34.0, 24.0, 0xffff_ffff);
    z::text_centered(ui, cx, cy, &shown.name, 0xffff_ffff);
    let track = area(cx - wide / 2.0, cy + 16.0, wide, 4.0);
    z::rounded(ui, track, 2.0, 0x30ff_ffff);
    let done = Rect {
        w: (wide * shown.progress).max(4.0),
        ..track
    };
    z::rounded(ui, done, 2.0, accent);
}

fn cross(ui: &mut Ui, (w, h): (f32, f32)) {
    let (cx, cy) = ((w / 2.0).floor(), (h / 2.0).floor());
    for r in [
        area(cx - 4.0, cy, 9.0, 1.0),
        area(cx, cy - 4.0, 1.0, 4.0),
        area(cx, cy + 1.0, 1.0, 4.0),
    ] {
        z::rounded(ui, r, 0.0, 0xb0ff_ffff);
    }
}

/// Uma partida de mentira para as fotos: `olhos`, `seguir`, `livre` ou `carregando`.
#[cfg(feature = "dev")]
pub fn sample(view: &str, cursor: Option<(f32, f32)>) -> (Player, Shown) {
    let mark = |tick, kind, text: &str| Mark {
        tick,
        kind,
        text: text.into(),
    };
    let shown = Shown {
        name: "Bed Wars Solo · Arcade".into(),
        marks: vec![
            mark(700, Kind::Kill, "Fulano"),
            mark(1200, Kind::Bed, "Azul"),
            mark(1900, Kind::Final, "Beltrano"),
            mark(2600, Kind::Death, ""),
            mark(3100, Kind::User, ""),
        ],
        start: 100,
        ticks: 3600,
        tick: 1500,
        progress: if view == "carregando" { 0.6 } else { 1.0 },
        paused: view == "livre",
        speed: if view == "seguir" { 0.5 } else { 1.0 },
        view: match view {
            "seguir" => View::Follow,
            "livre" => View::Free,
            _ => View::Eyes,
        },
        hud: true,
        players: vec!["Zetten".into(), "Fulano".into()],
        watching: "Zetten".into(),
        grabbed: false,
        key: "F".into(),
    };
    let mut player = Player::default();
    player.set_cursor(cursor.unwrap_or((-1.0, -1.0)));
    (player, shown)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn shown() -> Shown {
        let mark = |tick, kind| Mark {
            tick,
            kind,
            text: String::new(),
        };
        Shown {
            name: "Bed Wars".into(),
            marks: vec![
                mark(100, Kind::Start),
                mark(400, Kind::Kill),
                mark(900, Kind::Bed),
            ],
            start: 40,
            ticks: 2040,
            tick: 500,
            progress: 1.0,
            paused: false,
            speed: 1.0,
            view: View::Eyes,
            hud: true,
            players: vec!["Zetten".into()],
            watching: "Zetten".into(),
            grabbed: false,
            key: "H".into(),
        }
    }

    #[test]
    fn zetten_replay_speeds_go_up_and_down_and_stop_at_the_ends() {
        assert_eq!(next_speed(1.0, 1), 2.0);
        assert_eq!(next_speed(0.1, -1), 0.1);
        assert_eq!(next_speed(8.0, 1), 8.0);
        assert_eq!(format!("{}x {}x", 1.0f32, 0.25f32), "1x 0.25x");
    }

    #[test]
    fn zetten_replay_moments_start_a_bit_before() {
        let mut shown = shown();
        assert_eq!(shown.moment(1), Some(Do::Seek(840)));
        assert_eq!(shown.moment(-1), Some(Do::Seek(340)));
        shown.tick = 2000;
        assert_eq!(shown.moment(1), None);
    }

    #[test]
    fn zetten_replay_bar_goes_to_the_tick_under_the_mouse() {
        let (shown, size) = (shown(), (640.0, 360.0));
        let at = Places::new(size);
        assert_eq!(at.tick_at(&shown, at.bar.0), 40);
        assert_eq!(at.tick_at(&shown, at.bar.0 + at.bar.2), 2040);
        let mut player = Player::default();
        player.set_cursor((at.bar.0 + at.bar.2 / 2.0, at.bar.1));
        assert_eq!(player.press(MouseButton::Left, &shown, size), None);
        assert_eq!(player.release(MouseButton::Left), Some(Do::Seek(1040)));
    }

    #[test]
    fn zetten_replay_escape_leaves_only_on_the_second_time() {
        let mut shown = shown();
        let mut player = Player::default();
        shown.grabbed = true;
        let escape =
            |player: &mut Player, shown: &Shown| player.key(KeyCode::Escape, false, false, shown);
        assert_eq!(escape(&mut player, &shown), Some(Do::Grab(false)));
        shown.grabbed = false;
        player.hide();
        assert_eq!(escape(&mut player, &shown), None);
        assert!(!player.hidden);
        assert_eq!(escape(&mut player, &shown), None);
        assert_eq!(escape(&mut player, &shown), Some(Do::Close));
    }

    #[test]
    fn zetten_replay_world_click_moves_the_camera_only_outside_the_eyes() {
        let (mut shown, size) = (shown(), (640.0, 360.0));
        let mut player = Player::default();
        player.set_cursor((100.0, 100.0));
        assert_eq!(player.press(MouseButton::Left, &shown, size), None);
        assert!(player.said_at.is_some());
        shown.view = View::Free;
        assert_eq!(
            player.press(MouseButton::Left, &shown, size),
            Some(Do::Grab(true))
        );
        shown.grabbed = true;
        assert_eq!(player.press(MouseButton::Left, &shown, size), Some(Do::Aim));
    }
}
