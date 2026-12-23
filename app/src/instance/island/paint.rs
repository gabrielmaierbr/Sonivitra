//! Quadro da ilha: a mola de abrir e fechar, a linha recolhida e as cores
//! dela.

use std::time::{Duration, Instant};

use sonivitra_media::PlaybackState;
use sonivitra_render::{Color, Graphics};
use sonivitra_widgets::palette::Palette;
use sonivitra_widgets::widget::LyricsFrame;

use crate::instance::{Instance, PALETTE_TAU, controls::animate, island::ISLAND_FADE};
use crate::modules::island_line::line_spectrum;
use crate::source::Source;

impl Instance {
    /// Cores da linha recolhida da ilha: a "cor da ilha" e as cores próprias
    /// da linha.
    pub(crate) fn target_line_palette(&self, source: &Source) -> Palette {
        if let Some(hc) = self.appearance.high_contrast {
            return Palette::high_contrast(hc.window, hc.text, hc.highlight);
        }
        let Some(st) = &self.island else {
            return self.palette;
        };
        crate::modules::island_line::line_palette(
            &st.cfg,
            source.now.palette,
            self.appearance.accent,
            self.appearance.wallpaper,
            &self.custom_colors,
        )
    }

    /// Quadro da ilha: abre e fecha com a mola e desenha a passagem.
    pub(crate) fn step_island(
        &mut self,
        graphics: &Graphics,
        source: &Source,
        dt: f32,
        now: Instant,
    ) -> windows::core::Result<Option<Instant>> {
        use sonivitra_widgets::island;
        let noticing = self.view.noticing();
        let still = self.appearance.reduce_motion;
        let Some(st) = &mut self.island else {
            return Ok(None);
        };
        // Faixa nova: abre sozinha por alguns segundos.
        if !source.now.title.is_empty() && source.now.title != st.last_title {
            if !st.last_title.is_empty() && st.cfg.track_seconds > 0.0 && !st.cfg.never_opens() {
                st.forced_until = Some(now + Duration::from_secs_f32(st.cfg.track_seconds));
            }
            st.last_title = source.now.title.clone();
        }
        let forced = st.forced_until.is_some_and(|t| now < t);
        if st.forced_until.is_some() && !forced {
            st.forced_until = None;
        }
        // Sempre no topo, ou só enquanto é chamada (pelo atalho ou num
        // aplicativo da lista branca).
        let called = st.pinned || st.called_until.is_some_and(|t| now < t);
        self.host
            .set_on_top(st.saved.on_top || called || self.app_shown);
        // Sem música há um tempo: reduz ou some, se pedido.
        if source.state == PlaybackState::Playing {
            st.quiet_since = None;
        } else {
            st.quiet_since.get_or_insert(now);
        }
        let quiet_at = st
            .quiet_since
            .filter(|_| st.saved.idle != "keep")
            .map(|t| t + Duration::from_secs_f32(st.saved.idle_seconds));
        let quiet = quiet_at.is_some_and(|t| now >= t) && !noticing;
        // Reduzir (e voltar ao normal): a linha some com a animação e volta
        // já no tamanho novo.
        let change = quiet != st.quiet;
        let swapping =
            change && st.saved.idle == "shrink" && st.t < 0.01 && !still && self.opacity > 0.0;
        let relayout = change && !swapping;
        if relayout {
            st.quiet = quiet;
            st.cfg = st.shown();
        }
        let quiet_wake = quiet_at.filter(|&t| t > now);
        let quiet_hidden =
            quiet && st.saved.idle == "hide" && !forced && !st.pinned && !self.app_shown;
        let want_open = !st.cfg.never_opens()
            && (st.cfg.open == "always" || st.by_pointer || forced || st.pinned);
        let target = if (source.present || noticing)
            && !self.hidden
            && (!self.global_hidden || forced || st.pinned)
            && (!st.covered || forced || st.pinned || self.app_shown)
            // No aplicativo da lista, nem a troca de música mostra; só o atalho.
            && (!self.app_hidden || st.pinned)
            && !quiet_hidden
            && !swapping
        {
            1.0
        } else {
            0.0
        };
        let step = if still {
            1.0
        } else {
            dt / ISLAND_FADE.as_secs_f32()
        };
        self.opacity = if self.opacity < target {
            (self.opacity + step).min(target)
        } else {
            (self.opacity - step).max(target)
        };
        let open_target = if want_open && self.opacity > 0.0 {
            1.0
        } else {
            0.0
        };
        let spring_settled = if still {
            st.t = open_target;
            st.v = 0.0;
            true
        } else {
            island::spring(&mut st.t, &mut st.v, open_target, dt)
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
        let line_colors = self.target_line_palette(source);
        self.line_palette = self.line_palette.mix(&line_colors, k);
        let palette_settled = self.palette.distance(&colors) < 0.004
            && self.line_palette.distance(&line_colors) < 0.004;
        if palette_settled {
            self.palette = colors;
            self.line_palette = line_colors;
        }
        if relayout {
            self.layout_island()?;
            self.drawn_settled = false;
        }
        let Some(st) = &self.island else {
            return Ok(None);
        };
        let (t, g, cfg) = (st.t, st.geom, st.cfg.clone());
        // A linha cresce (e volta) suavemente quando a linha cantada tem
        // romanização para mostrar.
        let playing_now = source.state == PlaybackState::Playing;
        let roman_target =
            if cfg.tall() && cfg.line_text && playing_now && self.view.strip_has_roman(&source.now)
            {
                1.0
            } else {
                0.0
            };
        let roman = if still {
            roman_target
        } else {
            let step = (dt * 6.0).min(1.0);
            st.roman + (roman_target - st.roman) * step
        };
        let roman = if (roman - roman_target).abs() < 0.01 {
            roman_target
        } else {
            roman
        };
        let roman_moving = roman != roman_target;
        // O comprimento segue o texto que ela mostra agora.
        let line_as = |rect, angle| {
            let mut c = line_parts(&cfg, &self.line_palette, &self.appearance, rect, angle);
            c.pictures = island::line_pictures(&cfg, &st.pictures);
            c
        };
        let fit = cfg.fits_text().then(|| {
            let c = line_as(g.collapsed, 0.0).turned(cfg.turn_degrees());
            let text = self.view.strip_width(&source.now, playing_now);
            island::fitted_length(&c, text, cfg.line_center && cfg.line_middle)
        });
        let length = match (st.length, fit) {
            (Some(now), Some(to)) if !still && (now - to).abs() > 0.5 => {
                Some(now + (to - now) * (1.0 - (-dt * 9.0).exp()))
            }
            _ => fit,
        };
        let length_moving = length != fit;
        let forced_until = st.forced_until;
        if self.opacity <= 0.0 {
            self.host.set_visible(false);
            self.drawn_settled = false;
            // Sumiu para trocar de tamanho: volta logo.
            return Ok(swapping.then_some(now));
        }
        let playing = source.state == PlaybackState::Playing;
        // Com algo se mexendo (espectro, capa girando, widget aberto), desenha
        // na frequência do widget; parada, só quando algo muda.
        let moving = playing
            && (t > 0.0
                || (cfg.bubble() && (cfg.bubble_ring || cfg.spins()))
                || (cfg.tall() && (cfg.line_spectrum() || cfg.line_text || cfg.spins())));
        // Um GIF na linha anima mesmo sem música, como no widget.
        let gif = t < 1.0
            && !still
            && (0..cfg.pictures.len()).any(|i| cfg.pictures[i].visible && st.pictures.animated(i))
            && !cfg.bubble();
        let settled = spring_settled
            && controls_settled
            && palette_settled
            && !roman_moving
            && !length_moving
            && self.opacity == target
            && !moving
            && !gif
            && !((t > 0.0 || noticing) && self.view.animating());
        // A capa gira no widget aberto (desenho) ou na ilha recolhida (opção).
        let spin = cfg.spins();
        let angle = if (spin || self.view.design().cover.spin) && playing && !still {
            (self.view.cover_angle.get() + dt * 45.0) % 360.0
        } else {
            self.view.cover_angle.get()
        };
        self.view.cover_angle.set(angle);
        if let Some(st) = self.island.as_mut() {
            st.roman = roman;
            if st.length.is_some() != length.is_some() || length_moving {
                self.drawn_settled = false;
            }
            st.length = length;
        }
        if settled && self.drawn_settled {
            let wake = [forced_until.filter(|&w| w > now), quiet_wake]
                .into_iter()
                .flatten()
                .min();
            return Ok(wake);
        }
        if now < self.next_frame {
            return Ok(Some(self.next_frame));
        }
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
        let d = self.view.design();
        let bg_shape = d.background.shape.clone();
        // Recolhida, a ilha tem a opacidade escolhida; abrindo, chega à
        // inteira.
        let faint = cfg.collapsed_opacity + (1.0 - cfg.collapsed_opacity) * t.clamp(0.0, 1.0);
        // Fundo: da linha (cor e opacidade da ilha recolhida) ao do widget
        // aberto (as cores e a opacidade dele), conforme abre.
        let line_bg = self
            .line_palette
            .background
            .with_alpha(cfg.collapsed_opacity);
        let card_bg = self.palette.background.with_alpha(d.background.opacity);
        let base = sonivitra_widgets::palette::mix(line_bg, card_bg, t.clamp(0.0, 1.0));
        let fill = base.with_alpha(base.a * self.opacity);
        // Os cantos do widget aberto são os dele (em px); o arredondamento
        // da ilha vale só para a linha recolhida.
        let card_radius = d.background.radius.min(d.size[1] / 2.0);
        let from = self.island.as_ref().map_or(g.collapsed, |st| st.line());
        let notch = cfg.notch();
        let from_radius = if cfg.bubble() {
            from.w / 2.0
        } else if notch {
            (from.h * 0.45).min(14.0) * cfg.roundness
        } else {
            from.w.min(from.h) / 2.0 * cfg.roundness
        };
        // Aparecendo ou sumindo (sem música, tela cheia, oculta): a linha
        // nasce de um ponto no meio dela e cresce até o tamanho dela.
        let appear = {
            let o = self.opacity.clamp(0.0, 1.0);
            o * o * (3.0 - 2.0 * o)
        };
        let (from, from_radius, line_fill, line_content) = if appear < 1.0 && !still {
            let dot = from.w.min(from.h);
            let seed = sonivitra_render::Rect::new(
                from.x + (from.w - dot) / 2.0,
                from.y + (from.h - dot) / 2.0,
                dot,
                dot,
            );
            // Cresce até o tamanho configurado sem passar dele (a mola da
            // animação de abrir passava e voltava, parecendo um pulo).
            let k = appear;
            let rect = sonivitra_render::Rect::new(
                seed.x + (from.x - seed.x) * k,
                seed.y + (from.y - seed.y) * k,
                seed.w + (from.w - seed.w) * k,
                seed.h + (from.h - seed.h) * k,
            );
            let radius = dot / 2.0 + (from_radius - dot / 2.0) * k;
            let content = ((k - 0.5) / 0.5).clamp(0.0, 1.0);
            (rect, radius, 1.0, content)
        } else {
            (from, from_radius, 1.0, 1.0)
        };
        let line = base.with_alpha(base.a * line_fill);
        // Um movimento dos componentes vale no lugar da animação escolhida.
        let motion = cfg
            .motion
            .as_ref()
            .and_then(island::motion::Motion::from_effect);
        let a = match &motion {
            Some(m) => {
                let f = m.frame(t, from, g.card, from_radius, card_radius);
                if cfg.bubble() {
                    island::bubble::flow(f, from, g.card, cfg.bubble_way())
                } else {
                    f
                }
            }
            None if cfg.bubble() => island::open_from_bubble(
                &cfg.anim,
                t,
                from,
                g.card,
                from_radius,
                card_radius,
                cfg.bubble_way(),
            ),
            None => island::open_frame(&cfg.anim, t, from, g.card, from_radius, card_radius),
        };
        let frame = self.surface.begin(graphics, Color::TRANSPARENT);
        frame.reset_transform();
        // A opacidade do widget inteiro vale para ele aberto; a linha
        // recolhida tem a dela.
        let whole = 1.0 + (self.view.whole_opacity(&self.palette) - 1.0) * t.clamp(0.0, 1.0);
        if whole < 1.0 {
            frame.push_fade(whole);
        }
        // O notch fica preso à borda de cima: nada aparece acima dela.
        if notch {
            let keep = if g.bottom {
                sonivitra_render::Rect::new(0.0, -10_000.0, 10_000.0, 10_000.0 + g.top)
            } else {
                sonivitra_render::Rect::new(0.0, g.top, 10_000.0, 10_000.0)
            };
            frame.push_clip(keep);
        }
        let shape = |r: sonivitra_render::Rect, radius: f32, color: Color| {
            if color.a <= 0.0 {
                return;
            }
            if notch {
                island::paint_notch(&frame, r, radius, g.top, g.bottom, color);
            } else {
                frame.fill_round_rect(r, radius, color);
            }
        };
        // Contorno do widget aberto no formato escolhido para o fundo
        // (pílula, hexágono…), também no notch; `None` é o retângulo
        // arredondado (ou o notch).
        let card_outline = |r: sonivitra_render::Rect, radius: f32| {
            sonivitra_widgets::modules::shapes::outline(&bg_shape, r.w, r.h, radius).map(|p| {
                p.into_iter()
                    .map(|(x, y)| (x + r.x, y + r.y))
                    .collect::<Vec<_>>()
            })
        };
        // A linha (ou o notch) recolhida, quando o widget não cresce dela.
        // A bolha presa à borda também tem o formato do notch.
        if cfg.bubble() && notch {
            island::paint_notch(
                &frame,
                from,
                from.w / 2.0,
                g.top,
                g.bottom,
                line.with_alpha(line.a * a.collapsed),
            );
        }
        if !cfg.bubble() {
            shape(
                from,
                from_radius,
                line.with_alpha(line.a * a.collapsed_fill),
            );
        }
        // Fundo do widget, crescendo ou aparecendo.
        let grow = if cfg.bubble() && a.morph {
            (a.t / 0.25).min(1.0)
        } else {
            1.0
        };
        let card_fill = fill.with_alpha(fill.a * grow * a.fill);
        // Quando o widget cresce da linha, ela começa com o formato da
        // linha e passa aos poucos ao do widget: recolhida, a ilha nunca tem
        // o formato do widget aberto.
        let shaped = if a.morph {
            let k = ((t - 0.1) / 0.5).clamp(0.0, 1.0);
            k * k * (3.0 - 2.0 * k)
        } else {
            1.0
        };
        match card_outline(a.rect, a.radius) {
            Some(points) => {
                if shaped < 1.0 {
                    shape(
                        a.rect,
                        a.radius,
                        card_fill.with_alpha(card_fill.a * (1.0 - shaped)),
                    );
                }
                if shaped > 0.0 && card_fill.a > 0.0 {
                    frame.fill_polygon(&points, card_fill.with_alpha(card_fill.a * shaped));
                }
            }
            None => shape(a.rect, a.radius, card_fill),
        }
        let motion_paint = island::motion::Paint {
            frame: &frame,
            t,
            from,
            card: g.card,
            card_radius,
            open: &a,
            fill,
            opacity: self.opacity,
        };
        if let Some(m) = &motion
            && t > 0.0
        {
            m.paint(&motion_paint);
        }
        let rect = if cfg.bubble() || !a.morph {
            from
        } else {
            a.rect
        };
        let angle = if spin { angle } else { 0.0 };
        let mut c = line_parts(&cfg, &self.line_palette, &self.appearance, rect, angle);
        if let Some(st) = &self.island {
            c.pictures = island::line_pictures(&cfg, &st.pictures);
        }
        let turn = cfg.turn_degrees();
        let (mx, my) = c.middle();
        let c = c.turned(turn);
        // O espectro de baixo é recortado pela forma que a linha tem agora.
        let line_radius = if cfg.bubble() || !a.morph {
            from_radius
        } else {
            a.radius
        };
        let line_outline = if notch {
            island::notch_outline(rect, line_radius, g.top, g.bottom)
        } else {
            island::outline_of(c.rect, line_radius)
        };
        let inside = || {
            if cfg.floors() {
                let floor = island::Floor {
                    look: &cfg.floor,
                    outline: &line_outline,
                    gain: cfg.spectrum_sensitivity,
                    color: c.look.color,
                    order: self.view.bar_order,
                };
                let alpha = a.collapsed * line_content * faint;
                let levels = &source.levels;
                island::paint_floor(&frame, &self.line_palette, levels, c.rect, &floor, alpha);
            }
            // O fundo já foi desenhado acima: aqui só o que vai dentro dele.
            island::paint_collapsed(
                &frame,
                &self.line_palette,
                &source.now,
                &source.levels,
                &c,
                // A bolha desenha o próprio fundo; a linha já foi desenhada acima.
                line.with_alpha(if cfg.bubble() && !notch { line.a } else { 0.0 }),
                a.collapsed * line_content * faint,
            );
            if let Some(st) = &self.island {
                let alpha = a.collapsed * line_content * faint;
                island::paint_pictures(&frame, &c, &st.pictures, still, alpha);
            }
            if cfg.tall() && cfg.line_text && c.rect.h >= 16.0 {
                let free = island::live_text_rect(&c);
                let room = match (fit, length) {
                    (Some(to), Some(now)) => free.w + to - now,
                    _ => 0.0,
                };
                self.view.paint_strip_text(
                    &frame,
                    &self.line_palette,
                    &source.now,
                    free,
                    a.collapsed * line_content * faint,
                    sonivitra_widgets::island::StripText {
                        center: cfg.line_center,
                        whole: cfg.line_middle.then_some(c.rect),
                        playing,
                        words: self.line_word_sync,
                        room,
                    },
                );
            }
        };
        if turn == 0.0 {
            inside();
        } else {
            frame.rotated(turn, mx, my, inside);
        }
        let open_alpha = a.content * self.opacity;
        if open_alpha > 0.0 {
            let outline = match card_outline(a.rect, a.radius) {
                Some(points) if shaped >= 0.5 => points,
                _ if notch => island::notch_outline(a.rect, a.radius, g.top, g.bottom),
                _ => island::outline_of(a.rect, a.radius),
            };
            let clipped = frame.push_shape_clip(&outline);
            frame.set_transform(a.scale, a.origin.0, a.origin.1);
            // O fundo já foi pintado acima, no formato dele.
            self.view.bare.set(true);
            self.view.paint(
                &frame,
                &self.palette,
                &source.now,
                &source.levels,
                &source.peaks,
                &self.shown,
                open_alpha,
            );
            frame.reset_transform();
            if clipped {
                frame.pop_shape_clip();
            }
        }
        if let Some(m) = &motion
            && t > 0.0
        {
            m.paint_over(&motion_paint);
        }
        if notch {
            frame.pop_clip();
        }
        if whole < 1.0 {
            frame.pop_fade();
        }
        frame.present()?;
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

/// As partes da ilha recolhida `cfg` em `rect`, para desenhar ou medir.
fn line_parts(
    cfg: &sonivitra_storage::Island,
    palette: &Palette,
    appearance: &crate::instance::Appearance,
    rect: sonivitra_render::Rect,
    angle: f32,
) -> sonivitra_widgets::island::Collapsed {
    let (r, g, b) = appearance.accent;
    sonivitra_widgets::island::Collapsed {
        rect,
        bubble: cfg.bubble(),
        cover: cfg.cover,
        spectrum: cfg.spectrum,
        cover_right: cfg.cover_right,
        app_icon: cfg.app_icon,
        app_icon_left: cfg.app_icon_left,
        app_icon_size: cfg.app_icon_size,
        pictures: Default::default(),
        upright: 0.0,
        spectrum_left: cfg.spectrum_left,
        look: line_spectrum(cfg, palette, Color::rgba(r, g, b, 1.0)),
        gain: cfg.spectrum_sensitivity,
        ring: cfg.bubble_ring,
        cover_shape: cfg.cover_shape_static(),
        cover_ring: cfg.cover_ring,
        ring_look: cfg.ring_look,
        cover_size: cfg.cover_size,
        angle,
    }
}
