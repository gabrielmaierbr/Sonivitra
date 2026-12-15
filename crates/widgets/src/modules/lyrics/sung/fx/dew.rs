//! Orvalho: uma gota salta sobre a palavra cantada.

use super::Ctx;
use sonivitra_render::Rect;

pub fn paint(x: &Ctx) {
    x.base(x.c.dim);
    x.done_in(x.c.lit);
    x.word_in(x.a);
    let (Some(word), Some((m, _))) = (x.word_rect(), x.mark()) else {
        return;
    };
    let k = x.k();
    let hop = if x.still {
        0.0
    } else {
        (std::f32::consts::PI * x.frac).sin()
    };
    let (cx, cy) = (m, word.y - 4.0 * k - hop * 11.0 * k);
    // Halo, gota (de A para B) e o brilho.
    let halo = 9.0 * k;
    x.frame.fill_radial(
        Rect::new(cx - halo, cy - halo, halo * 2.0, halo * 2.0),
        (cx, cy),
        (halo, halo),
        &[
            (0.0, x.a.with_alpha(x.a.a * 0.5)),
            (1.0, x.a.with_alpha(0.0)),
        ],
    );
    let r = 4.5 * k;
    x.frame.fill_radial(
        Rect::new(cx - r, cy - r, r * 2.0, r * 2.0),
        (cx - r * 0.3, cy - r * 0.3),
        (r * 1.3, r * 1.3),
        &[(0.0, x.a), (1.0, x.b)],
    );
    x.frame.fill_circle(
        cx - r * 0.25,
        cy - r * 0.25,
        1.2 * k,
        sonivitra_render::Color::WHITE.with_alpha(x.a.a),
    );
    // Onde a gota tocou: um traço em B que some.
    x.frame.fill_round_rect(
        Rect::new(word.x, word.bottom() + 1.0, word.w.min(20.0 * k), 2.5 * k),
        1.25 * k,
        x.b.with_alpha(x.b.a * (1.0 - x.frac)),
    );
}
