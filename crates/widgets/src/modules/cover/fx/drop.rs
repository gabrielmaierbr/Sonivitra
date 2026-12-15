//! Gota: gota inclinada com a ponta deslocada para cima à direita.

use super::{Ctx, Path};

pub(super) fn mask() -> Path {
    Path::new(58.0, -72.0)
        .q(57.0, -34.0, 65.0, 8.0)
        .c((79.0, 79.0), (-31.0, 101.0), -61.0, 38.0)
        .c((-94.0, -31.0), (19.0, -50.0), 58.0, -72.0)
}

pub(super) fn paint(c: &Ctx) {
    let m = mask();
    c.art_in(&m);
    c.outline(&m, 1.1, 0.33);
}
