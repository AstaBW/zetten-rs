use mako_render::{Color, Ui, Weight, rgb};

const WHITE: u32 = 0xf2f2f4;
const SILVER: u32 = 0xf2f2f4;
pub const MARK_ASPECT: f32 = 0.6862;
const MARK_HEIGHT: f32 = 1.45;
const GAP: f32 = 0.5;
const TRACKING: f32 = 0.16;

#[derive(Clone, Copy)]
pub struct Colors {
    pub body: Color,
    pub shade: Color,
    pub word: Color,
}

impl Colors {
    pub fn flat(color: Color) -> Self {
        Self {
            body: color,
            shade: color,
            word: color,
        }
    }
}

impl Default for Colors {
    fn default() -> Self {
        Self {
            body: rgb(WHITE),
            shade: rgb(SILVER),
            word: rgb(SILVER),
        }
    }
}

// A espada e o anel do logo do ZETTEN, com altura 1.
const BLADE: &[(f32, f32)] = &[
    (0.2929, 0.8159),
    (0.2913, 0.7781),
    (0.2900, 0.7400),
    (0.2890, 0.7016),
    (0.2884, 0.6629),
    (0.2882, 0.6239),
    (0.2883, 0.5846),
    (0.2887, 0.5450),
    (0.2895, 0.5051),
    (0.2906, 0.4649),
    (0.2920, 0.4244),
    (0.2938, 0.3836),
    (0.2960, 0.3425),
    (0.2984, 0.3011),
    (0.3013, 0.2594),
    (0.3043, 0.2215),
    (0.3091, 0.1851),
    (0.3158, 0.1504),
    (0.3243, 0.1172),
    (0.3346, 0.0855),
    (0.3468, 0.0554),
    (0.3607, 0.0269),
    (0.3766, 0.0000),
    (0.4268, 0.1757),
    (0.4251, 0.2290),
    (0.4235, 0.2810),
    (0.4222, 0.3319),
    (0.4210, 0.3817),
    (0.4199, 0.4303),
    (0.4191, 0.4778),
    (0.4184, 0.5241),
    (0.4179, 0.5692),
    (0.4176, 0.6132),
    (0.4174, 0.6560),
    (0.4174, 0.6977),
    (0.4176, 0.7383),
    (0.4179, 0.7777),
    (0.4184, 0.8159),
];
const COLLAR: &[(f32, f32)] = &[
    (0.2845, 0.7866),
    (0.4268, 0.7866),
    (0.4268, 0.8368),
    (0.2845, 0.8368),
];
const GUARD: &[(f32, f32)] = &[
    (0.4854, 0.8619),
    (0.4805, 0.8695),
    (0.4663, 0.8766),
    (0.4437, 0.8826),
    (0.4142, 0.8873),
    (0.3799, 0.8902),
    (0.3431, 0.8912),
    (0.3063, 0.8902),
    (0.2720, 0.8873),
    (0.2425, 0.8826),
    (0.2199, 0.8766),
    (0.2057, 0.8695),
    (0.2008, 0.8619),
    (0.2057, 0.8543),
    (0.2199, 0.8473),
    (0.2425, 0.8412),
    (0.2720, 0.8366),
    (0.3063, 0.8336),
    (0.3431, 0.8326),
    (0.3799, 0.8336),
    (0.4142, 0.8366),
    (0.4437, 0.8412),
    (0.4663, 0.8473),
    (0.4805, 0.8543),
];
const GRIP: &[(f32, f32)] = &[
    (0.3054, 0.8870),
    (0.4059, 0.8870),
    (0.4059, 1.0000),
    (0.3054, 1.0000),
];
const RING_RIGHT: &[(f32, f32)] = &[
    (0.4716, 0.1631),
    (0.5002, 0.1762),
    (0.5274, 0.1918),
    (0.5531, 0.2099),
    (0.5771, 0.2302),
    (0.5991, 0.2527),
    (0.6189, 0.2771),
    (0.6364, 0.3032),
    (0.6515, 0.3308),
    (0.6639, 0.3596),
    (0.6737, 0.3895),
    (0.6807, 0.4201),
    (0.6849, 0.4513),
    (0.6862, 0.4827),
    (0.6846, 0.5141),
    (0.6802, 0.5452),
    (0.6729, 0.5757),
    (0.6629, 0.6055),
    (0.6501, 0.6343),
    (0.6348, 0.6617),
    (0.6171, 0.6877),
    (0.5971, 0.7119),
    (0.5749, 0.7341),
    (0.5508, 0.7543),
    (0.5249, 0.7721),
    (0.4983, 0.7296),
    (0.5204, 0.7143),
    (0.5410, 0.6971),
    (0.5599, 0.6781),
    (0.5770, 0.6574),
    (0.5922, 0.6353),
    (0.6052, 0.6119),
    (0.6161, 0.5873),
    (0.6246, 0.5619),
    (0.6308, 0.5358),
    (0.6346, 0.5092),
    (0.6360, 0.4824),
    (0.6349, 0.4556),
    (0.6313, 0.4291),
    (0.6253, 0.4029),
    (0.6170, 0.3774),
    (0.6063, 0.3528),
    (0.5935, 0.3292),
    (0.5785, 0.3070),
    (0.5616, 0.2861),
    (0.5428, 0.2670),
    (0.5224, 0.2496),
    (0.5005, 0.2342),
    (0.4772, 0.2208),
    (0.4528, 0.2096),
];
const RING_LEFT: &[(f32, f32)] = &[
    (0.1512, 0.7656),
    (0.1247, 0.7458),
    (0.1001, 0.7234),
    (0.0779, 0.6988),
    (0.0581, 0.6722),
    (0.0410, 0.6438),
    (0.0267, 0.6139),
    (0.0154, 0.5827),
    (0.0071, 0.5506),
    (0.0020, 0.5178),
    (0.0000, 0.4847),
    (0.0013, 0.4515),
    (0.0057, 0.4186),
    (0.0134, 0.3864),
    (0.0241, 0.3550),
    (0.0377, 0.3247),
    (0.0543, 0.2960),
    (0.0735, 0.2690),
    (0.0953, 0.2439),
    (0.1193, 0.2211),
    (0.1455, 0.2007),
    (0.1735, 0.1829),
    (0.2031, 0.1679),
    (0.2340, 0.1559),
    (0.2659, 0.1469),
    (0.2772, 0.1958),
    (0.2500, 0.2035),
    (0.2236, 0.2138),
    (0.1983, 0.2266),
    (0.1744, 0.2417),
    (0.1521, 0.2592),
    (0.1315, 0.2786),
    (0.1130, 0.3000),
    (0.0965, 0.3231),
    (0.0824, 0.3476),
    (0.0707, 0.3734),
    (0.0616, 0.4002),
    (0.0551, 0.4278),
    (0.0513, 0.4559),
    (0.0502, 0.4842),
    (0.0519, 0.5124),
    (0.0563, 0.5404),
    (0.0633, 0.5678),
    (0.0730, 0.5944),
    (0.0852, 0.6200),
    (0.0998, 0.6442),
    (0.1167, 0.6670),
    (0.1357, 0.6880),
    (0.1566, 0.7070),
    (0.1793, 0.7240),
];

