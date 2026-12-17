//! Discreto: uma linha fina com o preenchimento bem leve.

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
    if levels.len() < 2 {
        return;
    }
    let top: Vec<(f32, f32)> = smooth(levels, order, area)
        .into_iter()
        .map(|(x, v)| (x, area.bottom() - 2.0 - v * (area.h - 4.0)))
        .collect();
    let mut fill = top.clone();
    fill.push((area.right(), area.bottom()));
    fill.push((area.x, area.bottom()));
    frame.fill_polygon(&fill, palette.text.with_alpha(0.12 * opacity));

    for pair in top.windows(2) {
        frame.line(
            pair[0],
            pair[1],
            1.8,
            palette.text.with_alpha(0.84 * opacity),
        );
    }
}
