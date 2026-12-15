//! Trança: dois fios (A e B) se cruzam e convergem na posição atual.

use sonivitra_render::{Color, Rect};

use super::Ctx;

pub fn paint(x: &Ctx) {
    rest_and_head(x, || {
        let amp = x.v(10.0);
        let w = (3.8 * x.u).max(1.5);
        x.polyline(&x.wave(amp, -1.0, 0.75), w, x.b);
        x.polyline(&x.wave(amp, 1.0, 0.75), w, x.a);
    });
}

/// O trilho que falta, os fios (`draw`) e a cabeça com miolo escuro.
pub fn rest_and_head(x: &Ctx, draw: impl Fn()) {
    let gap = 9.0 * x.u;
    let th = (3.0 * x.u).max(1.0);
    if x.head + gap < x.area.right() {
        x.frame.fill_round_rect(
            Rect::new(
                x.head + gap,
                x.mid - th / 2.0,
                x.area.right() - x.head - gap,
                th,
            ),
            th / 2.0,
            x.rest,
        );
    }
    draw();
    x.frame
        .fill_circle(x.head, x.mid, (5.8 * x.u).max(2.5), x.a);
    x.frame.fill_circle(
        x.head,
        x.mid,
        (2.3 * x.u).max(1.0),
        Color::rgba(0x11, 0x14, 0x25, x.opacity),
    );
}