pub fn mark_lockup_height(size: f32) -> f32 {
    (size * MARK_HEIGHT).max(size * mako_render::ui::LINE_HEIGHT)
}

pub fn lockup_size(ui: &mut Ui, size: f32, name: bool) -> (f32, f32) {
    let mark_h = size * MARK_HEIGHT;
    let mut width = mark_h * MARK_ASPECT;
    if name {
        width += size * GAP + wordmark_width(ui, size);
    }
    (width, mark_h.max(ui.line_height(size)))
}

pub fn lockup(ui: &mut Ui, (x, y): (f32, f32), size: f32, name: bool, colors: Colors) -> f32 {
    let mark_h = size * MARK_HEIGHT;
    let line = ui.line_height(size);
    let middle = y + mark_h.max(line) / 2.0;
    let mark_w = mark(ui, (x, middle - mark_h / 2.0), mark_h, colors);
    if !name {
        return mark_w;
    }
    let text_x = x + mark_w + size * GAP;
    let at = Some((text_x, middle - line / 2.0));
    mark_w + size * GAP + wordmark(ui, at, size, colors, "CLIENT")
}

pub fn lockup_store(ui: &mut Ui, (x, y): (f32, f32), size: f32, colors: Colors) -> f32 {
    let mark_h = size * MARK_HEIGHT;
    let line = ui.line_height(size);
    let middle = y + mark_h.max(line) / 2.0;
    let mark_w = mark(ui, (x, middle - mark_h / 2.0), mark_h, colors);
    let text_x = x + mark_w + size * GAP;
    let at = Some((text_x, middle - line / 2.0));
    mark_w + size * GAP + wordmark(ui, at, size, colors, "STORE")
}

