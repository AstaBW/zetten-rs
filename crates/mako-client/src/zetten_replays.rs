//! A lista dos replays gravados (`ReplaysScreen` do ZETTEN em Java): assistir, guardar para sempre e apagar.

use std::borrow::Cow;
use std::path::PathBuf;
use std::sync::mpsc::{Receiver, channel};
use std::time::{Duration, Instant};

use jiff::tz::TimeZone;
use jiff::{Timestamp, ToSpan, Zoned};
use mako_render::Ui;

use crate::replay::file;
use crate::replay::info::{Info, time};
use crate::replay::library::{self, Entry};
use crate::widgets::Rect;
use crate::zetten_packs::Column;
use crate::zetten_replay_player::draw_tip;
use crate::zetten_ui::{self as z, area, icons as art};

const CARD: f32 = 40.0;
const GAP: f32 = 4.0;
const HEADER: f32 = 30.0;
const FOOTER: f32 = 32.0;
const PAD: f32 = 8.0;
const BTN: f32 = 18.0;
/// Quanto tempo um "tem certeza?" espera pelo segundo clique.
const CONFIRM: Duration = Duration::from_millis(3500);

pub enum Ask {
    Nothing,
    Click,
    Watch(Box<Entry>),
    /// Um arquivo não deixou mexer.
    Failed,
    OpenFolder,
    Close,
}

struct Places {
    window: Rect,
    list: Rect,
    close: Rect,
    folder: Rect,
    done: Rect,
}

impl Places {
    fn new((w, h): (f32, f32)) -> Self {
        // A tela do Minecraft tem um tamanho inteiro.
        let (w, h) = (w.ceil(), h.ceil());
        let (pw, ph) = ((w - 16.0).min(440.0), (h - 16.0).min(420.0));
        let (px, py) = (((w - pw) / 2.0).round(), ((h - ph) / 2.0).round());
        let top = py + HEADER + 2.0;
        let (bw, by) = (112.0, py + ph - FOOTER + 6.0);
        let bx = px + pw / 2.0 - bw - 3.0;
        Self {
            window: area(px, py, pw, ph),
            list: area(px + PAD, top, pw - PAD * 2.0, py + ph - FOOTER - 4.0 - top),
            close: area(px + pw - 24.0, py + 6.0, 18.0, 18.0),
            folder: area(bx, by, bw, 20.0),
            done: area(bx + bw + 6.0, by, bw, 20.0),
        }
    }
}

/// "hoje 21:07", "ontem 18:40" ou "12/12 20:15".
fn when(at: i64, now: &Zoned) -> String {
    let Ok(at) = Timestamp::from_millisecond(at) else {
        return String::new();
    };
    let at = at.to_zoned(now.time_zone().clone());
    let hour = at.strftime("%H:%M");
    if at.date() == now.date() {
        return format!("hoje {hour}");
    }
    if now
        .date()
        .checked_sub(1.day())
        .is_ok_and(|day| day == at.date())
    {
        return format!("ontem {hour}");
    }
    at.strftime("%d/%m %H:%M").to_string()
}

/// "5 abates · 2 finais · 1 cama", só o que houve.
fn deeds(info: &Info) -> String {
    let parts = [
        (info.kills, "abate", "abates"),
        (info.finals, "final", "finais"),
        (info.beds, "cama", "camas"),
    ];
    let said: Vec<String> = parts
        .into_iter()
        .filter(|(count, ..)| *count > 0)
        .map(|(count, one, many)| format!("{count} {}", if count == 1 { one } else { many }))
        .collect();
    said.join(" · ")
}

fn megabytes(bytes: u64) -> String {
    let mb = bytes as f64 / 1_048_576.0;
    if mb < 10.0 {
        // O Java escreve o número com a vírgula do Windows em português.
        format!("{mb:.1} MB").replace('.', ",")
    } else {
        format!("{} MB", mb.round())
    }
}

/// Os três botões de um cartão.
fn button(card: Rect, index: usize) -> Rect {
    let left = card.x + card.w - 6.0 - BTN * 3.0 - 8.0;
    let y = card.y + (CARD - BTN) / 2.0;
    area(left + (BTN + 4.0) * index as f32, y, BTN, BTN)
}

pub struct ReplaysScreen {
    dir: Option<PathBuf>,
    entries: Vec<Entry>,
    /// A pasta é lida fora do jogo: com muitos replays, abrir cada um leva um tempo.
    reading: Option<Receiver<Vec<Entry>>>,
    /// O mod está ligado? Muda o que a lista vazia diz.
    on: bool,
    /// Esperando o segundo clique: qual arquivo, se é para apagar, e desde quando.
    sure: Option<(PathBuf, bool, Instant)>,
    column: Column,
    cursor: (f32, f32),
    stepped: Option<Instant>,
}

