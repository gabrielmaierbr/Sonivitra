//! Em degradê, do tom das barras baixas ao das altas.

use sonivitra_render::{Frame, Rect};

use super::Track;
use crate::modules::shapes::rounded_outline;
use crate::palette::{Palette, mix};

/// Em degradê, do tom das barras baixas ao das altas.
pub fn paint(frame: &Frame<'_>, palette: &Palette, track: &Track) {
    let Track {
        area,
        frac,
        mid,
        rest,
        opacity,
        ..
    } = *track;
    // Do tom das barras baixas ao das altas, mais grossa.
    let h = area.h.clamp(3.0, 6.0);
    let track = Rect::new(area.x, mid - h / 2.0, area.w, h);
    frame.fill_round_rect(track, h / 2.0, rest);
    let done = Rect::new(track.x, track.y, (track.w * frac).max(h), h);
    if frac <= 0.0 {
        return;
    }
    let outline: Vec<(f32, f32)> = rounded_outline(done.w, done.h, h / 2.0)
        .into_iter()
        .map(|(x, y)| (x + done.x, y + done.y))
        .collect();
    let clipped = frame.push_shape_clip(&outline);
    let slices = 32;
    let sw = track.w / slices as f32;
    for i in 0..slices {
        let x = track.x + i as f32 * sw;
        if x > done.right() {
            break;
        }
        let c = mix(
            palette.bar_low,
            palette.bar_high,
            i as f32 / (slices - 1) as f32,
        );
        frame.fill_rect(
            Rect::new(x, done.y, sw + 0.5, h),
            c.with_alpha(c.a * opacity),
        );
    }
    if clipped {
        frame.pop_shape_clip();
    }
}
