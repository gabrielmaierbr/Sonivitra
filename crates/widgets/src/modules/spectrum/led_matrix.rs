//! Grade de LEDs como num aparelho de som, com o pico aceso no alto.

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
    gap: f32,
    order: BarOrder,
    opacity: f32,
) {
    let n = levels.len();
    if n == 0 {
        return;
    }
    let bw = ((area.w - gap * (n as f32 - 1.0)) / n as f32).max(2.5);
    let rows = ((area.h / 5.5).floor() as usize).clamp(4, 14);
    let cell_h = (area.h - (rows as f32 - 1.0) * 1.8) / rows as f32;

    for (i, &lv) in levels.iter().enumerate() {
        let s = slot(i, n, order);
        let x = area.x + s as f32 * (bw + gap);
        let lit = (lv.clamp(0.0, 1.0) * rows as f32).round() as usize;
        let pk_row = peaks
            .get(i)
            .map(|&p| (p.clamp(0.0, 1.0) * (rows as f32 - 1.0)).round() as usize);

        for r in 0..rows {
            let y = area.bottom() - (r as f32 + 1.0) * cell_h - r as f32 * 1.8;
            let rect = Rect::new(x, y, bw, cell_h.max(1.8));
            if Some(r) == pk_row && pk_row.unwrap_or(0) > lit {
                frame.fill_round_rect(rect, 1.0, palette.peak.with_alpha(opacity));
            } else if r < lit {
                let t = r as f32 / (rows as f32 - 1.0).max(1.0);
                let col = if t > 0.72 {
                    palette.bar_high
                } else {
                    palette.bar_low
                };
                frame.fill_round_rect(rect, 1.0, col.with_alpha((0.68 + 0.32 * t) * opacity));
            } else {
                frame.fill_round_rect(rect, 1.0, palette.lyrics_dim.with_alpha(0.11 * opacity));
            }
        }
    }
}