impl ReplaysScreen {
    pub fn new(dir: Option<PathBuf>, on: bool) -> Self {
        let reading = dir.clone().and_then(|dir| {
            let (send, receive) = channel();
            std::thread::Builder::new()
                .name("ZETTEN-Replays".into())
                .spawn(move || send.send(library::list(&dir)))
                .ok()
                .map(|_| receive)
        });
        Self {
            dir,
            entries: Vec::new(),
            reading,
            on,
            sure: None,
            column: Column::new(CARD, GAP),
            cursor: (-1.0, -1.0),
            stepped: None,
        }
    }

    pub fn dir(&self) -> Option<&PathBuf> {
        self.dir.as_ref()
    }

    /// Para as fotos: espera a pasta ser lida.
    #[cfg(feature = "dev")]
    pub fn wait(&mut self) {
        if let Some(list) = self.reading.take().and_then(|reading| reading.recv().ok()) {
            self.entries = list;
        }
    }

    // ---- mouse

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

    pub fn press(&mut self, size: (f32, f32), in_world: bool) -> Ask {
        let at = Places::new(size);
        let mouse = self.cursor;
        if at.close.contains(mouse) || at.done.contains(mouse) {
            return Ask::Close;
        }
        if at.folder.contains(mouse) {
            return Ask::OpenFolder;
        }
        if self.column.press_bar(mouse) {
            return Ask::Nothing;
        }
        let Some(row) = self.column.row_at(mouse) else {
            return Ask::Nothing;
        };
        let left = button(self.column.card(row), 0).x - 2.0;
        match ((mouse.0 - left) / (BTN + 4.0)).floor() as i32 {
            // Assistir tira você do servidor: um clique sem querer no meio da partida custaria caro.
            i32::MIN..=0 if in_world && !self.confirmed(row, false) => Ask::Click,
            i32::MIN..=0 => Ask::Watch(Box::new(self.entries[row].clone())),
            1 => self.keep(row),
            _ if !self.confirmed(row, true) => Ask::Click,
            _ => self.delete(row),
        }
    }

    /// É o segundo clique?
    fn confirmed(&mut self, row: usize, delete: bool) -> bool {
        let path = &self.entries[row].path;
        if self.asking(path) == Some(delete) {
            self.sure = None;
            return true;
        }
        self.sure = Some((path.clone(), delete, Instant::now()));
        false
    }

    fn asking(&self, path: &PathBuf) -> Option<bool> {
        self.sure
            .as_ref()
            .filter(|(asked, _, since)| asked == path && since.elapsed() <= CONFIRM)
            .map(|(_, delete, _)| *delete)
    }

    fn keep(&mut self, row: usize) -> Ask {
        let entry = &mut self.entries[row];
        entry.info.keep = !entry.info.keep;
        match file::update(&entry.path, &entry.info) {
            Ok(()) => Ask::Click,
            Err(error) => {
                entry.info.keep = !entry.info.keep;
                log::warn!("Replay: não deu para mexer no arquivo: {error}");
                Ask::Failed
            }
        }
    }

    fn delete(&mut self, row: usize) -> Ask {
        match std::fs::remove_file(&self.entries[row].path) {
            Err(error) if error.kind() != std::io::ErrorKind::NotFound => {
                log::warn!("Replay: não deu para apagar o arquivo: {error}");
                Ask::Failed
            }
            _ => {
                self.entries.remove(row);
                Ask::Click
            }
        }
    }

    // ---- desenho

