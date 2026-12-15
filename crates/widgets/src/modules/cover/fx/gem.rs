//! Gema: pedra de oito faces com quinas assimétricas e facetas de luz.

use sonivitra_render::Color;

use super::{Ctx, Path};

pub(super) fn mask() -> Path {
    Path {
        pts: vec![
            (-40.0, -66.0),
            (26.0, -72.0),
            (72.0, -29.0),
            (65.0, 29.0),
            (22.0, 72.0),
            (-24.0, 62.0),
            (-74.0, 15.0),
            (-64.0, -32.0),
        ],
    }
}

pub(super) fn paint(c: &Ctx) {
    let m = mask();
    c.art_in(&m);
    for facet in [
        [(-40.0, -66.0), (-20.0, -46.0), (-74.0, 15.0)],
        [(26.0, -72.0), (72.0, -29.0), (36.0, -20.0)],
        [(65.0, 29.0), (22.0, 72.0), (20.0, 48.0)],
    ] {
        c.fill(
            &Path {
                pts: facet.to_vec(),
            },
            Color::WHITE,
            0.19,
        );
    }
    c.outline(&m, 1.1, 0.33);
}
