//! Fluent 11: um traço em A se alonga sob a palavra cantada e desliza para
//! a próxima.

use super::Ctx;
use sonivitra_render::Rect;

pub fn paint(x: &Ctx) {
    x.base(x.c.dim);
    x.done_in(x.c.lit);
    x.word_in(x.a);
    if let Some(r) = x.slide() {
        let h = (3.5 * x.k()).max(2.0);
        x.frame
            .fill_round_rect(Rect::new(r.x, r.bottom() + 1.0, r.w, h), h / 2.0, x.a);
    }
}
