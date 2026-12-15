//! Grossa, com um vão entre o tocado e o resto e um ponto no fim.

use sonivitra_render::{Frame, Rect};

use super::Track;
use crate::palette::Palette;

/// Grossa, com um vão entre o tocado e o resto e um ponto no fim (como a
/// barra do Material 3).
pub fn paint(frame: &Frame<'_>, _palette: &Palette, track: &Track) {
    let Track {
        area,
        frac,
        mid,
        rest,
        on,
        ..
    } = *track;
    let h = area.h.clamp(4.0, 8.0);
    let top = mid - h / 2.0;
    let gap = 4.0;
    let end = area.x + area.w * frac;
    if end > area.x {
        frame.fill_round_rect(
            Rect::new(area.x, top, (end - area.x).max(h), h),
            h / 2.0,
            on,
        );
    }
    let start = (end + gap).max(area.x);
    if start < area.right() {
        frame.fill_round_rect(
            Rect::new(start, top, area.right() - start, h),
            h / 2.0,
            rest,
        );
        frame.fill_circle(area.right() - h / 2.0, mid, h / 4.0, on);
    }
}
