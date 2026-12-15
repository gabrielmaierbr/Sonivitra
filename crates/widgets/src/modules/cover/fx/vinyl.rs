//! Vinil: disco com sulcos na cor A, a capa como etiqueta no meio e um
//! reflexo, tudo girando com a música.

use sonivitra_render::{Color, Rect};

use super::{Ctx, Path};

pub(super) fn mask() -> Path {
    Path::circle(0.0, 0.0, 74.0)
}

pub(super) fn paint(c: &Ctx) {
    let (cx, cy) = c.p(0.0, 0.0);
    c.frame.fill_circle(
        cx,
        cy,
        74.0 * c.u,
        c.col(Color::rgba(0x21, 0x1F, 0x35, 1.0), 1.0),
    );
    for j in 0..18 {
        let r = (38.0 + j as f32 * 2.0) * c.u;
        c.frame.stroke_round_rect(
            Rect::new(cx - r, cy - r, r * 2.0, r * 2.0),
            r,
            0.7 * c.u,
            c.col(c.a, 0.18),
        );
    }
    let angle = (c.secs * 90.0) % 360.0;
    let disc = c.screen(&mask());
    c.frame.rotated(angle, cx, cy, || {
        // Reflexo: uma faixa clara de lado a lado, só sobre o disco.
        if c.frame.push_shape_clip(&disc) {
            c.fill(
                &Path {
                    pts: vec![(-65.0, -65.0), (-30.0, -80.0), (65.0, 65.0), (30.0, 80.0)],
                },
                Color::WHITE,
                0.13,
            );
            c.frame.pop_shape_clip();
        }
        let label = 37.0 * c.u;
        c.art(
            Rect::new(cx - label, cy - label, label * 2.0, label * 2.0),
            label,
        );
    });
    c.frame.fill_circle(
        cx,
        cy,
        4.5 * c.u,
        c.col(Color::rgba(0x12, 0x13, 0x1D, 1.0), 1.0),
    );
    c.outline(&mask(), 1.1, 0.33);
}
