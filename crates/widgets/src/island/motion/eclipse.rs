//! Eclipse: uma onda redonda sai da ilha e descobre o painel, com
//! um halo na cor A.

use sonivitra_render::{Color, Rect};

use super::{OpenFrame, Paint, Step};
use crate::modules::easing::smoothstep;

pub(super) fn frame(s: &Step) -> OpenFrame {
    let content = s.stage(0.82, 0.99);
    OpenFrame {
        t: s.raw,
        morph: false,
        rect: s.card,
        radius: s.card_radius,
        scale: 1.0,
        origin: (s.card.x, s.card.y + 10.0 * (1.0 - content)),
        // O fundo é a onda (nos detalhes); inteiro só no fim.
        fill: s.stage(0.9, 1.0),
        content,
        collapsed: 1.0 - s.stage(0.04, 0.42),
        collapsed_fill: 1.0 - s.stage(0.2, 0.5),
    }
}

pub(super) fn paint(p: &Paint, a: Color) {
    let u = smoothstep(p.t.clamp(0.0, 1.0));
    if u <= 0.0 {
        return;
    }
    let c = p.card;
    // Do ponto do painel mais perto do meio da ilha (a borda por onde ele
    // sai dela) até cobrir o painel todo.
    let (ix, iy) = (p.from.x + p.from.w / 2.0, p.from.y + p.from.h / 2.0);
    let (cx, cy) = (ix.clamp(c.x, c.right()), iy.clamp(c.y, c.bottom()));
    let far =
        ((c.right() - cx).max(cx - c.x).powi(2) + (c.bottom() - cy).max(cy - c.y).powi(2)).sqrt();
    let r = far * u;
    let outline = super::super::outline_of(c, p.card_radius);
    if p.frame.push_shape_clip(&outline) {
        p.frame.fill_circle(cx, cy, r, p.fill);
        let glow = 0.3 * (std::f32::consts::PI * u).sin() * p.opacity;
        p.frame.fill_radial(
            Rect::new(cx - r, cy - r, r * 2.0, r * 2.0),
            (cx, cy),
            (r, r),
            &[(0.0, a.with_alpha(0.8 * glow)), (1.0, a.with_alpha(0.0))],
        );
        p.frame.pop_shape_clip();
    }
}
