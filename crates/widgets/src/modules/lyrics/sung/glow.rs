//! Brilho: a palavra cantada acende com um halo desfocado em volta.

use sonivitra_render::{Color, Frame, Rect, TextStyle};

use super::{Rows, SungColors};
use crate::modules::blurred_text::blurred_text;

/// O texto apagado só no que falta cantar (por baixo do cantado ele
/// apareceria dobrado).
pub fn paint_dim(
    frame: &Frame<'_>,
    style: &TextStyle,
    text: &str,
    wrap: f32,
    s: sonivitra_lyrics::Sung,
    dim: Color,
    rows: Rows,
) {
    let tr = rows.tr;
    let u16_at = |b: usize| text[..b.min(text.len())].encode_utf16().count() as u32;
    let from = if s.frac > 0.0 {
        u16_at(s.word.1)
    } else {
        u16_at(s.done)
    };
    let total = text.encode_utf16().count() as u32;
    for r in style.range_rects(text, wrap, from, total.saturating_sub(from)) {
        let (y, h) = rows.of(r);
        frame.push_clip(Rect::new(tr.x + r.x, y - 2.0, r.w + 4.0, h + 4.0));
        frame.text(text, style, tr, dim);
        frame.pop_clip();
    }
}

/// Halo de um trecho cantado (`clip`); a palavra atual (`current`) também
/// troca da apagada para a acesa conforme `a`.
#[allow(clippy::too_many_arguments)]
pub fn paint_word(
    frame: &Frame<'_>,
    style: &TextStyle,
    text: &str,
    tr: Rect,
    clip: Rect,
    current: bool,
    a: f32,
    c: SungColors,
) {
    if current {
        frame.push_clip(clip);
        frame.text(text, style, tr, c.dim.with_alpha(c.dim.a * (1.0 - a)));
        frame.pop_clip();
    }
    frame.push_clip(Rect::new(
        clip.x - 4.0,
        clip.y - 4.0,
        clip.w + 8.0,
        clip.h + 8.0,
    ));
    blurred_text(
        frame,
        text,
        style,
        tr,
        c.glow.with_alpha(c.glow.a * 0.45 * a),
        2.0,
    );
    frame.pop_clip();
}
