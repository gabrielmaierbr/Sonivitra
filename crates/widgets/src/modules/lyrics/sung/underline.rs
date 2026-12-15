//! Sublinhado: um traço sob a palavra cantada.

use sonivitra_render::{Color, Frame, Rect};

/// Traço sob o trecho que começa em `x`, com largura `w`, na linha de topo
/// `y` e altura `h`.
pub fn paint(frame: &Frame<'_>, x: f32, y: f32, w: f32, h: f32, lit: Color) {
    let line_h = (h * 0.08).clamp(2.0, 3.0);
    frame.fill_round_rect(
        Rect::new(x, y + h - line_h * 0.5, w, line_h),
        line_h / 2.0,
        lit.with_alpha(lit.a * 0.9),
    );
}
