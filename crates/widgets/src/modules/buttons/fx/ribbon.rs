//! Fita: uma faixa translúcida sob cada botão e um realce cheio no
//! principal e no botão com o mouse; o ícone escurece sobre o realce.

use sonivitra_render::Color;

use super::{Ctx, DARK, LIGHT};

pub(super) fn paint(c: &Ctx) -> (Color, f32) {
    c.mix_rect(c.rect(-46.0, -34.0, 92.0, 68.0), 34.0 * c.u, 0.22);
    let on = if c.main { 1.0 } else { c.lift };
    if on > 0.0 {
        c.mix_rect(c.rect(-42.0, -29.0, 84.0, 58.0), 29.0 * c.u, 0.94 * on);
    }
    (Ctx::blend(LIGHT, DARK, on), if c.main { 0.8 } else { 0.78 })
}
