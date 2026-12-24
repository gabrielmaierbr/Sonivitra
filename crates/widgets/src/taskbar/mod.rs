//! Barra de tarefas: só a linha cantada da letra.

use sonivitra_lyrics::Lyrics;
use sonivitra_render::{Color, Frame, Rect};

use crate::modules::lyrics::gaps;
use crate::modules::lyrics::options::{Gaps, Romanization, WordSync};
use crate::modules::lyrics::sung::slide::slide;
use crate::modules::lyrics::sung::{self, SungColors, SungLook};
use crate::modules::lyrics::text::sung_rects;
use crate::modules::shapes::rect;
use crate::palette::{Palette, mix};
use crate::widget::{MediaWidget, NowPlaying};

impl MediaWidget {
    /// Larguras para mostrar inteiros o título e o artista, e a letra: a da
    /// linha mais comprida, para o widget não mudar de tamanho a cada linha
    /// (0 = a música não tem letra com tempos).
    pub fn bar_needs(&self, now: &NowPlaying, roman: Romanization) -> (f32, f32) {
        const ROOM: f32 = 100_000.0;
        let info = self
            .title
            .measure(&now.title, ROOM)
            .0
            .max(self.artist.measure(&now.artist, ROOM).0);
        let lyric = now
            .lyrics
            .as_deref()
            .filter(|l| l.sync != sonivitra_lyrics::Sync::None)
            .map_or(0.0, |l| {
                l.lines
                    .iter()
                    .map(|line| {
                        let text = || self.lyrics.measure(&line.text, ROOM).0;
                        match (roman, line.roman.as_deref()) {
                            (Romanization::Only, Some(r)) => self.lyrics.measure(r, ROOM).0,
                            (Romanization::Both, Some(r)) => {
                                text().max(self.roman.measure(r, ROOM).0)
                            }
                            _ => text(),
                        }
                    })
                    .fold(0.0, f32::max)
            });
        // Uma folga: medido e desenhado podem diferir numa fração.
        let pad = |v: f32| if v > 0.0 { v.ceil() + 2.0 } else { 0.0 };
        (pad(info), pad(lyric))
    }

