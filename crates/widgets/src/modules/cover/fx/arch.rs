//! Arco: janela de base plana e topo em arco.

use super::{Ctx, Path};

pub(super) fn mask() -> Path {
    Path::new(-60.0, 71.0)
        .l(-60.0, -12.0)
        .arc((0.0, -12.0, 60.0), 180.0, 360.0)
        .l(60.0, 71.0)
}

pub(super) fn paint(c: &Ctx) {
    let m = mask();
    c.art_in(&m);
    c.outline(&m, 1.1, 0.33);
}
