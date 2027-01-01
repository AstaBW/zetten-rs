//! A tela inicial do ZETTEN, passada do Java (`TitleScreen`, `MenuCard` e `GlassButton`).

use std::borrow::Cow;
use std::time::Instant;

use mako_render::Ui;

use super::{Action, Item, Menu};
use crate::heads;
use crate::widgets::Rect;
use crate::zetten_accounts::draw_letter;
use crate::zetten_ui::{self as z, area, ease, icons};

const DOCK_BUTTON: f32 = 24.0;
const DOCK_GAP: f32 = 5.0;
const CARD_GAP: f32 = 8.0;
/// Parte visível da katana na figura (fração do lado).
const MARK_L: f32 = 0.26;
const MARK_R: f32 = 0.76;
const WELCOME: &str = "Bem-vindo de volta";
pub(super) const SITE_URL: &str = "https://zettenclient.com.br";

struct Card {
    icon: &'static [u8],
    title: &'static str,
    subtitle: &'static str,
    action: Action,
    accent: bool,
}

const CARDS: [Card; 4] = [
    Card {
        icon: icons::SINGLEPLAYER,
        title: "Um jogador",
        subtitle: "Seus mundos",
        action: Action::Singleplayer,
        accent: true,
    },
    Card {
        icon: icons::MULTIPLAYER,
        title: "Multijogador",
        subtitle: "Servidores",
        action: Action::Multiplayer,
        accent: false,
    },
    Card {
        icon: icons::MODS,
        title: "Zetten Mods",
        subtitle: "Liga e configura",
        action: Action::Mods,
        accent: false,
    },
    Card {
        icon: icons::COSMETICS,
        title: "Cosméticos",
        subtitle: "Capas do ZETTEN",
        action: Action::Locker,
        accent: false,
    },
];

const DOCK: [(&[u8], &str, Action); 7] = [
    (icons::ACCOUNTS, "Contas", Action::Accounts),
    (icons::FRIENDS, "Amigos", Action::Friends),
    (icons::SETTINGS, "Opções", Action::Options),
    (icons::HUD, "Editar HUD", Action::Hud),
    (icons::REPLAY, "Replays", Action::Replays),
    (icons::SITE, "Site do ZETTEN", Action::Site),
    (icons::QUIT, "Sair do jogo", Action::Quit),
];

struct Layout {
    compact: bool,
    logo: f32,
    top: f32,
    cards: [Rect; 4],
}

fn layout((w, h): (f32, f32)) -> Layout {
    let compact = h < 300.0;
    let logo = if compact { 40.0 } else { (h * 0.14).min(70.0) };
    let card_w = ((w - 60.0) / 4.0 - 8.0).min(115.0);
    let card_h = (card_w * 0.9).min(if compact { 70.0 } else { 104.0 });
    let gap = if compact { 14.0 } else { 24.0 };
    let block = logo + gap + card_h;
    let top = ((h - DOCK_BUTTON - 26.0 - block) / 2.0).max(28.0);
    let left = (w - card_w * 4.0 - CARD_GAP * 3.0) / 2.0;
    Layout {
        compact,
        logo,
        top,
        cards: std::array::from_fn(|i| {
            let x = left + i as f32 * (card_w + CARD_GAP);
            area(x, top + logo + gap, card_w, card_h)
        }),
    }
}

impl Menu {
    fn player_name(&self) -> &str {
        if self.profile.name.is_empty() {
            &self.username
        } else {
            &self.profile.name
        }
    }

    pub(super) fn zetten_items(&self, size: (f32, f32)) -> Vec<Item> {
        let (w, h) = size;
        let mut items: Vec<Item> = layout(size)
            .cards
            .into_iter()
            .zip(&CARDS)
            .map(|(rect, card)| Item {
                rect,
                label: Cow::Borrowed(card.title),
                enabled: true,
                id: card.action,
            })
            .collect();
        let count = DOCK.len() as f32;
        let mut x = (w - count * DOCK_BUTTON - (count - 1.0) * DOCK_GAP) / 2.0;
        for &(_, label, id) in &DOCK {
            items.push(Item {
                rect: area(x, h - DOCK_BUTTON - 12.0, DOCK_BUTTON, DOCK_BUTTON),
                label: Cow::Borrowed(label),
                enabled: true,
                id,
            });
            x += DOCK_BUTTON + DOCK_GAP;
        }
        items
    }

