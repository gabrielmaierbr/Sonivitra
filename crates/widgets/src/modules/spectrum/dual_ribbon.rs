//! Duas curvas suaves sobrepostas: o espectro e uma versão mais calma.

use sonivitra_render::{Frame, Rect};

use super::{BarOrder, smooth};
use crate::palette::Palette;

pub fn paint(
    frame: &Frame<'_>,
    palette: &Palette,
    area: Rect,
    levels: &[f32],
    order: BarOrder,
    opacity: f32,
) {
    let n = levels.len();
    if n < 2 {
        return;
    }
    // Segunda curva levemente suavizada entre vizinhas
    let soft: Vec<f32> = (0..n)
        .map(|i| {
            let a = levels[i.saturating_sub(1)];
            let b = levels[i];
            let c = levels[(i + 1).min(n - 1)];
            (a * 0.28 + b * 0.44 + c * 0.28) * 0.88
        })
        .collect();

    let pts_a: Vec<(f32, f32)> = smooth(levels, order, area)
        .into_iter()
        .map(|(x, v)| (x, area.bottom() - (v * area.h).max(1.5)))
        .collect();
    let pts_b: Vec<(f32, f32)> = smooth(&soft, order, area)
        .into_iter()
        .map(|(x, v)| (x, area.bottom() - (v * area.h).max(1.5)))
        .collect();

    let mut poly_b = pts_b.clone();
    poly_b.push((area.right(), area.bottom()));
    poly_b.push((area.x, area.bottom()));
    frame.fill_polygon(&poly_b, palette.bar_high.with_alpha(0.24 * opacity));

    let mut poly_a = pts_a.clone();
    poly_a.push((area.right(), area.bottom()));
    poly_a.push((area.x, area.bottom()));
    frame.fill_polygon(&poly_a, palette.bar_low.with_alpha(0.36 * opacity));

    for pair in pts_b.windows(2) {
        frame.line(
            pair[0],
            pair[1],
            1.6,
            palette.bar_high.with_alpha(0.75 * opacity),
        );
    }
    for pair in pts_a.windows(2) {
        frame.line(
            pair[0],
            pair[1],
            2.2,
            palette.peak.with_alpha(0.95 * opacity),
        );
    }
}
