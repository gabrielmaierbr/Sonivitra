//! Curva suave sobre as bandas, preenchida até a base.

use sonivitra_render::{Frame, Rect};

use super::{BarOrder, slot};
use crate::palette::Palette;

/// Curva suave sobre as bandas, preenchida até a base.
pub fn paint(
    frame: &Frame<'_>,
    palette: &Palette,
    area: Rect,
    levels: &[f32],
    order: BarOrder,
    opacity: f32,
) {
    let n = levels.len();
    if n < 2 {
        return;
    }
    let mut ordered = vec![0.0; n];
    for (i, &l) in levels.iter().enumerate() {
        ordered[slot(i, n, order)] = l.max(0.0);
    }
    // Catmull-Rom entre os pontos, 4 segmentos por intervalo.
    let at = |i: isize| ordered[i.clamp(0, n as isize - 1) as usize];
    let y = |v: f32| area.bottom() - (v * area.h).max(1.5);
    let step = area.w / (n - 1) as f32;
    let mut top = Vec::with_capacity(n * 4 + 1);
    for i in 0..n as isize - 1 {
        let (p0, p1, p2, p3) = (at(i - 1), at(i), at(i + 1), at(i + 2));
        for k in 0..4 {
            let t = k as f32 / 4.0;
            let (t2, t3) = (t * t, t * t * t);
            let v = 0.5
                * (2.0 * p1
                    + (-p0 + p2) * t
                    + (2.0 * p0 - 5.0 * p1 + 4.0 * p2 - p3) * t2
                    + (-p0 + 3.0 * p1 - 3.0 * p2 + p3) * t3);
            top.push((area.x + (i as f32 + t) * step, y(v.max(0.0))));
        }
    }
    top.push((area.right(), y(at(n as isize - 1))));
    let mut shape = top.clone();
    shape.push((area.right(), area.bottom()));
    shape.push((area.x, area.bottom()));
    frame.fill_polygon(&shape, palette.bar_low.with_alpha(0.55 * opacity));
    for pair in top.windows(2) {
        frame.line(pair[0], pair[1], 2.0, palette.bar_high.with_alpha(opacity));
    }
}
