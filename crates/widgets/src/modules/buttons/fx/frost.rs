//! Vidro fosco: esferas de vidro com reflexo e um brilho passeando; o
//! principal tem o miolo nas duas cores.

use sonivitra_render::Color;

use super::{Ctx, DARK, LIGHT};

pub(super) fn paint(c: &Ctx) -> (Color, f32) {
    let r = c.rect(-38.0, -38.0, 76.0, 76.0);
    // Vidro: claro em cima, as cores embaixo.
    c.frame.fill_linear(
        r,
        r.w / 2.0,
        (r.x, r.y),
        (r.x + r.w * 0.3, r.bottom()),
        &[
            (0.0, c.col(Color::WHITE, 0.4)),
            (0.45, c.col(c.a, 0.13 + 0.1 * c.lift)),
            (1.0, c.col(c.b, 0.34 + 0.1 * c.lift)),
        ],
    );
    // Reflexo em arco no alto.
    let n = 16;
    let start = 162.0_f32.to_radians();
    let end = 327.0_f32.to_radians();
    let pts: Vec<(f32, f32)> = (0..=n)
        .map(|i| {
            let ang = start + (end - start) * i as f32 / n as f32;
            c.p(38.0 * ang.cos(), 38.0 * ang.sin())
        })
        .collect();
    for w in pts.windows(2) {
        c.frame.line(w[0], w[1], 1.5 * c.u, c.col(LIGHT, 0.68));
    }
    // Brilho que passeia de um lado a outro.
    let tau = std::f32::consts::TAU;
    let hx = (tau * c.secs / 4.0 + c.sign).sin() * 17.0;
    let (x, y) = c.p(hx, -20.0);
    let hr = 16.0 * c.u;
    c.frame.fill_radial(
        sonivitra_render::Rect::new(x - hr, y - hr, hr * 2.0, hr * 2.0),
        (x, y),
        (hr, hr),
        &[(0.0, c.col(c.a, 0.36)), (1.0, c.col(c.b, 0.0))],
    );
    if c.main {
        c.mix_dot(0.0, 0.0, 31.0, 0.95);
        return (DARK, 0.8);
    }
    (LIGHT, 0.74)
}
