//! Realce: um marca-texto translúcido atrás da palavra cantada.

use sonivitra_render::{Color, Frame, Rect};

/// Marca-texto atrás do trecho que começa em `x`, com largura `w`, na linha
/// de topo `y` e altura `h`.
pub fn paint(frame: &Frame<'_>, x: f32, y: f32, w: f32, h: f32, lit: Color) {
    frame.fill_round_rect(
        Rect::new(x - 4.0, y - 1.0, w + 8.0, h + 2.0),
        (h * 0.3).min(8.0),
        lit.with_alpha(lit.a * 0.2),
    );
}