    pub fn draw(&mut self, ui: &mut Ui, accent: u32) {
        if let Some(list) = self.reading.as_ref().and_then(|list| list.try_recv().ok()) {
            self.entries = list;
            self.reading = None;
        }
        let now = Instant::now();
        let passed = self.stepped.replace(now).map_or(0.0, |before| {
            now.saturating_duration_since(before).as_secs_f32()
        });
        let at = Places::new(ui.size());
        self.column.at = at.list;
        self.column.count = self.entries.len();
        self.column.step(passed);
        let mouse = self.cursor;
        let p = at.window;
        z::shadow(ui, Rect { y: p.y + 2.0, ..p }, 10.0, 14.0, 0x9000_0000);
        z::rounded(ui, p, 10.0, 0xe00c_0c0e);
        z::outline(ui, p, 10.0, 0.5, 0x26ff_ffff);
        z::icon(ui, art::REPLAY, p.x + 10.0, p.y + 9.0, 12.0, 0xffff_ffff);
        let name = (p.x + 28.0, p.y + 10.0);
        ui.label(name, "Replays", 1.25, 0.3, z::argb(0xffff_ffff));
        if !self.entries.is_empty() {
            let total = self.entries.iter().map(|entry| entry.bytes).sum();
            let sum = format!("{}  ·  {}", self.entries.len(), megabytes(total));
            let y = (p.y + 11.0).round();
            z::text_right(ui, p.x + p.w - 32.0, y, &sum, 0x80ff_ffff);
        }
        for y in [p.y + HEADER - 4.0, p.y + p.h - FOOTER] {
            let line = area((p.x + PAD).round(), y.round(), at.list.w.round(), 1.0);
            z::rounded(ui, line, 0.0, 0x14ff_ffff);
        }
        for (r, label, icon, bright) in [
            (at.close, "", art::CLOSE, false),
            (at.folder, "Abrir pasta", art::FOLDER, false),
            (at.done, "Concluído", art::CHECK, true),
        ] {
            let hover = z::glow(r, r.contains(mouse));
            z::glass(ui, r, label, Some(icon), hover, bright);
        }
        if self.entries.is_empty() {
            self.draw_empty(ui, at.list);
            return;
        }
        let over = self.column.row_at(mouse);
        let today = Timestamp::now().to_zoned(TimeZone::system());
        let l = at.list;
        ui.set_clip(Some((l.x - 2.0, l.y, l.w + 4.0, l.h)));
        for row in self.column.visible() {
            let hover = over == Some(row);
            self.draw_card(ui, row, hover, &today, accent);
        }
        ui.set_clip(None);
        self.column.draw_bar(ui, mouse, accent);
        let Some(row) = over else { return };
        let card = self.column.card(row);
        let keep = self.entries[row].info.keep;
        let tips = [
            "Assistir",
            if keep {
                "Deixar de guardar"
            } else {
                "Guardar para sempre"
            },
            "Apagar",
        ];
        for (index, tip) in tips.into_iter().enumerate() {
            let r = button(card, index);
            if r.contains(mouse) {
                let at = (r.x + r.w / 2.0, r.y - 3.0);
                draw_tip(ui, ui.size().0, tip, at, 0xffff_ffff);
            }
        }
    }

    fn draw_empty(&self, ui: &mut Ui, list: Rect) {
        let (cx, cy) = (list.x + list.w / 2.0, list.y + list.h / 2.0);
        if self.reading.is_some() {
            z::text_centered(ui, cx, cy - 4.0, "Lendo os replays...", 0x80ff_ffff);
            return;
        }
        let hint = if self.on {
            "Jogue uma partida num servidor: ela aparece aqui quando acabar."
        } else {
            "Ligue o mod Replay no menu de mods para gravar as partidas."
        };
        z::icon(ui, art::REPLAY, cx - 12.0, cy - 32.0, 24.0, 0x40ff_ffff);
        z::text_centered(ui, cx, cy, "Nenhum replay ainda", 0xccff_ffff);
        z::text_centered(ui, cx, cy + 13.0, hint, 0x80ff_ffff);
    }

    fn draw_card(&self, ui: &mut Ui, row: usize, hover: bool, today: &Zoned, accent: u32) {
        let entry = &self.entries[row];
        let info = &entry.info;
        let asking = self.asking(&entry.path);
        let open = hover || asking.is_some();
        let r = self.column.card(row);
        let (fill, line) = if hover {
            (0xd01c_1c20, z::with_alpha(accent, 0x8c))
        } else {
            (0xa013_1315, 0x1aff_ffff)
        };
        z::rounded(ui, r, 6.0, fill);
        z::outline(ui, r, 6.0, 0.5, line);
        // Vitória, derrota ou sem resultado.
        let result = match info.won {
            None => 0xff5a_5a60,
            Some(true) => 0xff4a_de80,
            Some(false) => 0xffff_5a6a,
        };
        let bar = area(r.x + 5.0, r.y + 7.0, 2.5, CARD - 14.0);
        z::rounded(ui, bar, 1.25, result);

        let (tx, right) = (r.x + 14.0, r.x + r.w - 6.0);
        let end = if open {
            button(r, 0).x - 6.0
        } else {
            right - 52.0
        };
        let date = when(info.at, today);
        let (second, third, ink) = match asking {
            Some(delete) => {
                let sure = if delete {
                    "Clique de novo para apagar"
                } else {
                    "Clique de novo: você sai do servidor"
                };
                (sure.to_string(), date, 0xffff_c857)
            }
            None => {
                let done = deeds(info);
                let third = if done.is_empty() {
                    info.server.clone()
                } else {
                    done
                };
                let second = format!("{date} · {}", megabytes(entry.bytes));
                (second, third, 0xff9a_9a9a)
            }
        };
        for (text, down, ink) in [
            (info.name(), 7.0, 0xffff_ffff),
            (second, 18.0, ink),
            (third, 28.0, 0xff77_777d),
        ] {
            let text = z::ellipsize(ui, &text, (end - tx).round());
            z::text(ui, tx.round(), (r.y + down).round(), &text, ink);
        }
        if !open {
            let length = time(info.seconds());
            let y = (r.y + 7.0).round();
            z::text_right(ui, right - 4.0, y, &length, 0xccff_ffff);
            if info.keep {
                z::icon(ui, art::PIN_FILL, right - 13.0, r.y + 21.0, 9.0, accent);
            }
            return;
        }
        let (pin, pin_ink) = if info.keep {
            (art::PIN_FILL, accent)
        } else {
            (art::PIN, 0xffff_ffff)
        };
        for (index, (icon, ink, lit)) in [
            (art::MUSIC_PLAY, 0xffff_ffff, asking == Some(false)),
            (pin, pin_ink, false),
            (art::TRASH, 0xffff_7a86, asking == Some(true)),
        ]
        .into_iter()
        .enumerate()
        {
            let b = button(r, index);
            let over = hover && b.contains(self.cursor);
            let fill = if lit {
                0x50ff_c857
            } else if over {
                0x40ff_ffff
            } else {
                0x1eff_ffff
            };
            z::rounded(ui, b, 5.0, fill);
            let ink = if over || lit {
                ink
            } else {
                z::with_alpha(ink, 0xbf)
            };
            z::icon(ui, icon, b.x + 4.0, b.y + 4.0, 10.0, ink);
        }
    }
}

