//! Três camadas de montanhas suaves, uma atrás da outra.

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
    let raw = smooth(levels, order, area);
    let layers = [
        (1.00_f32, 0.0_f32, 0.22_f32, palette.bar_high),
        (0.74_f32, 0.14_f32, 0.38_f32, palette.bar_low),
        (0.50_f32, 0.28_f32, 0.62_f32, palette.bar_high),
    ];

    for (scale, y_shift, alpha, col) in layers {
        let mut pts: Vec<(f32, f32)> = raw
            .iter()
            .map(|&(x, v)| {
                let h = (v * area.h * scale).max(1.5);
                let base = area.bottom() - area.h * y_shift * 0.2;
                (x, (base - h).max(area.y))
            })
            .collect();
        let top = pts.clone();
        pts.push((area.right(), area.bottom()));
        pts.push((area.x, area.bottom()));
        frame.fill_polygon(&pts, col.with_alpha(alpha * opacity));
        for pair in top.windows(2) {
            frame.line(
                pair[0],
                pair[1],
                1.4,
                col.with_alpha((alpha + 0.32).min(1.0) * opacity),
            );
        }
    }
}
