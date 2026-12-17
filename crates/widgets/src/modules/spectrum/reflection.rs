//! Barras sobre uma linha d'água, com o reflexo apagado embaixo.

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
    let bw = ((area.w - gap * (n as f32 - 1.0)) / n as f32).max(2.0);
    let water_y = area.y + area.h * 0.72;
    let top_h = (water_y - area.y).max(4.0);
    let bot_h = (area.bottom() - water_y).max(2.0);

    // Linha sutil da superfície da água
    frame.line(
        (area.x, water_y),
        (area.right(), water_y),
        1.0,
        palette.bar_high.with_alpha(0.28 * opacity),
    );

    for (i, &lv) in levels.iter().enumerate() {
        let s = slot(i, n, order);
        let x = area.x + s as f32 * (bw + gap);
        let v = lv.clamp(0.0, 1.0);
        let h_up = (v * top_h).max(2.0);
        let h_dn = (v * bot_h * 0.85).max(1.5);
        let r = (bw * 0.45).min(3.5);

        // Barra principal acima da linha d'água
        frame.fill_round_rect(
            Rect::new(x, water_y - h_up, bw, h_up),
            r,
            palette.bar_low.with_alpha((0.65 + 0.35 * v) * opacity),
        );
        // Brilho no topo da barra
        frame.fill_round_rect(
            Rect::new(x, water_y - h_up, bw, (bw * 0.6).min(h_up)),
            r,
            palette.bar_high.with_alpha(0.92 * opacity),
        );
        // Reflexo suave invertido abaixo
        frame.fill_round_rect(
            Rect::new(x, water_y + 1.5, bw, h_dn),
            r,
            palette.bar_low.with_alpha(0.26 * opacity),
        );
    }
}
