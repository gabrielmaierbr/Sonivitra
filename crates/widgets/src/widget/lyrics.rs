//! Painel de letra do widget: a linha cantada em foco e as vizinhas
//! rolando.

use sonivitra_render::{Color, Frame, Rect, TextStyle};

use crate::modules::blurred_text::blurred_text;
use crate::modules::lyrics::gaps;
use crate::modules::lyrics::options::{Gaps, Romanization, WordSync};
use crate::modules::lyrics::sung::{self, SungColors, SungLook};
use crate::modules::lyrics::text::LyricsFrame;
use crate::modules::lyrics::text::{
    LYRICS_ANCHOR, LYRICS_DIM, LYRICS_SCROLL_MS, NOTE_SECONDS, shown_text,
};
use crate::modules::shapes::rect;
use crate::palette::{Palette, mix};
use crate::widget::{MediaWidget, NowPlaying};

impl MediaWidget {
    /// Letra: a linha cantada em foco, as vizinhas atenuadas, rolando
    /// suavemente para a próxima. Sem tempos, o texto fica parado do começo.
    /// A roda do mouse rola por cima disso ([`LyricsFrame::scroll`]).
    pub(crate) fn paint_lyrics(
        &self,
        frame: &Frame<'_>,
        palette: &Palette,
        now: &NowPlaying,
        opacity: f32,
    ) {
        let full = rect(self.design.lyrics.rect);
        let fade = |c: Color, a: f32| c.with_alpha(c.a * opacity * a);
        let Some(lyrics) = now.lyrics.as_deref().filter(|l| !l.lines.is_empty()) else {
            if let Some(note) = &now.lyrics_note {
                // Resultado: visível por alguns segundos, depois só com o mouse.
                let k = if now.lyrics_note_brief {
                    let mut since = self.note_since.borrow_mut();
                    let key = format!("{}\u{1}{note}", now.title);
                    if since.0 != key {
                        *since = (key, std::time::Instant::now());
                    }
                    let t = since.1.elapsed().as_secs_f32();
                    let alone = 1.0 - ((t - NOTE_SECONDS) / 0.4).clamp(0.0, 1.0);
                    alone.max(self.pointer.get())
                } else {
                    1.0
                };
                if k > 0.0 {
                    let c = palette
                        .no_lyrics
                        .unwrap_or(palette.secondary.with_alpha(palette.secondary.a * 0.8));
                    frame.text(note, &self.artist, full, fade(c, k));
                }
            }
            return;
        };
        // O rodapé só existe para o crédito que a fonte exige (Unison) e só
        // aparece com o mouse sobre o widget; o nome do provedor fica na
        // página Sobre.
        let credit = full.h >= 40.0 && now.lyrics_credit.is_some() && lyrics.credit.is_some();
        let area = if credit {
            Rect::new(full.x, full.y, full.w, full.h - 12.0)
        } else {
            full
        };
        let at = self.lyrics_at.get();
        let mode = at.romanization;
        let gap = (self.design.lyrics.size * self.design.text_scale * 0.45).max(4.0);
        let heights = self.line_heights(lyrics, area.w, mode);
        let block = |i: usize| heights[i] + gap;

        let pos = at.position_ms;
        // Índice "contínuo": durante a rolagem fica entre a linha anterior e
        // a atual, o que move o texto e o destaque juntos.
        let synced = lyrics.sync != sonivitra_lyrics::Sync::None;
        let current = lyrics.current(pos);
        let (focus, anchor_frac) = match current {
            Some(i) => {
                let start = lyrics.lines[i].time_ms.unwrap_or(0);
                let t = if at.still {
                    1.0
                } else {
                    ((pos - start) as f32 / LYRICS_SCROLL_MS).clamp(0.0, 1.0)
                };
                let eased = 1.0 - (1.0 - t).powi(3);
                // A primeira linha não rola de baixo: já espera na âncora.
                ((i as f32 - 1.0 + eased).max(0.0), LYRICS_ANCHOR)
            }
            // Antes da primeira linha cantada: ela já fica onde vai ser
            // cantada, para a letra não saltar quando a voz começa.
            None if synced => (0.0, LYRICS_ANCHOR),
            // Sem tempos: do começo.
            None => (0.0, 0.0),
        };
        // Só a linha cantada (com tempos): ela no alto, sem as vizinhas nem
        // a rolagem.
        let single = (self.design.lyrics.single && synced)
            .then(|| lyrics.shown(pos, at.gaps == Gaps::Off).or(current))
            .map(|i| i.unwrap_or(0));
        // Só a linha cantada numa caixa de uma linha: com a romanização
        // embaixo, a caixa cresce para caber as duas, um terço para cima e o
        // resto para baixo (o que fica em cima é texto, embaixo, a barra).
        let area = match single {
            Some(i) if heights[i] > area.h + 0.5 => {
                let extra = heights[i] - area.h;
                Rect::new(area.x, area.y - extra / 3.0, area.w, heights[i])
            }
            _ => area,
        };
        let (focus, anchor_frac) = match single {
            Some(i) => (i as f32, 0.0),
            None => (focus, anchor_frac),
        };
        let at = if single.is_some() {
            LyricsFrame { scroll: 0.0, ..at }
        } else {
            at
        };
        // Topo da primeira linha, sem a rolagem manual.
        let base = focus.floor().max(0.0) as usize;
        let frac = focus - base as f32;
        let before: f32 = (0..base).map(block).sum();
        let mut top = area.y + area.h * anchor_frac - frac * block(base) - before;
        // Rolagem manual, limitada ao começo e ao fim do texto.
        let total: f32 = (0..lyrics.lines.len()).map(block).sum();
        let auto = area.y - top;
        let scrolled = (auto + at.scroll).clamp(0.0, (total - area.h).max(0.0));
        if at.scroll != 0.0 {
            top = area.y - scrolled;
        }
        // Só a linha cantada: no meio da altura (com a romanização embaixo,
        // as duas juntas).
        if let Some(i) = single {
            top += ((area.h - heights[i]) / 2.0).max(0.0);
        }

        // Intervalo sem canto: a letra esmaece (e o símbolo aparece).
        let mut gap_k = if at.gaps == Gaps::Off || at.scroll != 0.0 {
            0.0
        } else {
            lyrics.gap(pos)
        };
        if at.still {
            gap_k = gap_k.round();
        }
        let shown = if at.gaps == Gaps::Dim {
            1.0 - 0.6 * gap_k
        } else {
            1.0 - gap_k
        };

        // Só a palavra cantada: as outras linhas não aparecem (rolando à mão,
        // a letra volta inteira).
        let only = at.words == WordSync::Only
            && synced
            && at.scroll == 0.0
            && self.design.effects.lyrics.is_none();
        frame.push_clip(area);
        let mut y = top;
        for (i, line) in lyrics.lines.iter().enumerate() {
            let h = heights[i];
            if y > area.bottom() {
                break;
            }
            if single.is_some_and(|c| c != i) {
                y += h + gap;
                continue;
            }
            let away = only && current != Some(i);
            if y + h > area.y && !(away && (current.is_none() || !line.words.is_empty())) {
                let distance = (i as f32 - focus).abs();
                // Sem tempos por palavra, a linha inteira troca com a próxima.
                let alone = if only && line.words.is_empty() {
                    1.0 - distance.min(1.0)
                } else {
                    1.0
                };
                let alpha = shown
                    * alone
                    * if synced && at.scroll == 0.0 {
                        1.0 - distance.min(1.0) * (1.0 - LYRICS_DIM)
                    } else {
                        0.9
                    };
                // Desfoque das vizinhas: cresce com a distância da cantada.
                let blur = if at.blur > 0.0 && synced && at.scroll == 0.0 && !only {
                    2.6 * at.blur * distance.min(1.5)
                } else {
                    0.0
                };
                let text = |t: &str, style: &TextStyle, r: Rect, c: Color| {
                    blurred_text(frame, t, style, r, c, blur)
                };
                let (main, roman) = shown_text(line, mode);
                // Sem tempo por palavra não há trecho aceso: a linha em foco
                // tem a cor própria (e, sem tempo nenhum, o texto todo).
                let bright = match palette.plain {
                    Some(c)
                        if at.words != WordSync::Off
                            && (line.words.is_empty() || main != line.text) =>
                    {
                        let k = if synced { 1.0 - distance.min(1.0) } else { 1.0 };
                        mix(palette.lyrics, c, k)
                    }
                    _ => palette.lyrics,
                };
                let color = fade(mix(palette.lyrics_dim, bright, alpha), alpha);
                let mh = self.lyrics.measure(main, area.w).1;
                let main_rect = Rect::new(area.x, y, area.w, mh + 2.0);
                // Linha cantada com tempos por palavra: o trecho já cantado
                // acende por cima da linha atenuada.
                // Antes da primeira linha (introdução), ela já espera apagada
                // no modo palavra a palavra: não aparece cheia e depois apaga.
                // A que vem logo depois de um trecho sem canto, também.
                let waiting = synced
                    && (current.is_none() && i == 0 || single.is_some() && current != Some(i));
                let sung =
                    ((current == Some(i) || waiting) && at.scroll == 0.0 && main == line.text)
                        .then(|| match at.words {
                            WordSync::Off => None,
                            _ => lyrics.sung(i, pos),
                        })
                        .flatten();
                match sung {
                    Some(s) => {
                        let effect = at.words;
                        // A cor escolhida pinta o trecho cantado; no brilho,
                        // ela vai no halo e o texto fica na cor da letra.
                        let colors = SungColors {
                            dim: fade(mix(palette.lyrics_dim, palette.lyrics, 0.35), alpha * 0.8),
                            lit: match palette.highlight {
                                Some(c) if effect != WordSync::Glow => fade(c, alpha),
                                _ => fade(palette.lyrics, alpha),
                            },
                            glow: fade(palette.highlight.unwrap_or(palette.bar_high), alpha),
                        };
                        sung::paint(
                            frame,
                            &self.lyrics,
                            main,
                            main_rect,
                            area.w,
                            s,
                            SungLook {
                                effect,
                                still: at.still,
                                one_line: false,
                                fx: self
                                    .design
                                    .effects
                                    .lyrics
                                    .as_ref()
                                    .and_then(sung::fx::LyricsFx::from_effect),
                            },
                            colors,
                        );
                    }
                    None => text(main, &self.lyrics, main_rect, color),
                }
                if let Some(r) = roman {
                    text(
                        r,
                        &self.roman,
                        Rect::new(area.x, y + mh + 1.0, area.w, h - mh),
                        fade(palette.roman.unwrap_or(palette.lyrics_dim), alpha),
                    );
                }
            }
            y += h + gap;
        }
        if gap_k > 0.0 {
            let alpha = gap_k * opacity;
            gaps::paint_gap(
                at.gaps,
                frame,
                &self.lyrics,
                &self.design.lyrics,
                palette,
                area,
                pos,
                lyrics.gap_progress(pos).unwrap_or(0.0),
                alpha,
                at.still,
            );
        }
        frame.pop_clip();
        // Rolada à mão: botão que volta para a linha cantada, com a seta
        // para o lado onde ela está.
        self.lyrics_return.set(None);
        if synced && at.scroll != 0.0 && area.h >= 40.0 {
            let r = 11.0;
            let (cx, cy) = (area.right() - r - 2.0, area.bottom() - r - 2.0);
            frame.fill_circle(cx, cy, r, palette.button.with_alpha(0.92 * opacity));
            let c = palette.on_button.with_alpha(opacity);
            let d = if at.scroll < 0.0 { 1.0 } else { -1.0 };
            let (w, h) = (4.5, 2.6);
            frame.line((cx - w, cy - h * d), (cx, cy + h * d), 1.8, c);
            frame.line((cx, cy + h * d), (cx + w, cy - h * d), 1.8, c);
            self.lyrics_return
                .set(Some(Rect::new(cx - r, cy - r, r * 2.0, r * 2.0)));
        }
        let mut links = self.credit_links.borrow_mut();
        links.clear();
        let shown = self.pointer.get();
        if credit && shown > 0.0 {
            let row = Rect::new(full.x, full.bottom() - 12.0, full.w, 12.0);
            let dim = fade(palette.secondary, 0.55 * shown);
            if let (Some((from, by)), Some(c)) = (&now.lyrics_credit, &lyrics.credit) {
                {
                    // Da direita para a esquerda: "Letra do X · enviada por Y",
                    // cada parte com o seu link.
                    let link = fade(palette.secondary, 0.8 * shown);
                    let sep = " · ";
                    let w = |t: &str| self.credit.measure(t, 10_000.0).0;
                    let parts: [(&str, Option<&str>); 3] = [
                        (from, Some(c.song_url.as_str())),
                        (sep, None),
                        (by, Some(c.by_url.as_str())),
                    ];
                    let total: f32 = parts.iter().map(|p| w(p.0)).sum();
                    let mut x = (row.right() - total).max(row.x);
                    for (text, url) in parts {
                        let pw = w(text);
                        let r = Rect::new(x, row.y, pw + 0.5, row.h);
                        frame.text(
                            text,
                            &self.credit,
                            r,
                            if url.is_some() { link } else { dim },
                        );
                        if let Some(u) = url
                            && shown > 0.5
                        {
                            links.push((r, u.to_string()));
                        }
                        x += pw;
                    }
                }
            }
        }
    }

    /// Alturas das linhas (com a romanização, se for o caso), medidas uma vez
    /// por letra, largura e modo.
    pub(crate) fn line_heights(
        &self,
        lyrics: &sonivitra_lyrics::Lyrics,
        width: f32,
        mode: Romanization,
    ) -> std::cell::Ref<'_, Vec<f32>> {
        let key = lyrics as *const _ as usize;
        let size = self.design.lyrics.size * self.design.text_scale;
        let stale = {
            let c = self.heights.borrow();
            c.0 != key
                || c.1 != width
                || c.2 != size
                || c.3 != mode
                || c.4.len() != lyrics.lines.len()
        };
        if stale {
            let hs = lyrics
                .lines
                .iter()
                .map(|line| {
                    let (main, roman) = shown_text(line, mode);
                    let mut h = self.lyrics.measure(main, width).1;
                    if let Some(r) = roman {
                        h += 1.0 + self.roman.measure(r, width).1;
                    }
                    h
                })
                .collect();
            *self.heights.borrow_mut() = (key, width, size, mode, hs);
        }
        std::cell::Ref::map(self.heights.borrow(), |c| &c.4)
    }
}
