//! Fluent 11: painel flutuante que desce suave, com o brilho fino da borda
//! de cima, revelando o conteúdo em seguida.

use sonivitra_render::Color;

use super::{OpenFrame, Paint, Step};

pub(super) fn frame(s: &Step) -> OpenFrame {
    let sx = 1.0 - (1.0 - s.raw).powi(3);
    let rect = s.grow(sx, s.u);
    s.morph(rect, s.radius(s.u), s.stage(0.41, 0.93))
}

pub(super) fn paint(p: &Paint) {
    let r = p.open.rect;
    let k = p.open.radius;
    if r.w <= 2.0 * k {
        return;
    }
    let a = 0.18 * p.opacity * p.t.clamp(0.0, 1.0);
    p.frame.line(
        (r.x + k, r.y + 0.5),
        (r.right() - k, r.y + 0.5),
        1.0,
        Color::WHITE.with_alpha(a),
    );
}
