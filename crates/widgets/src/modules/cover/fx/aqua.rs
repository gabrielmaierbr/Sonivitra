//! Aqua: capa de curvatura contínua com um disco saindo à direita, de
//! sulcos na cor A e reflexo balançando.

use sonivitra_render::Color;

use super::{Ctx, Path};

pub(super) fn mask() -> Path {
    Path::new(-11.0, -67.0)
        .c((51.0, -67.0), (54.0, -64.0), 54.0, 0.0)
        .c((54.0, 64.0), (51.0, 67.0), -11.0, 67.0)
        .c((-73.0, 67.0), (-76.0, 64.0), -76.0, 0.0)
        .c((-76.0, -64.0), (-73.0, -67.0), -11.0, -67.0)
}

/// A capa e o disco que sai dela.
pub(super) fn whole() -> Path {
    let mut pts = mask().pts;
    pts.extend(Path::circle(13.0, 0.0, 62.0).pts);
    super::hull(pts)
}

pub(super) fn paint(c: &Ctx) {
    let (dx, dy) = c.p(13.0, 0.0);
    c.frame.fill_circle(
        dx,
        dy,
        62.0 * c.u,
        c.col(Color::rgba(0x49, 0x47, 0x55, 1.0), 1.0),
    );
    c.frame.fill_circle(
        dx,
        dy,
        61.0 * c.u,
        c.col(Color::rgba(0x24, 0x25, 0x36, 1.0), 1.0),
    );
    for i in 0..9 {
        let r = 40.0 + 2.5 * i as f32;
        c.stroke_open(
            &Path::default().arc((13.0, 0.0, r), -90.0, 90.0),
            0.7,
            c.a,
            0.21,
        );
    }
    c.frame.rotated(c.drift() * 18.0, dx, dy, || {
        c.fill(
            &Path::new(13.0, 0.0).l(70.0, -20.0).q(78.0, -3.0, 73.0, 7.0),
            c.a,
            0.18,
        );
    });
    let m = mask();
    c.art_in(&m);
    c.outline(&m, 1.0, 0.19);
}
