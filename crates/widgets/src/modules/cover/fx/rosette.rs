//! Roseta: nove pétalas num contorno contínuo.

use super::{Ctx, Path};

pub(super) fn mask() -> Path {
    let pts = (0..=270)
        .map(|j| {
            let q = j as f32 / 270.0 * std::f32::consts::TAU;
            let r = 66.0 + 8.0 * (q * 9.0 + 1.57).cos();
            (q.cos() * r, q.sin() * r)
        })
        .collect();
    Path { pts }
}

pub(super) fn paint(c: &Ctx) {
    let m = mask();
    c.art_in(&m);
    c.outline(&m, 1.1, 0.33);
}
