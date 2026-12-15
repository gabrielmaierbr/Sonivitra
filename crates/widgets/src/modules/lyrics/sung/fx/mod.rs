//! Efeitos de letra do formato `.rs` (componentes): cada estilo no seu
//! arquivo, com as duas cores do componente. Animados pelo progresso da
//! palavra cantada, como a demonstração do componente.
//!
//! Aqui fica o que todos usam: onde estão as palavras já cantadas, a atual
//! e o trecho dela já cantado, e como pintar o texto dentro de um pedaço.

mod aqua;
mod dew;
mod echo;
mod fluent;
mod focus;
mod glow;
mod material;
mod metro;
mod spark;
mod wash;

use sonivitra_render::{Color, Frame, Rect, TextStyle};
use sonivitra_storage::effects::Effect;

use super::super::text::sung_rects;
use super::{Rows, SungColors};
use crate::modules::easing::smoothstep;

/// Estilos de efeito de letra.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Style {
    Wash,
    Dew,
    Echo,
    Focus,
    Spark,
    Glow,
    Fluent,
    Metro,
    Material,
    Aqua,
}

impl Style {
    pub fn parse(key: &str) -> Option<Self> {
        Some(match key {
            "wash" => Self::Wash,
            "dew" => Self::Dew,
            "echo" => Self::Echo,
            "focus" => Self::Focus,
            "spark" => Self::Spark,
            "glow" => Self::Glow,
            "fluent11_lyrics" => Self::Fluent,
            "metro_lyrics" => Self::Metro,
            "material_lyrics" => Self::Material,
            "aqua_lyrics" => Self::Aqua,
            _ => return None,
        })
    }
}

/// Efeito de letra pronto para desenhar.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct LyricsFx {
    pub style: Style,
    pub a: Color,
    pub b: Color,
}

impl LyricsFx {
    /// O efeito guardado no desenho, se for de letra e válido.
    pub fn from_effect(e: &Effect) -> Option<Self> {
        let color =
            |v: &str| sonivitra_storage::parse_hex(v).map(|(r, g, b)| Color::rgba(r, g, b, 1.0));
        Some(Self {
            style: Style::parse(&e.style)?,
            a: color(&e.a)?,
            b: color(&e.b)?,
        })
    }
}

/// Tudo o que um efeito precisa para desenhar a linha cantada.
pub(crate) struct Ctx<'a, 'f> {
    pub frame: &'a Frame<'f>,
    pub style: &'a TextStyle,
    pub text: &'a str,
    pub rows: Rows,
    /// Cores da letra (apagada e acesa), com a transparência do quadro.
    pub c: SungColors,
    /// Cores do efeito, com a mesma transparência.
    pub a: Color,
    pub b: Color,
    /// Palavras já cantadas por inteiro (retângulos por linha do texto).
    pub done: Vec<Rect>,
    /// A palavra atual inteira e o trecho dela já cantado.
    pub word: Vec<Rect>,
    pub sweep: Vec<Rect>,
    /// A palavra anterior (para deslizar dela para a atual).
    pub prev: Option<Rect>,
    /// Quanto da palavra atual já foi cantado (0 a 1).
    pub frac: f32,
    pub still: bool,
}

impl Ctx<'_, '_> {
    /// Retângulo na tela de um trecho medido no texto.
    pub fn abs(&self, r: Rect) -> Rect {
        let (y, h) = self.rows.of(r);
        Rect::new(self.rows.tr.x + r.x, y, r.w, h)
    }

    /// Pinta o texto em `color` só dentro de `r` (já na tela).
    pub fn text_in(&self, r: Rect, color: Color) {
        if color.a <= 0.0 || r.w <= 0.0 {
            return;
        }
        self.frame
            .push_clip(Rect::new(r.x, r.y - 2.0, r.w, r.h + 4.0));
        self.frame.text(self.text, self.style, self.rows.tr, color);
        self.frame.pop_clip();
    }

    /// A linha inteira em `color` (a base, por baixo do efeito).
    pub fn base(&self, color: Color) {
        self.frame.text(self.text, self.style, self.rows.tr, color);
    }

    /// Pinta as palavras já cantadas em `color`.
    pub fn done_in(&self, color: Color) {
        for r in &self.done {
            self.text_in(self.abs(*r), color);
        }
    }

    /// Pinta a palavra atual inteira em `color`.
    pub fn word_in(&self, color: Color) {
        for r in &self.word {
            self.text_in(self.abs(*r), color);
        }
    }

    /// Pinta o trecho já cantado da palavra atual em `color`.
    pub fn sweep_in(&self, color: Color) {
        for r in &self.sweep {
            self.text_in(self.abs(*r), color);
        }
    }

