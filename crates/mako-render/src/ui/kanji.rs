//! As duas letras do nome do clã (絶天), que a letra do menu não tem. São traços desenhados aqui.

type Stroke = &'static [(f32, f32)];

const ZETSU: &[Stroke] = &[
    &[(0.24, 0.04), (0.09, 0.22), (0.24, 0.32)],
    &[(0.37, 0.15), (0.08, 0.47), (0.41, 0.44)],
    &[(0.33, 0.35), (0.43, 0.52)],
    &[(0.24, 0.47), (0.24, 0.96)],
    &[(0.12, 0.61), (0.05, 0.85)],
    &[(0.35, 0.60), (0.43, 0.80)],
    &[(0.63, 0.03), (0.47, 0.27)],
    &[(0.59, 0.14), (0.83, 0.14), (0.71, 0.32)],
    &[
        (0.54, 0.86),
        (0.54, 0.32),
        (0.93, 0.32),
        (0.93, 0.60),
        (0.54, 0.60),
    ],
    &[(0.735, 0.32), (0.735, 0.60)],
    &[
        (0.54, 0.86),
        (0.59, 0.93),
        (0.91, 0.93),
        (0.96, 0.88),
        (0.96, 0.74),
    ],
];

const TEN: &[Stroke] = &[
    &[(0.12, 0.12), (0.88, 0.12)],
    &[(0.06, 0.45), (0.94, 0.45)],
    &[
        (0.50, 0.12),
        (0.50, 0.45),
        (0.44, 0.64),
        (0.30, 0.81),
        (0.07, 0.94),
    ],
    &[(0.51, 0.47), (0.58, 0.66), (0.72, 0.82), (0.94, 0.94)],
];

/// A letra num quadrado de `side` pontos, ou nada se não for uma das duas.
pub(super) fn bitmap(ch: char, side: u32, bold: bool) -> Option<Vec<u8>> {
    let strokes = match ch {
        '絶' => ZETSU,
        '天' => TEN,
        _ => return None,
    };
    let size = side as f32;
    let reach = (size * if bold { 0.050 } else { 0.036 }).max(0.5);
    let mut out = Vec::with_capacity((side * side) as usize);
    for y in 0..side {
        for x in 0..side {
            let at = (x as f32 + 0.5, y as f32 + 0.5);
            let near = strokes
                .iter()
                .flat_map(|stroke| stroke.windows(2))
                .map(|line| {
                    let (ax, ay) = (line[0].0 * size, line[0].1 * size);
                    let (dx, dy) = (line[1].0 * size - ax, line[1].1 * size - ay);
                    let along = ((at.0 - ax) * dx + (at.1 - ay) * dy) / (dx * dx + dy * dy);
                    let along = along.clamp(0.0, 1.0);
                    (at.0 - ax - dx * along).hypot(at.1 - ay - dy * along)
                })
                .fold(f32::MAX, f32::min);
            out.push(((reach + 0.5 - near).clamp(0.0, 1.0) * 255.0) as u8);
        }
    }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::bitmap;

    #[test]
    fn zetten_the_clan_letters_are_drawn_and_nothing_else_is() {
        for ch in ['絶', '天'] {
            for side in [10, 24] {
                let ink = bitmap(ch, side, false).unwrap();
                assert_eq!(ink.len(), (side * side) as usize);
                let dark = ink.iter().filter(|&&a| a > 128).count();
                assert!(
                    dark > ink.len() / 10 && dark < ink.len() * 7 / 10,
                    "{ch} {side}: {dark}"
                );
            }
        }
        assert!(bitmap('A', 12, false).is_none());
    }
}
