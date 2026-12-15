//! Só os ícones; o do mouse cresce e acende.

use sonivitra_render::{Color, Frame};

use super::Face;
use crate::palette::Palette;

/// Desenha o fundo; devolve a cor e o tamanho do ícone.
pub fn paint(_frame: &Frame<'_>, palette: &Palette, face: &Face) -> (Color, f32) {
    let Face {
        r,
        play,
        hover,
        press,
        alpha,
        ..
    } = *face;
    let ink = palette.button;
    let grow = 1.0 + 0.12 * hover - 0.1 * press;
    let a = (0.78 + 0.22 * hover) * alpha;
    (ink.with_alpha(a), r * if play { 1.05 } else { 0.85 } * grow)
}