/// Um aviso curto no topo da tela (`Notices` do Java); some sozinho.
pub struct Notice {
    text: Cow<'static, str>,
    since: Instant,
}

impl Notice {
    pub fn new(text: impl Into<Cow<'static, str>>) -> Self {
        Self {
            text: text.into(),
            since: Instant::now(),
        }
    }

    /// `false` quando já acabou.
    pub fn draw(&self, ui: &mut Ui) -> bool {
        let age = self.since.elapsed().as_secs_f32();
        if age > 3.5 {
            return false;
        }
        let shown = (age / 0.18).min((3.5 - age) / 0.3).min(1.0);
        let start = ui.vertex_count();
        let w = z::width(ui, &self.text) + 24.0;
        let (x, y) = ((ui.size().0 - w) / 2.0, 8.0 - (1.0 - shown) * 6.0);
        let r = area(x, y, w, 20.0);
        z::rounded(ui, r, 6.0, z::with_alpha(z::PANEL, 0xf2));
        z::outline(ui, r, 6.0, 0.5, z::with_alpha(z::TEXT, 0x40));
        z::text(
            ui,
            (x + 12.0).round(),
            (y + 6.0).round(),
            &self.text,
            z::TEXT,
        );
        ui.fade_since(start, shown);
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn zetten_replays_say_the_day_like_the_java_screen() {
        let now: Zoned = "2026-12-28T10:00[America/Sao_Paulo]".parse().unwrap();
        let at = |text: &str| {
            let at: Zoned = format!("{text}[America/Sao_Paulo]").parse().unwrap();
            when(at.timestamp().as_millisecond(), &now)
        };
        assert_eq!(at("2026-12-28T09:07"), "hoje 09:07");
        assert_eq!(at("2026-12-27T23:59"), "ontem 23:59");
        assert_eq!(at("2026-12-12T20:15"), "12/12 20:15");
    }

    #[test]
    fn zetten_replays_count_only_what_happened() {
        let info = Info {
            kills: 5,
            beds: 1,
            ..Info::default()
        };
        assert_eq!(deeds(&info), "5 abates · 1 cama");
        assert_eq!(deeds(&Info::default()), "");
    }

    #[test]
    fn zetten_replays_ask_twice_before_deleting_or_leaving_a_server() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("a.zrp");
        std::fs::write(&path, b"x").unwrap();
        let size = (640.0, 360.0);
        let mut screen = ReplaysScreen::new(None, true);
        screen.entries.push(Entry {
            path: path.clone(),
            info: Info::default(),
            bytes: 1,
        });
        screen.column.at = Places::new(size).list;
        screen.column.count = 1;
        let card = screen.column.card(0);
        screen.set_cursor((card.x + 30.0, card.y + 10.0));
        assert!(matches!(screen.press(size, true), Ask::Click));
        assert!(matches!(screen.press(size, true), Ask::Watch(_)));
        assert!(matches!(screen.press(size, false), Ask::Watch(_)));
        let trash = button(card, 2);
        screen.set_cursor((trash.x + 5.0, trash.y + 5.0));
        assert!(matches!(screen.press(size, false), Ask::Click));
        assert!(path.exists());
        assert!(matches!(screen.press(size, false), Ask::Click));
        assert!(!path.exists() && screen.entries.is_empty());
    }
}
