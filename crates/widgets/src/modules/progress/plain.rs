//! Barra simples: trilho fino e a parte tocada (o desenho padrão).

use sonivitra_render::{Frame, Rect};

use crate::palette::Palette;

/// Barra de progresso: trilho fino e a parte tocada, centrados na altura.
pub fn paint(frame: &Frame<'_>, palette: &Palette, area: Rect, frac: f32, opacity: f32) {
    let h = area.h.clamp(2.0, 4.0);
    let track = Rect::new(area.x, area.y + (area.h - h) / 2.0, area.w, h);
    let c = palette.secondary;
    frame.fill_round_rect(track, h / 2.0, c.with_alpha(c.a * 0.25 * opacity));
    if frac > 0.0 {
        let done = Rect::new(track.x, track.y, (track.w * frac).max(h), h);
        let f = palette.bar_high;
        frame.fill_round_rect(done, h / 2.0, f.with_alpha(f.a * opacity));
    }
}
