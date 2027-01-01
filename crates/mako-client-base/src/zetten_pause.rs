//! O menu do ESC do ZETTEN, passado do Java (`PauseScreen` e `GlassButton`): o mundo desfocado atrás, a logo e os
//! botões no meio, e os atalhos nos cantos.

use mako_render::Ui;

use crate::hud::MenuAction;
use crate::widgets::Rect;
use crate::zetten_ui::{self as z, area, ease, icons};

const CORNER: f32 = 22.0;
const CORNER_GAP: f32 = 5.0;
const EDGE: f32 = 8.0;
const ROWS: f32 = 5.0;
const RELOAD: &str = "Recarregar texturas";
const FRIENDS: &str = "Amigos";
const TRACKING: f32 = 1.2;
/// A largura dos botões de recarregar e de amigos antes do primeiro desenho.
pub const WIDTHS: (f32, f32) = (130.0, 70.0);

type Icon = &'static [u8];

const CORNERS: [(Icon, &str, MenuAction); 3] = [
    (icons::TROPHY, "Conquistas", MenuAction::Achievements),
    (icons::STATS, "Estatísticas", MenuAction::Statistics),
    (icons::FOLDER, "Capturas de tela", MenuAction::Screenshots),
];

pub struct Spot {
    pub rect: Rect,
    pub action: MenuAction,
    label: &'static str,
    icon: Option<Icon>,
    place: Place,
}

/// Onde o botão fica e qual é a vez dele na entrada.
#[derive(Clone, Copy, PartialEq)]
enum Place {
    Center(usize),
    Corner(usize),
    Reload(usize),
    Friends(usize),
}

struct Layout {
    logo_y: f32,
    logo: f32,
    title: f32,
    column: Rect,
    button: f32,
    gap: f32,
}

fn layout((w, h): (f32, f32)) -> Layout {
    let compact = h < 300.0;
    let pick = |small: f32, large: f32| if compact { small } else { large };
    let column = (w * 0.34).clamp(170.0, 214.0);
    let (button, gap) = (pick(19.0, 21.0), pick(4.0, 5.0));
    let logo = pick(20.0, 26.0);
    let head = logo + pick(12.0, 18.0);
    let buttons = ROWS * button + (ROWS - 1.0) * gap;
    let logo_y = ((h - head - buttons) / 2.0 - 6.0).max(CORNER + 16.0);
    Layout {
        logo_y,
        logo,
        title: pick(1.7, 2.1),
        column: area(w / 2.0 - column / 2.0, logo_y + head, column, buttons),
        button,
        gap,
    }
}

/// Todos os botões. `local`: num mundo do próprio jogador, que não tem servidor para trocar.
pub fn spots(size: (f32, f32), local: bool, widths: (f32, f32)) -> Vec<Spot> {
    let (reload_width, friends_width) = widths;
    let l = layout(size);
    let c = l.column;
    let half = (c.w - l.gap) / 2.0;
    let mut spots = Vec::with_capacity(13);
    let mut center = |row: f32, side: Option<usize>, label, icon, action| {
        let y = c.y + row * (l.button + l.gap);
        let (x, w) = match side {
            None => (c.x, c.w),
            Some(0) => (c.x, half),
            Some(_) => (c.x + half + l.gap, half),
        };
        spots.push(Spot {
            rect: area(x, y, w, l.button),
            action,
            label,
            icon,
            place: Place::Center(spots.len()),
        });
    };
    center(0.0, None, "Voltar ao jogo", None, MenuAction::Resume);
    let (mods, dress) = (Some(icons::MODS), Some(icons::COSMETICS));
    center(1.0, Some(0), "Zetten Mods", mods, MenuAction::Mods);
    center(1.0, Some(1), "Cosméticos", dress, MenuAction::Cosmetics);
    let (hud, packs) = (Some(icons::HUD), Some(icons::PACKS));
    center(2.0, Some(0), "Editar HUD", hud, MenuAction::EditHud);
    center(2.0, Some(1), "Pacotes", packs, MenuAction::Packs);
    let settings = Some(icons::SETTINGS);
    center(3.0, None, "Opções do jogo", settings, MenuAction::Options);
    let quit = Some(icons::QUIT);
    if local {
        center(4.0, None, "Salvar e sair", quit, MenuAction::QuitToTitle);
    } else {
        let servers = Some(icons::MULTIPLAYER);
        center(4.0, Some(0), "Multijogador", servers, MenuAction::Servers);
        center(4.0, Some(1), "Desconectar", quit, MenuAction::Quit);
    }
    let mut x = EDGE;
    for (i, (icon, label, action)) in CORNERS.into_iter().enumerate() {
        spots.push(Spot {
            rect: area(x, EDGE, CORNER, CORNER),
            action,
            label,
            icon: Some(icon),
            place: Place::Corner(i),
        });
        x += CORNER + CORNER_GAP;
    }
    spots.push(Spot {
        rect: area(EDGE, size.1 - EDGE - l.button, reload_width, l.button),
        action: MenuAction::ReloadTextures,
        label: RELOAD,
        icon: Some(icons::RESET),
        place: Place::Reload(CORNERS.len()),
    });
    spots.push(Spot {
        rect: area(size.0 - friends_width - EDGE, EDGE, friends_width, CORNER),
        action: MenuAction::Friends,
        label: FRIENDS,
        icon: Some(icons::FRIENDS),
        place: Place::Friends(CORNERS.len()),
    });
    spots
}

