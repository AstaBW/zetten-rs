//! A janela de mods do ZETTEN, passada do Java (`ModsScreen`, `ModuleTile`, `SettingRow` e `HudEditorScreen`).
//!
//! Só o desenho é daqui. O que cada clique faz continua em `ModMenu::activate`.

use super::profiles::{ProfileHit, Tab};
use super::*;
use crate::widgets::Rect;
use crate::zetten_pt::pt;
use crate::zetten_ui::{self as z, area, icons as art};

const SIDEBAR: f32 = 124.0;
pub(super) const TILE_H: f32 = 70.0;
pub(super) const TILE_GAP: f32 = 7.0;
const TILE_BAR: f32 = 20.0;
const NAV_H: f32 = 19.0;
const NAV_STEP: f32 = 22.0;
const SETTING_H: f32 = 22.0;
const SETTING_GAP: f32 = 4.0;
const ACTION_H: f32 = 30.0;
const LIST_ITEM_H: f32 = 26.0;
/// Posição de "Desempenho" em `SECTIONS`: tem lugar próprio na barra lateral.
const PERFORMANCE: usize = 1;

/// Os filtros que existem aqui: posição em `FILTERS`, nome e ícone.
const PILLS: [(usize, &str, &[u8]); 5] = [
    (0, "Todos", art::ALL),
    (1, "Favoritos", art::HEART),
    (2, "Ligados", art::CHECK),
    (3, "HUD", art::HUD),
    (4, "Visual", art::VISUAL),
];

/// As partes de "Configurações": posição em `SECTIONS`, nome e ícone.
const PARTS: [(usize, &str, &[u8]); 4] = [
    (0, "Geral", art::SETTINGS),
    (2, "HUD", art::HUD),
    (4, "Chat", art::MISC),
    (5, "Privacidade", art::ACCOUNTS),
];

/// As linhas de cada parte. As do Mako que só mudam o visual dele ficam de fora.
fn rows_of(section: usize) -> &'static [Row] {
    match SECTIONS[section.min(SECTIONS.len() - 1)].0 {
        Section::General => &[
            Row::Accent,
            Row::Wallpaper,
            Row::Blur,
            Row::Flag(Flag::DynamicFov),
            Row::Flag(Flag::FriendNotices),
            Row::FriendsKey,
        ],
        Section::Hud => &[Row::Guides, Row::Snap, Row::ResetLayout],
        Section::Import => &[],
        section => section_rows(section),
    }
}

const PREVIEW_PAD: f32 = 7.0;
const PREVIEW_LABEL: f32 = 12.0;

fn hud_size(id: &str, mods: &Mods, frame: &HudFrame) -> Option<(f32, f32)> {
    let sample = HudFrame {
        sample: true,
        ..*frame
    };
    hud_mods::element_size(id, &mods.config, &sample)
}

/// O tamanho do mod na prévia e o quanto ele pode crescer: os do HUD ficam no tamanho do jogo.
fn preview_of(id: &str, mods: &Mods, frame: &HudFrame) -> Option<((f32, f32), f32)> {
    let hud = hud_size(id, mods, frame).map(|size| {
        let scale = mods.config.placement(id).map_or(1.0, |place| place.scale);
        (size, scale)
    });
    let most = if id == mako_mods::HIT_COLOUR {
        1.3
    } else {
        1.0
    };
    hud.or_else(|| mod_preview::size(id).map(|size| (size, most)))
}

/// A prévia ao lado das opções, ou em cima quando a janela é estreita ou o mod é largo demais.
fn split_preview(whole: Rect, (w, h): (f32, f32), most: f32) -> (Option<Rect>, Rect) {
    let fits = |room: (f32, f32)| (room.0 / (w * most)).min(room.1 / (h * most));
    let side = (whole.w * 0.33).min(150.0);
    let strip = (whole.h * 0.34).clamp(50.0, 84.0);
    let pad = PREVIEW_PAD * 2.0;
    let beside = fits((side - pad, whole.h - pad - PREVIEW_LABEL));
    let above = fits((whole.w - pad, strip - pad));
    if whole.w >= 380.0 && beside >= above.min(1.0) {
        let x = whole.x + side + 8.0;
        let list = area(x, whole.y, whole.w - side - 8.0, whole.h);
        return (Some(area(whole.x, whole.y, side, whole.h)), list);
    }
    let y = whole.y + strip + 6.0;
    let list = area(whole.x, y, whole.w, whole.h - strip - 6.0);
    (Some(area(whole.x, whole.y, whole.w - 2.0, strip)), list)
}

fn icon_of(id: &str) -> &'static [u8] {
    match id {
        mako_mods::CUSTOM_SKY => art::WEATHER_CHANGER,
        mako_mods::EMOTES => art::EMOTES,
        mako_mods::FPS => art::FPS,
        mako_mods::CPS => art::CPS,
        mako_mods::PING => art::PING,
        mako_mods::KEYSTROKES => art::KEYSTROKES,
        mako_mods::ARMOR_STATUS => art::ARMOR_STATUS,
        mako_mods::POTION_STATUS => art::POTION_EFFECTS,
        mako_mods::DIRECTION => art::DIRECTION,
        mako_mods::COORDINATES => art::COORDINATES,
        mako_mods::SPEEDOMETER => art::SPEEDOMETER,
        mako_mods::REACH => art::REACH,
        mako_mods::COMBO => art::COMBO,
        mako_mods::HIT_DELAY => art::HIT_DELAY,
        mako_mods::CLOCK => art::CLOCK,
        mako_mods::SERVER_ADDRESS => art::SERVER_ADDRESS,
        mako_mods::PACK_DISPLAY => art::PACK_DISPLAY,
        mako_mods::SCOREBOARD => art::SCOREBOARD,
        mako_mods::BOSS_BAR => art::BOSS_BARS,
        mako_mods::TITLES => art::HUD,
        mako_mods::TOGGLE_SPRINT => art::TOGGLE_SPRINT,
        mako_mods::TOGGLE_SNEAK => art::TOGGLE_SNEAK,
        mako_mods::HURT_CAM => art::NO_HURT_CAM,
        mako_mods::CUSTOM_CROSSHAIR => art::CROSSHAIR,
        mako_mods::ZOOM => art::ZOOM,
        mako_mods::FOV_CHANGER => art::PERSPECTIVE,
        mako_mods::FULLBRIGHT => art::FULLBRIGHT,
        mako_mods::TIME_CHANGER | mako_mods::TNT_COUNTDOWN => art::TIME_CHANGER,
        mako_mods::WEATHER_CHANGER => art::WEATHER_CHANGER,
        mako_mods::PARTICLE_CHANGER => art::PARTICLES,
        mako_mods::BLOCK_OUTLINE => art::BLOCK_OVERLAY,
        mako_mods::HIT_COLOUR => art::HIT_COLOR,
        mako_mods::NAMETAG | mako_mods::NICK_HIDER => art::NAMETAGS,
        mako_mods::ITEM_PHYSICS => art::FLAT_ITEMS,
        mako_mods::TAB_LIST => art::TAB,
        mako_mods::CENTERED_INVENTORY => art::CENTERED_INVENTORY,
        mako_mods::LOW_FIRE => art::OVERLAY,
        mako_mods::GLINT_COLOR => art::VISUAL,
        mako_mods::LOW_HEALTH => art::VIGNETTE,
        mako_mods::OLD_ANIMATIONS => art::OLD_ANIMATIONS,
        mako_mods::MOTION_BLUR => art::MOTION_BLUR,
        mako_mods::CHAT => art::CHAT,
        mako_mods::SOUND_FILTER => art::SOUND_FILTER,
        mako_mods::NO_SCROLL => art::NO_SCROLL,
        mako_mods::MUSIC => art::MUSIC,
        mako_mods::REPLAY => art::REPLAY,
        mako_mods::HELD_ITEM => art::HELD_ITEM,
        mako_mods::HEIGHT_LIMIT => art::HEIGHT_LIMIT,
        mako_mods::MUSH_BEDWARS => art::MUSH_BEDWARS,
        mako_mods::MUSH_OVERLAY => art::SCOREBOARD,
        mako_mods::CAPE_PHYSICS => art::CAPE_PHYSICS,
        mako_mods::FRAME_TIME => art::FRAME_TIME,
        mako_mods::SKIN_3D => art::SKIN_3D,
        mako_mods::KILL_EFFECTS => art::KILL_EFFECTS,
        mako_mods::NO_HIT_DELAY => art::NO_HIT_DELAY,
        mako_mods::MINIMAL_BOBBING => art::MINIMAL_BOBBING,
        mako_mods::COLOR_SATURATION => art::COLOR_SATURATION,
        mako_mods::GUI_SCALE => art::HUD,
        mako_mods::BORDERLESS | mako_mods::STRETCHED => art::VISUAL,
        mako_mods::CHAT_HOTKEYS => art::CHAT,
        // Como no Java: Perspective, Waypoints, Hitbox e Item Scale usam o mesmo desenho.
        mako_mods::FREELOOK | mako_mods::WAYPOINTS | mako_mods::HITBOX | mako_mods::VIEW_MODEL => {
            art::PERSPECTIVE
        }
        _ => art::MISC,
    }
}

/// Uma chave por peça da tela, para as animações não se misturarem.
fn key(kind: u64, index: usize) -> u64 {
    kind << 32 | index as u64
}

impl ModMenu {
    fn accent(&self) -> u32 {
        z::accent(self.zetten_accent)
    }

