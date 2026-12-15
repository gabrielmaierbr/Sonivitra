//! Cristal: prismas de seis lados com faces de luz e sombra; a face clara
//! acende com o toque.

use sonivitra_render::Color;

use super::{Ctx, DARK, LIGHT};

pub(super) fn paint(c: &Ctx) -> (Color, f32) {
    let hex = c.points(
        &[
            (-40.0, 0.0),
            (-21.0, -36.0),
            (21.0, -36.0),
            (40.0, 0.0),
            (21.0, 36.0),
            (-21.0, 36.0),
        ],
        false,
    );
    c.mix_poly(&hex, if c.main { 1.0 } else { 0.64 });
    let light = c.points(
        &[(-40.0, 0.0), (-21.0, -36.0), (21.0, -36.0), (0.0, 0.0)],
        false,
    );
    c.frame
        .fill_polygon(&light, c.col(LIGHT, 0.12 + c.lift * 0.42));
    let shade = c.points(
        &[(-21.0, 36.0), (0.0, 0.0), (40.0, 0.0), (21.0, 36.0)],
        false,
    );
    c.frame.fill_polygon(&shade, c.col(DARK, 0.25));
    (DARK, if c.main { 0.8 } else { 0.78 })
}