pub fn click(
    size: (f32, f32),
    local: bool,
    widths: (f32, f32),
    cursor: (f32, f32),
) -> Option<MenuAction> {
    spots(size, local, widths)
        .into_iter()
        .find(|spot| spot.rect.contains(cursor))
        .map(|spot| spot.action)
}

/// Desenha o menu; `t` é a entrada, de 0 a 1, e `waiting` o número no botão de amigos com a cor dele. Devolve as
/// larguras dos botões de recarregar e de amigos.
pub fn draw(
    ui: &mut Ui,
    local: bool,
    cursor: (f32, f32),
    t: f32,
    waiting: (u32, u32),
) -> (f32, f32) {
    let size = ui.size();
    let (w, h) = size;
    let widths = (z::width(ui, RELOAD) + 34.0, z::width(ui, FRIENDS) + 34.0);
    let dark = |alpha: f32| (alpha * t).round() as u32;
    z::rounded(ui, area(0.0, 0.0, w, h), 0.0, dark(80.0) << 24 | 0x06_0606);
    let top = (h * 0.55).round();
    let shades = (z::argb(0), z::argb(dark(128.0) << 24));
    ui.gradient_rect((0.0, top, w, h - top), shades, 0.0);
    let content = ui.vertex_count();
    let mut tip = None;
    for spot in spots(size, local, widths) {
        let (shown, drop) = match spot.place {
            Place::Center(i) => {
                let shown = ease(t * 1.8 - 0.08 * (i as f32 + 1.0));
                (shown, (1.0 - shown) * 8.0)
            }
            Place::Corner(i) | Place::Reload(i) | Place::Friends(i) => {
                (ease(t * 1.8 - 0.35 - 0.04 * i as f32), 0.0)
            }
        };
        let hover = z::glow(spot.rect, spot.rect.contains(cursor));
        if shown <= 0.01 {
            continue;
        }
        let start = ui.vertex_count();
        let r = Rect {
            y: spot.rect.y + drop - hover * 0.6,
            ..spot.rect
        };
        let corner = matches!(spot.place, Place::Corner(_));
        z::glass(
            ui,
            r,
            if corner { "" } else { spot.label },
            spot.icon,
            hover,
            false,
        );
        if matches!(spot.place, Place::Friends(_)) {
            z::badge(ui, r, waiting.0, waiting.1);
        }
        ui.fade_since(start, shown);
        if corner && hover > 0.05 {
            tip = Some((r, spot.label, hover));
        }
    }
    title(ui, &layout(size), t);
    let version = "ZETTEN CLIENT Rust  ·  Minecraft 1.8.9";
    z::text_right(ui, w - 8.0, h - 13.0, version, 0x80ff_ffff);
    if let Some((r, label, hover)) = tip {
        draw_tip(ui, r, label, hover);
    }
    ui.fade_since(content, t);
    widths
}

