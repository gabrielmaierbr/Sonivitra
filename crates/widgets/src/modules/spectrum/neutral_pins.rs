//! Discreto: fios finos de 2 px.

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
    if n == 0 {
        return;
    }
    let step = area.w / n as f32;
    let w = 2.0_f32;
    for (i, &lv) in levels.iter().enumerate() {
        let s = slot(i, n, order);
        let v = lv.clamp(0.0, 1.0);
        let h = (v * area.h).max(2.0);
        let x = area.x + (s as f32 + 0.5) * step - w / 2.0;
        let col = if v > 0.78 {
            palette.bar_high
        } else {
            palette.text
        };
        frame.fill_round_rect(
            Rect::new(x, area.bottom() - h, w, h),
            1.0,
            col.with_alpha((0.28 + 0.68 * v) * opacity),
        );
    }
}
