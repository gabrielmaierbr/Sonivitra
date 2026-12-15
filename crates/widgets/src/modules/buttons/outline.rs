//! Contorno: o círculo enche com o mouse.

use sonivitra_render::{Color, Frame, Rect};

use super::Face;
use crate::palette::{Palette, mix};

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
    let r = r * (1.0 - 0.08 * press);
    let w = (r * if play { 0.1 } else { 0.07 }).max(1.2);
    if hover > 0.0 {
        frame.fill_circle(cx, cy, r, ink.with_alpha(0.9 * hover * alpha));
    }
    frame.stroke_round_rect(
        Rect::new(cx - r + w / 2.0, cy - r + w / 2.0, r * 2.0 - w, r * 2.0 - w),
        r,
        w,
        ink.with_alpha(0.75 * alpha),
    );
    let c = mix(ink, palette.on_button, hover);
    (c.with_alpha(alpha), r * 0.72)
}
