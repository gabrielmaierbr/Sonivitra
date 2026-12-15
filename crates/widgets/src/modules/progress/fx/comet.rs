//! Cometa: cabeça luminosa, rastro em degradê de A para B e partículas.

use sonivitra_render::Rect;

use super::Ctx;

pub fn paint(x: &Ctx) {
    let (l, w, h) = (
        x.area.x,
        x.area.w,
        (6.0 * x.u).clamp(3.0, x.area.h.max(3.0)),
    );
    let y = x.mid - h / 2.0;
    x.frame
        .fill_round_rect(Rect::new(l, y, w, h), h / 2.0, x.rest);
    if x.head > l {
        x.frame.fill_linear(
            Rect::new(l, y, x.head - l, h),
            h / 2.0,
            (l, x.mid),
            (x.head, x.mid),
            &[(0.0, x.b), (1.0, x.a)],
        );
    }
    x.halo(x.head, x.mid, 14.0 * x.u + h, x.a, 0.9);
    // Partículas soltas atrás da cabeça.
    for i in 0..19 {
        let k = (i as f32 / 19.0 + x.secs * 0.75).fract();
        let px = x.head - k * 100.0 * x.u;
        if px > l {
            let py = x.mid + x.v((i as f32 * 46.0).sin() * 15.0 * k);
            let a = x.a.with_alpha(x.a.a * (1.0 - k));
            x.frame.fill_circle(px, py, ((2.0 - k) * x.u).max(0.6), a);
        }
    }
    x.frame
        .fill_circle(x.head, x.mid, (6.0 * x.u).max(h * 0.8), x.white(1.0));
}
