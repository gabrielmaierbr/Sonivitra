//! Um ponto por banda, na altura do nível, sobre uma trilha discreta.

use sonivitra_render::{Frame, Rect};

use super::{BarOrder, slot};
use crate::palette::{Palette, mix};

/// Um ponto por banda, na altura do nível, sobre uma trilha discreta.
pub fn paint(
    frame: &Frame<'_>,
    palette: &Palette,
    area: Rect,
    levels: &[f32],
    order: BarOrder,
    opacity: f32,
) {
    let n = levels.len();
    if n == 0 {
        return;
    }
    let step = area.w / n as f32;
    let r = (step * 0.32).clamp(1.0, area.h / 4.0);
    for (i, &level) in levels.iter().enumerate() {
        let cx = area.x + (slot(i, n, order) as f32 + 0.5) * step;
        let v = level.max(0.0);
        let cy = area.bottom() - r - v * (area.h - 2.0 * r);
        frame.fill_circle(
            cx,
            area.bottom() - r,
            r * 0.45,
            palette.bar_low.with_alpha(0.25 * opacity),
        );
        frame.fill_circle(
            cx,
            cy,
            r,
            mix(palette.bar_low, palette.bar_high, v).with_alpha(opacity),
        );
    }
}
