//! Fluent 11: o principal num círculo cheio com sombra; os outros só com o
//! ícone claro e um quadrado suave com o mouse.

use sonivitra_render::Color;

use super::Ctx;

pub(super) fn paint(c: &Ctx) -> (Color, f32) {
    if c.main {
        let (x, y) = c.p(0.0, 2.0);
        c.frame
            .fill_circle(x, y, 36.0 * c.u, c.col(Color::rgba(0, 0, 0, 1.0), 0.24));
        let (x, y) = c.p(0.0, 0.0);
        c.frame.fill_circle(x, y, 36.0 * c.u, c.col(c.a, 1.0));
        c.frame
            .fill_circle(x, y, 36.0 * c.u, c.col(c.b, 0.23 * c.press));
        return (Color::rgba(0x10, 0x1E, 0x2B, 1.0), 0.8);
    }
    if c.lift > 0.0 {
        c.frame.fill_round_rect(
            c.rect(-30.0, -30.0, 60.0, 60.0),
            9.0 * c.u,
            c.col(Color::WHITE, 0.09 * c.lift),
        );
    }
    (Color::rgba(0xFA, 0xFA, 0xFF, 1.0), 0.78)
}
