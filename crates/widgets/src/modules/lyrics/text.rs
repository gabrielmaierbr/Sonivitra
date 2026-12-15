//! Texto da letra e tempos: o que mostrar de cada linha, a posição na faixa
//! e quanto cada trecho já foi cantado.

use sonivitra_render::{Rect, TextStyle};

use super::options::{Gaps, Romanization, WordSync};

/// Letra num quadro: posição na faixa e se pode animar.
#[derive(Debug, Clone, Copy, Default)]
pub struct LyricsFrame {
    pub position_ms: i64,
    /// Duração da faixa (0 = desconhecida: a barra de progresso fica vazia).
    pub duration_ms: i64,
    /// Sem efeitos de animação: a troca de linha é imediata.
    pub still: bool,
    pub romanization: Romanization,
    pub words: WordSync,
    /// Rolagem feita com a roda do mouse, em DIP (0 = a automática).
    pub scroll: f32,
    pub gaps: Gaps,
    /// Desfoque das linhas que não estão sendo cantadas, de 0 (nenhum) a 1.
    pub blur: f32,
}

/// Duração da rolagem para a próxima linha.
pub const LYRICS_SCROLL_MS: f32 = 350.0;
/// Opacidade das linhas fora de foco.
pub const LYRICS_DIM: f32 = 0.38;

/// Altura (fração da área) onde fica a linha cantada.
pub const LYRICS_ANCHOR: f32 = 0.3;

/// Por quanto tempo o aviso da letra (não encontrada…) fica sem o mouse.
pub const NOTE_SECONDS: f32 = 5.0;

/// Texto principal e, abaixo dele, a romanização (conforme o modo).
pub fn shown_text(line: &sonivitra_lyrics::Line, mode: Romanization) -> (&str, Option<&str>) {
    // Linha vazia (pausa instrumental) vira uma nota.
    let text = if line.text.is_empty() {
        "♪"
    } else {
        line.text.as_str()
    };
    match (mode, line.roman.as_deref()) {
        (Romanization::Both, Some(r)) => (text, Some(r)),
        (Romanization::Only, Some(r)) => (r, None),
        _ => (text, None),
    }
}

/// Retângulos do trecho já cantado: as palavras anteriores inteiras e a
/// atual até a fração cantada (inteira, sem animações).
pub fn sung_rects(
    style: &TextStyle,
    text: &str,
    width: f32,
    s: sonivitra_lyrics::Sung,
    still: bool,
) -> Vec<Rect> {
    let u16_at = |b: usize| text[..b.min(text.len())].encode_utf16().count() as u32;
    let done = u16_at(s.done);
    let mut rects = style.range_rects(text, width, 0, done);
    let (a, b) = (u16_at(s.word.0), u16_at(s.word.1));
    let frac = if still {
        if s.frac > 0.0 { 1.0 } else { 0.0 }
    } else {
        s.frac
    };
    if frac > 0.0 && b > a {
        let word = style.range_rects(text, width, a, b - a);
        let total: f32 = word.iter().map(|r| r.w).sum();
        let mut left = total * frac;
        for r in word {
            if left <= 0.0 {
                break;
            }
            let w = r.w.min(left);
            left -= w;
            rects.push(Rect::new(r.x, r.y, w, r.h));
        }
    }
    rects
}
