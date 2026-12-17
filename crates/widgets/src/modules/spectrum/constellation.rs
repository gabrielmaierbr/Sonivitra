//! Pontos na altura de cada banda ligados por linhas finas.

use sonivitra_render::{Frame, Rect};

use super::{BarOrder, slot};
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
    let step = area.w / (n as f32 - 1.0);
    let mut pts = vec![(0.0, 0.0); n];
    let mut vals = vec![0.0; n];
    for (i, &lv) in levels.iter().enumerate() {
        let s = slot(i, n, order);
        let v = lv.clamp(0.0, 1.0);
        vals[s] = v;
        pts[s] = (
            area.x + s as f32 * step,
            area.bottom() - 4.0 - v * (area.h - 8.0),
        );
    }

    for pair in pts.windows(2) {
        frame.line(
            pair[0],
            pair[1],
            1.25,
            palette.bar_low.with_alpha(0.55 * opacity),
        );
    }
    for (idx, &(px, py)) in pts.iter().enumerate() {
        let v = vals[idx];
        if v > 0.55 {
            frame.fill_circle(
                px,
                py,
                3.0 + v * 5.0,
                palette.bar_high.with_alpha(0.24 * v * opacity),
            );
        }
        frame.fill_circle(
            px,
            py,
            1.8 + v * 2.4,
            if v > 0.72 {
                palette.peak
            } else {
                palette.bar_high
            }
            .with_alpha((0.55 + 0.45 * v) * opacity),
        );
    }
}