fn wordmark_width(ui: &mut Ui, size: f32) -> f32 {
    wordmark(ui, None, size, Colors::default(), "CLIENT")
}

fn wordmark(ui: &mut Ui, at: Option<(f32, f32)>, size: f32, colors: Colors, second: &str) -> f32 {
    let tracking = size * TRACKING;
    let space = ui.text_width(" ", size, Weight::Brand);
    let mut buf = [0u8; 4];
    let mut width = 0.0;
    for (index, (word, color)) in [("ZETTEN", colors.body), (second, colors.word)]
        .into_iter()
        .enumerate()
    {
        if index > 0 {
            width += space + tracking;
        }
        for (i, c) in word.chars().enumerate() {
            if i > 0 {
                width += tracking;
            }
            let glyph = c.encode_utf8(&mut buf);
            if let Some((x, y)) = at {
                ui.text(x + width, y, glyph, size, Weight::Brand, color);
            }
            width += ui.text_width(glyph, size, Weight::Brand);
        }
    }
    width
}

pub fn mark(ui: &mut Ui, (x, y): (f32, f32), height: f32, colors: Colors) -> f32 {
    let scale = ui.scale().max(1.0);
    let step = 1.0 / scale;
    let y = (y * scale).round() / scale;
    for (shape, color) in [
        (BLADE, colors.body),
        (COLLAR, colors.body),
        (GUARD, colors.body),
        (GRIP, colors.body),
        (RING_LEFT, colors.shade),
        (RING_RIGHT, colors.shade),
    ] {
        fill(ui, shape, (x, y), height, step, color);
    }
    height * MARK_ASPECT
}

fn fill(
    ui: &mut Ui,
    shape: &[(f32, f32)],
    (x, y): (f32, f32),
    height: f32,
    step: f32,
    color: Color,
) {
    let rows = (height / step).ceil() as usize;
    let mut crossings = [0.0f32; 32];
    for row in 0..rows {
        let top = row as f32 * step;
        let level = (top + step / 2.0) / height;
        let mut count = 0;
        for (i, &(ax, ay)) in shape.iter().enumerate() {
            let (bx, by) = shape[(i + 1) % shape.len()];
            if (ay <= level) != (by <= level) && count < crossings.len() {
                crossings[count] = ax + (level - ay) / (by - ay) * (bx - ax);
                count += 1;
            }
        }
        let hits = &mut crossings[..count];
        hits.sort_by(f32::total_cmp);
        for &[left, right] in hits.as_chunks::<2>().0 {
            ui.rect(
                x + left * height,
                y + top,
                (right - left) * height,
                step,
                color,
                0.0,
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lockup_width_matches_what_is_drawn() {
        let mut ui = Ui::new();
        ui.begin(1280, 720, 2.0);
        let (width, height) = lockup_size(&mut ui, 7.0, true);
        let drawn = lockup(&mut ui, (10.0, 10.0), 7.0, true, Colors::default());
        assert!((width - drawn).abs() < 0.01);
        assert!(height >= 7.0 * MARK_HEIGHT);
        let (mark_only, _) = lockup_size(&mut ui, 7.0, false);
        assert!(mark_only < width);
    }

    #[test]
    fn mark_shapes_are_closed_and_inside_the_box() {
        for shape in [BLADE, COLLAR, GUARD, GRIP, RING_LEFT, RING_RIGHT] {
            assert!(shape.len() >= 3);
            assert!(
                shape
                    .iter()
                    .all(|&(x, y)| (0.0..=MARK_ASPECT).contains(&x) && (0.0..=1.0).contains(&y))
            );
        }
    }
}
