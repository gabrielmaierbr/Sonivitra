//! Em segmentos que enchem um a um.

use sonivitra_render::{Frame, Rect};

use super::Track;
use crate::palette::Palette;

/// Em segmentos que enchem um a um.
pub fn paint(frame: &Frame<'_>, _palette: &Palette, track: &Track) {
    let Track {
        area,
        frac,
        mid,
        rest,
        on,
        ..
    } = *track;
    let (seg, gap) = (10.0, 3.0);
    let n = ((area.w + gap) / (seg + gap)).floor().max(1.0) as usize;
    let seg = (area.w - gap * (n as f32 - 1.0)) / n as f32;
    let h = area.h.clamp(2.0, 4.0);
    let filled = frac * n as f32;
    for i in 0..n {
        let r = Rect::new(area.x + i as f32 * (seg + gap), mid - h / 2.0, seg, h);
        frame.fill_round_rect(r, h / 2.0, rest);
        let part = (filled - i as f32).clamp(0.0, 1.0);
        if part > 0.0 {
            frame.fill_round_rect(Rect::new(r.x, r.y, r.w * part, h), h / 2.0, on);
        }
    }
}