/// A dica em cima do botão; sem espaço em cima, embaixo.
fn draw_tip(ui: &mut Ui, r: Rect, label: &str, hover: f32) {
    let start = ui.vertex_count();
    let w = z::width(ui, label) + 12.0;
    let x = (r.x + r.w / 2.0 - w / 2.0).max(2.0);
    let above = r.y - 20.0 + (1.0 - hover) * 3.0;
    let y = if above < 2.0 {
        r.y + r.h + 5.0 - (1.0 - hover) * 3.0
    } else {
        above
    };
    let tip = area(x, y, w, 15.0);
    z::rounded(ui, tip, 4.0, 0xf010_1012);
    z::outline(ui, tip, 4.0, 0.5, 0x30ff_ffff);
    let at = ((x + 6.0).round(), (y + 4.0).round());
    z::text(ui, at.0, at.1, label, 0xffff_ffff);
    ui.fade_since(start, hover);
}

/// A logo e "ZETTEN CLIENT" na mesma linha.
fn title(ui: &mut Ui, l: &Layout, t: f32) {
    let shown = ease(t * 1.5);
    let y = l.logo_y - (1.0 - shown) * 6.0;
    let word = |ui: &mut Ui, s: &str| ui.label_width(s, l.title, TRACKING) - TRACKING * l.title;
    let (zetten, client) = (word(ui, "ZETTEN"), word(ui, "CLIENT"));
    let space = 4.0 * l.title;
    let total = l.logo + 7.0 + zetten + space + client;
    let x = (ui.size().0 - total) / 2.0;
    let plate = area(x, y, l.logo, l.logo);
    let glow = (l.logo * 0.6).round();
    z::shadow(ui, plate, l.logo / 4.0, glow, 0x22ff_ffff);
    z::logo(ui, x, y, l.logo);
    let ty = y + l.logo / 2.0 - 4.0 * l.title;
    let tx = x + l.logo + 7.0;
    let mut put = |x, s, color| ui.label((x, ty), s, l.title, TRACKING, z::argb(color));
    put(tx, "ZETTEN", 0xffff_ffff);
    put(tx + zetten + space, "CLIENT", 0xb3ff_ffff);
}

#[cfg(test)]
mod tests {
    use super::*;

    const SIZES: [(f32, f32); 5] = [
        (320.0, 240.0),
        (427.0, 240.0),
        (640.0, 360.0),
        (960.0, 540.0),
        (1920.0, 1080.0),
    ];

    #[test]
    fn zetten_pause_buttons_fit_and_never_touch() {
        for size in SIZES {
            for local in [false, true] {
                let spots = spots(size, local, WIDTHS);
                for (i, a) in spots.iter().enumerate() {
                    let r = a.rect;
                    assert!(r.x >= 0.0 && r.x + r.w <= size.0, "{} {size:?}", a.label);
                    assert!(r.y >= 0.0 && r.y + r.h <= size.1, "{} {size:?}", a.label);
                    // Na menor janela o botão do canto encosta na coluna, como no Java.
                    for b in spots[i + 1..].iter().filter(|_| size.0 > 500.0) {
                        let b = b.rect;
                        let apart = r.x + r.w <= b.x
                            || b.x + b.w <= r.x
                            || r.y + r.h <= b.y
                            || b.y + b.h <= r.y;
                        assert!(apart, "{} {size:?}", a.label);
                    }
                }
            }
        }
    }

    #[test]
    fn zetten_pause_has_the_buttons_of_the_java_menu() {
        let labels = |local| -> Vec<&str> {
            spots((640.0, 360.0), local, WIDTHS)
                .iter()
                .map(|spot| spot.label)
                .collect()
        };
        assert_eq!(
            labels(false),
            [
                "Voltar ao jogo",
                "Zetten Mods",
                "Cosméticos",
                "Editar HUD",
                "Pacotes",
                "Opções do jogo",
                "Multijogador",
                "Desconectar",
                "Conquistas",
                "Estatísticas",
                "Capturas de tela",
                "Recarregar texturas",
                "Amigos",
            ]
        );
        assert!(labels(true).contains(&"Salvar e sair"));
        assert!(!labels(true).contains(&"Multijogador"));
    }

    #[test]
    fn zetten_pause_clicks_reach_their_button() {
        let size = (640.0, 360.0);
        for local in [false, true] {
            for spot in spots(size, local, WIDTHS) {
                let at = (spot.rect.x + 1.0, spot.rect.y + 1.0);
                assert_eq!(click(size, local, WIDTHS, at), Some(spot.action));
            }
        }
        assert_eq!(click(size, false, WIDTHS, (320.0, 5.0)), None);
    }
}
