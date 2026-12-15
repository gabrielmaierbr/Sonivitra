//! Destaque por sílaba: o trecho cantado acende sobre o texto apagado. O que
//! é próprio de cada efeito fica no arquivo dele; aqui fica a ordem do
//! desenho, comum a todos.

use sonivitra_render::{Color, Frame, Rect, TextStyle};

use super::options::WordSync;
use super::text::sung_rects;
use crate::modules::easing::smoothstep;

pub mod edge;
pub mod fx;
pub mod glow;
pub mod marker;
pub mod underline;

/// Cores do destaque por sílaba (já com a transparência do quadro).
#[derive(Clone, Copy)]
pub struct SungColors {
    /// O que falta cantar.
    pub dim: Color,
    /// O trecho cantado.
    pub lit: Color,
    /// O halo do brilho.
    pub glow: Color,
}

/// Como desenhar o destaque por sílaba.
#[derive(Clone, Copy)]
pub struct SungLook {
    pub effect: WordSync,
    /// Sem animações (efeitos do Windows desligados).
    pub still: bool,
    /// Faixa de uma linha só (barra, ilha): vale só a posição na horizontal
    /// dos trechos (a medida centra na vertical numa caixa alta).
    pub one_line: bool,
    /// Efeito do desenho (componente de letra): no lugar de `effect`.
    pub fx: Option<fx::LyricsFx>,
}

/// Onde fica, na vertical, um trecho medido dentro do texto em `tr`.
#[derive(Clone, Copy)]
pub struct Rows {
    pub tr: Rect,
    pub one_line: bool,
}

impl Rows {
    /// Topo e altura da linha do trecho `r`.
    pub fn of(self, r: Rect) -> (f32, f32) {
        if self.one_line {
            (self.tr.y, self.tr.h)
        } else {
            (self.tr.y + r.y, r.h)
        }
    }
}

/// Destaque por sílaba de `text`, desenhado em `tr` (quebrando em `wrap`),
/// com o efeito escolhido: varredura, palavra acendendo, brilho, realce ou
/// sublinhado.
#[allow(clippy::too_many_arguments)]
pub fn paint(
    frame: &Frame<'_>,
    style: &TextStyle,
    text: &str,
    tr: Rect,
    wrap: f32,
    s: sonivitra_lyrics::Sung,
    look: SungLook,
    c: SungColors,
) {
    let SungLook {
        effect,
        still,
        one_line,
        fx,
    } = look;
    let rows = Rows { tr, one_line };
    if let Some(fx) = fx {
        fx::paint(frame, style, text, wrap, s, rows, c, fx, still);
        return;
    }
    let whole = effect.whole();
    let glowing = effect == WordSync::Glow && !still;
    if glowing {
        glow::paint_dim(frame, style, text, wrap, s, c.dim, rows);
    } else {
        frame.text(text, style, tr, c.dim);
    }
    let rects = sung_rects(style, text, wrap, s, still || whole);
    // Só as palavras já cantadas: a atual vem por cima, aos poucos.
    let done = if whole {
        sung_rects(
            style,
            text,
            wrap,
            sonivitra_lyrics::Sung { frac: 0.0, ..s },
            true,
        )
        .len()
    } else {
        rects.len()
    };
    let marked = matches!(effect, WordSync::Marker | WordSync::Underline);
    if marked && let Some(r) = slide(&rects, done, s.frac, still) {
        let (y, h) = rows.of(r);
        if effect == WordSync::Marker {
            marker::paint(frame, tr.x + r.x, y, r.w, h, c.lit);
        } else {
            underline::paint(frame, tr.x + r.x, y, r.w, h, c.lit);
        }
    }
    for (k, r) in rects.iter().enumerate() {
        let (y, h) = rows.of(*r);
        let clip = Rect::new(tr.x + r.x, y - 1.0, r.w, h + 2.0);
        let a = match k {
            _ if k < done => 1.0,
            // Realce e sublinhado: a palavra acende junto com o realce.
            _ if marked => smoothstep(s.frac * 4.0),
            _ => s.frac.clamp(0.0, 1.0),
        };
        if glowing {
            glow::paint_word(frame, style, text, tr, clip, k >= done, a, c);
        }
        frame.push_clip(clip);
        frame.text(text, style, tr, c.lit.with_alpha(c.lit.a * a));
        frame.pop_clip();
    }
    if let Some(r) = rects.last().filter(|_| !still && !whole && s.frac < 1.0) {
        edge::paint(frame, style, text, *r, rows, c.lit);
    }
}

/// Realce e sublinhado: desliza da palavra anterior para a atual logo no
/// começo dela (ou fica na última cantada, entre as palavras).
fn slide(rects: &[Rect], done: usize, frac: f32, still: bool) -> Option<Rect> {
    let current = rects.get(done).copied();
    let previous = done.checked_sub(1).and_then(|i| rects.get(i)).copied();
    match (current, previous) {
        (Some(cur), Some(prev)) if !still && (prev.y - cur.y).abs() < 1.0 => {
            let k = smoothstep(frac * 4.0);
            Some(Rect::new(
                prev.x + (cur.x - prev.x) * k,
                cur.y,
                prev.w + (cur.w - prev.w) * k,
                cur.h,
            ))
        }
        (Some(cur), _) => Some(cur),
        (None, prev) => prev,
    }
}
