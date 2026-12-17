//! Barras em leque, num meio círculo a partir da base.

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
    let cx = area.x + area.w / 2.0;
    let cy = area.bottom() - 2.0;
    let max_r = (area.h - 4.0).min(area.w * 0.48).max(8.0);
    let inner_r = max_r * 0.34;
    let span = max_r - inner_r;
    let stroke = ((std::f32::consts::PI * inner_r / n as f32) * 0.65).clamp(1.6, 4.0);

    for (i, &lv) in levels.iter().enumerate() {
        let s = slot(i, n, order);
        let u = s as f32 / (n as f32 - 1.0);
        let ang = std::f32::consts::PI * (1.0 - u); // da esquerda para a direita
        let v = lv.clamp(0.0, 1.0);
        let r2 = inner_r + (v * span).max(2.5);
        let p0 = (cx + ang.cos() * inner_r, cy - ang.sin() * inner_r);
        let p1 = (cx + ang.cos() * r2, cy - ang.sin() * r2);
        let col = if v > 0.68 {
            palette.bar_high
        } else {
            palette.bar_low
        };
        frame.line(p0, p1, stroke, col.with_alpha((0.55 + 0.45 * v) * opacity));
    }
}
