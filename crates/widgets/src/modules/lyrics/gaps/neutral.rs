//! Trechos sem canto discretos, no jeito do Windows: uma pílula que respira,
//! um trilho fino que enche e três traços.

use std::f32::consts::TAU;

use sonivitra_render::{Frame, Rect};

use super::Spot;
use crate::palette::Palette;

/// Uma pílula só, alargando e estreitando devagar.
pub fn breathe(frame: &Frame<'_>, s: &Spot, palette: &Palette) {
    let b = if s.still {
        0.5
    } else {
        0.5 + 0.5 * (s.sec * TAU / 2.6).sin()
    };
    let (w, h) = ((26.0 + 18.0 * b).min(s.area.w), 3.2);
    let c = palette.lyrics;
    frame.fill_round_rect(
        Rect::new(s.start(w), s.cy - h / 2.0, w, h),
        h / 2.0,
        c.with_alpha(c.a * s.alpha * (0.35 + 0.45 * b)),
    );
}

/// Trilho fino que enche até a próxima linha, com um ponto na ponta.
pub fn countdown_pill(frame: &Frame<'_>, s: &Spot, palette: &Palette, frac: f32) {
    let w = s.width(0.42, 44.0, 168.0);
    let x = s.start(w);
    let dim = palette.lyrics_dim;
    frame.fill_round_rect(
        Rect::new(x, s.cy - 1.0, w, 2.0),
        1.0,
        dim.with_alpha(dim.a * s.alpha * 0.3),
    );
    let fill = (w * frac.clamp(0.0, 1.0)).max(2.0);
    let c = palette.lyrics;
    frame.fill_round_rect(
        Rect::new(x, s.cy - 1.25, fill, 2.5),
        1.25,
        c.with_alpha(c.a * s.alpha * 0.88),
    );
    let tip = palette.highlight.unwrap_or(palette.lyrics);
    frame.fill_circle(x + fill, s.cy, 3.0, tip.with_alpha(tip.a * s.alpha));
}

/// Três traços curtos acendendo em sequência.
pub fn tick(frame: &Frame<'_>, s: &Spot, palette: &Palette) {
    let (dw, dh, gap) = (12.0, 2.6, 6.0);
    let x0 = s.start(3.0 * dw + 2.0 * gap);
    let lit = palette.highlight.unwrap_or(palette.lyrics);
    for i in 0..3 {
        let pulse = if s.still {
            0.75
        } else {
            0.25 + 0.75 * (0.5 + 0.5 * (s.sec * TAU / 1.8 - i as f32 * 1.1).sin())
        };
        let col = if pulse > 0.75 { lit } else { palette.lyrics };
        frame.fill_round_rect(
            Rect::new(x0 + i as f32 * (dw + gap), s.cy - dh / 2.0, dw, dh),
            dh / 2.0,
            col.with_alpha(col.a * s.alpha * pulse),
        );
    }
}
