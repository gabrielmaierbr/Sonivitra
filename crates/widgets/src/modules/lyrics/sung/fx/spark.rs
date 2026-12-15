//! Centelha: a varredura solta faíscas nas cores A e B.

use super::Ctx;

pub fn paint(x: &Ctx) {
    x.base(x.c.dim);
    x.done_in(x.c.lit);
    x.sweep_in(x.a);
    if x.still || x.frac >= 1.0 {
        return;
    }
    let Some((m, r)) = x.mark() else {
        return;
    };
    let k = x.k();
    let mid = r.y + r.h / 2.0;
    for i in 0..7 {
        let age = (x.frac * 1.3 + i as f32 * 0.31).fract();
        let cx = m - age * 14.0 * k + (i as f32 * 2.0).sin() * 8.0 * k;
        let cy = mid - 6.0 * k - age * 25.0 * k;
        let size = 4.5 * k * (1.0 - age);
        let color = if i % 2 == 0 { x.a } else { x.b };
        star(x, cx, cy, size, color.with_alpha(color.a * (1.0 - age)));
    }
}

/// Estrela de quatro pontas.
fn star(x: &Ctx, cx: f32, cy: f32, size: f32, color: sonivitra_render::Color) {
    if size <= 0.2 {
        return;
    }
    let s = size * 0.3;
    let pts = [
        (cx, cy - size),
        (cx + s, cy - s),
        (cx + size, cy),
        (cx + s, cy + s),
        (cx, cy + size),
        (cx - s, cy + s),
        (cx - size, cy),
        (cx - s, cy - s),
    ];
    x.frame.fill_polygon(&pts, color);
}
