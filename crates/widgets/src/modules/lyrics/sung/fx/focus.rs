//! Foco: cantoneiras em volta da palavra cantada, deslizando entre elas.

use super::Ctx;

pub fn paint(x: &Ctx) {
    x.base(x.c.dim);
    x.done_in(x.c.lit);
    x.word_in(x.a);
    let Some(r) = x.slide() else {
        return;
    };
    let k = x.k();
    let (pad, arm, w) = (4.0 * k, 6.0 * k, (2.1 * k).max(1.0));
    let (l, t, rt, b) = (
        r.x - pad,
        r.y - pad * 0.5,
        r.right() + pad,
        r.bottom() + pad * 0.5,
    );
    for (cx, cy, dx, dy) in [
        (l, t, 1.0, 1.0),
        (rt, t, -1.0, 1.0),
        (l, b, 1.0, -1.0),
        (rt, b, -1.0, -1.0),
    ] {
        x.frame.line((cx, cy), (cx + dx * arm, cy), w, x.a);
        x.frame.line((cx, cy), (cx, cy + dy * arm), w, x.a);
    }
}
