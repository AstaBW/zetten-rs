//! O desenho dos mods do Mush, com as mesmas medidas e cores do Java.

use mako_mods::{MUSH_BEDWARS, MUSH_OVERLAY, ModConfig};
use mako_render::rgb;
use mako_world::ItemStack;

use super::{CORNER, HudFrame, Painter, style};
use crate::chat;
use crate::mush::mode::Mode;
use crate::mush::player::{Lookup, Stats};
use crate::mush::stock::Ores;
use crate::mush::{Mush, Row, sample_rows, sort};
use crate::text::{draw_spans, spans_width};
use crate::widgets::Rect;

const GREEN: u32 = 0x5bf29b;
const YELLOW: u32 = 0xffd166;
const RED: u32 = 0xff5a6a;
const GRAY: u32 = 0xaaaaaa;
const DIM: u32 = 0x777777;
const MUTED: u32 = 0x8a8f98;
const WHITE: u32 = 0xffffff;

/// A largura por dentro da borda que o painel já tem.
const PANEL_W: f32 = 124.0;
const PANEL_ROW: f32 = 13.0;
const ROMAN: [&str; 6] = ["", "I", "II", "III", "IV", "V"];
const DIAMOND: u16 = 264;
const EMERALD: u16 = 388;
const FURNACE: u16 = 61;
const CHEST: u16 = 54;
const ENDER_CHEST: u16 = 130;
const TRIPWIRE_HOOK: u16 = 131;
/// Ferro, ouro, diamante e esmeralda.
const DROPS: [u16; 4] = [265, 266, DIAMOND, EMERALD];
const DROPS_X: [f32; 4] = [15.0, 45.0, 73.0, 97.0];
/// Armadura, espada, regeneração, forja e pressa.
const UPGRADES: [u16; 5] = [307, 267, 138, FURNACE, 285];
const REGENERATION: usize = 2;

const ROW: f32 = 12.0;
const TITLE_H: f32 = 15.0;
const HEAD_H: f32 = 11.0;
const PAD: f32 = 5.0;
const GAP: f32 = 8.0;
const FACE: f32 = 8.0;
const DANGER_W: f32 = 21.0;
const MAX_NAME: f32 = 150.0;
const COLUMNS_BEDWARS: [&str; 6] = ["WS", "FKDR", "KDR", "WLR", "WINS", "LOSSES"];
const COLUMNS_DUELS: [&str; 6] = ["WS", "BEST WS", "KDR", "WLR", "WINS", "LOSSES"];

fn clock(seconds: u64) -> String {
    format!("{}:{:02}", seconds / 60, seconds % 60)
}

/// "1.294", como no Brasil.
fn thousands(value: u32) -> String {
    let digits = value.to_string();
    let mut out = String::new();
    for (i, digit) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i).is_multiple_of(3) {
            out.push('.');
        }
        out.push(digit);
    }
    out
}

fn ratio_color(value: f64) -> u32 {
    match value {
        v if v < 1.0 => GRAY,
        v if v < 2.0 => WHITE,
        v if v < 3.0 => 0xffd45a,
        v if v < 5.0 => 0xffaa00,
        v if v < 10.0 => 0xff5555,
        _ => 0xff55ff,
    }
}

fn streak_color(value: u32) -> u32 {
    match value {
        0..5 => GRAY,
        5..15 => WHITE,
        15..30 => 0xffaa00,
        _ => 0xff5555,
    }
}

fn wins_color(value: u32) -> u32 {
    match value {
        0..100 => GRAY,
        100..1000 => WHITE,
        1000..5000 => 0xffaa00,
        _ => 0xff5555,
    }
}

fn danger_level(ratio: f64) -> usize {
    [0.5, 1.5, 3.0, 6.0]
        .iter()
        .filter(|limit| ratio >= **limit)
        .count()
        + 1
}

