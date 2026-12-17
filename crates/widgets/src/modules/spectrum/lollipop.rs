//! Hastes finas com uma esfera na ponta e o pico acima.

use sonivitra_render::{Frame, Rect};

use super::{BarOrder, slot};
use crate::palette::Palette;

#[allow(clippy::too_many_arguments)]
pub fn paint(
    frame: &Frame<'_>,
    palette: &Palette,
    area: Rect,
    levels: &[f32],
    peaks: &[f32],
    order: BarOrder,
    opacity: f32,
) {
    let n = levels.len();
    if n == 0 {
        return;
    }
    let step = area.w / n as f32;
    let base_y = area.bottom() - 2.0;

    for (i, &lv) in levels.iter().enumerate() {
        let s = slot(i, n, order);
        let cx = area.x + (s as f32 + 0.5) * step;
        let v = lv.clamp(0.0, 1.0);
        let top_y = base_y - (v * (area.h - 8.0)).max(2.0);

        frame.line(
            (cx, base_y),
            (cx, top_y),
            1.6,
            palette.bar_low.with_alpha((0.45 + 0.45 * v) * opacity),
        );
        let r = (step * 0.28).clamp(2.0, 4.4) * (0.75 + 0.35 * v);
        frame.fill_circle(cx, top_y, r, palette.bar_high.with_alpha(opacity));

        if let Some(&pk) = peaks.get(i) {
            let py = base_y - (pk.clamp(0.0, 1.0) * (area.h - 8.0)).max(2.0);
            if py < top_y - 3.5 {
                frame.fill_circle(cx, py, 1.6, palette.peak.with_alpha(0.85 * opacity));
            }
        }
    }
}
