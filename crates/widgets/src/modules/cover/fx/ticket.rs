//! Ingresso: recortes redondos nas laterais e uma serrilha fina.

use sonivitra_render::Color;

use super::{Ctx, Path};

pub(super) fn mask() -> Path {
    Path::new(-73.0, -52.0)
        .l(73.0, -52.0)
        .l(73.0, -15.0)
        .arc((73.0, 0.0, 15.0), 270.0, 90.0)
        .l(73.0, 52.0)
        .l(-73.0, 52.0)
        .l(-73.0, 15.0)
        .arc((-73.0, 0.0, 15.0), 90.0, -90.0)
}

pub(super) fn paint(c: &Ctx) {
    let m = mask();
    c.art_in(&m);
    for j in 0..14 {
        c.frame.fill_round_rect(
            c.rect(42.0, -46.0 + 7.0 * j as f32, 1.6, 4.0),
            0.8 * c.u,
            c.col(Color::WHITE, 0.86),
        );
    }
    c.outline(&m, 1.1, 0.33);
}
