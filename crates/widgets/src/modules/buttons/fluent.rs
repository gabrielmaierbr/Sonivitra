//! Como o painel de mídia do Windows 11: o principal num círculo cheio; os outros só com o ícone e
//! um quadrado suave no mouse.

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
    let r = r * (1.0 + 0.04 * hover - 0.08 * press);
    if play {
        frame.fill_circle(cx, cy, r, ink.with_alpha((0.9 + 0.1 * hover) * alpha));
        (palette.on_button.with_alpha(alpha), r * 0.8)
    } else {
        if hover > 0.0 {
            let side = r * 1.7;
            frame.fill_round_rect(
                Rect::new(cx - side / 2.0, cy - side / 2.0, side, side),
                side * 0.22,
                ink.with_alpha(0.13 * hover * alpha),
            );
        }
        (ink.with_alpha(alpha), r * 0.78)
    }
}
