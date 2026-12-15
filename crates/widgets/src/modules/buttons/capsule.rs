//! Pílulas lado a lado; a do meio cheia.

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
    let k = 1.0 - 0.06 * press;
    let (w, h) = (r * 2.0 * k, r * 1.5 * k);
    let pill = Rect::new(cx - w / 2.0, cy - h / 2.0, w, h);
    if play {
        frame.fill_round_rect(pill, h / 2.0, ink.with_alpha((0.9 + 0.1 * hover) * alpha));
        (palette.on_button.with_alpha(alpha), r * 0.72)
    } else {
        frame.fill_round_rect(pill, h / 2.0, ink.with_alpha((0.12 + 0.14 * hover) * alpha));
        (ink.with_alpha(alpha), r * 0.68)
    }
}
