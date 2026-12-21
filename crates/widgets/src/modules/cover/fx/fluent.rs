//! Fluent 11: duas lâminas deslocadas (a de trás na cor A) e um canto
//! recortado na diagonal, com a dobra clara.

use sonivitra_render::Color;

use super::{Ctx, Path};

pub(super) fn mask() -> Path {
    Path::new(-59.0, -61.0)
        .l(51.0, -61.0)
        .q(63.0, -61.0, 63.0, -49.0)
        .l(63.0, 39.0)
        .l(30.0, 72.0)
        .l(-59.0, 72.0)
        .q(-71.0, 72.0, -71.0, 60.0)
        .l(-71.0, -49.0)
        .q(-71.0, -61.0, -59.0, -61.0)
}

/// As duas lâminas.
pub(super) fn whole() -> Path {
    let mut pts = mask().pts;
    let (l, t, r, b, k) = (-58.0, -73.0, 71.0, 59.0, 4.0);
    pts.extend([(l + k, t), (r - k, t), (r, t + k), (r, b)]);
    super::hull(pts)
}

pub(super) fn paint(c: &Ctx) {
    c.frame.fill_round_rect(
        c.rect(-58.0, -73.0, 129.0, 132.0),
        12.0 * c.u,
        c.col(c.a, 0.42),
    );
    let m = mask();
    c.art_in(&m);
    c.fill(
        &Path::new(30.0, 72.0)
            .l(30.0, 50.0)
            .q(30.0, 39.0, 41.0, 39.0)
            .l(63.0, 39.0),
        Color::rgba(0xD7, 0xF6, 0xFF, 1.0),
        0.74,
    );
    c.outline(&m, 1.0, 0.19);
}
