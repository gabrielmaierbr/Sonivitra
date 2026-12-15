//! Deslizar de palavra em palavra (realce, sublinhado e os efeitos de letra
//! que acompanham a palavra): sai da palavra anterior e chega na atual logo
//! no começo dela. Com tempos por sílaba, só a primeira sílaba desliza; as
//! outras ficam paradas na palavra inteira.

use sonivitra_render::{Rect, TextStyle};

use crate::modules::easing::smoothstep;

/// Palavra inteira (bytes) que contém o byte `b` de `text`.
pub fn word_at(text: &str, b: usize) -> (usize, usize) {
    let b = b.min(text.len());
    let start = text[..b]
        .char_indices()
        .rev()
        .find(|(_, c)| c.is_whitespace())
        .map_or(0, |(i, c)| i + c.len_utf8());
    let end = text[b..]
        .char_indices()
        .find(|(_, c)| c.is_whitespace())
        .map_or(text.len(), |(i, _)| b + i);
    (start, end)
}

/// Palavra inteira antes da que começa em `start`.
pub fn word_before(text: &str, start: usize) -> Option<(usize, usize)> {
    let head = text.get(..start)?.trim_end();
    (!head.is_empty()).then(|| word_at(text, head.len() - 1))
}

/// Retângulo (no texto) de um trecho em bytes; o primeiro pedaço, se
/// quebrar.
pub fn rect_of(style: &TextStyle, text: &str, wrap: f32, (a, b): (usize, usize)) -> Option<Rect> {
    let u16_at = |i: usize| text[..i.min(text.len())].encode_utf16().count() as u32;
    let (a, b) = (u16_at(a), u16_at(b));
    style
        .range_rects(text, wrap, a, b.saturating_sub(a))
        .first()
        .copied()
}

/// Onde está o destaque agora (no texto).
pub fn slide(
    style: &TextStyle,
    text: &str,
    wrap: f32,
    s: sonivitra_lyrics::Sung,
    still: bool,
) -> Option<Rect> {
    let word = word_at(text, s.word.0);
    let cur = rect_of(style, text, wrap, word)?;
    let first = word.0 == s.word.0;
    if still || !first {
        return Some(cur);
    }
    let Some(prev) = word_before(text, word.0).and_then(|w| rect_of(style, text, wrap, w)) else {
        return Some(cur);
    };
    if (prev.y - cur.y).abs() >= 1.0 {
        return Some(cur);
    }
    let k = smoothstep(s.frac * 4.0);
    Some(Rect::new(
        prev.x + (cur.x - prev.x) * k,
        cur.y,
        prev.w + (cur.w - prev.w) * k,
        cur.h,
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn palavras_inteiras() {
        let t = "A noite dança";
        assert_eq!(word_at(t, 0), (0, 1));
        assert_eq!(word_at(t, 2), (2, 7));
        // No meio da palavra (sílaba "te"): a palavra inteira.
        assert_eq!(word_at(t, 5), (2, 7));
        assert_eq!(word_before(t, 8), Some((2, 7)));
        assert_eq!(word_before(t, 2), Some((0, 1)));
        assert_eq!(word_before(t, 0), None);
    }
}