    pub(super) fn draw_zetten_title(&mut self, ui: &mut Ui, now: Instant) {
        let size = ui.size();
        let (_, h) = size;
        let since = *self.title_since.get_or_insert(now);
        let seconds = if z::is_moving() {
            now.saturating_duration_since(since).as_secs_f32()
        } else {
            f32::MAX
        };
        z::title_shades(ui);
        self.fades.tick(now);
        let layout = layout(size);
        let items = self.zetten_items(size);
        let blocked = self.notice.is_some();
        let mut tip = None;
        for (i, item) in items.iter().enumerate() {
            let shown = ease(seconds * 2.4 - 0.06 * (i as f32 + 2.0));
            let over = !blocked && item.rect.contains(self.cursor);
            let hover = self.fades.get(i as u64, over && item.enabled);
            let start = ui.vertex_count();
            if let Some(card) = CARDS.get(i) {
                let rect = Rect {
                    y: item.rect.y + (1.0 - shown) * 10.0 - hover * 2.0,
                    ..item.rect
                };
                draw_card(ui, rect, card, hover, layout.compact);
                ui.fade_since(start, if item.enabled { shown } else { shown * 0.55 });
                if over && !item.enabled {
                    tip = Some((item.rect, card.subtitle));
                }
            } else if let Some(&(png, label, _)) = DOCK.get(i - CARDS.len()) {
                let rect = Rect {
                    y: item.rect.y + (1.0 - shown) * 8.0 - hover * 0.6,
                    ..item.rect
                };
                draw_dock_button(ui, rect, png, hover);
                if item.id == Action::Friends {
                    z::badge(ui, rect, self.friends_waiting, self.accent);
                }
                ui.fade_since(start, shown);
                if over {
                    tip = Some((item.rect, label));
                }
            }
        }
        let shown = ease(seconds * 2.0);
        let start = ui.vertex_count();
        draw_logo(ui, &layout, shown);
        ui.fade_since(start, shown);
        self.draw_player(ui, shown);

        let version = match self.version {
            mako_protocol::ProtocolVersion::V1_8_9 => "1.8.9",
            mako_protocol::ProtocolVersion::V1_21_11 => "1.21.11",
        };
        let left = format!("ZETTEN CLIENT Rust  ·  Minecraft {version}");
        z::text(ui, 8.0, h - 13.0, &left, 0x99ff_ffff);
        let legal = "Sem vínculo com a Mojang ou a Microsoft.";
        z::text_right(ui, size.0 - 8.0, h - 13.0, legal, 0x66ff_ffff);
        if let Some((rect, label)) = tip {
            draw_tip(ui, rect, label);
        }
    }

    fn player_rect(&self, ui: &mut Ui) -> Rect {
        let name = z::width(ui, self.player_name());
        let w = name.max(z::width(ui, WELCOME)) + 52.0;
        area(ui.size().0 - w - 10.0, 10.0, w, 26.0)
    }

    fn draw_player(&mut self, ui: &mut Ui, shown: f32) {
        let start = ui.vertex_count();
        let home = self.player_rect(ui);
        let hover = home.contains(self.cursor) && self.notice.is_none();
        let r = Rect {
            y: home.y - (1.0 - shown) * 10.0,
            ..home
        };
        z::shadow(ui, r, 7.0, 6.0, 0x8000_0000);
        z::rounded(ui, r, 7.0, if hover { 0xcc1c_1c20 } else { 0xa60e_0e10 });
        let edge = if hover { 0x8cff_ffff } else { 0x26ff_ffff };
        z::outline(ui, r, 7.0, 0.5, edge);
        let (face, model) = (self.profile.face, self.profile.model);
        if self.face_letter {
            let at = area(r.x + 5.0, r.y + 5.0, 16.0, 16.0);
            draw_letter(ui, at, 4.0, self.player_name(), self.accent);
        } else {
            heads::draw_sized_rounded(ui, r.x + 5.0, r.y + 5.0, 16.0, model, face, 2.0);
        }
        z::text(ui, r.x + 27.0, r.y + 4.0, self.player_name(), 0xffff_ffff);
        z::text(ui, r.x + 27.0, r.y + 14.0, WELCOME, 0x99ff_ffff);
        let ink = if hover { 0xffff_ffff } else { 0x99ff_ffff };
        let at = (r.x + r.w - 13.0, r.y + r.h / 2.0 - 4.0);
        z::icon(ui, icons::ARROW_DOWN, at.0, at.1, 8.0, ink);
        ui.fade_since(start, shown);
        self.player_hit = home;
    }
}

fn draw_logo(ui: &mut Ui, layout: &Layout, shown: f32) {
    let size = layout.logo;
    let scale = size / 22.0;
    let word = ui.label_width("ZETTEN", scale, 1.6) - 1.6 * scale;
    let group = (MARK_R - MARK_L) * size + size * 0.08 + word;
    let x = (ui.size().0 - group) / 2.0 - MARK_L * size;
    let y = layout.top - (1.0 - shown) * 8.0;
    z::mark(ui, x, y, size);
    let tx = x + MARK_R * size + size * 0.08;
    let cap = 8.0 * scale;
    let middle = y + size / 2.0;
    let white = z::argb(0xffff_ffff);
    ui.label((tx, middle - cap * 0.72), "ZETTEN", scale, 1.6, white);
    let small = (scale * 0.42).max(1.0);
    let soft = z::argb(0x99ff_ffff);
    ui.label((tx + 1.0, middle + cap * 0.42), "CLIENT", small, 3.2, soft);
}

