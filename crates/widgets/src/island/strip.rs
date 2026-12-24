//! Texto da ilha recolhida: a linha cantada, com a romanização, ou o nome
//! e o artista.

use sonivitra_render::{Color, Frame, Rect, TextStyle};

use crate::modules::lyrics::gaps;
use crate::modules::lyrics::options::{Gaps, Romanization, WordSync};
use crate::modules::lyrics::sung::slide::slide;
use crate::modules::lyrics::sung::{self, SungColors, SungLook};
use crate::modules::marquee::marquee_text;
use crate::palette::{Palette, mix};
use crate::widget::{MediaWidget, NowPlaying};

/// Como o texto da ilha recolhida aparece.
#[derive(Debug, Clone, Copy)]
pub struct StripText {
    /// No meio quando cabe.
    pub center: bool,
    /// Com `center`: a pílula inteira, para centralizar no meio exato dela
    /// (sem passar por cima da capa e do espectro).
    pub whole: Option<Rect>,
    /// Tocando: a linha cantada; pausada, o nome da música.
    pub playing: bool,
    /// Destaque por sílaba da linha recolhida (a ilha aberta tem o dela).
    pub words: WordSync,
    /// Espaço que o texto vai ter quando a linha terminar de crescer para
    /// ele; menor que o de agora, não vale.
    pub room: f32,
}

/// O que a linha mostra numa música sem letra com tempos.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum NoLyrics {
    /// Nome e artista.
    #[default]
    Title,
    /// O símbolo dos trechos sem canto.
    Gap,
    Nothing,
}

impl NoLyrics {
    pub fn parse(s: &str) -> Self {
        match s {
            "gap" => Self::Gap,
            "none" => Self::Nothing,
            _ => Self::Title,
        }
    }
}

/// O que aparece no lugar da linha cantada.
enum Rest {
    /// O símbolo dos trechos sem canto: quanto dele aparece e quanto do
    /// intervalo já passou.
    Symbol {
        mode: Gaps,
        amount: f32,
        frac: f32,
    },
    Nothing,
    /// O nome da música; `dim` menor que 1 = apagado (num trecho sem canto).
    Title {
        dim: f32,
    },
}

/// Espaço do símbolo dos trechos sem canto, em DIP.
const SYMBOL_W: f32 = 96.0;

fn full_title(now: &NowPlaying) -> String {
    if now.artist.is_empty() {
        now.title.clone()
    } else {
        format!("{} · {}", now.title, now.artist)
    }
}

impl MediaWidget {
    /// Sem linha cantada agora: num trecho sem canto, o símbolo escolhido,
    /// sumir ou o nome da música apagado; numa música sem letra, o que foi
    /// escolhido para ela; pausada, sempre o nome.
    fn strip_rest(&self, now: &NowPlaying, playing: bool) -> Rest {
        let mode = self.line_gaps.get();
        let at = self.lyrics_at.get();
        let pos = at.position_ms;
        let timed = now
            .lyrics
            .as_deref()
            .filter(|l| l.sync != sonivitra_lyrics::Sync::None);
        if !playing {
            return Rest::Title { dim: 1.0 };
        }
        let Some(l) = timed else {
            return match (self.no_lyrics.get(), mode) {
                (NoLyrics::Title, _) => Rest::Title { dim: 1.0 },
                (NoLyrics::Nothing, _) | (NoLyrics::Gap, Gaps::Hide) => Rest::Nothing,
                (NoLyrics::Gap, mode) => Rest::Symbol {
                    // "Apagar" e "deixar como está" não têm o que mostrar
                    // aqui: fica a nota.
                    mode: if mode.draws() { mode } else { Gaps::Note },
                    amount: 1.0,
                    frac: if at.duration_ms > 0 {
                        (pos as f32 / at.duration_ms as f32).clamp(0.0, 1.0)
                    } else {
                        0.0
                    },
                },
            };
        };
        let amount = l.gap(pos);
        match mode {
            _ if !l.in_gap(pos) => Rest::Title { dim: 1.0 },
            mode if mode.draws() => Rest::Symbol {
                mode,
                amount,
                frac: l.gap_progress(pos).unwrap_or(0.0),
            },
            Gaps::Hide => Rest::Nothing,
            Gaps::Dim => Rest::Title {
                dim: 1.0 - 0.6 * amount,
            },
            _ => Rest::Title { dim: 1.0 },
        }
    }

