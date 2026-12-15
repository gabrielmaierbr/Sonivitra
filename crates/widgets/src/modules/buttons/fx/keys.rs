//! Teclas: blocos com uma base que aparece quando a tecla afunda.

use sonivitra_render::Color;

use super::{Ctx, DARK, LIGHT};

pub(super) fn paint(c: &Ctx) -> (Color, f32) {
    // A tecla desce até a base com o clique.
    let dy = 6.0 * c.press;
    c.frame.fill_round_rect(
        c.rect(-37.0, -29.0, 74.0, 71.0 - 5.0 * c.press - dy),
        16.0 * c.u,
        c.col(c.b, 0.55),
    );
    let top = c.rect(-37.0, -35.0 + dy, 74.0, 68.0);
    if c.main {
        c.mix_rect(top, 16.0 * c.u, 1.0);
    } else {
        let side = Color::rgba(0x34, 0x2C, 0x33, 1.0);
        let lit = Ctx::blend(side, c.a, 0.18 * c.lift);
        c.frame.fill_round_rect(top, 16.0 * c.u, c.col(lit, 1.0));
    }
    c.frame.line(
        c.p(-28.0, -28.0 + dy),
        c.p(28.0, -28.0 + dy),
        2.0 * c.u,
        c.col(LIGHT, 0.3),
    );
    let ink = if c.main { DARK } else { c.a };
    (ink, if c.main { 0.8 } else { 0.78 })
}
