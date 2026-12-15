//! Brilho duplo: a palavra cantada acende com um halo em A sobre um brilho
//! largo em B.

use super::Ctx;
use crate::modules::blurred_text::blurred_text;
use sonivitra_render::Rect;

pub fn paint(x: &Ctx) {
    x.base(x.c.dim);
    x.done_in(x.c.lit);
    if let Some(word) = x.word_rect() {
        let a = if x.still {
            1.0
        } else {
            (x.frac * 3.0).min(1.0)
        };
        // O brilho largo, atrás.
        let (cx, cy) = (word.x + word.w / 2.0, word.y + word.h / 2.0);
        let (rx, ry) = (word.w * 0.75 + 6.0, word.h);
        x.frame.fill_radial(
            Rect::new(cx - rx, cy - ry, rx * 2.0, ry * 2.0),
            (cx, cy),
            (rx, ry),
            &[
                (0.0, x.b.with_alpha(x.b.a * 0.3 * a)),
                (1.0, x.b.with_alpha(0.0)),
            ],
        );
        // O halo justo, em volta das letras.
        x.frame.push_clip(Rect::new(
            word.x - 8.0,
            word.y - 8.0,
            word.w + 16.0,
            word.h + 16.0,
        ));
        blurred_text(
            x.frame,
            x.text,
            x.style,
            x.rows.tr,
            x.a.with_alpha(x.a.a * 0.55 * a),
            3.0,
        );
        x.frame.pop_clip();
    }
    x.word_in(x.c.lit);
}