    /// Largura do que a linha recolhida mostra agora (0 = nada).
    pub fn strip_width(&self, now: &NowPlaying, playing: bool) -> f32 {
        let measure = |style: &TextStyle, text: &str| style.measure(text, 100_000.0).0;
        if self.noticing()
            && let Some(n) = self.notice.borrow().as_ref()
        {
            return measure(&self.strip, &n.line());
        }
        if playing && let Some((text, roman, ..)) = self.strip_line(now, WordSync::Off) {
            let small = roman.map_or(0.0, |r| measure(&self.strip_small, &r));
            return measure(&self.strip, &text).max(small);
        }
        match self.strip_rest(now, playing) {
            Rest::Symbol {
                mode: Gaps::Note | Gaps::Dots,
                ..
            } => SYMBOL_W / 2.0,
            Rest::Symbol { .. } => SYMBOL_W,
            Rest::Nothing => 0.0,
            Rest::Title { .. } => measure(&self.strip, &full_title(now)),
        }
    }

    /// Linha cantada agora para a ilha recolhida: texto, romanização (com
    /// a romanização "ambas"), começo, fim e, se o texto é o da letra (não
    /// só a romanização) e `words` acende as sílabas, o trecho cantado.
    /// `None` sem letra com tempos ou num intervalo.
    #[allow(clippy::type_complexity)]
    pub(crate) fn strip_line(
        &self,
        now: &NowPlaying,
        words: WordSync,
    ) -> Option<(
        String,
        Option<String>,
        i64,
        i64,
        Option<sonivitra_lyrics::Sung>,
    )> {
        let at = self.lyrics_at.get();
        let pos = at.position_ms;
        let l = now
            .lyrics
            .as_deref()
            .filter(|l| l.sync != sonivitra_lyrics::Sync::None)?;
        let i = l.shown(pos, self.line_gaps.get() == Gaps::Off)?;
        let line = &l.lines[i];
        let (text, roman) = match (at.romanization, line.roman.as_deref()) {
            (Romanization::Only, Some(r)) => (r.to_string(), None),
            (Romanization::Both, Some(r)) => (line.text.clone(), Some(r.to_string())),
            _ => (line.text.clone(), None),
        };
        let start = line.time_ms.unwrap_or(0);
        let end = line
            .end_ms
            .or_else(|| l.lines.get(i + 1).and_then(|n| n.time_ms))
            .unwrap_or(start + 4_000);
        let sung = (words != WordSync::Off && text == line.text)
            .then(|| l.sung(i, pos))
            .flatten();
        Some((text, roman, start, end, sung))
    }

    /// A linha cantada agora tem romanização para mostrar embaixo (a ilha
    /// recolhida cresce para ela).
    pub fn strip_has_roman(&self, now: &NowPlaying) -> bool {
        self.strip_line(now, WordSync::Off)
            .is_some_and(|s| s.1.is_some())
    }

