//! Borda suave na frente da varredura, em vez de um corte seco.

use sonivitra_render::{Color, Frame, Rect, TextStyle};

use super::Rows;

/// Três faixas finas, cada vez mais fracas, logo depois do último trecho
/// cantado `r`.
pub fn paint(frame: &Frame<'_>, style: &TextStyle, text: &str, r: Rect, rows: Rows, lit: Color) {
    let tr = rows.tr;
    let (y, h) = rows.of(r);
    for (k, a) in [0.55, 0.3, 0.12].into_iter().enumerate() {
        frame.push_clip(Rect::new(
            tr.x + r.right() + k as f32 * 2.5,
            y - 1.0,
            2.5,
            h + 2.0,
        ));
        frame.text(text, style, tr, lit.with_alpha(lit.a * a));
        frame.pop_clip();
    }
}