    /// A palavra atual (primeiro pedaço, na tela).
    pub fn word_rect(&self) -> Option<Rect> {
        self.word.first().map(|r| self.abs(*r))
    }

    /// Onde a varredura está agora (fim do trecho cantado), na tela.
    pub fn mark(&self) -> Option<(f32, Rect)> {
        let last = self.sweep.last().or(self.word.first())?;
        let r = self.abs(*last);
        let x = if self.sweep.is_empty() {
            r.x
        } else {
            r.right()
        };
        Some((x, r))
    }

    /// Retângulo que desliza da palavra anterior para a atual logo no
    /// começo dela (na mesma linha do texto).
    pub fn slide(&self) -> Option<Rect> {
        let cur = self.word_rect()?;
        match self.prev.map(|r| self.abs(r)) {
            Some(prev) if !self.still && (prev.y - cur.y).abs() < 1.0 => {
                let k = smoothstep(self.frac * 4.0);
                Some(Rect::new(
                    prev.x + (cur.x - prev.x) * k,
                    cur.y,
                    prev.w + (cur.w - prev.w) * k,
                    cur.h,
                ))
            }
            _ => Some(cur),
        }
    }

    /// Escala do efeito: 1 para uma letra de uns 30 DIP de altura.
    pub fn k(&self) -> f32 {
        self.word_rect()
            .map_or(1.0, |r| (r.h / 30.0).clamp(0.35, 2.0))
    }
}

/// Bytes da palavra antes de `start` em `text` (sem os espaços).
fn previous_word(text: &str, start: usize) -> Option<(usize, usize)> {
    let head = text.get(..start)?.trim_end();
    if head.is_empty() {
        return None;
    }
    let from = head
        .char_indices()
        .rev()
        .find(|(_, c)| c.is_whitespace())
        .map_or(0, |(i, c)| i + c.len_utf8());
    Some((from, head.len()))
}

/// Desenha a linha cantada `text` em `tr` com o efeito `fx`.
#[allow(clippy::too_many_arguments)]
pub fn paint(
    frame: &Frame<'_>,
    style: &TextStyle,
    text: &str,
    wrap: f32,
    s: sonivitra_lyrics::Sung,
    rows: Rows,
    c: SungColors,
    fx: LyricsFx,
    still: bool,
) {
    let u16_at = |b: usize| text[..b.min(text.len())].encode_utf16().count() as u32;
    let range = |a: usize, b: usize| {
        let (a, b) = (u16_at(a), u16_at(b));
        style.range_rects(text, wrap, a, b.saturating_sub(a))
    };
    let done = range(0, s.done);
    let word = if s.word.1 > s.word.0 {
        range(s.word.0, s.word.1)
    } else {
        Vec::new()
    };
    let all = sung_rects(style, text, wrap, s, still);
    let sweep = all
        .get(done.len()..)
        .map(<[Rect]>::to_vec)
        .unwrap_or_default();
    let prev = previous_word(text, s.word.0).and_then(|(a, b)| range(a, b).last().copied());
    let fade = c.lit.a;
    let ctx = Ctx {
        frame,
        style,
        text,
        rows,
        c,
        a: fx.a.with_alpha(fx.a.a * fade),
        b: fx.b.with_alpha(fx.b.a * fade),
        done,
        word,
        sweep,
        prev,
        frac: if still {
            if s.frac > 0.0 { 1.0 } else { 0.0 }
        } else {
            s.frac.clamp(0.0, 1.0)
        },
        still,
    };
    match fx.style {
        Style::Wash => wash::paint(&ctx),
        Style::Dew => dew::paint(&ctx),
        Style::Echo => echo::paint(&ctx),
        Style::Focus => focus::paint(&ctx),
        Style::Spark => spark::paint(&ctx),
        Style::Glow => glow::paint(&ctx),
        Style::Fluent => fluent::paint(&ctx),
        Style::Metro => metro::paint(&ctx),
        Style::Material => material::paint(&ctx),
        Style::Aqua => aqua::paint(&ctx),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn todos_os_estilos_do_formato() {
        for key in sonivitra_storage::portable::FxKind::Lyrics.styles() {
            assert!(Style::parse(key).is_some(), "{key}");
        }
    }

    #[test]
    fn palavra_anterior() {
        let t = "A noite dança";
        assert_eq!(previous_word(t, 8), Some((2, 7)));
        assert_eq!(previous_word(t, 2), Some((0, 1)));
        assert_eq!(previous_word(t, 0), None);
    }
}
