//! Metro: mosaico de três blocos retos com uma só capa contínua.

use super::{Ctx, Path};

fn block(x: f32, y: f32, w: f32, h: f32) -> Path {
    Path::new(x, y).l(x + w, y).l(x + w, y + h).l(x, y + h)
}

pub(super) fn paint(c: &Ctx) {
    for b in [
        block(-72.0, -72.0, 87.0, 144.0),
        block(19.0, -72.0, 53.0, 69.0),
        block(19.0, 1.0, 53.0, 71.0),
    ] {
        c.art_in(&b);
    }
}