    pub fn paint_strip_text(
        &self,
        frame: &Frame<'_>,
        palette: &Palette,
        now: &NowPlaying,
        r: Rect,
        alpha: f32,
        opts: StripText,
    ) {
        let StripText {
            center,
            whole,
            playing,
            words,
            room,
        } = opts;
        // Onde começa um texto centralizado de largura `full` que cabe em `r`.
        let place = |full: f32, r: Rect| match whole {
            Some(w) => (w.x + (w.w - full) / 2.0).clamp(r.x, (r.right() - full).max(r.x)),
            None => r.x + (r.w - full) / 2.0,
        };
        if alpha <= 0.0 || r.w < 12.0 {
            return;
        }
        let style = &self.strip;
        // Centralizada: o texto que cabe fica no meio; o que não cabe rola.
        let middle = |text: &str, r: Rect| {
            let full = style.measure(text, 100_000.0).0;
            if center && full < r.w {
                Rect::new(place(full, r), r.y, full + 2.0, r.h)
            } else {
                r
            }
        };
        let line_h = style.measure("Ág", 1000.0).1;
        let at = self.lyrics_at.get();
        let pos = at.position_ms;
        // Pausada: o nome da música em vez da letra.
        // Com um aviso, a linha mostra só ele.
        let notice = self
            .notice
            .borrow()
            .as_ref()
            .filter(|_| self.noticing())
            .map(|n| n.line());
        let sung = self
            .strip_line(now, words)
            .filter(|_| playing && notice.is_none());
        // Com romanização e altura para ela: as duas linhas juntas, no meio.
        let small_h = self.strip_small.measure("Ág", 1000.0).1;
        let two = sung.as_ref().is_some_and(|s| s.1.is_some()) && r.h >= line_h + small_h + 6.0;
        let top = if two {
            r.y + (r.h - line_h - small_h) / 2.0
        } else {
            r.y + (r.h - line_h) / 2.0
        };
        let full_r = r;
        let r = Rect::new(r.x, top, r.w, line_h);
        // Crescendo para o texto: ele já fica como vai ficar, só cortado.
        let r = match room {
            room if room <= r.w => r,
            room if center => Rect::new(r.x - (room - r.w) / 2.0, r.y, room, r.h),
            room => Rect::new(r.x, r.y, room, r.h),
        };
        frame.push_clip(Rect::new(full_r.x, full_r.y, full_r.w, full_r.h));
        match sung {
            Some((text, roman, start, end, sung_part)) => {
                // Rola para a esquerda acompanhando o canto, parada um pouco
                // no começo e no fim da linha.
                let t = ((pos - start) as f32 / (end - start).max(1) as f32 - 0.15) / 0.7;
                let t = t.clamp(0.0, 1.0);
                // Texto que rola desligado: a linha fica parada e o que não
                // cabe termina em reticências.
                let roll = self.marquee_speed.get().0 > 0.0;
                let ease = if at.still || !roll {
                    0.0
                } else {
                    t * t * (3.0 - 2.0 * t)
                };
                let k = ((pos - start) as f32 / 250.0).clamp(0.0, 1.0);
                let draw = |text: &str, style: &TextStyle, r: Rect, c: Color| {
                    let full = style.measure(text, 100_000.0).0;
                    let overflow = full - r.w;
                    let at_x = if overflow > 0.5 && !roll {
                        r
                    } else if overflow > 0.5 {
                        Rect::new(r.x - overflow * ease, r.y, full + 2.0, r.h)
                    } else if center {
                        Rect::new(place(full, r), r.y, full + 2.0, r.h)
                    } else {
                        r
                    };
                    frame.text(
                        text,
                        style,
                        at_x,
                        c.with_alpha(c.a * alpha * (0.4 + 0.6 * k)),
                    );
                };
                let only = words == WordSync::Only && self.design.effects.lyrics.is_none();
                let fits = style.measure(&text, 100_000.0).0 <= r.w + 0.5;
                match sung_part {
                    // Destaque por sílaba, com o efeito escolhido (sem rolar,
                    // a linha que não cabe vai inteira, com reticências).
                    Some(sg) if roll || fits || only => {
                        let full = style.measure(&text, 100_000.0).0;
                        let overflow = full - r.w;
                        // Só a palavra cantada: a linha anda até ela, que tem
                        // de caber à vista.
                        let word = slide(style, &text, full + 2.0, sg, at.still).filter(|_| only);
                        let along = match word {
                            Some(w) => (w.x + (w.w - r.w) / 2.0).clamp(0.0, overflow.max(0.0)),
                            None => overflow * ease,
                        };
                        let tr = if overflow > 0.5 {
                            Rect::new(r.x - along, r.y, full + 2.0, r.h)
                        } else if center {
                            Rect::new(place(full, r), r.y, full + 2.0, r.h)
                        } else {
                            Rect::new(r.x, r.y, full + 2.0, r.h)
                        };
                        let a = alpha * (0.4 + 0.6 * k);
                        let f = |c: Color| c.with_alpha(c.a * a);
                        let colors = SungColors {
                            dim: f(mix(palette.lyrics_dim, palette.lyrics, 0.35).with_alpha(0.8)),
                            lit: match palette.highlight {
                                Some(h) if words != WordSync::Glow => f(h),
                                _ => f(palette.lyrics),
                            },
                            glow: f(palette.highlight.unwrap_or(palette.bar_high)),
                        };
                        sung::paint(
                            frame,
                            style,
                            &text,
                            tr,
                            full + 2.0,
                            sg,
                            SungLook {
                                effect: words,
                                still: at.still,
                                one_line: true,
                                // O efeito de letra do desenho também vale aqui.
                                fx: self.design.effects.lyrics.as_ref().and_then(
                                    crate::modules::lyrics::sung::fx::LyricsFx::from_effect,
                                ),
                            },
                            colors,
                        );
                    }
                    // Sem tempo por palavra: a cor própria dessa letra.
                    None if words != WordSync::Off => {
                        draw(&text, style, r, palette.plain.unwrap_or(palette.lyrics))
                    }
                    _ => draw(&text, style, r, palette.lyrics),
                }
                if let Some(roman) = roman.filter(|_| two) {
                    let rr = Rect::new(r.x, r.bottom(), r.w, small_h);
                    draw(
                        &roman,
                        &self.strip_small,
                        rr,
                        palette.roman.unwrap_or(palette.secondary),
                    );
                }
            }
            None => {
                let mut look = self.design.lyrics.clone();
                look.size = 12.0;
                look.align = if center { "center" } else { "left" }.into();
                // Numa música sem letra, o símbolo tem a cor dela.
                let song = playing
                    && now
                        .lyrics
                        .as_deref()
                        .is_none_or(|l| l.sync == sonivitra_lyrics::Sync::None);
                let symbol = if song && palette.no_lyrics.is_some() {
                    Palette {
                        gap: palette.no_lyrics,
                        ..*palette
                    }
                } else {
                    *palette
                };
                let dim = match self.strip_rest(now, playing) {
                    _ if notice.is_some() => 1.0,
                    Rest::Symbol { mode, amount, frac } => {
                        gaps::paint_gap(
                            mode,
                            frame,
                            style,
                            &look,
                            &symbol,
                            r,
                            pos,
                            frac,
                            alpha * if at.still { amount.round() } else { amount },
                            at.still,
                        );
                        frame.pop_clip();
                        return;
                    }
                    Rest::Nothing => {
                        frame.pop_clip();
                        return;
                    }
                    Rest::Title { dim } => dim,
                };
                let alpha = alpha * dim;
                let c = match (notice.is_some(), dim < 1.0) {
                    (true, _) => None,
                    (_, true) => palette.gap,
                    (_, false) => palette.no_lyrics,
                };
                let c = c.unwrap_or(palette.secondary);
                let text = notice.unwrap_or_else(|| full_title(now));
                let t = {
                    let mut since = self.strip_since.borrow_mut();
                    if since.0 != text {
                        *since = (text.clone(), std::time::Instant::now());
                    }
                    since.1.elapsed().as_secs_f32()
                };
                let color = c.with_alpha(c.a * alpha);
                if at.still {
                    frame.text(&text, style, middle(&text, r), color);
                } else {
                    marquee_text(
                        frame,
                        &text,
                        style,
                        middle(&text, r),
                        color,
                        t,
                        self.marquee_speed.get(),
                    );
                }
            }
        }
        frame.pop_clip();
    }
}
