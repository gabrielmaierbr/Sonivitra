//! Fusão: uma gota se solta da ilha e volta, e as duas se unem num painel
//! que cresce em mola, primeiro a largura.

use super::{OpenFrame, Paint, Step};

fn wobble(s: &Step) -> f32 {
    0.07 * (s.raw * std::f32::consts::TAU * 1.5).sin() * s.u * (1.0 - s.u)
}

pub(super) fn frame(s: &Step) -> OpenFrame {
    let w = wobble(s);
    let rect = s.grow(s.stage(0.2, 0.88) + w, s.stage(0.31, 1.0) + w);
    s.morph(rect, s.radius(s.u), s.stage(0.45, 0.9))
}

/// A gota: sai da ponta da ilha e volta para ela.
pub(super) fn paint(p: &Paint) {
    let join = (p.t / 0.35).clamp(0.0, 1.0);
    if join <= 0.0 || join >= 1.0 {
        return;
    }
    let f = p.from;
    let r = f.w.min(f.h) / 2.0;
    let out = (std::f32::consts::PI * join).sin();
    // Em pé, a ponta é a de baixo.
    let (cx, cy) = if f.h > f.w {
        (f.x + r, f.bottom() - r + r * 1.6 * out)
    } else {
        (f.right() - r + r * 1.6 * out, f.y + r)
    };
    p.frame.fill_circle(cx, cy, r * (0.6 + 0.4 * out), p.fill);
}
