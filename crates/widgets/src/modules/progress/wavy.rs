//! Ondulada: o trecho tocado ondula, o resto é reto (como no Material You).

use sonivitra_render::{Frame, Rect};

use super::Track;
use crate::palette::Palette;

/// Ondulada: o trecho tocado ondula, o resto é reto (como no Material You).
pub fn paint(frame: &Frame<'_>, _palette: &Palette, track: &Track) {
    let Track {
        area,
        frac,
        mid,
        rest,
        on,
        pos_ms,
        ..
    } = *track;
    // Como no Material You: o trecho tocado ondula, o resto é reto.
    let amp = (area.h / 2.0 - 1.5).clamp(1.0, 3.0);
    let width = 3.0;
    let end = area.x + area.w * frac;
    let gap = 4.0;
    if end + gap < area.right() {
        frame.fill_round_rect(
            Rect::new(end + gap, mid - 1.5, area.right() - end - gap, 3.0),
            1.5,
            rest,
        );
    }
    if frac <= 0.0 {
        return;
    }
    let wave = 18.0;
    let phase = (pos_ms as f32 / 1000.0) * std::f32::consts::TAU * 0.6;
    let y = |x: f32| mid + amp * ((x - area.x) / wave * std::f32::consts::TAU - phase).sin();
    let mut x = area.x;
    let mut last = (x, y(x));
    while x < end {
        x = (x + 2.0).min(end);
        let next = (x, y(x));
        frame.line(last, next, width, on);
        last = next;
    }
    frame.fill_circle(area.x, y(area.x), width / 2.0, on);
    frame.fill_circle(last.0, last.1, width / 2.0, on);
}
