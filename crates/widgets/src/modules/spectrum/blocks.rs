//! Barras em blocos, como um medidor de LED.

use sonivitra_render::{Frame, Rect};

use super::{BarOrder, slot};
use crate::palette::{Palette, mix};

/// Barras em blocos, como um medidor de LED.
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
    // Blocos quase quadrados, separados por uma fresta.
    let seg_gap = (bar_w * 0.25).clamp(1.0, 2.0);
    let rows = ((area.h + seg_gap) / (bar_w * 0.6 + seg_gap))
        .floor()
        .clamp(3.0, 24.0) as usize;
    let seg_h = (area.h - seg_gap * (rows - 1) as f32) / rows as f32;
    for (i, &level) in levels.iter().enumerate() {
        let x = area.x + slot(i, n, order) as f32 * (bar_w + gap);
        let lit = (level.clamp(0.0, 1.0) * rows as f32).ceil() as usize;
        for r in 0..rows {
            let y = area.bottom() - (r + 1) as f32 * seg_h - r as f32 * seg_gap;
            let k = r as f32 / (rows - 1).max(1) as f32;
            let color = mix(palette.bar_low, palette.bar_high, k);
            let a = if r < lit { opacity } else { 0.12 * opacity };
            frame.fill_round_rect(Rect::new(x, y, bar_w, seg_h), 1.0, color.with_alpha(a));
        }
    }
}