fn draw_card(ui: &mut Ui, r: Rect, card: &Card, hover: f32, compact: bool) {
    const RADIUS: f32 = 9.0;
    let dark = z::with_alpha(0, (80.0 + hover * 60.0) as u32);
    let below = Rect { y: r.y + 1.0, ..r };
    z::shadow(ui, below, RADIUS, 10.0, dark);
    let (bg, fg, sub) = if card.accent {
        let bg = z::lerp(0xf0f2_f2f4, 0xffff_ffff, hover);
        (bg, 0xff0c_0c0e, 0x990c_0c0e)
    } else {
        let bg = z::lerp(0xa60e_0e10, 0xd01c_1c20, hover);
        (bg, 0xffff_ffff, 0x8cff_ffff)
    };
    z::rounded(ui, r, RADIUS, bg);
    if !card.accent {
        let sheen = z::with_alpha(0xff_ffff, (5.0 + hover * 7.0) as u32);
        let top = area(r.x + 1.0, r.y + 0.5, r.w - 2.0, r.h * 0.4);
        z::rounded(ui, top, RADIUS - 0.5, sheen);
        let edge = z::lerp(0x1fff_ffff, 0x8cff_ffff, hover);
        z::outline(ui, r, RADIUS, 0.5, edge);
    }
    let pad = (r.w * 0.11).max(8.0);
    let side = (r.h * 0.2).min(22.0);
    z::icon(ui, card.icon, r.x + pad, r.y + pad, side, fg);
    let wanted = if r.w > 110.0 { 1.5 } else { 1.25 };
    // Na janela pequena o título encolhe para caber no cartão.
    let room = r.w - pad * 2.0;
    let full = ui.label_width(card.title, wanted, 0.0);
    let scale = if full > room {
        (wanted * room / full).max(0.7)
    } else {
        wanted
    };
    let lift = if compact { 0.0 } else { 12.0 };
    let ty = r.y + r.h - pad - 8.0 * scale - lift;
    z::text_scaled(ui, (r.x + pad, ty), card.title, scale, fg);
    if !compact {
        z::text(ui, r.x + pad, r.y + r.h - pad - 8.0, card.subtitle, sub);
    }
}

fn draw_dock_button(ui: &mut Ui, r: Rect, png: &'static [u8], hover: f32) {
    let radius = (r.h / 2.6).min(7.0);
    let dark = z::with_alpha(0, (90.0 + hover * 50.0) as u32);
    z::shadow(ui, r, radius, 6.0, dark);
    z::rounded(ui, r, radius, z::lerp(0xa60e_0e10, 0xcc1c_1c20, hover));
    let sheen = z::with_alpha(0xff_ffff, (6.0 + hover * 8.0) as u32);
    let top = area(r.x + 1.0, r.y + 0.5, r.w - 2.0, r.h * 0.45);
    z::rounded(ui, top, radius - 0.5, sheen);
    let edge = z::lerp(0x26ff_ffff, 0x8cff_ffff, hover);
    z::outline(ui, r, radius, 0.5, edge);
    let ink = z::lerp(0xffe6_e6e6, 0xffff_ffff, hover);
    z::icon(ui, png, r.x + 6.0, r.y + 6.0, 12.0, ink);
}

fn draw_tip(ui: &mut Ui, r: Rect, label: &str) {
    let w = z::width(ui, label) + 12.0;
    let tip = area(r.x + (r.w - w) / 2.0, r.y - 19.0, w, 15.0);
    z::rounded(ui, tip, 4.0, 0xf010_1012);
    z::outline(ui, tip, 4.0, 0.5, 0x30ff_ffff);
    z::text(ui, tip.x + 6.0, tip.y + 4.0, label, z::TEXT);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn zetten_title_fits_from_the_smallest_window() {
        for size in [
            (320.0, 240.0),
            (427.0, 240.0),
            (640.0, 360.0),
            (960.0, 540.0),
        ] {
            let menu = Menu::new("Teste");
            let items = menu.zetten_items(size);
            for item in &items {
                assert!(item.rect.x >= 0.0 && item.rect.x + item.rect.w <= size.0);
                assert!(item.rect.y >= 0.0 && item.rect.y + item.rect.h <= size.1);
            }
            for (i, a) in items.iter().enumerate() {
                for b in &items[i + 1..] {
                    let apart = a.rect.x + a.rect.w <= b.rect.x
                        || b.rect.x + b.rect.w <= a.rect.x
                        || a.rect.y + a.rect.h <= b.rect.y;
                    assert!(apart, "{} e {} em {size:?}", a.label, b.label);
                }
            }
        }
    }

    #[test]
    fn zetten_title_has_the_java_shortcuts() {
        let menu = Menu::new("Teste");
        let items = menu.zetten_items((640.0, 360.0));
        for wanted in [
            Action::Accounts,
            Action::Friends,
            Action::Hud,
            Action::Replays,
        ] {
            assert!(items.iter().any(|item| item.id == wanted), "{wanted:?}");
        }
        assert!(items.iter().all(|item| !item.label.contains("Mako")));
    }
}
