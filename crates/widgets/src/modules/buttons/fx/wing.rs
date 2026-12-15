//! Asas: o principal num trapézio; os lados viram asas que abrem ao toque.

use sonivitra_render::Color;

use super::{Ctx, DARK};

pub(super) fn paint(c: &Ctx) -> (Color, f32) {
    if c.main {
        let body = c.points(
            &[
                (-22.0, -36.0),
                (22.0, -36.0),
                (31.0, -34.0),
                (34.0, -25.0),
                (42.0, 24.0),
                (40.0, 33.0),
                (32.0, 36.0),
                (-32.0, 36.0),
                (-40.0, 33.0),
                (-42.0, 24.0),
                (-34.0, -25.0),
                (-31.0, -34.0),
            ],
            false,
        );
        c.mix_poly(&body, 1.0);
        return (DARK, 0.8);
    }
    // A asa se afasta um pouco com o mouse.
    let push = 10.0 * c.lift;
    let shift = |pts: &[(f32, f32)]| -> Vec<(f32, f32)> {
        pts.iter().map(|&(x, y)| (x + push, y)).collect()
    };
    let wing = c.points(
        &shift(&[
            (-49.0, -40.0),
            (34.0, -25.0),
            (44.0, -19.0),
            (40.0, -8.0),
            (15.0, 30.0),
            (2.0, 36.0),
            (-27.0, 36.0),
            (-38.0, 33.0),
            (-39.0, 27.0),
        ]),
        true,
    );
    c.mix_poly(&wing, 0.25 + 0.35 * c.lift);
    let edge = c.points(&shift(&[(-43.0, -38.0), (32.0, -24.0)]), true);
    c.frame.line(edge[0], edge[1], 2.5 * c.u, c.col(c.a, 0.9));
    (c.a, 0.78)
}
