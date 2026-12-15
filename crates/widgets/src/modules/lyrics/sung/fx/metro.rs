//! Metro: varredura em A com um cursor vertical em B no trecho cantado.

use super::Ctx;
use sonivitra_render::Rect;

pub fn paint(x: &Ctx) {
    x.base(x.c.dim);
    x.done_in(x.a);
    x.sweep_in(x.a);
    if !x.still
        && x.frac < 1.0
        && let Some((m, r)) = x.mark()
    {
        let w = (2.0 * x.k()).max(1.5);
        x.frame.fill_rect(Rect::new(m, r.y, w, r.h), x.b);
    }
}
