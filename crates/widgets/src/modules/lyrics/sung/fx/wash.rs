//! Aquarela: cor líquida atravessa a palavra e deixa as cantadas tingidas.

use super::Ctx;
use crate::palette::mix;

pub fn paint(x: &Ctx) {
    x.base(x.c.dim);
    // As cantadas ficam na cor A.
    x.done_in(x.a);
    // O trecho cantado vai de A a B, em faixas finas (uma tinta escorrendo).
    for r in &x.sweep {
        let r = x.abs(*r);
        let n = (r.w / 3.0).ceil().max(1.0) as usize;
        for i in 0..n {
            let q = (i as f32 + 0.5) / n as f32;
            let w = r.w / n as f32;
            x.text_in(
                sonivitra_render::Rect::new(r.x + i as f32 * w, r.y, w + 0.5, r.h),
                mix(x.a, x.b, q),
            );
        }
    }
    // Um halo na frente da tinta.
    if !x.still
        && x.frac < 1.0
        && let Some((m, r)) = x.mark()
    {
        let cy = r.y + r.h / 2.0;
        let rad = r.h * 0.75;
        x.frame.fill_radial(
            sonivitra_render::Rect::new(m - rad, cy - rad, rad * 2.0, rad * 2.0),
            (m, cy),
            (rad, rad),
            &[
                (0.0, x.a.with_alpha(x.a.a * 0.38)),
                (1.0, x.a.with_alpha(0.0)),
            ],
        );
    }
}
