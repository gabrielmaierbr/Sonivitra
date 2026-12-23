//! Só a palavra cantada: ela aparece no lugar dela e some quando a próxima
//! chega; o resto da linha não é desenhado.

use sonivitra_render::{Frame, Rect, TextStyle};

use super::slide::{word_at, word_before};
use super::{Rows, SungColors};
use crate::modules::easing::smoothstep;

/// Ideogramas e kana são escritos sem espaços entre as palavras.
fn unspaced(c: char) -> bool {
    ('\u{2E80}'..='\u{9FFF}').contains(&c) || ('\u{F900}'..='\u{FAFF}').contains(&c)
}

/// O trecho a mostrar agora (bytes): a palavra inteira ou, na escrita sem
/// espaços, só o pedaço que tem tempo.
pub fn shown(text: &str, s: sonivitra_lyrics::Sung) -> (usize, usize) {
    let word = word_at(text, s.word.0);
    let timed = text.get(s.word.0..s.word.1);
    if timed.is_some_and(|t| t.chars().any(unspaced)) {
        s.word
    } else {
        word
    }
}

/// O que estava à mostra antes do trecho que começa em `start`.
fn previous(text: &str, start: usize) -> Option<(usize, usize)> {
    let head = text.get(..start)?.trim_end();
    let last = head.chars().next_back()?;
    if unspaced(last) {
        return Some((head.len() - last.len_utf8(), head.len()));
    }
    word_before(text, start)
}

/// Opacidade da palavra atual e da anterior.
fn alphas(text: &str, s: sonivitra_lyrics::Sung, still: bool) -> (f32, f32) {
    if shown(text, s).0 != s.word.0 {
        // Outra sílaba da mesma palavra: ela já está à mostra.
        return (1.0, 0.0);
    }
    let a = match still {
        true if s.frac > 0.0 => 1.0,
        true => 0.0,
        false => smoothstep((s.frac * 4.0).clamp(0.0, 1.0)),
    };
    (a, 1.0 - a)
}

#[allow(clippy::too_many_arguments)]
pub fn paint(
    frame: &Frame<'_>,
    style: &TextStyle,
    text: &str,
    wrap: f32,
    s: sonivitra_lyrics::Sung,
    rows: Rows,
    c: SungColors,
    still: bool,
) {
    let now = shown(text, s);
    let (a, b) = alphas(text, s, still);
    let u16_at = |i: usize| {
        let head = text.char_indices().take_while(|(k, _)| *k < i);
        head.map(|(_, c)| c.len_utf16() as u32).sum::<u32>()
    };
    let draw = |(from, to): (usize, usize), alpha: f32| {
        if alpha <= 0.0 {
            return;
        }
        let (from, to) = (u16_at(from), u16_at(to));
        for r in style.range_rects(text, wrap, from, to.saturating_sub(from)) {
            let (y, h) = rows.of(r);
            frame.push_clip(Rect::new(rows.tr.x + r.x, y - 1.0, r.w, h + 2.0));
            frame.text(text, style, rows.tr, c.lit.with_alpha(c.lit.a * alpha));
            frame.pop_clip();
        }
    };
    if let Some(before) = previous(text, now.0) {
        draw(before, b);
    }
    draw(now, a);
}

#[cfg(test)]
mod tests {
    use super::*;
    use sonivitra_lyrics::Sung;

    fn at(word: (usize, usize), frac: f32) -> Sung {
        Sung {
            done: word.0,
            word,
            frac,
        }
    }

    #[test]
    fn palavra_inteira_mesmo_por_silaba() {
        let t = "A noite dança";
        // Segunda sílaba de "noite": a palavra toda, já acesa.
        assert_eq!(shown(t, at((5, 7), 0.1)), (2, 7));
        assert_eq!(alphas(t, at((5, 7), 0.0), false), (1.0, 0.0));
        // Começando: a anterior some enquanto ela aparece.
        assert_eq!(alphas(t, at((2, 5), 0.0), false), (0.0, 1.0));
        assert_eq!(alphas(t, at((2, 5), 0.5), false), (1.0, 0.0));
        assert_eq!(previous(t, 2), Some((0, 1)));
        assert_eq!(previous(t, 0), None);
    }

    #[test]
    fn escrita_sem_espacos_mostra_so_o_trecho() {
        let t = "夜が踊る";
        assert_eq!(shown(t, at((3, 6), 0.5)), (3, 6));
        assert_eq!(previous(t, 3), Some((0, 3)));
        // Hangul tem espaços entre as palavras.
        let k = "밤이 춤춘다";
        assert_eq!(shown(k, at((0, 3), 0.5)), (0, 6));
    }
}
