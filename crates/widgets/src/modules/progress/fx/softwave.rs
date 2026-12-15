//! Onda suave: um fio só, com a onda atenuada junto à cabeça.

use super::Ctx;

pub fn paint(x: &Ctx) {
    super::braid::rest_and_head(x, || {
        let w = (3.8 * x.u).max(1.5);
        x.polyline(&x.wave(x.v(7.0), 1.0, 0.75), w, x.a);
    });
}
