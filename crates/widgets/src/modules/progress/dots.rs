//! Pontos: os tocados maiores, o atual maior ainda.

use sonivitra_render::Frame;

use super::Track;
use crate::palette::Palette;

/// Pontos: os tocados maiores, o atual maior ainda.
pub fn paint(frame: &Frame<'_>, _palette: &Palette, track: &Track) {
    let Track {
        area,
        frac,
        mid,
        rest,
        on,
        ..
    } = *track;
    let step = 8.0;
    let n = (area.w / step).floor().max(1.0) as usize;
    let step = area.w / n as f32;
    let now = (frac * n as f32).floor() as usize;
    for i in 0..=n {
        let x = area.x + i as f32 * step;
        let (r, c) = if i == now {
            (3.0, on)
        } else if i < now {
            (2.0, on)
        } else {
            (1.5, rest)
        };
        frame.fill_circle(x, mid, r, c);
    }
}