impl Painter<'_, '_> {
    /// Texto com códigos de cor (§). Devolve a largura.
    fn coded(&mut self, x: f32, y: f32, text: &str, color: u32) -> f32 {
        let spans = chat::legacy(text, rgb(color));
        let width = spans_width(self.font, &spans);
        self.grow(x + width, y + super::TEXT_H);
        if let Some(ui) = self.ui.as_deref_mut() {
            let at = (self.origin.0 + x, self.origin.1 + y);
            draw_spans(self.font, ui, at, &spans, 1.0, true);
        }
        width
    }

    /// Um item em tamanho de texto.
    fn small_item(&mut self, x: f32, y: f32, item: u16) {
        const SIZE: f32 = 0.625;
        let Some(ui) = self.ui.as_deref_mut() else {
            return;
        };
        let base = ui.scale();
        ui.set_scale(base * SIZE);
        let (x, y) = ((self.origin.0 + x) / SIZE, (self.origin.1 + y) / SIZE);
        self.items.draw(ui, x, y, &ItemStack::new(item, 1, 0));
        ui.set_scale(base);
    }

    /// Texto que termina em `right`.
    fn ending(&mut self, right: f32, y: f32, text: &str, color: u32) {
        self.text(right - self.font.width(text), y, text, color);
    }

    fn ore_line(&mut self, place: u16, ores: Ores, fresh: bool, y: f32) {
        self.small_item(2.0, y, place);
        for ((item, x), count) in DROPS.into_iter().zip(DROPS_X).zip(ores) {
            self.small_item(2.0 + x, y, item);
            let color = match count {
                0 => DIM,
                _ if fresh => self.ink,
                _ => GRAY,
            };
            let count = count.min(999).to_string();
            self.text(2.0 + x + 11.0, y + 1.0, &count, color);
        }
    }
}

/// O painel do BedWars.
pub(super) fn bedwars(config: &ModConfig, frame: &HudFrame, p: &mut Painter) -> Option<()> {
    let on = |key: &str| config.flag(MUSH_BEDWARS, key);
    let live = frame.zetten.mush.filter(|mush| mush.in_bedwars());
    if live.is_none() && !frame.sample {
        return None;
    }
    let mut y = 2.0;
    if on("timers") {
        for (generator, item) in [DIAMOND, EMERALD].into_iter().enumerate() {
            let (level, left) = live.map_or((1, Some([192, 553][generator])), |mush| {
                let left = mush.game.seconds_left(generator, mush.now());
                (mush.game.level(generator), left)
            });
            let max = level >= 3;
            p.small_item(2.0, y, item);
            let next = ROMAN[if max { 3 } else { usize::from(level) + 1 }];
            let ink = if max { GRAY } else { p.ink };
            p.text(16.0, y + 1.0, &format!("Nível {next}"), ink);
            let (text, color) = match left {
                _ if max => ("máximo".to_owned(), GRAY),
                None => ("?".to_owned(), DIM),
                Some(left) => {
                    let color = match left {
                        0..=10 => GREEN,
                        11..=30 => YELLOW,
                        _ => p.ink,
                    };
                    (clock(left), color)
                }
            };
            p.ending(PANEL_W, y + 1.0, &text, color);
            y += PANEL_ROW;
        }
    }
    let ores = |real: fn(&Mush) -> Option<Ores>, sample: Ores| live.map_or(Some(sample), real);
    if on("base")
        && let Some(ores) = ores(|mush| mush.stock.drops(), [34, 9, 0, 0])
    {
        let fresh = live.is_none_or(|mush| mush.stock.seeing());
        p.ore_line(FURNACE, ores, fresh, y);
        y += PANEL_ROW;
    }
    if on("chests") {
        if let Some(ores) = ores(|mush| mush.stock.chests(), [48, 12, 3, 0]) {
            p.ore_line(CHEST, ores, true, y);
            y += PANEL_ROW;
        }
        if let Some(ores) = ores(|mush| mush.stock.ender(), [0, 0, 5, 2]) {
            p.ore_line(ENDER_CHEST, ores, true, y);
            y += PANEL_ROW;
        }
    }
    let upgrades = live.map_or([2, 1, 1, 0, 0], |mush| mush.game.upgrades);
    if on("upgrades") && upgrades.iter().any(|level| *level > 0) {
        let mut x = 2.0;
        for (i, (item, level)) in UPGRADES.into_iter().zip(upgrades).enumerate() {
            if level == 0 {
                continue;
            }
            p.small_item(x, y, item);
            let level = if i == REGENERATION {
                ""
            } else {
                ROMAN[usize::from(level.min(5))]
            };
            x += 14.0 + p.text(x + 11.0, y + 1.0, level, p.ink);
        }
        y += PANEL_ROW;
    }
    if on("trap") {
        let armed = live.map_or(1, |mush| mush.game.traps());
        let (text, color) = match armed {
            _ if live.is_some_and(Mush::trap_fired) => ("Armadilha ativada!".to_owned(), RED),
            0 => ("Sem armadilha".to_owned(), DIM),
            1 => ("Armadilha armada".to_owned(), GREEN),
            many => (format!("{many} armadilhas"), GREEN),
        };
        p.small_item(2.0, y, TRIPWIRE_HOOK);
        p.text(16.0, y + 1.0, &text, color);
        y += PANEL_ROW;
    }
    if y <= 2.0 {
        return None;
    }
    p.grow(PANEL_W + 2.0, y);
    Some(())
}

