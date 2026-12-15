//! Vidro: todos em círculos translúcidos com borda fina.

use sonivitra_render::{Color, Frame, Rect};

use super::Face;
use crate::palette::Palette;

/// Desenha o fundo; devolve a cor e o tamanho do ícone.
pub fn paint(frame: &Frame<'_>, palette: &Palette, face: &Face) -> (Color, f32) {
    let Face {
        cx,
        cy,
        r,
        play,
        hover,
        press,
        alpha,
    } = *face;
    let ink = palette.button;
    let r = r * (1.0 + 0.05 * hover - 0.08 * press);
    let fill = if play { 0.26 } else { 0.14 } + 0.12 * hover;
    frame.fill_circle(cx, cy, r, ink.with_alpha(fill * alpha));
    frame.stroke_round_rect(
        Rect::new(cx - r, cy - r, r * 2.0, r * 2.0),
        r,
        1.0,
        ink.with_alpha((0.35 + 0.25 * hover) * alpha),
    );
    (ink.with_alpha(alpha), r * 0.74)
}
