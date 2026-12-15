//! Material You: um fundo em A acompanha a largura da palavra cantada e
//! inverte o contraste dela.

use super::Ctx;
use crate::palette::mix;
use sonivitra_render::{Color, Rect};

pub fn paint(x: &Ctx) {
    x.base(x.c.dim);
    x.done_in(x.c.lit);
    let Some(r) = x.slide() else {
        return;
    };
    // Pílula da altura da linha, nunca mais estreita que alta.
    let h = r.h * 0.92;
    let w = (r.w + h * 0.5).max(h);
    let pill = Rect::new(r.x + r.w / 2.0 - w / 2.0, r.y + (r.h - h) / 2.0, w, h);
    x.frame.fill_round_rect(pill, pill.h / 2.0, x.a);
    // Texto escuro sobre o fundo claro (B escurecido, para combinar).
    let ink = mix(x.b, Color::rgba(0, 0, 0, 1.0), 0.65);
    x.text_in(pill, ink.with_alpha(x.a.a));
}