    fn fade(&mut self, kind: u64, index: usize, on: bool) -> f32 {
        self.fades.get(key(kind, index), on)
    }

    /// Uma chave de ligar: mais devagar, e passa um pouco do lugar antes de parar.
    fn switch(&mut self, kind: u64, index: usize, on: bool) -> f32 {
        let target = if on { 1.0 } else { 0.0 };
        self.fades
            .to(key(kind, index), target, z::NORMAL, z::Curve::Back)
    }

    fn focus_ring(&self, ui: &mut Ui, r: Rect, radius: f32, hit: Hit) {
        if self.is_focused(hit) {
            z::outline(ui, r, radius, 1.0, self.accent());
        }
    }

    /// Uma etiqueta que escolhe entre telas ou ordens (`Button.Style.GHOST` com `activeWhen`).
    fn zetten_choice(
        &mut self,
        ui: &mut Ui,
        r: Rect,
        hit: Hit,
        active: bool,
        (label, icon): (&str, &'static [u8]),
    ) {
        let hover = self.is_hovered(hit);
        let place = (r.x as usize) << 12 | r.y as usize;
        let t = self.fade(1, place, hover);
        let look = z::Button {
            label,
            icon: Some(icon),
            style: z::Style::Ghost,
            active,
            accent: self.accent(),
        };
        z::button(ui, r, &look, t);
        self.focus_ring(ui, r, z::RADIUS, hit);
        self.push(r, hit);
    }

    fn zetten_button(
        &mut self,
        ui: &mut Ui,
        r: Rect,
        hit: Hit,
        style: z::Style,
        (label, icon): (&str, Option<&'static [u8]>),
    ) {
        // A posição vira a chave: os botões não se movem dentro de uma tela.
        let hover = self.is_hovered(hit);
        let place = (r.x as usize) << 12 | r.y as usize;
        let t = self.fade(1, place, hover);
        let down = hover && self.pressed == Some(hit);
        let down = if down { 1.0 } else { 0.0 };
        // Apertado, o botão encolhe um pouco.
        let inset = 0.8
            * self
                .fades
                .to(key(12, place), down, z::PRESS, z::Curve::Cubic);
        let shown = area(
            r.x + inset,
            r.y + inset,
            r.w - inset * 2.0,
            r.h - inset * 2.0,
        );
        let look = z::Button {
            label,
            icon,
            style,
            active: false,
            accent: self.accent(),
        };
        z::button(ui, shown, &look, t);
        self.focus_ring(ui, r, z::RADIUS, hit);
        self.push(r, hit);
    }

    pub(super) fn draw_zetten_panel(
        &mut self,
        ui: &mut Ui,
        (w, h): (f32, f32),
        mods: &Mods,
        frame: &HudFrame,
        gui_scale: f32,
    ) -> Option<HealthPreview> {
        self.zetten_accent = mods.config.accent & 0xff_ffff;
        let now = Instant::now();
        self.fades.tick(now);
        if self.page == Page::Locker {
            self.draw_wardrobe(ui, (w, h), gui_scale, now);
            return None;
        }
        let intro = self.window_in.shown(0, now, z::SLOW, z::Curve::Quart);
        self.push(Rect::new(0.0, 0.0, w, h), Hit::Backdrop);
        let dim = z::with_alpha(0x08_0808, (89.0 * intro) as u32);
        ui.rect(0.0, 0.0, w, h, z::argb(dim), 0.0);
        let window = ui.vertex_count();
        let (pw, ph) = ((w - 24.0).min(600.0), (h - 24.0).min(360.0));
        let p = area(((w - pw) / 2.0).round(), ((h - ph) / 2.0).round(), pw, ph);
        z::shadow(ui, p, z::RADIUS_LG, 8.0, 0xa000_0000);
        z::rounded(ui, p, z::RADIUS_LG, z::PANEL);
        self.push(p, Hit::Card(usize::MAX));
        self.draw_zetten_sidebar(ui, p);
        z::outline(ui, p, z::RADIUS_LG, 0.5, 0x30ff_ffff);

        let content = area(p.x + SIDEBAR + 12.0, p.y, p.w - SIDEBAR - 24.0, p.h);
        let place = match self.page {
            Page::Mods if self.profiles.open => 1,
            Page::Mods => 8 + self.filter as u64,
            Page::Mod(i) => 1 << 8 | i as u64,
            _ => 1 << 16 | self.section as u64,
        };
        if self.view_place != place {
            self.view_place = place;
            // As linhas de uma página não herdam o estado das da outra.
            self.fades
                .retain(|key| !matches!(key >> 32, 1 | 6 | 7 | 8 | 12 | 13));
        }
        let view = self.view_in.shown(place, now, z::NORMAL, z::Curve::Cubic);
        let start = ui.vertex_count();
        let mut preview = None;
        match self.page {
            Page::Mods if self.profiles.open => self.draw_zetten_profiles(ui, content, mods),
            Page::Mods => self.draw_zetten_mods(ui, content, mods),
            Page::Mod(i) => {
                preview = self.draw_zetten_mod(ui, content, i, mods, frame, gui_scale);
            }
            _ => self.draw_zetten_settings(ui, content, mods),
        }
        self.set_clip(ui, None);
        ui.shift_since(start, (1.0 - view) * 10.0, 0.0);
        ui.fade_since(start, view);
        self.frame_rect = p;
        if let Some(picker) = self.picker {
            let start = ui.vertex_count();
            self.draw_picker(ui, picker, (w, h));
            self.picker_in.play(ui, start, 0);
        } else {
            self.picker_in.clear();
        }
        ui.shift_since(window, 0.0, (1.0 - intro) * 10.0);
        ui.fade_since(window, intro);
        preview
    }

    /// A tela de cosméticos ocupa a janela toda, sem a barra lateral, como no Java.
    fn draw_wardrobe(&mut self, ui: &mut Ui, (w, h): (f32, f32), gui_scale: f32, now: Instant) {
        let intro = self.window_in.shown(1, now, z::SLOW, z::Curve::Quart);
        self.push(Rect::new(0.0, 0.0, w, h), Hit::Backdrop);
        let dim = z::with_alpha(0x08_0808, (89.0 * intro) as u32);
        ui.rect(0.0, 0.0, w, h, z::argb(dim), 0.0);
        let window = ui.vertex_count();
        let menu = ui.scale();
        let mouse = (self.cursor.0 / menu, self.cursor.1 / menu);
        let accent = self.accent();
        let ready = self.locker_pictures;
        let wardrobe = self
            .wardrobe
            .get_or_insert_with(|| Box::new(super::cosmetics::Wardrobe::new()));
        wardrobe.set_pictures(ready);
        wardrobe.set_account(&self.account);
        if wardrobe.account_open() {
            wardrobe.draw_account(ui, (w, h), mouse, accent);
            self.stage_doll = None;
            ui.shift_since(window, 0.0, (1.0 - intro) * 10.0);
            ui.fade_since(window, intro);
            return;
        }
        let doll = wardrobe.draw(ui, (w, h), mouse, (accent, &self.player_name), intro);
        self.stage_doll = Some(doll.scaled(menu / gui_scale));
        ui.shift_since(window, 0.0, (1.0 - intro) * 10.0);
        ui.fade_since(window, intro);
    }

    fn draw_zetten_sidebar(&mut self, ui: &mut Ui, p: Rect) {
        const FILL: u32 = 0xff0c_0c0c;
        let side = area(p.x, p.y, SIDEBAR, p.h);
        // Só os cantos da esquerda são redondos: a metade direita é tapada com um retângulo reto.
        ui.set_clip(Some((side.x, side.y, SIDEBAR / 2.0, side.h)));
        z::rounded(ui, side, z::RADIUS_LG, FILL);
        ui.set_clip(None);
        let half = area(p.x + SIDEBAR / 2.0, p.y, SIDEBAR / 2.0, p.h);
        z::rounded(ui, half, 0.0, FILL);
        z::rounded(ui, area(p.x + SIDEBAR, p.y, 1.0, p.h), 0.0, z::BORDER);

        let accent = self.accent();
        z::logo(ui, p.x + 10.0, p.y + 11.0, 20.0);
        let white = z::argb(z::TEXT);
        ui.label((p.x + 36.0, p.y + 13.0), "ZETTEN", 1.0, 1.3, white);
        let small = z::argb(accent);
        ui.label((p.x + 36.0, p.y + 23.0), "CLIENT", 0.75, 1.6, small);

        let full = self.only.is_none();
        let x = p.x + 8.0;
        let mut y = p.y + 46.0;
        let grid = matches!(self.page, Page::Mods | Page::Mod(_)) && !self.profiles.open;
        let settings = self.page == Page::Settings;
        let speed = settings && self.section == PERFORMANCE;
        self.nav(ui, (x, y), "Mods", art::MODS, grid, Some(Hit::TabMods));
        if full {
            y += NAV_STEP;
            let hit = Some(Hit::TabLocker);
            self.nav(ui, (x, y), "Cosméticos", art::COSMETICS, false, hit);
            y += NAV_STEP;
            let hit = Some(Hit::Section(PERFORMANCE));
            self.nav(ui, (x, y), "Desempenho", art::PERFORMANCE, speed, hit);
            y += NAV_STEP;
            let hit = Some(Hit::Profile(ProfileHit::Chip));
            let open = self.profiles.open;
            self.nav(ui, (x, y), "Perfis", art::PROFILES, open, hit);
            let y = p.y + p.h - 70.0;
            let hit = Some(Hit::Section(0));
            let active = settings && !speed;
            self.nav(ui, (x, y), "Configurações", art::SETTINGS, active, hit);
        }
        self.zetten_button(
            ui,
            area(x, p.y + p.h - 46.0, 108.0, 20.0),
            Hit::EditHud,
            z::Style::Primary,
            ("Editar HUD", Some(art::EDIT)),
        );
        let now = jiff::Zoned::now().strftime("%d/%m  ·  %H:%M").to_string();
        let middle = p.x + SIDEBAR / 2.0;
        z::text_centered(ui, middle, p.y + p.h - 18.0, &now, z::TEXT_FAINT);
    }

    /// Um lugar da barra lateral. Sem `hit` ele ainda não existe nesta edição e fica apagado.
    fn nav(
        &mut self,
        ui: &mut Ui,
        (x, y): (f32, f32),
        label: &str,
        icon: &'static [u8],
        active: bool,
        hit: Option<Hit>,
    ) {
        let r = area(x, y, 108.0, NAV_H);
        let over = hit.is_some_and(|hit| self.is_hovered(hit));
        let hover = self.fade(2, y as usize, over);
        let on = self.fade(10, y as usize, active);
        if on > 0.0 {
            let part = |alpha: f32| (alpha * on) as u32;
            z::rounded(ui, r, 6.0, z::with_alpha(0x1e_1e22, part(255.0)));
            z::outline(ui, r, 6.0, 0.5, z::with_alpha(0xff_ffff, part(36.0)));
            let tall = 8.0 * on;
            let mark = area(x + 1.0, y + (NAV_H - tall) / 2.0, 2.0, tall);
            z::rounded(ui, mark, 1.0, self.accent());
        }
        if hover > 0.0 && !active {
            let glow = z::with_alpha(0xff_ffff, (hover * 12.0) as u32);
            z::rounded(ui, r, 6.0, glow);
        }
        let ink = match hit {
            None => 0xff44_4444,
            Some(_) => z::lerp(z::TEXT_MUTED, z::TEXT, hover.max(on)),
        };
        z::icon(ui, icon, x + 9.0, y + (NAV_H - 10.0) / 2.0, 10.0, ink);
        z::text(ui, x + 26.0, y + NAV_H / 2.0 - 4.0, label, ink);
        if let Some(hit) = hit {
            self.focus_ring(ui, r, 6.0, hit);
            self.push(r, hit);
        } else {
            let soon = "breve";
            let w = ui.label_width(soon, 0.75, 0.0);
            let at = (x + 104.0 - w, y + NAV_H / 2.0 - 3.0);
            z::text_scaled(ui, at, soon, 0.75, z::TEXT_FAINT);
        }
    }

    fn zetten_title(ui: &mut Ui, c: Rect, title: &str, subtitle: &str) {
        z::text_scaled(ui, (c.x, c.y + 14.0), title, 1.25, z::TEXT);
        z::text(ui, c.x, c.y + 27.0, subtitle, z::TEXT_FAINT);
    }

    fn pills(&mut self, ui: &mut Ui, c: Rect, pills: &[(Hit, &'static str, &'static [u8], bool)]) {
        const H: f32 = 15.0;
        const GAP: f32 = 4.0;
        let widths: Vec<f32> = pills
            .iter()
            .map(|(_, label, ..)| z::width(ui, label) + 26.0)
            .collect();
        let total = widths.iter().sum::<f32>() + GAP * (pills.len() as f32 - 1.0);
        let named = total <= c.w;
        let accent = self.accent();
        let mut x = c.x;
        for (i, (&(hit, label, icon, active), &full)) in pills.iter().zip(&widths).enumerate() {
            let r = area(x, c.y + 38.0, if named { full } else { 22.0 }, H);
            let over = self.is_hovered(hit);
            // Mods e Configurações têm cada um os seus filtros.
            let slot = i + if self.page == Page::Mods { 0 } else { 16 };
            let hover = self.fade(3, slot, over);
            let on = self.fade(11, slot, active);
            let bg = z::lerp(z::lerp(0xff18_181b, 0xff22_2226, hover), accent, on);
            let ink = z::lerp(z::TEXT_MUTED, z::TEXT, hover);
            let ink = z::lerp(ink, z::on_accent(accent), on);
            z::rounded(ui, r, H / 2.0, bg);
            z::icon(ui, icon, r.x + 7.0, r.y + 3.5, 8.0, ink);
            if named {
                z::text(ui, r.x + 18.0, r.y + 3.5, label, ink);
            }
            self.push(r, hit);
            x += r.w + GAP;
        }
    }

    fn zetten_scrollbar(&self, ui: &mut Ui, track: Rect, scroll: SmoothScroll, content: f32) {
        if scroll.max() <= 0.0 || content <= 0.0 {
            return;
        }
        let span = (track.h * (content - scroll.max()) / content).max(18.0);
        let y = track.y + (track.h - span) * (scroll.offset() / scroll.max()).clamp(0.0, 1.0);
        let thumb = area(track.x, y, 2.5, span);
        z::rounded(ui, thumb, 1.25, z::with_alpha(z::TEXT, 0x66));
    }

    /// `TextField` do Java: `text` já escrito, ou a dica apagada.
    fn text_box(
        &mut self,
        ui: &mut Ui,
        r: Rect,
        hit: Hit,
        icon: Option<&'static [u8]>,
        (text, hint, focused): (&str, &str, bool),
    ) {
        z::rounded(ui, r, z::RADIUS, z::SURFACE);
        let edge = if focused {
            z::with_alpha(self.accent(), 0xcc)
        } else {
            z::BORDER
        };
        z::outline(ui, r, z::RADIUS, 0.5, edge);
        let ty = r.y + r.h / 2.0 - 4.0;
        let left = if let Some(png) = icon {
            z::icon(
                ui,
                png,
                r.x + 6.0,
                r.y + (r.h - 9.0) / 2.0,
                9.0,
                z::TEXT_FAINT,
            );
            r.x + 19.0
        } else {
            r.x + 7.0
        };
        let room = r.x + r.w - 7.0 - left;
        // Texto comprido: mostra o fim, que é onde se escreve.
        let mut shown = text;
        while z::width(ui, shown) > room {
            let next = shown.chars().next().map_or(0, char::len_utf8);
            if next == 0 {
                break;
            }
            shown = &shown[next..];
        }
        let end = left + z::text(ui, left, ty, shown, z::TEXT);
        if text.is_empty() {
            let hint = z::ellipsize(ui, hint, room);
            z::text(ui, left, ty, &hint, z::TEXT_FAINT);
        }
        let millis = self.opened_at.elapsed().as_millis();
        if focused && (millis / 500).is_multiple_of(2) {
            let caret = area(end + 0.5, r.y + (r.h - 10.0) / 2.0, 1.0, 10.0);
            z::rounded(ui, caret, 0.0, self.accent());
        }
        self.push(r, hit);
    }

    fn draw_zetten_mods(&mut self, ui: &mut Ui, c: Rect, mods: &Mods) {
        let offered = || BUILTIN.iter().filter(|info| self.offers(info.id));
        let total = offered().count();
        let on = offered().filter(|info| mods.active(info.id)).count();
        let word = if total == 1 { "mod" } else { "mods" };
        let state = if on == 1 { "ligado" } else { "ligados" };
        let subtitle = format!("{total} {word} · {on} {state}");
        Self::zetten_title(ui, c, "Mods", &subtitle);

        let w = (c.w * 0.5).clamp(80.0, 150.0);
        let search = area(c.x + c.w - w, c.y + 12.0, w, 18.0);
        let typed = self.search_text.clone();
        let look = (typed.as_str(), "Buscar mods...", !typed.is_empty());
        self.text_box(ui, search, Hit::Search, Some(art::SEARCH), look);

        let pills = PILLS.map(|(i, label, icon)| {
            let icon = if i == 1 && self.filter == 1 {
                art::HEART_FILL
            } else {
                icon
            };
            (Hit::FilterChip(i), label, icon, self.filter == i)
        });
        self.pills(ui, c, &pills);

        self.visible.clear();
        let filter = FILTERS[self.filter.min(FILTERS.len() - 1)].0;
        for (i, info) in BUILTIN.iter().enumerate() {
            if self.offers(info.id) && matches(info, filter, &self.query, mods) {
                self.visible.push(i);
            }
        }
        self.visible
            .sort_by_key(|&i| !mods.config.favorite(BUILTIN[i].id));
        if self.visible.is_empty() {
            let middle = c.x + c.w / 2.0;
            let text = "Nenhum mod encontrado";
            z::text_centered(ui, middle, c.y + 102.0, text, z::TEXT_FAINT);
        }

        let list = area(c.x - 5.0, c.y + 57.0, c.w + 9.0, c.h - 67.0);
        const PAD: f32 = 5.0;
        self.columns = (((c.w + TILE_GAP) / 107.0).floor() as usize).clamp(2, 6);
        let columns = self.columns as f32;
        let tile_w = (c.w - TILE_GAP * (columns - 1.0)) / columns;
        let lines = self.visible.len().div_ceil(self.columns) as f32;
        let content = PAD * 2.0 + lines * (TILE_H + TILE_GAP) - TILE_GAP;
        self.grid_view = list.h;
        self.grid_scroll.set_max(content - list.h);
        let offset = self.grid_scroll.offset();
        self.set_clip(ui, Some(list));
        for (n, index) in self.visible.clone().into_iter().enumerate() {
            let line = (n / self.columns) as f32;
            let y = list.y + PAD + line * (TILE_H + TILE_GAP) - offset;
            if y > list.y + list.h || y + TILE_H < list.y {
                continue;
            }
            let x = c.x + (n % self.columns) as f32 * (tile_w + TILE_GAP);
            self.draw_tile(ui, area(x, y, tile_w, TILE_H), index, mods);
        }
        self.set_clip(ui, None);
        let track = area(list.x + list.w - 2.5, list.y, 2.5, list.h);
        self.zetten_scrollbar(ui, track, self.grid_scroll, content);
    }

    fn draw_tile(&mut self, ui: &mut Ui, r: Rect, index: usize, mods: &Mods) {
        const RADIUS: f32 = 10.0;
        let info = &BUILTIN[index];
        let start = ui.vertex_count();
        let locked = mods.reason(info.id).is_some();
        let over = self.hovered.and_then(help_target) == Some(Help::Mod(index));
        let hover = self.fade(4, index, over);
        let on = self.switch(5, index, mods.active(info.id)).clamp(0.0, 1.0);
        let accent = self.accent();
        let home = r;
        let r = Rect {
            y: r.y - hover,
            ..r
        };
        z::shadow(ui, r, RADIUS, 5.0, 0x7000_0000);
        // O bloco inteiro na cor da barra e, por cima, a parte de cima com a cor dela.
        let bar = z::lerp(z::lerp(0xff23_2327, 0xff2a_2a2f, hover), accent, on);
        z::rounded(ui, r, RADIUS, bar);
        let top = z::lerp(0xff16_1618, 0xff1e_1e22, hover);
        z::rounded(ui, area(r.x, r.y, r.w, r.h - TILE_BAR), RADIUS, top);
        let square = area(r.x, r.y + RADIUS, r.w, r.h - TILE_BAR - RADIUS);
        z::rounded(ui, square, 0.0, top);
        let idle = z::lerp(0x1fff_ffff, 0x40ff_ffff, hover);
        let edge = z::lerp(idle, z::with_alpha(accent, 0x99), on);
        z::outline(ui, r, RADIUS, 0.5, edge);

        let ink = z::lerp(0xffb8_b8b8, 0xffff_ffff, hover.max(on));
        let middle = r.y + (r.h - TILE_BAR) / 2.0;
        let at = (r.x + r.w / 2.0 - 11.0, middle - 11.0);
        z::icon(ui, icon_of(info.id), at.0, at.1, 22.0, ink);

        let name_ink = z::lerp(z::TEXT, z::on_accent(accent), on);
        let room = r.w - 26.0;
        let scale = (room / z::width(ui, info.name)).clamp(0.8, 1.0);
        let name = z::ellipsize(ui, info.name, room / scale);
        let at = (r.x + 8.0, r.y + r.h - 14.0 + 4.0 * (1.0 - scale));
        z::text_scaled(ui, at, &name, scale, name_ink);
        let favorite = mods.config.favorite(info.id);
        let png = if favorite {
            art::HEART_FILL
        } else {
            art::HEART
        };
        let soft = z::with_alpha(name_ink, if favorite { 0xff } else { 0x80 });
        let at = (r.x + r.w - 15.0, r.y + r.h - 14.0);
        z::icon(ui, png, at.0, at.1, 8.0, soft);
        if hover > 0.0 {
            let lit = self.is_hovered(Hit::Gear(index));
            let base = if lit { z::TEXT } else { z::TEXT_MUTED };
            let ink = z::with_alpha(base, (hover * 255.0) as u32);
            z::icon(ui, art::SETTINGS, r.x + r.w - 16.5, r.y + 7.5, 9.0, ink);
        }
        if locked {
            ui.fade_since(start, 0.45);
        }
        self.focus_ring(ui, r, RADIUS, Hit::Toggle(index));
        self.push(home, Hit::Toggle(index));
        let gear = area(r.x + r.w - 20.0, r.y + 4.0, 16.0, 16.0);
        self.push(gear, Hit::Gear(index));
        let heart = area(r.x + r.w - 18.0, r.y + r.h - 17.0, 14.0, 14.0);
        self.push(heart, Hit::Favorite(index));
    }

    fn draw_zetten_mod(
        &mut self,
        ui: &mut Ui,
        c: Rect,
        index: usize,
        mods: &Mods,
        frame: &HudFrame,
        gui_scale: f32,
    ) -> Option<HealthPreview> {
        let info = &BUILTIN[index];
        let back = area(c.x, c.y + 11.0, 20.0, 20.0);
        let style = z::Style::Secondary;
        self.zetten_button(ui, back, Hit::Back, style, ("", Some(art::BACK)));
        z::text_scaled(ui, (c.x + 28.0, c.y + 14.0), info.name, 1.25, z::TEXT);
        let (detail, ink) = match mods.reason(info.id) {
            _ if self.capture.is_some() => ("Aperte uma tecla. ESC cancela.", self.accent()),
            Some(reason) => (reason, z::DANGER),
            None => (info.description, z::TEXT_FAINT),
        };
        let detail = z::ellipsize(ui, detail, c.w - 28.0 - 100.0);
        z::text(ui, c.x + 28.0, c.y + 27.0, &detail, ink);
        let reset = area(c.x + c.w - 92.0, c.y + 12.0, 62.0, 18.0);
        let look = ("Resetar", Some(art::RESET));
        self.zetten_button(ui, reset, Hit::ResetMod(index), style, look);
        let hit = Hit::Toggle(index);
        let on = self.switch(5, index, mods.active(info.id));
        let over = self.is_hovered(hit);
        let hover = self.fade(6, usize::MAX >> 40, over);
        let at = (c.x + c.w - 22.0, c.y + 16.0);
        z::toggle(ui, at.0, at.1, on, hover, self.accent());
        self.push(area(at.0, at.1, z::TOGGLE_W, z::TOGGLE_H), hit);

        let top = c.y + 40.0;
        let whole = area(c.x, top, c.w, c.y + c.h - 10.0 - top);
        let shown = preview_of(info.id, mods, frame);
        let (well, list) = match shown {
            Some((size, most)) => split_preview(whole, size, most),
            None => (None, whole),
        };
        let items: Vec<Item> = Self::mod_items(info)
            .into_iter()
            .filter(|item| match item {
                Item::Section(_) => false,
                // A cor da barra só existe com a barra na tela.
                Item::Setting(slot) if info.settings[*slot].key == "bar_color" => {
                    mods.config.flag(info.id, "show_progress")
                }
                _ => true,
            })
            .collect();
        let tall = |item: &Item| match item {
            Item::Replays => ACTION_H,
            _ => SETTING_H,
        };
        let content = items
            .iter()
            .map(|item| tall(item) + SETTING_GAP)
            .sum::<f32>()
            - SETTING_GAP;
        self.list_scroll.set_max(content - list.h);
        let mut next = list.y - self.list_scroll.offset();
        self.set_clip(ui, Some(list));
        for (n, item) in items.into_iter().enumerate() {
            let (y, h) = (next, tall(&item));
            next += h + SETTING_GAP;
            if y + h < list.y || y > list.y + list.h {
                continue;
            }
            let row = area(list.x, y, list.w - 6.0, h);
            match item {
                Item::Replays => self.action_row(
                    ui,
                    row,
                    n,
                    (
                        z::icons::REPLAY,
                        "Seus replays",
                        "Assistir, guardar e apagar",
                    ),
                    ("Abrir", Hit::Replays),
                ),
                Item::Setting(slot) => self.draw_zetten_setting(ui, row, index, slot, mods),
                Item::Scale => {
                    self.row_back(ui, row, n, "Tamanho", None);
                    let scale = mods.config.placement(info.id).map_or(1.0, |p| p.scale);
                    let text = format!("{:.0}%", scale * 100.0);
                    let target = SliderTarget::Scale(index);
                    let value = self.slider_value(target, mods);
                    self.number(ui, row, target, value, &text);
                }
                Item::ChatText(slot) => {
                    let label = format!("Mensagem {}", slot + 1);
                    self.row_back(ui, row, n, &label, None);
                    let editing = self
                        .nick_edit
                        .as_ref()
                        .filter(|_| self.chat_slot == Some(slot))
                        .map(|field| field.text());
                    let focused = editing.is_some();
                    let text = editing.unwrap_or_else(|| mods.config.chat_text(slot).to_owned());
                    let field = area(row.x + row.w - 116.0, row.y + 3.0, 110.0, 16.0);
                    let look = (text.as_str(), "Ex.: /lobby", focused);
                    self.text_box(ui, field, Hit::ChatField(slot), None, look);
                }
                Item::NickText => {
                    self.row_back(ui, row, n, "Apelido", None);
                    let editing = self.nick_edit.as_ref().map(|field| field.text());
                    let focused = editing.is_some();
                    let text =
                        editing.unwrap_or_else(|| codes_to_ampersand(mods.config.nick_text()));
                    let field = area(row.x + row.w - 116.0, row.y + 3.0, 110.0, 16.0);
                    let look = (text.as_str(), "Ex.: &cZett", focused);
                    self.text_box(ui, field, Hit::NickField, None, look);
                }
                Item::Section(_) => {}
            }
        }
        self.set_clip(ui, None);
        let track = area(list.x + list.w - 2.5, list.y, 2.5, list.h);
        self.zetten_scrollbar(ui, track, self.list_scroll, content);

        if let (Some(well), Some((size, most))) = (well, shown) {
            self.draw_preview(ui, well, index, (size, most), mods, frame, gui_scale);
        }
        None
    }

    /// O mod como ele aparece no jogo, no tamanho escolhido, sobre uma foto do panorama.
    #[allow(clippy::too_many_arguments)]
    fn draw_preview(
        &mut self,
        ui: &mut Ui,
        well: Rect,
        index: usize,
        (size, most): ((f32, f32), f32),
        mods: &Mods,
        frame: &HudFrame,
        gui_scale: f32,
    ) {
        let id = BUILTIN[index].id;
        z::rounded(ui, well, z::RADIUS, z::SURFACE_ACTIVE);
        let inside = area(well.x + 2.0, well.y + 2.0, well.w - 4.0, well.h - 4.0);
        let corner = z::RADIUS - 2.0;
        match self.scenery {
            Some(aspect) => {
                let Rect { x, y, w, h } = inside;
                ui.rounded_image(x, y, w, h, aspect, [1.0; 4], corner);
            }
            None => {
                let sky = (z::argb(0xff5b_7ea6), z::argb(0xff9f_b4c4));
                ui.gradient_rect((inside.x, inside.y, inside.w, inside.h), sky, corner);
            }
        }
        let name = z::width(ui, "Prévia") + 8.0;
        let label = if well.h > 100.0 || size.0 * most > well.w - (name + 10.0) * 2.0 {
            PREVIEW_LABEL
        } else {
            0.0
        };
        let room = area(
            well.x + PREVIEW_PAD,
            well.y + PREVIEW_PAD + label,
            well.w - PREVIEW_PAD * 2.0,
            well.h - PREVIEW_PAD * 2.0 - label,
        );
        let base = ui.scale();
        let fit = (room.w / size.0).min(room.h / size.1).min(most);
        let step = base * fit;
        let at = |from: f32, side: f32, part: f32| {
            ((from + (side - part * fit) / 2.0) * base).round() / step
        };
        let origin = (at(room.x, room.w, size.0), at(room.y, room.h, size.1));
        if id == mako_mods::HIT_COLOUR {
            let corner = (origin.0 * fit, origin.1 * fit);
            self.draw_hit_preview(ui, corner, fit, base / gui_scale, mods);
            self.preview_tag(ui, well, name);
            return;
        }
        ui.set_scale(step);
        let mut doll = None;
        if hud_size(id, mods, frame).is_some() {
            let sample = HudFrame {
                sample: true,
                ..*frame
            };
            ui.swap_mc_font();
            hud_mods::paint(ui, id, &mods.config, &sample, origin, size);
            ui.swap_mc_font();
            doll = doll_spot(id, origin, size, ui.scale() / gui_scale);
        } else {
            mod_preview::paint(ui, id, mods, frame, origin);
        }
        ui.set_scale(base);
        if let Some(spot) = doll {
            self.dolls.push(spot);
            ui.split_for_models();
        }
        self.preview_tag(ui, well, name);
    }

    fn preview_tag(&self, ui: &mut Ui, well: Rect, width: f32) {
        let tag = area(well.x + 5.0, well.y + 5.0, width, 12.0);
        z::rounded(ui, tag, 3.0, 0xd008_0808);
        z::text(ui, tag.x + 4.0, tag.y + 2.0, "Prévia", z::TEXT);
    }

    /// A sombra no chão e o nome de cada um; os personagens entram por cima disto.
    fn draw_hit_preview(
        &mut self,
        ui: &mut Ui,
        (x, y): (f32, f32),
        fit: f32,
        factor: f32,
        mods: &Mods,
    ) {
        for (middle, label) in HitPreview::MIDDLES.into_iter().zip(["Normal", "Dano"]) {
            let middle = x + middle * fit;
            let floor = y + HitPreview::FLOOR * fit;
            for (half, alpha) in [(21.0, 0x3000_0000), (16.0, 0x4000_0000)] {
                let (w, h) = (half * 2.0 * fit, half * 0.42 * fit);
                let shadow = area(middle - w / 2.0, floor - h / 2.0, w, h);
                z::rounded(ui, shadow, h / 2.0, alpha);
            }
            let w = z::width(ui, label) + 8.0;
            let tag = area(middle - w / 2.0, floor + 7.0 * fit, w, 12.0);
            z::rounded(ui, tag, 3.0, 0xd008_0808);
            z::text(ui, tag.x + 4.0, tag.y + 2.0, label, z::TEXT);
        }
        self.hit_preview = Some(HitPreview::new((x, y), fit, factor, mods));
        ui.split_for_models();
    }

    /// O fundo e o nome de uma linha de opção; devolve o quanto o mouse já acendeu.
    fn row_back(&mut self, ui: &mut Ui, r: Rect, n: usize, label: &str, hint: Option<&str>) {
        let over = r.contains(self.cursor) && self.clip.is_none_or(|c| c.contains(self.cursor));
        let hover = self.fade(7, n, over);
        let bg = z::lerp(z::SURFACE, z::SURFACE_HOVER, hover);
        z::rounded(ui, r, z::RADIUS, bg);
        let end = r.x + 8.0 + z::text(ui, r.x + 8.0, r.y + 7.0, label, z::TEXT);
        if let Some(hint) = hint.filter(|hint| !hint.is_empty()) {
            // A dica só aparece quando cabe inteira antes do controle.
            let room = r.x + r.w - 190.0 - (end + 10.0);
            if ui.label_width(hint, 0.85, 0.0) <= room {
                let at = (end + 10.0, r.y + 7.8);
                z::text_scaled(ui, at, hint, 0.85, z::TEXT_FAINT);
            }
        }
    }

    /// Título, descrição e um botão à direita (`ActionRow`).
    fn action_row(
        &mut self,
        ui: &mut Ui,
        r: Rect,
        n: usize,
        (icon, title, hint): (&'static [u8], &str, &str),
        (label, hit): (&str, Hit),
    ) {
        let over = r.contains(self.cursor) && self.clip.is_none_or(|c| c.contains(self.cursor));
        let hover = self.fade(7, n, over);
        let bg = z::lerp(z::SURFACE, z::SURFACE_HOVER, hover * 0.6);
        z::rounded(ui, r, z::RADIUS, bg);
        z::icon(ui, icon, r.x + 8.0, r.y + 10.0, 10.0, z::TEXT_MUTED);
        let bw = z::width(ui, label) + 16.0;
        let room = (r.w - 34.0 - bw - 6.0).round();
        for (text, down, ink) in [(title, 5.0, z::TEXT), (hint, 17.0, z::TEXT_FAINT)] {
            let text = z::ellipsize(ui, text, room);
            let at = ((r.x + 24.0).round(), (r.y + down).round());
            z::text(ui, at.0, at.1, &text, ink);
        }
        let button = area(r.x + r.w - bw - 6.0, r.y + 6.0, bw, r.h - 12.0);
        let bg = if self.is_hovered(hit) {
            z::lerp(z::SURFACE_ACTIVE, self.accent(), 0.2)
        } else {
            z::SURFACE_ACTIVE
        };
        z::rounded(ui, button, z::RADIUS_SM, bg);
        let at = ((button.x + 8.0).round(), (r.y + 11.0).round());
        z::text(ui, at.0, at.1, label, z::TEXT);
        self.focus_ring(ui, button, z::RADIUS_SM, hit);
        self.push(button, hit);
    }

    fn switch_row(&mut self, ui: &mut Ui, r: Rect, n: usize, hit: Hit, on: bool) {
        let over = self.is_hovered(hit);
        let hover = self.fade(6, n, over);
        let t = self.switch(8, n, on);
        let at = (r.x + r.w - 28.0, r.y + (r.h - z::TOGGLE_H) / 2.0);
        z::toggle(ui, at.0, at.1, t, hover, self.accent());
        self.focus_ring(ui, r, z::RADIUS, hit);
        self.push(r, hit);
    }

    fn number(&mut self, ui: &mut Ui, r: Rect, target: SliderTarget, value: f32, text: &str) {
        let accent = self.accent();
        let hit = Hit::Slider(target);
        let track = area(r.x + r.w - 126.0, r.y + r.h / 2.0 - 1.5, 86.0, 3.0);
        z::rounded(ui, track, 1.5, 0xff2c_2c2c);
        let slot = match target {
            SliderTarget::Range(_, slot) => slot,
            SliderTarget::Scale(_) => 1 << 8,
            _ => 1 << 12 | r.y as usize,
        };
        let value = value.clamp(0.0, 1.0);
        let value = self
            .fades
            .to(key(13, slot), value, z::FAST, z::Curve::Cubic);
        let filled = track.w * value;
        z::rounded(ui, Rect { w: filled, ..track }, 1.5, accent);
        let knob = area(track.x + filled - 4.0, track.y - 2.5, 8.0, 8.0);
        z::rounded(ui, knob, 4.0, accent);
        let dot = area(knob.x + 2.0, knob.y + 2.0, 4.0, 4.0);
        z::rounded(ui, dot, 2.0, z::on_accent(accent));
        let text = z::ellipsize(ui, text, 34.0);
        z::text_right(ui, r.x + r.w - 6.0, r.y + 7.0, &text, z::TEXT_MUTED);
        self.focus_ring(ui, r, z::RADIUS, hit);
        self.push(area(track.x, r.y, track.w, r.h), hit);
    }

    fn choice(&mut self, ui: &mut Ui, r: Rect, (back, next): (Hit, Hit), value: &str) {
        let w = (z::width(ui, value) + 26.0).clamp(70.0, r.w * 0.55);
        let b = area(r.x + r.w - w - 6.0, r.y + 4.0, w, 14.0);
        z::rounded(ui, b, z::RADIUS_SM, 0xff22_2222);
        let left = area(b.x, b.y, 13.0, b.h);
        let right = area(b.x + 13.0, b.y, b.w - 13.0, b.h);
        for (part, hit, mark, x) in [
            (left, back, "<", b.x + 4.0),
            (right, next, ">", b.x + b.w - 9.0),
        ] {
            let ink = if self.is_hovered(hit) {
                z::TEXT
            } else {
                z::TEXT_MUTED
            };
            z::text(ui, x, b.y + 3.0, mark, ink);
            self.focus_ring(ui, part, z::RADIUS_SM, hit);
            self.push(part, hit);
        }
        let value = z::ellipsize(ui, value, b.w - 26.0);
        z::text_centered(ui, b.x + b.w / 2.0, b.y + 3.0, &value, z::TEXT);
    }

    fn color(&mut self, ui: &mut Ui, r: Rect, target: ColorTarget, color: u32) {
        let swatch = area(r.x + r.w - 22.0, r.y + 5.0, 14.0, 12.0);
        self.swatch(ui, swatch, target, color);
        let hex = format!("#{:06X}", color >> 8);
        z::text_right(ui, swatch.x - 6.0, r.y + 7.0, &hex, z::TEXT_MUTED);
    }

    fn draw_zetten_setting(
        &mut self,
        ui: &mut Ui,
        r: Rect,
        index: usize,
        slot: usize,
        mods: &Mods,
    ) {
        let info = &BUILTIN[index];
        let def = &info.settings[slot];
        self.row_back(ui, r, slot, def.label, None);
        match def.kind {
            SettingKind::Toggle { .. } => {
                let on = mods.config.flag(info.id, def.key);
                self.switch_row(ui, r, slot, Hit::Setting(index, slot, 1), on);
            }
            SettingKind::Choice { .. } => {
                let hits = (Hit::Setting(index, slot, -1), Hit::Setting(index, slot, 1));
                self.choice(ui, r, hits, &setting_text(info, slot, mods));
            }
            SettingKind::Range { .. } => {
                let target = SliderTarget::Range(index, slot);
                let value = self.slider_value(target, mods);
                self.number(ui, r, target, value, &setting_text(info, slot, mods));
            }
            SettingKind::Key { .. } => {
                let bind = mods.config.key(info.id, def.key);
                self.zetten_key_chip(ui, r, (index, slot), bind);
            }
            SettingKind::Color { .. } => {
                let value = mods.config.color(info.id, def.key);
                self.color(ui, r, ColorTarget::Mod(index, slot), value);
            }
        }
    }

    fn draw_zetten_settings(&mut self, ui: &mut Ui, c: Rect, mods: &Mods) {
        let speed = self.section == PERFORMANCE;
        let top = if speed {
            Self::zetten_title(ui, c, "Desempenho", "Mais FPS ou mais beleza");
            c.y + 44.0
        } else {
            Self::zetten_title(ui, c, "Configurações", "Menu, HUD, chat e privacidade");
            let parts =
                PARTS.map(|(i, label, icon)| (Hit::Section(i), label, icon, self.section == i));
            self.pills(ui, c, &parts);
            c.y + 62.0
        };
        let list = area(c.x, top, c.w, c.y + c.h - 10.0 - top);
        let rows = rows_of(self.section);
        let step = SETTING_H + SETTING_GAP;
        let content = rows.len() as f32 * step - SETTING_GAP;
        self.list_scroll.set_max(content - list.h);
        let offset = self.list_scroll.offset();
        self.set_clip(ui, Some(list));
        for (n, &row) in rows.iter().enumerate() {
            let y = list.y + n as f32 * step - offset;
            if y + SETTING_H < list.y || y > list.y + list.h {
                continue;
            }
            // Cada parte tem as suas chaves: a animação de uma não passa para a outra.
            let n = self.section << 8 | n;
            self.draw_zetten_row(ui, area(list.x, y, list.w - 6.0, SETTING_H), n, row, mods);
        }
        self.set_clip(ui, None);
        let track = area(list.x + list.w - 2.5, list.y, 2.5, list.h);
        self.zetten_scrollbar(ui, track, self.list_scroll, content);
    }

    /// A tecla de um ajuste; clicada, espera a nova.
    fn zetten_key_chip(
        &mut self,
        ui: &mut Ui,
        r: Rect,
        (index, slot): (usize, usize),
        bind: mako_mods::KeyBind,
    ) {
        let waiting = self
            .capture
            .is_some_and(|(i, s, _)| i == index && s == slot);
        let label = if waiting {
            "Pressione...".to_string()
        } else {
            bind_label(bind)
        };
        // Os nomes como o Java mostra.
        let sides = [("Left ", "Esq."), ("Right ", "Dir.")];
        let named = label.split(" + ").map(|key| {
            let side = sides
                .iter()
                .find_map(|(side, name)| Some((key.strip_prefix(side)?, name)));
            match side {
                Some((key @ ("Shift" | "Alt"), side)) => format!("{key} {side}"),
                Some(("Ctrl" | "Control", side)) => format!("Ctrl {side}"),
                _ => key.to_string(),
            }
        });
        let named = named.collect::<Vec<_>>().join(" + ");
        let label = pt(&named);
        let w = (z::width(ui, &label) + 14.0).max(54.0);
        let b = area(r.x + r.w - w - 6.0, r.y + 4.0, w, 14.0);
        z::rounded(ui, b, z::RADIUS_SM, 0xff22_2222);
        if waiting {
            z::outline(ui, b, z::RADIUS_SM, 0.5, self.accent());
        }
        z::text_centered(ui, b.x + b.w / 2.0, b.y + 3.0, &label, z::TEXT);
        self.push(b, Hit::KeyChip(index, slot));
    }

    fn draw_zetten_row(&mut self, ui: &mut Ui, r: Rect, n: usize, row: Row, mods: &Mods) {
        let (label, hint) = row.text();
        let n = 1 << 16 | n;
        self.row_back(ui, r, n, &pt(label), Some(&pt(hint)));
        let editor = mods.config.hud_editor;
        match row {
            Row::Accent => {
                let value = (mods.config.accent & 0xff_ffff) << 8 | 0xff;
                self.color(ui, r, ColorTarget::Accent, value);
            }
            Row::Wallpaper => {
                let panorama = mods.config.wallpaper == Wallpaper::Panorama;
                let (name, other) = if panorama {
                    ("Panorama", Wallpaper::Off)
                } else {
                    ("Escuro", Wallpaper::Panorama)
                };
                let hit = Hit::WallpaperMode(other);
                self.choice(ui, r, (hit, hit), name);
            }
            Row::Blur => self.switch_row(ui, r, n, Hit::EditorBlur, editor.blur),
            Row::FriendsKey => {
                let bind = self.game.friends_key;
                self.zetten_key_chip(ui, r, (super::FRIENDS_KEY, 0), bind);
            }
            Row::Guides => self.switch_row(ui, r, n, Hit::EditorGuides, editor.guides),
            Row::Snap => self.switch_row(ui, r, n, Hit::EditorSnap, editor.snap),
            Row::Flag(flag) => {
                let on = flag.get(&self.game);
                self.switch_row(ui, r, n, Hit::Flag(flag), on);
            }
            Row::Slider(slider) => {
                let target = SliderTarget::Game(slider);
                let value = self.slider_value(target, mods);
                let text = label_value(self.game.label(slider));
                self.number(ui, r, target, value, &pt(&text));
            }
            Row::Cycle(cycle) => {
                let value = cycle.value(&self.game);
                let hits = (Hit::Cycle(cycle, -1), Hit::Cycle(cycle, 1));
                self.choice(ui, r, hits, &pt(&value));
            }
            Row::Preset => {
                let active = self.game.performance_preset();
                let mut right = r.x + r.w - 6.0;
                for preset in PerformancePreset::ALL.into_iter().rev() {
                    let label = pt(preset.label());
                    let w = z::width(ui, &label) + 14.0;
                    let b = area(right - w, r.y + 4.0, w, 14.0);
                    let hit = Hit::PerfPreset(preset);
                    let accent = self.accent();
                    let (bg, ink) = match (active == Some(preset), self.is_hovered(hit)) {
                        (true, _) => (accent, z::on_accent(accent)),
                        (false, true) => (0xff2c_2c2c, z::TEXT),
                        (false, false) => (0xff22_2222, z::TEXT_MUTED),
                    };
                    z::rounded(ui, b, z::RADIUS_SM, bg);
                    z::text(ui, b.x + 7.0, b.y + 3.0, &label, ink);
                    self.push(b, hit);
                    right = b.x - 4.0;
                }
            }
            Row::ResetLayout => {
                let b = area(r.x + r.w - 68.0, r.y + 3.0, 62.0, 16.0);
                let look = ("Resetar", Some(art::RESET));
                self.zetten_button(ui, b, Hit::ResetLayout, z::Style::Danger, look);
            }
            _ => {}
        }
    }

    /// As linhas do editor do HUD atrás das peças: a cada 20 px, e o meio mais forte.
    pub(super) fn draw_zetten_grid(ui: &mut Ui) {
        let (w, h) = ui.size();
        let faint = z::argb(0x0cff_ffff);
        let mut at = 20.0;
        while at < w.max(h) {
            if at < w {
                ui.rect(at, 0.0, 1.0, h, faint, 0.0);
            }
            if at < h {
                ui.rect(0.0, at, w, 1.0, faint, 0.0);
            }
            at += 20.0;
        }
        let strong = z::argb(0x18ff_ffff);
        ui.rect((w / 2.0).floor(), 0.0, 1.0, h, strong, 0.0);
        ui.rect(0.0, (h / 2.0).floor(), w, 1.0, strong, 0.0);
    }

    pub(super) fn draw_zetten_hub(&mut self, ui: &mut Ui, size: (f32, f32), mods: &Mods) {
        self.zetten_accent = mods.config.accent & 0xff_ffff;
        self.fades.tick(Instant::now());
        // Saindo do editor, a janela de mods entra de novo.
        self.window_in.clear();
        self.view_in.clear();
        for (rect, hit) in hub_buttons(size) {
            let (style, look) = match hit {
                Hit::EditorMods => (z::Style::Secondary, ("Mods", Some(art::MODS))),
                Hit::ResetLayout => (z::Style::Secondary, ("Restaurar tudo", Some(art::RESET))),
                _ => (z::Style::Primary, ("Concluído", Some(art::CHECK))),
            };
            z::shadow(ui, rect, z::RADIUS, 6.0, 0x8000_0000);
            self.zetten_button(ui, rect, hit, style, look);
        }
        let hint = if self.elements.is_empty() {
            "Ligue um mod da tela em Mods para ele aparecer aqui"
        } else {
            "Arraste para mover · cantos ou roda do mouse mudam o tamanho · botão direito restaura"
        };
        let middle = size.0 / 2.0;
        let y = 34.0;
        z::text_centered(ui, middle + 0.6, y + 0.6, hint, 0x9900_0000);
        z::text_centered(ui, middle, y, hint, 0xccff_ffff);
    }
}

/// Os botões de cima do editor do HUD.
pub(super) fn hub_buttons((w, _): (f32, f32)) -> [(Rect, Hit); 3] {
    const W: f32 = 88.0;
    const GAP: f32 = 6.0;
    let x = ((w - W * 3.0 - GAP * 2.0) / 2.0).round();
    let at = |n: f32| area(x + n * (W + GAP), 10.0, W, 18.0);
    [
        (at(0.0), Hit::EditorMods),
        (at(1.0), Hit::ResetLayout),
        (at(2.0), Hit::Close),
    ]
}

/// A lista de perfis desenha com o que `profiles.rs` guarda.
pub(super) struct ProfilesView {
    pub names: Vec<String>,
    pub active: usize,
    /// O nome que está sendo escrito; `true` quando é uma troca de nome.
    pub edit: Option<(String, bool)>,
    pub confirm: bool,
    /// Um aviso curto, e se é erro.
    pub message: Option<(String, bool)>,
    /// O servidor em que o jogador está, e se este perfil já é o dele.
    pub server: Option<(String, bool)>,
    /// A aba "Nuvem", quando é ela que está aberta.
    pub cloud: Option<CloudView>,
    /// A aba "Públicos", quando é ela que está aberta.
    pub public: Option<PublicView>,
}

pub(super) struct CloudView {
    /// O nome, quando foi salvo e se espera o segundo clique para apagar; `None` enquanto a lista não chega.
    pub entries: Option<Vec<(String, String, bool)>>,
    pub busy: bool,
}

pub(super) struct PublicView {
    /// `None` enquanto a lista não chega.
    pub entries: Option<Vec<mako_auth::PublicProfile>>,
    pub newest: bool,
    pub busy: bool,
    pub code: String,
}

impl ModMenu {
    fn draw_zetten_profiles(&mut self, ui: &mut Ui, c: Rect, mods: &Mods) {
        let Some(view) = self.profiles_view(mods) else {
            return;
        };
        let subtitle = "Cada perfil guarda os seus mods e as opções deles";
        Self::zetten_title(ui, c, "Perfis", subtitle);
        let tab = match (&view.cloud, &view.public) {
            (Some(_), _) => Tab::Cloud,
            (None, Some(_)) => Tab::Public,
            (None, None) => Tab::Own,
        };
        let wide = (c.w - 8.0) / 3.0;
        for (n, (this, label, icon)) in [
            (Tab::Own, "Meus perfis", art::PROFILES),
            (Tab::Cloud, "Nuvem", art::ARROW_UP),
            (Tab::Public, "Públicos", art::MULTIPLAYER),
        ]
        .into_iter()
        .enumerate()
        {
            let r = area(c.x + n as f32 * (wide + 4.0), c.y + 40.0, wide, 16.0);
            let hit = Hit::Profile(ProfileHit::Tab(this));
            self.zetten_choice(ui, r, hit, tab == this, (label, icon));
        }
        let top = c.y + 62.0;
        if let Some(cloud) = &view.cloud {
            let active = view.names.get(view.active).map_or("", String::as_str);
            self.draw_cloud_profiles(ui, c, top, cloud, active, view.message.as_ref());
            return;
        }
        if let Some(public) = &view.public {
            self.draw_public_profiles(ui, c, top, public, view.message.as_ref());
            return;
        }
        let field = area(c.x, top, c.w - 78.0, 20.0);
        let renaming = view.edit.as_ref().is_some_and(|(_, rename)| *rename);
        let text = view.edit.as_ref().map_or("", |(text, _)| text.as_str());
        let editing = view.edit.is_some();
        let hint = if renaming { "Novo nome" } else { "Novo perfil" };
        let hit = Hit::Profile(if editing {
            ProfileHit::Name
        } else {
            ProfileHit::New
        });
        self.text_box(ui, field, hit, None, (text, hint, editing));
        let hit = Hit::Profile(if editing {
            ProfileHit::Save
        } else {
            ProfileHit::New
        });
        let look = if renaming {
            ("Salvar", Some(art::CHECK))
        } else {
            ("Criar", Some(art::PLUS))
        };
        let create = area(c.x + c.w - 72.0, top, 72.0, 20.0);
        self.zetten_button(ui, create, hit, z::Style::Primary, look);

        let bottom = c.y + c.h - 10.0;
        let foot = if view.server.is_some() { 46.0 } else { 22.0 };
        let list = area(c.x, top + 28.0, c.w, bottom - foot - 16.0 - top - 28.0);
        let step = LIST_ITEM_H + SETTING_GAP;
        let content = view.names.len() as f32 * step - SETTING_GAP;
        self.list_scroll.set_max(content - list.h);
        let offset = self.list_scroll.offset();
        self.set_clip(ui, Some(list));
        for (i, name) in view.names.iter().enumerate() {
            let r = area(
                list.x,
                list.y + i as f32 * step - offset,
                list.w - 6.0,
                LIST_ITEM_H,
            );
            self.draw_profile_item(ui, r, i, name, &view);
        }
        self.set_clip(ui, None);
        let track = area(list.x + list.w - 2.5, list.y, 2.5, list.h);
        self.zetten_scrollbar(ui, track, self.list_scroll, content);

        if let Some((text, danger)) = &view.message {
            let ink = if *danger { z::DANGER } else { z::TEXT_MUTED };
            let text = z::ellipsize(ui, &pt(text), c.w);
            z::text(ui, c.x, bottom - foot - 11.0, &text, ink);
        }
        let half = (c.w - 6.0) / 2.0;
        let y = bottom - foot + 2.0;
        for (n, (action, label)) in [
            (ProfileHit::CopyCode, "Copiar código"),
            (ProfileHit::PasteCode, "Colar código"),
        ]
        .into_iter()
        .enumerate()
        {
            let b = area(c.x + n as f32 * (half + 6.0), y, half, 20.0);
            let style = z::Style::Secondary;
            self.zetten_button(ui, b, Hit::Profile(action), style, (label, None));
        }
        if let Some((server, used)) = &view.server {
            let label = if *used {
                format!("Usado em {server}")
            } else {
                format!("Usar sempre em {server}")
            };
            let icon = if *used { art::CHECK } else { art::MULTIPLAYER };
            let b = area(c.x, y + 24.0, c.w, 20.0);
            let hit = Hit::Profile(ProfileHit::Server);
            self.zetten_button(ui, b, hit, z::Style::Secondary, (&label, Some(icon)));
        }
    }

    /// A aba "Nuvem": salvar o perfil em uso e a lista do que está na conta.
    fn draw_cloud_profiles(
        &mut self,
        ui: &mut Ui,
        c: Rect,
        top: f32,
        view: &CloudView,
        active: &str,
        message: Option<&(String, bool)>,
    ) {
        self.want_cloud_profiles();
        let save = area(c.x, top, c.w, 30.0);
        z::rounded(ui, save, z::RADIUS, z::SURFACE);
        let ink = z::TEXT_MUTED;
        z::icon(ui, art::ARROW_UP, save.x + 8.0, save.y + 10.0, 10.0, ink);
        let room = save.w - 34.0 - 66.0;
        let title = format!("Salvar \"{}\" na nuvem", pt(active));
        let title = z::ellipsize(ui, &title, room);
        z::text(ui, save.x + 24.0, save.y + 5.0, &title, z::TEXT);
        let hint = "Mods, HUD e opções. Abre em qualquer PC, no Java e no Rust.";
        let hint = z::ellipsize(ui, hint, room);
        z::text(ui, save.x + 24.0, save.y + 17.0, &hint, z::TEXT_FAINT);
        let button = area(save.x + save.w - 66.0, save.y + 6.0, 60.0, 18.0);
        let hit = Hit::Profile(ProfileHit::CloudSave);
        self.zetten_button(ui, button, hit, z::Style::Primary, ("Salvar", None));

        let bottom = c.y + c.h - 10.0;
        let list = area(c.x, top + 38.0, c.w, bottom - 14.0 - top - 38.0);
        let entries = view.entries.as_deref().unwrap_or_default();
        let step = LIST_ITEM_H + SETTING_GAP;
        let content = (entries.len() as f32 * step - SETTING_GAP).max(0.0);
        self.list_scroll.set_max(content - list.h);
        let offset = self.list_scroll.offset();
        self.set_clip(ui, Some(list));
        for (i, (name, saved, asks)) in entries.iter().enumerate() {
            let y = list.y + i as f32 * step - offset;
            if y + LIST_ITEM_H < list.y || y > list.y + list.h {
                continue;
            }
            let r = area(list.x, y, list.w - 6.0, LIST_ITEM_H);
            let hit = Hit::Profile(ProfileHit::CloudPick(i));
            let bin = Hit::Profile(ProfileHit::CloudDelete(i));
            let over = self.is_hovered(hit);
            let hover = self.fade(9, 64 + i, over);
            let bg = z::lerp(z::SURFACE, z::SURFACE_HOVER, hover);
            z::rounded(ui, r, z::RADIUS, bg);
            let ink = if over { z::TEXT } else { z::TEXT_MUTED };
            z::icon(ui, art::ARROW_DOWN, r.x + 8.0, r.y + 8.0, 10.0, ink);
            let (detail, ink) = if *asks {
                ("Clique de novo para apagar".to_owned(), z::DANGER)
            } else {
                (format!("Salvo em {saved}"), z::TEXT_FAINT)
            };
            let room = r.w - 62.0 - z::width(ui, &detail);
            z::text_right(ui, r.x + r.w - 30.0, r.y + 9.0, &detail, ink);
            let title = z::ellipsize(ui, name, room);
            z::text(ui, r.x + 24.0, r.y + 9.0, &title, z::TEXT);
            self.push(r, hit);
            let lit = self.is_hovered(bin) || *asks;
            let ink = if lit { z::DANGER } else { z::TEXT_FAINT };
            z::icon(ui, art::TRASH, r.x + r.w - 20.0, r.y + 8.0, 10.0, ink);
            self.push(area(r.x + r.w - 24.0, r.y + 4.0, 18.0, 18.0), bin);
        }
        self.set_clip(ui, None);
        let track = area(list.x + list.w - 2.5, list.y, 2.5, list.h);
        self.zetten_scrollbar(ui, track, self.list_scroll, content);
        let (text, danger) = match message {
            _ if view.busy => ("Conectando à nuvem...".to_owned(), false),
            Some((text, danger)) => (pt(text).into_owned(), *danger),
            None if entries.is_empty() => ("Nada salvo na nuvem ainda.".to_owned(), false),
            None => ("Clique num perfil para baixar e usar.".to_owned(), false),
        };
        let ink = if danger { z::DANGER } else { z::TEXT_MUTED };
        let text = z::ellipsize(ui, &text, c.w);
        z::text(ui, c.x, bottom - 8.0, &text, ink);
    }

    /// A aba "Públicos": um código, a ordem e a lista de todo mundo.
    fn draw_public_profiles(
        &mut self,
        ui: &mut Ui,
        c: Rect,
        top: f32,
        view: &PublicView,
        message: Option<&(String, bool)>,
    ) {
        self.want_public_profiles();
        let field = area(c.x, top, c.w - 78.0, 20.0);
        let look = (view.code.as_str(), "Código do perfil (ex.: ZX7K2P)", true);
        let name = Hit::Profile(ProfileHit::Name);
        self.text_box(ui, field, name, Some(art::SEARCH), look);
        let button = area(c.x + c.w - 72.0, top, 72.0, 20.0);
        let look = ("Usar", Some(art::ARROW_DOWN));
        let hit = Hit::Profile(ProfileHit::UseCode);
        self.zetten_button(ui, button, hit, z::Style::Primary, look);
        let half = (c.w - 4.0) / 2.0;
        for (n, (newest, label, icon)) in [
            (false, "Mais usados", art::PVP),
            (true, "Mais novos", art::TIME_CHANGER),
        ]
        .into_iter()
        .enumerate()
        {
            let r = area(c.x + n as f32 * (half + 4.0), top + 26.0, half, 16.0);
            let hit = Hit::Profile(ProfileHit::Newest(newest));
            self.zetten_choice(ui, r, hit, view.newest == newest, (label, icon));
        }
        let bottom = c.y + c.h - 10.0;
        let list = area(c.x, top + 48.0, c.w, bottom - 14.0 - top - 48.0);
        let entries = view.entries.as_deref().unwrap_or_default();
        let step = LIST_ITEM_H + SETTING_GAP;
        let content = (entries.len() as f32 * step - SETTING_GAP).max(0.0);
        self.list_scroll.set_max(content - list.h);
        let offset = self.list_scroll.offset();
        self.set_clip(ui, Some(list));
        for (i, entry) in entries.iter().enumerate() {
            let y = list.y + i as f32 * step - offset;
            if y + LIST_ITEM_H < list.y || y > list.y + list.h {
                continue;
            }
            let r = area(list.x, y, list.w - 6.0, LIST_ITEM_H);
            let hit = Hit::Profile(ProfileHit::PublicPick(i));
            let over = self.is_hovered(hit);
            let hover = self.fade(9, 64 + i, over);
            let bg = z::lerp(z::SURFACE, z::SURFACE_HOVER, hover);
            z::rounded(ui, r, z::RADIUS, bg);
            let ink = if over { z::TEXT } else { z::TEXT_MUTED };
            z::icon(ui, art::PROFILES, r.x + 8.0, r.y + 8.0, 10.0, ink);
            let detail = format!("{} · {} usos · {}", entry.author, entry.uses, entry.code);
            let detail = z::ellipsize(ui, &detail, r.w * 0.55);
            let room = r.w - 40.0 - z::width(ui, &detail);
            z::text_right(ui, r.x + r.w - 8.0, r.y + 9.0, &detail, z::TEXT_FAINT);
            let title = z::ellipsize(ui, &entry.title, room);
            z::text(ui, r.x + 24.0, r.y + 9.0, &title, z::TEXT);
            self.push(r, hit);
        }
        self.set_clip(ui, None);
        let track = area(list.x + list.w - 2.5, list.y, 2.5, list.h);
        self.zetten_scrollbar(ui, track, self.list_scroll, content);
        let (text, danger) = match message {
            _ if view.busy => ("Conectando à nuvem...".to_owned(), false),
            Some((text, danger)) => (pt(text).into_owned(), *danger),
            None if view.entries.as_ref().is_some_and(Vec::is_empty) => {
                ("Nenhum perfil público ainda.".to_owned(), false)
            }
            None => ("Clique num perfil para baixar e usar.".to_owned(), false),
        };
        let ink = if danger { z::DANGER } else { z::TEXT_MUTED };
        let text = z::ellipsize(ui, &text, c.w);
        z::text(ui, c.x, bottom - 8.0, &text, ink);
    }

    fn draw_profile_item(
        &mut self,
        ui: &mut Ui,
        r: Rect,
        i: usize,
        name: &str,
        view: &ProfilesView,
    ) {
        let active = i == view.active;
        let hit = Hit::Profile(ProfileHit::Pick(i));
        let over = self.is_hovered(hit);
        let hover = self.fade(9, i, over);
        let bg = z::lerp(z::SURFACE, z::SURFACE_HOVER, hover);
        z::rounded(ui, r, z::RADIUS, bg);
        if active {
            let edge = z::with_alpha(self.accent(), 0xa0);
            z::outline(ui, r, z::RADIUS, 0.5, edge);
        }
        let ink = if active { z::TEXT } else { z::TEXT_MUTED };
        z::icon(ui, art::PROFILES, r.x + 8.0, r.y + 8.0, 10.0, ink);
        let name = z::ellipsize(ui, &pt(name), r.w - 200.0);
        z::text(ui, r.x + 24.0, r.y + 9.0, &name, z::TEXT);
        self.push(r, hit);
        if !active {
            return;
        }
        let mut right = r.x + r.w - 8.0;
        if view.names.len() > 1 {
            right -= 14.0;
            let hit = Hit::Profile(ProfileHit::Delete);
            let lit = self.is_hovered(hit) || view.confirm;
            let ink = if lit { z::DANGER } else { z::TEXT_FAINT };
            z::icon(ui, art::TRASH, right + 2.0, r.y + 8.0, 10.0, ink);
            self.push(area(right - 1.0, r.y + 4.0, 16.0, 18.0), hit);
        }
        let rename = "Renomear";
        let wide = z::width(ui, rename);
        right -= wide + 6.0;
        let hit = Hit::Profile(ProfileHit::Rename);
        let ink = if self.is_hovered(hit) {
            z::TEXT
        } else {
            z::TEXT_FAINT
        };
        z::text(ui, right, r.y + 9.0, rename, ink);
        self.push(area(right - 2.0, r.y + 4.0, wide + 4.0, 18.0), hit);
        let (label, ink) = if view.confirm {
            ("Clique de novo para excluir", z::DANGER)
        } else {
            ("Ativo", z::TEXT_MUTED)
        };
        z::text_right(ui, right - 10.0, r.y + 9.0, label, ink);
    }
}
