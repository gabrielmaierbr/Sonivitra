//! Estilo terminal: colchetes e ícones em pixels.

use sonivitra_render::{Frame, Rect};

use super::{Button, ControlsView, icons};
use crate::palette::{Palette, mix};

/// Estilo terminal: colchetes e ícones em pixels, como num shell com fonte
/// de programador; o mouse vira um cursor em bloco.
#[allow(clippy::too_many_arguments)]
pub fn paint(
    frame: &Frame<'_>,
    palette: &Palette,
    b: Button,
    (cx, cy, r): (f32, f32, f32),
    view: &ControlsView,
    hover: f32,
    press: f32,
    alpha: f32,
) {
    let ink = palette.button;
    let (w, h) = (r * 1.8, r * 1.55);
    let bx = Rect::new(cx - w / 2.0, cy - h / 2.0, w, h);
    let line = (r * 0.09).max(1.0);
    // Cursor em bloco no mouse; afunda um pouco no clique.
    let block = (hover * 0.92 + press * 0.08).min(1.0);
    if block > 0.0 {
        frame.fill_rect(bx, ink.with_alpha(block * alpha));
    }
    let c = mix(ink, palette.on_button, block).with_alpha(alpha);
    // Colchetes [ ].
    let arm = w * 0.14;
    for (x, d) in [(bx.x, 1.0), (bx.right() - line, -1.0)] {
        frame.fill_rect(Rect::new(x, bx.y, line, h), c);
        let ax = if d > 0.0 { x } else { x + line - arm };
        frame.fill_rect(Rect::new(ax, bx.y, arm, line), c);
        frame.fill_rect(Rect::new(ax, bx.bottom() - line, arm, line), c);
    }
    // Ícones numa grade de pixels.
    let u = (r * 0.13).max(1.0);
    let px = |x: f32, y: f32, pw: f32, ph: f32| {
        frame.fill_rect(Rect::new(cx + x * u, cy + y * u, pw * u, ph * u), c);
    };
    // Triângulo em degraus apontando para a direita, a partir de `x0`.
    let steps = |x0: f32, dir: f32| {
        for i in 0..4 {
            let hgt = 7.0 - 2.0 * i as f32;
            let x = if dir > 0.0 {
                x0 + i as f32
            } else {
                x0 - i as f32 - 1.0
            };
            px(x, -hgt / 2.0, 1.0, hgt);
        }
    };
    match b {
        Button::PlayPause if view.playing > 0.5 => {
            px(-2.5, -3.5, 2.0, 7.0);
            px(0.5, -3.5, 2.0, 7.0);
        }
        Button::PlayPause => steps(-1.5, 1.0),
        Button::Next => {
            steps(-2.5, 1.0);
            px(1.5, -3.5, 1.0, 7.0);
        }
        Button::Previous => {
            steps(2.5, -1.0);
            px(-2.5, -3.5, 1.0, 7.0);
        }
        Button::Shuffle | Button::Repeat => {
            let on = if b == Button::Shuffle {
                view.shuffle > 0.5
            } else {
                view.repeat > 0
            };
            let glyph = if on {
                palette.bar_high.with_alpha(alpha)
            } else {
                c
            };
            if b == Button::Shuffle {
                icons::paint_shuffle(frame, cx, cy, r * 1.1, glyph);
            } else {
                icons::paint_repeat(frame, cx, cy, r * 1.1, view.repeat == 1, glyph);
            }
        }
    }
}
