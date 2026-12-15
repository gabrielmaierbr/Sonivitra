//! Onda espelhada em volta do meio, preenchida, com contorno claro.

use sonivitra_render::{Frame, Rect};

use super::{BarOrder, smooth};
use crate::palette::Palette;

/// Onda espelhada em volta do meio, preenchida, com contorno claro.
pub fn paint(
    frame: &Frame<'_>,
    palette: &Palette,
    area: Rect,
    levels: &[f32],
    order: BarOrder,
    opacity: f32,
) {
    if levels.len() < 2 {
        return;
    }
    let mid = area.y + area.h / 2.0;
    let pts = smooth(levels, order, area);
    let half = |v: f32| (v * area.h / 2.0).max(0.75);
    let top: Vec<(f32, f32)> = pts.iter().map(|&(x, v)| (x, mid - half(v))).collect();
    let mut shape = top.clone();
    shape.extend(pts.iter().rev().map(|&(x, v)| (x, mid + half(v))));
    frame.fill_polygon(&shape, palette.bar_low.with_alpha(0.6 * opacity));
    for pair in top.windows(2) {
        frame.line(pair[0], pair[1], 1.5, palette.bar_high.with_alpha(opacity));
    }
    for pair in shape[top.len()..].windows(2) {
        frame.line(
            pair[0],
            pair[1],
            1.5,
            palette.bar_high.with_alpha(0.7 * opacity),
        );
    }
}
