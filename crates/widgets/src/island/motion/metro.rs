//! Metro: faixa de cantos retos presa ao lado da ilha, que cresce pela
//! lateral e depois desce, com a barra na cor A.

use sonivitra_render::{Color, Rect};

use super::{OpenFrame, Paint, Step};

pub(super) fn frame(s: &Step) -> OpenFrame {
    let (f, c) = (s.from, s.card);
    // Sem suavizar: velocidade constante, como no Windows 10.
    let linear = |l: f32, h: f32| ((s.raw - l) / (h - l)).clamp(0.0, 1.0);
    let sx = linear(0.0, 0.48);
    let sy = linear(0.37, 1.0);
    // Linear: a borda esquerda vai direto ao lugar e a largura cresce.
    let x = f.x + (c.x - f.x) * sx;
    let w = f.w + (c.w - f.w) * sx;
    let rect = s.grow(sx, sy);
    let rect = Rect::new(x, rect.y, w, rect.h);
    s.morph(rect, s.radius(sx) * (1.0 - sx), s.stage(0.52, 0.95))
}

pub(super) fn paint(p: &Paint, a: Color) {
    let r = p.open.rect;
    let k = p.t.clamp(0.0, 1.0);
    if k > 0.0 {
        p.frame
            .fill_rect(Rect::new(r.x, r.y, 4.0, r.h), a.with_alpha(k * p.opacity));
    }
}