    /// A linha cantada agora e o texto dela; `None` sem letra com tempos ou
    /// num trecho sem canto.
    fn bar_line<'a>(&self, now: &'a NowPlaying) -> Option<(&'a Lyrics, usize, &'a str)> {
        let at = self.lyrics_at.get();
        let l = now.lyrics.as_deref()?;
        if l.sync == sonivitra_lyrics::Sync::None {
            return None;
        }
        let i = l.shown(at.position_ms, at.gaps == Gaps::Off)?;
        let line = &l.lines[i];
        let text = match (at.romanization, line.roman.as_deref()) {
            (Romanization::Only, Some(r)) => r,
            _ => &line.text,
        };
        Some((l, i, text))
    }

    /// Letra embaixo do título com a original e a romanização: as duas não
    /// cabem numa linha só, então ficam também com o lugar do título enquanto
    /// se canta. Vale para a música toda que tem romanização: se dependesse
    /// de cada linha, o título ficaria piscando.
    pub(crate) fn lyric_over_title(&self, now: &NowPlaying) -> bool {
        let d = &self.design;
        d.preset == "taskbar"
            && d.lyrics.visible
            && !d.artist.visible
            && self.lyrics_at.get().romanization == Romanization::Both
            && self
                .bar_line(now)
                .is_some_and(|(l, _, _)| l.lines.iter().any(|x| x.roman.is_some()))
    }

    /// Barra de tarefas: só a linha cantada. Com espaço, ela fica ao lado do
    /// título e do artista; sem espaço, no lugar do artista, que volta sem
    /// letra (ou num trecho sem canto).
    pub(crate) fn paint_lyric_line(
        &self,
        frame: &Frame<'_>,
        palette: &Palette,
        now: &NowPlaying,
        fade: impl Fn(Color) -> Color,
    ) {
        let mut r = self.text_rect(&self.design.lyrics);
        // Ao lado do artista (ele já está à vista) ou no lugar dele.
        let beside = self.design.artist.visible;
        if beside {
            // Centrada no espaço livre de verdade: do fim do título/artista
            // (o espaço deles é reservado, mas o texto costuma ser menor) até
            // o próximo item.
            let d = &self.design;
            let slot = rect(d.title.rect);
            let used = self
                .title
                .measure(&now.title, slot.w)
                .0
                .max(self.artist.measure(&now.artist, slot.w).0)
                .min(slot.w);
            let start = slot.x + used + 12.0;
            if start < r.x {
                r.w += r.x - start;
                r.x = start;
            }
        }
        let style = &self.lyrics;
        let at = self.lyrics_at.get();
        let pos = at.position_ms;
        let line = self.bar_line(now);
        let over = self.lyric_over_title(now);
        if over {
            // A altura toda da barra, com a linha (ou as duas) no meio.
            r = Rect::new(r.x, 0.0, r.w, self.design.size[1]);
            if let Some((l, i, text)) = line
                && l.lines[i].roman.is_none()
            {
                let h = style.measure(text, 100_000.0).1;
                r = Rect::new(r.x, (r.h - h) / 2.0, r.w, h);
            }
        }
        match line {
            Some((l, i, text)) => {
                let line = &l.lines[i];
                let start = line.time_ms.unwrap_or(0);
                // A linha nova aparece em 250 ms.
                let k = if at.still {
                    1.0
                } else {
                    ((pos - start) as f32 / 250.0).clamp(0.0, 1.0)
                };
                // Com o destaque ligado, a letra sem tempo por palavra tem a cor
                // própria dela.
                let plain = self.bar_words
                    && at.words != WordSync::Off
                    && (line.words.is_empty() || text != line.text);
                let c = palette.plain.filter(|_| plain).unwrap_or(palette.lyrics);
                let color = fade(c.with_alpha(c.a * (0.35 + 0.65 * k)));
                // "Ambas": a romanização embaixo, menor; as duas juntas no
                // meio da altura da linha.
                let roman = match (at.romanization, line.roman.as_deref()) {
                    (Romanization::Both, Some(rt)) => Some(rt),
                    _ => None,
                };
                if let Some(rt) = roman {
                    let h1 = style.measure(text, 100_000.0).1;
                    let (rw, h2) = self.roman.measure(rt, 100_000.0);
                    // Com letras grandes numa barra baixa, as duas se
                    // aproximam em vez de sair por baixo.
                    let gap = (r.h - h1 - h2).min(1.0);
                    let gap = if over { gap } else { 1.0 };
                    let top = r.y + (r.h - h1 - gap - h2) / 2.0;
                    let rr = Rect::new(r.x, top + h1 + gap, r.w, h2);
                    // Longa demais: rola com o tempo da linha, como o original.
                    let overflow = (rw - r.w).max(0.0);
                    let offset = if overflow > 0.5 && !at.still {
                        let end = line
                            .end_ms
                            .or_else(|| l.lines.get(i + 1).and_then(|n| n.time_ms))
                            .unwrap_or(start + 4_000);
                        let t = ((pos - start) as f32 / (end - start).max(1) as f32 - 0.15) / 0.7;
                        let t = t.clamp(0.0, 1.0);
                        overflow * t * t * (3.0 - 2.0 * t)
                    } else {
                        0.0
                    };
                    let box_w = if overflow > 0.5 { rw + 2.0 } else { rr.w };
                    let dim = palette.roman.unwrap_or(palette.lyrics_dim);
                    frame.push_clip(rr);
                    frame.text(
                        rt,
                        &self.roman,
                        Rect::new(rr.x - offset, rr.y, box_w, rr.h),
                        fade(dim.with_alpha(dim.a * (0.35 + 0.65 * k))),
                    );
                    frame.pop_clip();
                    r = Rect::new(r.x, top, r.w, h1);
                }
                // Palavra a palavra, se pedido e se a letra tiver os tempos.
                let sung = (self.bar_words && at.words != WordSync::Off && text == line.text)
                    .then(|| l.sung(i, pos))
                    .flatten();
                let full = style.measure(text, 100_000.0).0;
                let overflow = (full - r.w).max(0.0);
                // Sem animação (ou cabendo), a linha fica parada, com reticências.
                if (overflow <= 0.5 || at.still) && sung.is_none() {
                    frame.text(text, style, r, color);
                    return;
                }
                // Linha que não cabe: rola para a esquerda acompanhando o
                // canto (pela palavra cantada ou, sem ela, pelo tempo da
                // linha), parada um pouco no começo e no fim.
                let box_w = if overflow > 0.5 { full + 2.0 } else { r.w };
                let rects = sung.map(|s| sung_rects(style, text, box_w, s, at.still));
                // Só a palavra cantada: ela fica no meio do espaço, inteira.
                let only = at.words == WordSync::Only && self.design.effects.lyrics.is_none();
                let word = sung
                    .filter(|_| only)
                    .and_then(|s| slide(style, text, box_w, s, at.still));
                let offset = if overflow > 0.5 {
                    let lead = match &rects {
                        _ if let Some(w) = word => w.x + (w.w - r.w) / 2.0,
                        Some(rs) => rs.last().map_or(0.0, |q| q.right()) - r.w * 0.5,
                        None => {
                            let end = line
                                .end_ms
                                .or_else(|| l.lines.get(i + 1).and_then(|n| n.time_ms))
                                .unwrap_or(start + 4_000);
                            let t =
                                ((pos - start) as f32 / (end - start).max(1) as f32 - 0.15) / 0.7;
                            let t = t.clamp(0.0, 1.0);
                            overflow * t * t * (3.0 - 2.0 * t)
                        }
                    };
                    lead.clamp(0.0, overflow)
                } else {
                    0.0
                };
                let tr = Rect::new(r.x - offset, r.y, box_w, r.h);
                // Folga embaixo e em cima: alguns efeitos sublinham ou cercam a
                // palavra.
                frame.push_clip(Rect::new(r.x, r.y - 4.0, r.w, r.h + 8.0));
                match sung {
                    Some(sg) => {
                        let dim = fade(
                            mix(palette.lyrics_dim, palette.lyrics, 0.35)
                                .with_alpha(c.a * 0.8 * (0.35 + 0.65 * k)),
                        );
                        let colors = SungColors {
                            dim,
                            lit: match palette.highlight {
                                Some(h) if at.words != WordSync::Glow => h.with_alpha(color.a),
                                _ => color,
                            },
                            glow: palette
                                .highlight
                                .unwrap_or(palette.bar_high)
                                .with_alpha(color.a),
                        };
                        sung::paint(
                            frame,
                            style,
                            text,
                            tr,
                            box_w,
                            sg,
                            SungLook {
                                effect: at.words,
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
                    None => frame.text(text, style, tr, color),
                }
                frame.pop_clip();
            }
            None => {
                // Trecho sem canto: o mesmo símbolo dos widgets da área de
                // trabalho, no lugar da linha.
                let gap = now
                    .lyrics
                    .as_deref()
                    .filter(|l| l.sync != sonivitra_lyrics::Sync::None)
                    .filter(|l| l.in_gap(pos))
                    .map(|l| (l.gap(pos), l.gap_progress(pos)));
                let alpha = fade(Color::rgba(255, 255, 255, 1.0)).a;
                match (at.gaps, gap) {
                    (mode, Some((k, frac))) if mode.draws() => {
                        gaps::paint_gap(
                            mode,
                            frame,
                            &self.lyrics,
                            &self.design.lyrics,
                            palette,
                            r,
                            pos,
                            frac.unwrap_or(0.0),
                            alpha * if at.still { k.round() } else { k },
                            at.still,
                        );
                    }
                    _ if !beside && !now.artist.is_empty() => {
                        frame.text(&now.artist, &self.artist, r, fade(palette.secondary));
                    }
                    _ => {}
                }
            }
        }
    }
}
