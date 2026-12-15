//! Aqua: a palavra cantada acende por opacidade, sem a letra sair do lugar,
//! com um brilho perolado atrás dela.

use super::Ctx;
use crate::modules::easing::smoothstep;
use sonivitra_render::Rect;

pub fn paint(x: &Ctx) {
    // Tudo em A; o que não é a palavra atual fica a meia luz.
    x.base(x.a.with_alpha(x.a.a * 0.52));
    let on = if x.still {
        1.0
    } else {
        smoothstep(x.frac * 4.0)
    };
    // A anterior apaga enquanto a atual acende.
    if let Some(prev) = x.prev {
        x.text_in(x.abs(prev), x.a.with_alpha(x.a.a * 0.48 * (1.0 - on)));
    }
    // Pérola: um brilho suave em B atrás da palavra, que acende com ela.
    if let Some(w) = x.word_rect() {
        let (cx, cy) = (w.x + w.w / 2.0, w.y + w.h / 2.0);
        let (rx, ry) = (w.w / 2.0 + w.h * 0.5, w.h * 0.6);
        x.frame.fill_radial(
            Rect::new(cx - rx, cy - ry, rx * 2.0, ry * 2.0),
            (cx, cy),
            (rx, ry),
            &[
                (0.0, x.b.with_alpha(x.b.a * 0.22 * on)),
                (1.0, x.b.with_alpha(0.0)),
            ],
        );
    }
    x.word_in(x.a.with_alpha(x.a.a * (0.52 + 0.48 * on)));
}
