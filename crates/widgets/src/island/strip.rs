//! Texto da ilha recolhida: a linha cantada, com a romanização, ou o nome
//! e o artista.

use sonivitra_render::{Color, Frame, Rect, TextStyle};

use crate::modules::lyrics::gaps;
use crate::modules::lyrics::options::{Gaps, Romanization, WordSync};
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
}

impl MediaWidget {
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
        let i = l.current(pos)?;
        let line = &l.lines[i];
        // Sem tratamento de trecho sem canto: a última linha fica.
        let quiet = self.line_gaps.get() != Gaps::Off && l.gap(pos) > 0.5;
        if line.text.trim().is_empty() || quiet {
            return None;
        }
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
        let sung = self.strip_line(now, words).filter(|_| playing);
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
                let fits = style.measure(&text, 100_000.0).0 <= r.w + 0.5;
                match sung_part {
                    // Destaque por sílaba, com o efeito escolhido (sem rolar,
                    // a linha que não cabe vai inteira, com reticências).
                    Some(sg) if roll || fits => {
                        let full = style.measure(&text, 100_000.0).0;
                        let overflow = full - r.w;
                        let tr = if overflow > 0.5 {
                            Rect::new(r.x - overflow * ease, r.y, full + 2.0, r.h)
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
                // Trecho sem canto, tocando: o símbolo escolhido, sumir, ou o
                // nome da música apagado.
                let gap = now
                    .lyrics
                    .as_deref()
                    .filter(|l| playing && l.sync != sonivitra_lyrics::Sync::None)
                    .map(|l| (l.gap(pos), l.gap_progress(pos)))
                    .filter(|&(k, _)| k > 0.0);
                let mode = self.line_gaps.get();
                let mut look = self.design.lyrics.clone();
                look.size = 12.0;
                look.align = if center { "center" } else { "left" }.into();
                let area = r;
                let mut dim = 1.0;
                match (mode, gap) {
                    (Gaps::Note | Gaps::Dots, Some((k, _))) => {
                        gaps::paint_note(
                            frame,
                            style,
                            &look,
                            palette,
                            area,
                            pos,
                            alpha * if at.still { k.round() } else { k },
                            at.still,
                            mode == Gaps::Note,
                        );
                        frame.pop_clip();
                        return;
                    }
                    (Gaps::Countdown, Some((k, frac))) => {
                        gaps::paint_countdown(
                            frame,
                            style,
                            &look,
                            palette,
                            area,
                            frac.unwrap_or(0.0),
                            alpha * k,
                        );
                        frame.pop_clip();
                        return;
                    }
                    (Gaps::Hide, Some(_)) => {
                        frame.pop_clip();
                        return;
                    }
                    (Gaps::Dim, Some((k, _))) => dim = 1.0 - 0.6 * k,
                    _ => {}
                }
                let alpha = alpha * dim;
                let text = if now.artist.is_empty() {
                    now.title.clone()
                } else {
                    format!("{} · {}", now.title, now.artist)
                };
                let t = {
                    let mut since = self.strip_since.borrow_mut();
                    if since.0 != text {
                        *since = (text.clone(), std::time::Instant::now());
                    }
                    since.1.elapsed().as_secs_f32()
                };
                let c = palette.secondary;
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
