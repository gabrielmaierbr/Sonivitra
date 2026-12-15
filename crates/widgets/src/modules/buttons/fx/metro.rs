//! Metro: blocos retos; o principal cheio na cor B, os outros planos com um
//! traço na cor A embaixo ao passar o mouse.

use sonivitra_render::Color;

use super::Ctx;

pub(super) fn paint(c: &Ctx) -> (Color, f32) {
    let white = Color::rgba(0xFA, 0xFA, 0xFF, 1.0);
    let block = c.rect(-40.0, -32.0, 80.0, 64.0);
    if c.main {
        c.frame.fill_rect(block, c.col(c.b, 1.0));
        return (white, 0.74);
    }
    c.frame.fill_rect(block, c.col(white, 0.07 + c.lift * 0.13));
    if c.lift > 0.0 {
        c.frame
            .fill_rect(c.rect(-40.0, 30.0, 80.0, 2.0), c.col(c.a, c.lift));
    }
    (white, 0.78)
}
