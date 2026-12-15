//! Eco: a palavra cantada solta cópias que sobem e somem.

use super::Ctx;
use sonivitra_render::Rect;

pub fn paint(x: &Ctx) {
    x.base(x.c.dim);
    x.done_in(x.c.lit);
    if !x.still
        && let Some(word) = x.word_rect()
    {
        let k = x.k();
        let tr = x.rows.tr;
        for j in 0..3 {
            let age = (x.frac + j as f32 / 3.0).fract();
            let (dx, dy) = (age * 6.0 * k, -16.0 * age * k);
            x.frame.push_clip(Rect::new(
                word.x + dx - 2.0,
                word.y + dy - 2.0,
                word.w + 4.0,
                word.h + 4.0,
            ));
            x.frame.text(
                x.text,
                x.style,
                Rect::new(tr.x + dx, tr.y + dy, tr.w, tr.h),
                x.b.with_alpha(x.b.a * 0.34 * (1.0 - age)),
            );
            x.frame.pop_clip();
        }
    }
    x.word_in(x.a);
}
