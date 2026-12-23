//! O quadro: avança as animações e desenha quando é a hora do widget.

use std::time::Instant;

use sonivitra_media::PlaybackState;
use sonivitra_render::{Color, Graphics};
use sonivitra_widgets::widget::LyricsFrame;

use crate::instance::{CARD_FADE, FADE, Instance, LYRICS_RETURN, PALETTE_TAU, controls::animate};
use crate::source::Source;

impl Instance {
    /// Avança a animação e desenha se for a hora deste widget.
    /// Devolve quando quer o próximo quadro (`None` = só quando algo mudar).
    pub(crate) fn step_own(
        &mut self,
        graphics: &Graphics,
        source: &Source,
        dt: f32,
        now: Instant,
    ) -> windows::core::Result<Option<Instant>> {
        if self.island.is_some() {
            return self.step_island(graphics, source, dt, now);
        }
        if self.paused && self.peek_until.is_none() && !self.app_shown {
            // Coberto pela tela cheia: o último quadro fica como está.
            return Ok(None);
        }
        // Nada tocando há um tempo: some, se pedido.
        if source.state == PlaybackState::Playing {
            self.idle_since = None;
        } else if self.idle_since.is_none() {
            self.idle_since = Some(now);
        }
        let idle_until = self
            .hide_idle
            .zip(self.idle_since)
            .map(|(after, since)| since + after);
        // No aplicativo da lista branca ele não some.
        let idle_out = !self.app_shown && idle_until.is_some_and(|t| now >= t);
        let peek_on = self.peek_until.is_some_and(|t| now < t);
        // Fim do "mostrar": some por cima de tudo antes de voltar ao fundo.
        let floats = self.on_top || self.app_shown;
        let leaving = self.peek_until.is_some() && !peek_on && !floats;
        let target = if leaving {
            0.0
        } else if (source.present || self.view.noticing())
            && !self.hidden
            && (peek_on || (!idle_out && !self.global_hidden && !self.app_hidden))
        {
            1.0
        } else {
            0.0
        };
        // Sem efeitos de animação: os estados trocam de uma vez.
        let still = self.appearance.reduce_motion;
        // O cartão da barra responde ao mouse: aparece mais rápido.
        let fade = if self.card { CARD_FADE } else { FADE };
        let step = if still { 1.0 } else { dt / fade.as_secs_f32() };
        self.opacity = if self.opacity < target {
            (self.opacity + step).min(target)
        } else {
            (self.opacity - step).max(target)
        };

        let wanted = self.controls_target(source);
        let controls_settled = if still {
            self.shown = wanted;
            true
        } else {
            animate(&mut self.shown, &wanted, dt)
        };
        let colors = self.target_palette(source);
        let k = if still {
            1.0
        } else {
            1.0 - (-dt / PALETTE_TAU).exp()
        };
        self.palette = self.palette.mix(&colors, k);
        let palette_settled = self.palette.distance(&colors) < 0.004;
        if palette_settled {
            self.palette = colors;
        }

        if self.peek_until.is_some() && !peek_on && (self.opacity <= 0.0 || floats) {
            self.peek_until = None;
            self.host.set_peek(false);
        }
        if self.opacity <= 0.0 && self.is_obs() && !self.hidden {
            // Nada tocando: a janela continua aberta, vazia, para o OBS não
            // a perder.
            if !self.obs_blank {
                self.surface.begin(graphics, Color::TRANSPARENT).present()?;
                self.host.set_visible(true);
                self.obs_blank = true;
            }
            self.drawn_settled = false;
            return Ok(None);
        }
        self.obs_blank = false;
        if self.opacity <= 0.0 {
            // Sem fonte: nada na tela, nada desenhado.
            self.host.set_visible(false);
            self.drawn_settled = false;
            return Ok(None);
        }
        // Letra sincronizada rolada à mão: continua desenhando até ela
        // voltar a acompanhar a música, mesmo com o player pausado.
        let lyrics_returning = self.lyrics_scroll != 0.0
            && source
                .now
                .lyrics
                .as_ref()
                .is_some_and(|l| l.sync != sonivitra_lyrics::Sync::None);
        let settled = controls_settled
            && palette_settled
            && self.opacity == target
            && source.idle
            && source.state != PlaybackState::Playing
            && !lyrics_returning
            && !self.view.animating();
        // Capa girando: uma volta a cada 8 s, só com a música tocando.
        let spin = self.view.design().cover.spin;
        let angle = if !spin {
            0.0
        } else if source.state == PlaybackState::Playing && !still {
            (self.view.cover_angle.get() + dt * 45.0) % 360.0
        } else {
            self.view.cover_angle.get()
        };
        self.view.cover_angle.set(angle);
        if settled && self.drawn_settled {
            // Acorda na hora de sumir por falta de música ou de acabar o
            // "mostrar".
            let wake = [idle_until, self.peek_until]
                .into_iter()
                .flatten()
                .filter(|&t| t > now)
                .min();
            return Ok(wake);
        }
        if now < self.next_frame {
            return Ok(Some(self.next_frame));
        }

        // Outra letra: volta à rolagem automática. Com tempos, a rolagem
        // manual também volta sozinha depois de alguns segundos parada.
        let seen = source
            .now
            .lyrics
            .as_ref()
            .map_or(0, |l| std::sync::Arc::as_ptr(l) as usize);
        if seen != self.lyrics_seen {
            self.lyrics_seen = seen;
            self.lyrics_scroll = 0.0;
        }
        let synced = source
            .now
            .lyrics
            .as_ref()
            .is_some_and(|l| l.sync != sonivitra_lyrics::Sync::None);
        if synced && self.lyrics_scroll != 0.0 && self.lyrics_scrolled_at.elapsed() > LYRICS_RETURN
        {
            self.lyrics_scroll = 0.0;
        }
        // Arrastando o progresso: a posição (e a letra) segue o mouse.
        let position_ms = match self.seeking {
            Some(f) => (f as f64 * source.duration_ms as f64) as i64,
            None => source.position_ms(),
        };
        self.view.lyrics_at.set(LyricsFrame {
            // A letra com o atraso escolhido (o progresso fica como está).
            position_ms: position_ms - self.lyrics_offset,
            duration_ms: source.duration_ms,
            still,
            romanization: self.romanization,
            words: self.word_sync,
            gaps: self.gaps,
            blur: self.blur_lyrics,
            scroll: self.lyrics_scroll,
        });
        let frame = self.surface.begin(graphics, Color::TRANSPARENT);
        // Com margem para os efeitos, o widget começa dentro dela.
        let m = self.view.overflow;
        frame.set_transform(1.0, m, m);
        self.view.paint(
            &frame,
            &self.palette,
            &source.now,
            &source.levels,
            &source.peaks,
            &self.shown,
            self.opacity,
        );
        frame.reset_transform();
        frame.present()?;
        if self.taskbar.is_some() && self.shown.hover.iter().any(|&h| h > 0.0) {
            crate::host::log_mouse(format_args!(
                "quadro: destaque {:.2} {:.2} {:.2}",
                self.shown.hover[0], self.shown.hover[1], self.shown.hover[2]
            ));
        }
        if self.taskbar.is_none() && !self.is_obs() {
            let b = &self.view.design().background;
            let [w, h] = self.view.design().size;
            // Fundo recuado: o que sai do cartão (a capa) também recebe cliques.
            let shape = if b.inset.iter().any(|&v| v > 0.0) {
                "rounded"
            } else {
                b.shape.as_str()
            };
            self.host
                .set_shape(shape, (w, h), b.radius, self.view.overflow);
        }
        self.host.set_visible(true);
        self.drawn_settled = settled;
        self.frames += 1;
        self.next_frame = match self.interval {
            Some(i) => (self.next_frame + i).max(now),
            None => now,
        };
        Ok(Some(self.next_frame))
    }
}
