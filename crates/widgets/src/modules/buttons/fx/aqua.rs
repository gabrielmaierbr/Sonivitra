//! Aqua: símbolos brancos sem fundo; o principal maior, encolhendo um pouco
//! com o clique; os outros ganham um halo e a cor A com o mouse.

use sonivitra_render::Color;

use super::Ctx;

pub(super) fn paint(c: &Ctx) -> (Color, f32) {
    let white = Color::rgba(0xFA, 0xFA, 0xFF, 1.0);
    if c.main {
        return (white, 1.05 * (1.0 - 0.1 * c.press));
    }
    if c.lift > 0.0 {
        let (x, y) = c.p(0.0, 0.0);
        c.frame
            .fill_circle(x, y, 28.0 * c.u, c.col(c.a, 0.12 * c.lift));
    }
    (Ctx::blend(white, c.a, c.lift), 0.86)
}
