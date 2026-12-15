//! Texto desfocado (usado nas linhas de letra fora de foco).

use sonivitra_render::{Color, Frame, Rect, TextStyle};

/// Texto com um desfoque simples: cópias deslocadas em círculo, mais fracas.
/// Sem camadas nem efeitos, então funciona dentro de recortes e prévias.
pub fn blurred_text(
    frame: &Frame<'_>,
    text: &str,
    style: &TextStyle,
    r: Rect,
    c: Color,
    radius: f32,
) {
    if radius < 0.3 {
        frame.text(text, style, r, c);
        return;
    }
    const N: usize = 8;
    let each = c.with_alpha(c.a * 0.24);
    for k in 0..N {
        let a = k as f32 * std::f32::consts::TAU / N as f32;
        let (dx, dy) = (a.cos() * radius, a.sin() * radius);
        frame.text(text, style, Rect::new(r.x + dx, r.y + dy, r.w, r.h), each);
    }
}
