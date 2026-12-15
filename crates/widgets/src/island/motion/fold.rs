//! Origami: o painel desce e abre duas abas dobradas a partir de uma
//! lombada no meio, uma em cada cor.

use sonivitra_render::Color;

use super::{OpenFrame, Paint, Step};
use crate::modules::easing::smoothstep;

pub(super) fn frame(s: &Step) -> OpenFrame {
    let rect = s.grow(s.stage(0.16, 1.0), s.stage(0.0, 0.58));
    s.morph(rect, s.radius(s.u), s.stage(0.45, 0.9))
}

pub(super) fn paint(p: &Paint, a: Color, b: Color) {
    let u = smoothstep(p.t.clamp(0.0, 1.0));
    let alpha = 0.46 * (std::f32::consts::PI * u).sin() * p.opacity;
    if alpha <= 0.01 {
        return;
    }
    let r = p.open.rect;
    let mid = r.x + r.w / 2.0;
    let outline = super::super::outline_of(r, p.open.radius);
    if !p.frame.push_shape_clip(&outline) {
        return;
    }
    for (side, color) in [(r.x, a), (r.right(), b)] {
        p.frame.fill_polygon(
            &[
                (mid, r.y),
                (side, r.y + 24.0 * (1.0 - u)),
                (side, r.bottom() - 12.0),
                (mid, r.bottom()),
            ],
            color.with_alpha(alpha),
        );
    }
    p.frame.pop_shape_clip();
}