/// Os números de uma linha, na ordem das colunas.
fn values(stats: &Stats, mode: Mode) -> [(String, u32); 6] {
    let two = |value: f64| (format!("{value:.2}"), ratio_color(value));
    let streak = |value: u32| (value.to_string(), streak_color(value));
    [
        streak(stats.winstreak),
        if mode.finals() {
            two(stats.fkdr())
        } else {
            streak(stats.best_winstreak)
        },
        two(stats.kdr()),
        two(stats.wlr()),
        (thousands(stats.wins), wins_color(stats.wins)),
        (thousands(stats.losses), 0xcfd2d6),
    ]
}

/// O que aparece no lugar dos números.
fn waiting(lookup: &Lookup) -> Option<(&'static str, u32)> {
    match lookup {
        Lookup::Found(_) => None,
        Lookup::Loading => Some(("carregando…", GRAY)),
        Lookup::Nick => Some(("NICK (escondido)", 0xff5555)),
        Lookup::Error => Some(("sem conexão", 0x555555)),
    }
}

fn fitting<'a>(font: &crate::font::BitmapFont, text: &'a str, width: f32) -> &'a str {
    let mut end = text.len();
    while end > 0 && font.width(&text[..end]) > width {
        end = text[..end].char_indices().last().map_or(0, |(at, _)| at);
    }
    &text[..end]
}

