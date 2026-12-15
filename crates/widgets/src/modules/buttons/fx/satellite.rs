//! Satélites: núcleo com o degradê e uma órbita girando com um satélite.

use sonivitra_render::Color;

use super::{Ctx, DARK};

pub(super) fn paint(c: &Ctx) -> (Color, f32) {
    let radius = if c.main { 36.0 } else { 30.0 };
    let fill = if c.main { 1.0 } else { 0.14 + c.lift * 0.3 };
    c.mix_dot(0.0, 0.0, radius, fill);
    // Órbita de três quartos de volta, girando com a faixa.
    let turn = (c.secs * 90.0 + c.sign * 90.0).to_radians();
    let orbit = 43.0;
    let n = 30;
    let pts: Vec<(f32, f32)> = (0..=n)
        .map(|i| {
            let ang = std::f32::consts::PI + i as f32 / n as f32 * 1.5 * std::f32::consts::PI;
            c.p(orbit * (ang + turn).cos(), orbit * (ang + turn).sin())
        })
        .collect();
    let line = c.col(c.a, if c.main { 0.65 } else { 0.28 });
    for w in pts.windows(2) {
        c.frame.line(w[0], w[1], 1.5 * c.u, line);
    }
    let end = std::f32::consts::FRAC_PI_2 + turn;
    let (x, y) = c.p(orbit * end.cos(), orbit * end.sin());
    c.frame.fill_circle(x, y, 3.5 * c.u, c.col(c.b, 1.0));
    let ink = if c.main { DARK } else { c.a };
    (ink, if c.main { 0.8 } else { 0.78 })
}
