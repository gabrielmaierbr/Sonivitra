//! Material You: folha com dois cantos arredondados e dois em arco largo.

use super::{Ctx, Path};

pub(super) fn mask() -> Path {
    Path::new(-72.0, -61.0)
        .q(-72.0, -72.0, -61.0, -72.0)
        .l(-8.0, -72.0)
        .q(72.0, -72.0, 72.0, 8.0)
        .l(72.0, 61.0)
        .q(72.0, 72.0, 61.0, 72.0)
        .l(8.0, 72.0)
        .q(-72.0, 72.0, -72.0, -8.0)
}

pub(super) fn paint(c: &Ctx) {
    let m = mask();
    c.art_in(&m);
    c.outline(&m, 1.0, 0.19);
}