/// A tabela com os números de quem está na partida.
pub(super) fn overlay(config: &ModConfig, frame: &HudFrame, p: &mut Painter) -> Option<()> {
    let on = |key: &str| config.flag(MUSH_OVERLAY, key);
    let mush = frame.zetten.mush;
    if !frame.sample && !mush.is_some_and(|mush| mush.visible) {
        return None;
    }
    let mode = mush.map_or(crate::mush::mode::BEDWARS, |mush| mush.mode);
    let sample;
    let rows: &[Row] = match mush.map(|mush| mush.rows.as_slice()) {
        Some(rows) if !rows.is_empty() || !frame.sample => rows,
        _ => {
            let mut rows = sample_rows();
            sort(&mut rows, config, mode);
            for row in &mut rows {
                row.team = row.team.take().filter(|_| on("team"));
                row.rival = row.rival.filter(|_| on("rivals"));
            }
            sample = rows;
            &sample
        }
    };
    let columns = if mode.finals() {
        COLUMNS_BEDWARS
    } else {
        COLUMNS_DUELS
    };
    let sorted = match config.choice(MUSH_OVERLAY, "sort") {
        1 => None,
        2 => Some(4),
        3 => Some(0),
        _ if mode.finals() => Some(1),
        _ => Some(2),
    };
    let heading = |i: usize| {
        let mark = if sorted == Some(i) { " ▼" } else { "" };
        format!("{}{mark}", columns[i])
    };
    let font = p.font;
    let coded = |text: &str| spans_width(font, &chat::legacy(text, rgb(WHITE)));
    let score = |row: &Row| row.rival.map(|vs| format!("{}-{}", vs.won, vs.lost));
    let clan = |row: &Row| match &row.lookup {
        Lookup::Found(player) if !player.clan.is_empty() => {
            Some((format!(" [{}]", player.clan), player.clan_color))
        }
        _ => None,
    };
    let stats: Vec<Option<Stats>> = rows
        .iter()
        .map(|row| match &row.lookup {
            Lookup::Found(player) => Some(player.stats(mode)),
            _ => None,
        })
        .collect();

    // As colunas se ajustam ao que há nelas: nível 100+ e nicks longos não encostam no vizinho.
    let mut level_w = font.width("LVL");
    let mut name_w = font.width("JOGADOR");
    let mut widths: [f32; 6] = std::array::from_fn(|i| font.width(&heading(i)));
    let (mut team_w, mut rival_w, mut waiting_w) = (0.0_f32, 0.0_f32, 0.0_f32);
    for (row, stats) in rows.iter().zip(&stats) {
        if let Some(score) = score(row) {
            rival_w = rival_w.max(font.width("VS")).max(font.width(&score));
        }
        if let Some(team) = &row.team {
            team_w = team_w.max(font.width_styled(&team.letter, true) + 4.0);
        }
        let clan = clan(row).map_or(0.0, |(clan, _)| font.width(&clan));
        name_w = name_w.max(font.width(&row.name) + clan);
        if let Some((text, _)) = waiting(&row.lookup) {
            waiting_w = waiting_w.max(font.width(text));
        }
        if let Some(stats) = stats {
            level_w = level_w.max(coded(&stats.level_text));
            for (width, (text, _)) in widths.iter_mut().zip(values(stats, mode)) {
                *width = width.max(font.width(&text));
            }
        }
    }
    let name_w = name_w.min(MAX_NAME);
    let stats_w: f32 = widths.iter().map(|width| width + GAP).sum();
    widths[5] += (waiting_w - stats_w).max(0.0);
    let faces = on("heads");
    let danger = on("danger");
    let left = PAD + 3.0 + if faces { FACE + 3.0 } else { 0.0 };
    let mut inner = left + level_w + GAP + team_w + name_w + GAP;
    inner += if rival_w > 0.0 { rival_w + GAP } else { 0.0 };
    inner += widths.iter().map(|width| width + GAP).sum::<f32>();
    inner += if danger { DANGER_W + GAP } else { 0.0 };
    let count = format!("{} jogadores", rows.len());
    let title = coded("§lZETTEN") + 4.0 + font.width(&format!("MUSH · {}", mode.label));
    let title = title + 20.0 + font.width(&count) + PAD * 2.0;
    let w = (inner - GAP + PAD).max(title).ceil();
    let h = TITLE_H + HEAD_H + rows.len().max(1) as f32 * ROW + PAD;

    let area = |x: f32, y: f32, w: f32, h: f32| Rect { x, y, w, h };
    match style(MUSH_OVERLAY, config).background {
        Some(fill) => p.panel(area(0.0, 0.0, w, h), fill, CORNER),
        None => p.grow(w, h),
    }
    let title = p.coded(PAD + 1.0, 4.0, "§lZETTEN", WHITE);
    let subtitle = format!("MUSH §7· §f{}", mode.label);
    p.coded(PAD + 5.0 + title, 4.0, &subtitle, 0xf2f2f2);
    let loading = rows.iter().filter(|row| row.lookup == Lookup::Loading);
    let right = match loading.count() {
        0 => count,
        n => format!("carregando {n}…"),
    };
    p.ending(w - PAD, 4.0, &right, GRAY);

    let tint = |on: bool| if on { WHITE } else { MUTED };
    let y = TITLE_H;
    let mut x = left;
    p.text(x, y, "LVL", tint(sorted.is_none()));
    x += level_w + GAP;
    p.text(x, y, "JOGADOR", MUTED);
    x += team_w + name_w + GAP;
    if rival_w > 0.0 {
        p.ending(x + rival_w, y, "VS", MUTED);
        x += rival_w + GAP;
    }
    for (i, width) in widths.iter().enumerate() {
        p.text(x, y, &heading(i), tint(sorted == Some(i)));
        x += width + GAP;
    }
    if danger {
        let sword = p.font.width("⚔");
        p.text(x + ((DANGER_W - sword) / 2.0).floor(), y, "⚔", MUTED);
    }
    let top = TITLE_H + HEAD_H;
    p.rect(
        area(PAD, top - 2.0, w - PAD * 2.0, 1.0),
        [1.0, 1.0, 1.0, 0.15],
        0.0,
    );
    if rows.is_empty() {
        p.text(PAD + 3.0, top + 2.0, "Ninguém na partida ainda", MUTED);
        return Some(());
    }
    for (i, (row, stats)) in rows.iter().zip(&stats).enumerate() {
        let y = top + i as f32 * ROW;
        let stripe = match i % 2 {
            _ if row.me => 0.14,
            1 => 0.05,
            _ => 0.0,
        };
        if stripe > 0.0 {
            p.rect(area(0.0, y, w, ROW), [1.0, 1.0, 1.0, stripe], 0.0);
        }
        if let Some(color) = row.team.as_ref().map(|team| team.color).or(row.color) {
            p.rect(area(3.0, y + 1.0, 2.0, ROW - 2.0), rgb(color), 0.0);
        }
        let text_y = y + 2.0;
        if faces && let Some(ui) = p.ui.as_deref_mut() {
            let (x, y) = (p.origin.0 + PAD + 3.0, p.origin.1 + text_y);
            crate::heads::draw_sized(ui, x, y, FACE, row.model, row.face);
        }
        let mut x = left;
        if let Some(stats) = stats {
            p.coded(x, text_y, &stats.level_text, p.ink);
        }
        x += level_w + GAP;
        if let Some(team) = &row.team {
            p.coded(x, text_y, &format!("§l{}", team.letter), team.color);
        }
        x += team_w;
        let clan = clan(row);
        let clan_w = clan.as_ref().map_or(0.0, |(clan, _)| p.font.width(clan));
        let name = fitting(p.font, &row.name, name_w - clan_w);
        let color = match &row.lookup {
            Lookup::Found(player) => player.rank_color,
            _ => 0xb0b0b0,
        };
        let name_end = x + p.text(x, text_y, name, color);
        if let Some((clan, color)) = clan {
            p.text(name_end, text_y, &clan, color);
        }
        x += name_w + GAP;
        if rival_w > 0.0 {
            if let (Some(text), Some(vs)) = (score(row), row.rival) {
                let color = match vs.won.cmp(&vs.lost) {
                    std::cmp::Ordering::Greater => GREEN,
                    std::cmp::Ordering::Less => RED,
                    std::cmp::Ordering::Equal => YELLOW,
                };
                p.ending(x + rival_w, text_y, &text, color);
            }
            x += rival_w + GAP;
        }
        let Some(stats) = stats else {
            if let Some((text, color)) = waiting(&row.lookup) {
                p.text(x, text_y, text, color);
            }
            continue;
        };
        for ((text, color), width) in values(stats, mode).into_iter().zip(widths) {
            p.ending(x + width, text_y, &text, color);
            x += width + GAP;
        }
        if danger {
            const LEVELS: [u32; 5] = [0x5fd068, 0xc8d84a, 0xffc23d, 0xff7a2f, 0xff3b3b];
            let level = danger_level(stats.danger(mode));
            for bar in 0..5 {
                let color = if bar < level {
                    rgb(LEVELS[level - 1])
                } else {
                    [1.0, 1.0, 1.0, 0.2]
                };
                p.rect(area(x + bar as f32 * 4.0, y + 4.0, 3.0, 4.0), color, 0.0);
            }
        }
    }
    Some(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn zetten_numbers_look_like_in_brazil() {
        assert_eq!(thousands(1294), "1.294");
        assert_eq!(thousands(999), "999");
        assert_eq!(thousands(1_234_567), "1.234.567");
        assert_eq!(clock(553), "9:13");
        assert_eq!((danger_level(0.4), danger_level(6.0)), (1, 5));
    }
}
