//! Só a linha da curva, fina, sem preenchimento.

use sonivitra_render::{Frame, Rect};

use super::{BarOrder, smooth};
use crate::palette::{Palette, mix};

/// Só a linha da curva, fina, sem preenchimento.
pub fn paint(
    frame: &Frame<'_>,
    palette: &Palette,
    area: Rect,
    levels: &[f32],
    order: BarOrder,
    opacity: f32,
) {
    if levels.len() < 2 {
        return;
    }
    let pts = smooth(levels, order, area);
    let y = |v: f32| area.bottom() - 1.0 - v * (area.h - 2.0);
    for pair in pts.windows(2) {
        let (a, b) = (pair[0], pair[1]);
        let color = mix(palette.bar_low, palette.bar_high, (a.1 + b.1) / 2.0);
        frame.line((a.0, y(a.1)), (b.0, y(b.1)), 2.0, color.with_alpha(opacity));
    }
}
