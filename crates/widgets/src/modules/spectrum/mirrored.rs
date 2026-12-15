//! Barras espelhadas, crescendo do meio para cima e para baixo.

use sonivitra_render::{Frame, Rect};

use super::{BarOrder, slot};
use crate::palette::{Palette, mix};

/// Barras espelhadas, crescendo do meio para cima e para baixo.
pub fn paint(
    frame: &Frame<'_>,
    palette: &Palette,
    area: Rect,
    levels: &[f32],
    gap: f32,
    order: BarOrder,
    opacity: f32,
) {
    let n = levels.len();
    if n == 0 {
        return;
    }
    let bar_w = ((area.w - gap * (n - 1) as f32) / n as f32).max(1.0);
    let mid = area.y + area.h / 2.0;
    for (i, &level) in levels.iter().enumerate() {
        let x = area.x + slot(i, n, order) as f32 * (bar_w + gap);
        let bar_h = (level.max(0.0) * area.h).max(2.0);
        let color = mix(palette.bar_low, palette.bar_high, level);
        frame.fill_round_rect(
            Rect::new(x, mid - bar_h / 2.0, bar_w, bar_h),
            (bar_w / 2.0).min(2.0),
            color.with_alpha(opacity),
        );
    }
}
