//! Discreto: cápsulas no meio da faixa, sem tocar a base.

use sonivitra_render::{Frame, Rect};

use super::{BarOrder, slot};
use crate::palette::Palette;

#[allow(clippy::too_many_arguments)]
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
    let bw = ((area.w - gap * (n as f32 - 1.0)) / n as f32).clamp(2.5, 5.5);
    let total = n as f32 * bw + (n as f32 - 1.0) * gap;
    let x0 = area.x + (area.w - total) / 2.0;
    let cy = area.y + area.h / 2.0;

    for (i, &lv) in levels.iter().enumerate() {
        let s = slot(i, n, order);
        let v = lv.clamp(0.0, 1.0);
        let h = (bw + v * (area.h - bw)).clamp(bw, area.h);
        let x = x0 + s as f32 * (bw + gap);
        let col = if v > 0.72 {
            palette.bar_high
        } else {
            palette.text
        };
        frame.fill_round_rect(
            Rect::new(x, cy - h / 2.0, bw, h),
            bw / 2.0,
            col.with_alpha((0.35 + 0.62 * v) * opacity),
        );
    }
}
