//! Desenho do widget inteiro: fundo, capa, textos, espectro, imagem,
//! botões e barra de progresso.

use sonivitra_render::{Color, Frame, Rect, TextStyle};
use sonivitra_storage::design::PartId;

use crate::modules::buttons::{Button, ButtonStyle, ControlsView};
use crate::modules::cover::glow as cover_glow;
use crate::modules::marquee::marquee_text;
use crate::modules::shapes::{outline, rect};
use crate::modules::{app_icon, buttons, progress, spectrum};
use crate::palette::Palette;
use crate::widget::{MediaWidget, NowPlaying, VOLUME_SECONDS};

impl MediaWidget {
    /// Opacidade escolhida para o widget inteiro. Na barra e no alto
    /// contraste (a paleta com contorno), sempre inteira.
    pub fn whole_opacity(&self, palette: &Palette) -> f32 {
        if self.design.preset == "taskbar" || palette.outline.a > 0.0 {
            1.0
        } else {
            self.design.opacity
        }
    }

    /// Desenha o widget inteiro. `opacity` (0..1) permite aparecer e sumir suavemente.
    #[allow(clippy::too_many_arguments)]
    pub fn paint(
        &self,
        frame: &Frame<'_>,
        palette: &Palette,
        now: &NowPlaying,
        levels: &[f32],
        peaks: &[f32],
        controls: &ControlsView,
        opacity: f32,
    ) {
        // Numa camada só: o que fica embaixo (o fundo atrás da capa) não
        // aparece através do que está em cima. Na ilha, quem desenha o fundo
        // é ela, e a camada também.
        let whole = if self.bare.get() || self.window_fade {
            1.0
        } else {
            self.whole_opacity(palette)
        };
        if whole >= 1.0 {
            self.paint_full(frame, palette, now, levels, peaks, controls, opacity);
            return;
        }
        frame.push_fade(if self.linear_blend {
            linear_whole(palette.background, whole)
        } else {
            whole
        });
        self.paint_full(frame, palette, now, levels, peaks, controls, opacity);
        frame.pop_fade();
    }

    #[allow(clippy::too_many_arguments)]
    fn paint_full(
        &self,
        frame: &Frame<'_>,
        palette: &Palette,
        now: &NowPlaying,
        levels: &[f32],
        peaks: &[f32],
        controls: &ControlsView,
        opacity: f32,
    ) {
        // Na barra, sem fundo próprio, o conteúdo dá lugar ao aviso.
        let bar = self.design.preset == "taskbar";
        let entire = opacity;
        let opacity = if bar {
            opacity * (1.0 - self.notice_amount())
        } else {
            opacity
        };
        self.reveal.set(controls.reveal);
        self.pointer.set(controls.pointer);
        let d = &self.design;
        let fade = |c: Color| c.with_alpha(c.a * opacity);
        let (w, h) = self.size();
        // Com desfoque, o Windows arredonda a janela (8 px); o tom acompanha.
        let bg_radius = if d.background.blur {
            8.0
        } else {
            d.background.radius
        };
        // Fundo: a transparência vem do desenho, salvo quando a paleta pede
        // fundo sólido (alto contraste, transparência desligada).
        let bg = if d.preset == "taskbar" && palette.outline.a == 0.0 {
            // Na barra, sem fundo: o widget deve parecer parte dela. Um
            // alfa mínimo mantém o mouse chegando à janela.
            palette.background.with_alpha(1.0 / 255.0)
        } else if palette.background.a >= 1.0 {
            palette.background
        } else {
            let alpha = d.background.opacity;
            palette.background.with_alpha(if self.linear_blend {
                linear_inner(palette.background, alpha, self.whole_opacity(palette))
            } else {
                alpha
            })
        };
        // Fundo recuado: um cartão menor que o widget; o que fica fora dele
        // (a capa, por exemplo) sai do cartão.
        let [il, it, ir, ib] = d.background.inset;
        let card = Rect::new(il, it, (w - il - ir).max(1.0), (h - it - ib).max(1.0));
        let inset = card.x > 0.0 || card.y > 0.0 || card.w < w || card.h < h;
        // Outros formatos: o fundo e tudo o mais ficam dentro do contorno.
        let shape = (d.preset != "taskbar")
            .then(|| outline(&d.background.shape, card.w, card.h, d.background.radius))
            .flatten()
            .map(|p| {
                p.into_iter()
                    .map(|(x, y)| (x + card.x, y + card.y))
                    .collect::<Vec<_>>()
            });
        let bare = self.bare.get();
        // Sombra em volta do fundo (só aparece com margem: recuo ou efeitos
        // além das bordas, que a sombra liga sozinha).
        if !bare && d.background.shadow > 0.0 && d.preset != "taskbar" {
            paint_shadow(
                frame,
                card,
                bg_radius,
                shape.as_deref(),
                d.background.shadow,
                opacity,
            );
        }
        let clipped = match &shape {
            Some(points) => {
                if !bare {
                    frame.fill_polygon(points, fade(bg));
                }
                if palette.outline.a > 0.0 {
                    frame.stroke_polygon(points, 4.0, fade(palette.outline));
                }
                // Efeitos além das bordas (ou fundo recuado): nada de recorte.
                !d.overflow && !inset && frame.push_shape_clip(points)
            }
            None => {
                if !bare {
                    frame.fill_round_rect(card, bg_radius, fade(bg));
                }
                false
            }
        };
        // O conteúdo encolhe o que for preciso para caber no formato.
        let fit = shape
            .as_ref()
            .filter(|_| !inset)
            .map(|_| self.content_fit());
        // Borda escolhida (no lugar do contorno do alto contraste).
        let bw = d.background.border_width;
        if !bare && bw > 0.0 && palette.outline.a == 0.0 && d.preset != "taskbar" {
            let c = sonivitra_storage::parse_hex(&d.background.border_color)
                .map(|(r, g, b)| Color::rgba(r, g, b, 1.0))
                .unwrap_or(palette.bar_high);
            let c = fade(c.with_alpha(d.background.border_opacity));
            match &shape {
                Some(points) => frame.stroke_polygon(points, bw * 2.0, c),
                None => frame.stroke_round_rect(
                    Rect::new(
                        card.x + bw / 2.0,
                        card.y + bw / 2.0,
                        card.w - bw,
                        card.h - bw,
                    ),
                    (bg_radius - bw / 2.0).max(0.0),
                    bw,
                    c,
                ),
            }
        }
        let before = fit.map(|(k, cx, cy)| frame.push_scale(k, cx, cy));
        if shape.is_none() && palette.outline.a > 0.0 {
            frame.stroke_round_rect(
                Rect::new(card.x + 1.0, card.y + 1.0, card.w - 2.0, card.h - 2.0),
                (bg_radius - 1.0).max(0.0),
                2.0,
                fade(palette.outline),
            );
        }

        let mut cover = rect(d.cover.rect);
        let mut cover_radius = self.cover_radius();
        let ring = d.cover.ring && d.round_cover();
        let mut ring_len = 0.0;
        if ring {
            let (inner, len) = spectrum::ring::fit(cover, d.cover.ring_look);
            cover = inner;
            cover_radius = inner.w / 2.0;
            ring_len = len;
        }
        let marquee = self.bar_marquee
            && matches!(d.preset.as_str(), "taskbar" | "flyout")
            && !self.lyrics_at.get().still;
        let since = if marquee {
            let mut m = self.marquee.borrow_mut();
            let key = format!("{}\u{1}{}", now.title, now.artist);
            if m.0 != key {
                *m = (key, std::time::Instant::now());
            }
            Some(m.1.elapsed().as_secs_f32())
        } else {
            None
        };
        let text_line = |text: &str, style: &TextStyle, r: Rect, color: Color| match since {
            Some(t) => marquee_text(frame, text, style, r, color, t, self.marquee_speed.get()),
            None => frame.text(text, style, r, color),
        };
        // O escurecido sobre a capa, embaixo dos botões que ficam nela (uma
        // vez, antes do primeiro botão).
        let overlay = std::cell::Cell::new(false);
        let fx_buttons = self
            .design
            .effects
            .buttons
            .as_ref()
            .and_then(buttons::fx::ButtonsFx::from_effect);
        let button_secs = self.lyrics_at.get().position_ms as f32 / 1000.0;
        let paint_part = |part: PartId| match part {
            PartId::Cover => {
                if d.cover.visible {
                    let fx = d
                        .effects
                        .cover
                        .as_ref()
                        .and_then(crate::modules::cover::fx::CoverFx::from_effect);
                    if d.cover.glow {
                        cover_glow::paint(
                            frame,
                            d,
                            fx.as_ref(),
                            cover,
                            cover_radius,
                            self.overflow,
                            fade(palette.bar_low),
                            now.cover
                                .is_none()
                                .then(|| fade(palette.background.with_alpha(1.0))),
                        );
                    }
                    if ring {
                        let gain = d.spectrum.sensitivity;
                        spectrum::ring::paint(
                            frame,
                            palette,
                            cover,
                            (d.cover.ring_look, ring_len),
                            levels,
                            gain,
                            opacity,
                        );
                    }
                    let draw = || match &now.cover {
                        Some(image) => frame.image(image, cover, cover_radius, opacity),
                        None => {
                            frame.fill_round_rect(cover, cover_radius, fade(palette.placeholder))
                        }
                    };
                    let angle = self.cover_angle.get();
                    if let Some(fx) = &fx {
                        // O efeito recorta a capa no formato dele (o vinil gira sozinho).
                        let secs = self.lyrics_at.get().position_ms as f32 / 1000.0;
                        crate::modules::cover::fx::paint(
                            frame,
                            fx,
                            cover,
                            now.cover.as_ref(),
                            opacity,
                            secs,
                        );
                    } else if d.cover.spin && angle != 0.0 {
                        let (cx, cy) = (cover.x + cover.w / 2.0, cover.y + cover.h / 2.0);
                        frame.rotated(angle, cx, cy, draw);
                    } else {
                        draw();
                    }
                }
            }
            PartId::Title => {
                if d.title.visible && !now.title.is_empty() && !self.lyric_over_title(now) {
                    text_line(
                        &now.title,
                        &self.title,
                        self.text_rect(&d.title),
                        fade(palette.text),
                    );
                }
            }
            PartId::Artist => {
                if d.artist.visible && !now.artist.is_empty() {
                    let mut r = self.text_rect(&d.artist);
                    // Sem título, o artista sobe para o lugar dele.
                    if d.title.visible && now.title.is_empty() {
                        r.y = d.title.rect[1];
                    }
                    text_line(&now.artist, &self.artist, r, fade(palette.secondary));
                }
            }
            PartId::Lyrics => {
                if d.lyrics.visible && d.preset == "taskbar" {
                    self.paint_lyric_line(frame, palette, now, fade);
                } else if d.lyrics.visible {
                    self.paint_lyrics(frame, palette, now, opacity);
                }
            }
            PartId::Spectrum => {
                if d.spectrum.visible {
                    let area = rect(d.spectrum.rect);
                    // Além das bordas: com sensibilidade alta, os picos crescem para
                    // fora do espaço do espectro (e do widget, se ele estiver na borda).
                    let gain = d.spectrum.sensitivity;
                    let limit = if self.overflow > 0.0 {
                        1.0 + self.overflow * 0.8 / area.h.max(1.0)
                    } else {
                        1.0
                    };
                    let boost = |v: Vec<f32>| -> Vec<f32> {
                        if gain == 1.0 && limit == 1.0 {
                            v
                        } else {
                            v.into_iter().map(|x| (x * gain).min(limit)).collect()
                        }
                    };
                    let shown = boost(spectrum::regroup(levels, d.spectrum.bands as usize));
                    let shown_peaks = if d.spectrum.peaks {
                        boost(spectrum::regroup(peaks, d.spectrum.bands as usize))
                    } else {
                        Vec::new()
                    };
                    spectrum::paint(
                        &d.spectrum.style,
                        frame,
                        palette,
                        area,
                        &shown,
                        &shown_peaks,
                        d.spectrum.gap,
                        self.bar_order,
                        opacity,
                    );
                }
            }
            PartId::Picture
            | PartId::Picture2
            | PartId::Picture3
            | PartId::Picture4
            | PartId::Picture5
            | PartId::Picture6 => {
                let i = part.picture_index().unwrap_or(0);
                let picture = d.picture_at(i);
                if picture.visible {
                    let still = self.lyrics_at.get().still;
                    if let Some(image) = self.pictures.frame(i, still) {
                        let area = rect(picture.rect);
                        let r = if picture.fit == "cover" {
                            area
                        } else {
                            // Inteira, centrada, sem distorcer.
                            let k = (area.w / image.width as f32).min(area.h / image.height as f32);
                            let (iw, ih) = (image.width as f32 * k, image.height as f32 * k);
                            Rect::new(
                                area.x + (area.w - iw) / 2.0,
                                area.y + (area.h - ih) / 2.0,
                                iw,
                                ih,
                            )
                        };
                        frame.image(image, r, picture.radius, opacity);
                    }
                }
            }
            PartId::AppIcon => {
                if d.app_icon.visible {
                    let area = rect(d.app_icon.rect);
                    app_icon::paint(frame, palette, now.app_icon.as_ref(), area, opacity);
                }
            }
            PartId::Progress => {
                if d.progress.visible {
                    let at = self.lyrics_at.get();
                    let frac = if at.duration_ms > 0 {
                        (at.position_ms as f32 / at.duration_ms as f32).clamp(0.0, 1.0)
                    } else {
                        0.0
                    };
                    let area = rect(d.progress.rect);
                    let fx = self.progress_fx(controls.pointer);
                    if d.progress.times || (d.progress.knob && fx.is_none()) {
                        self.paint_progress_full(
                            frame,
                            palette,
                            area,
                            frac,
                            at.position_ms,
                            at.duration_ms,
                            opacity,
                            fx,
                        );
                    } else {
                        progress::paint(
                            frame,
                            palette,
                            area,
                            frac,
                            opacity,
                            &d.progress.style,
                            at.position_ms,
                            fx,
                        );
                    }
                }
            }
            PartId::Previous | PartId::Play | PartId::Next | PartId::Shuffle | PartId::Repeat => {
                if controls.reveal <= 0.0 {
                    return;
                }
                if !overlay.replace(true) && self.on_cover() {
                    let a = controls.reveal * opacity;
                    frame.fill_round_rect(cover, cover_radius, Color::rgba(0, 0, 0, 0.5 * a));
                }
                let b = match part {
                    PartId::Previous => Button::Previous,
                    PartId::Play => Button::PlayPause,
                    PartId::Next => Button::Next,
                    PartId::Shuffle => Button::Shuffle,
                    _ => Button::Repeat,
                };
                if let Some(circle) = self.button_circle(b) {
                    buttons::paint(
                        frame,
                        palette,
                        b,
                        circle,
                        controls,
                        opacity,
                        ButtonStyle::of(&self.design.buttons.style),
                        fx_buttons.as_ref().map(|f| (f, button_secs)),
                    );
                }
            }
        };
        // Cada elemento na sua camada, girado em volta do próprio meio.
        for part in d.layers() {
            let degrees = d.rotation(part);
            let on_cover =
                matches!(part, PartId::Previous | PartId::Play | PartId::Next) && self.on_cover();
            if degrees != 0.0 && !on_cover {
                let r = rect(d.rect(part));
                frame.rotated(degrees, r.x + r.w / 2.0, r.y + r.h / 2.0, || {
                    paint_part(part)
                });
            } else {
                paint_part(part);
            }
        }
        if let Some((level, since)) = self.volume_hint.get() {
            let t = since.elapsed().as_secs_f32();
            if t < VOLUME_SECONDS {
                let a = ((VOLUME_SECONDS - t) / 0.4).min(1.0) * opacity;
                // No meio do fundo (que pode ser menor que o widget), por cima
                // do resto, como o aviso de volume do Windows.
                let bw = (card.w * 0.45).clamp(40.0, 160.0);
                let r = Rect::new(
                    card.x + (card.w - bw) / 2.0,
                    card.y + card.h / 2.0 - 2.0,
                    bw,
                    4.0,
                );
                frame.fill_round_rect(
                    Rect::new(r.x - 12.0, r.y - 10.0, r.w + 24.0, r.h + 20.0),
                    12.0,
                    Color::rgba(0, 0, 0, 0.75 * a),
                );
                progress::plain::paint(frame, palette, r, level, a);
            }
        }
        if let Some(t) = before {
            frame.restore(t);
        }
        if let Some(points) = &shape {
            let k = self.notice_amount() * entire;
            if k > 0.0 {
                frame.fill_polygon(points, palette.background.with_alpha(k));
            }
        }
        // Noutro formato, o fundo já está ali; na barra não há um.
        let radius = (!bar && shape.is_none()).then_some(bg_radius);
        self.paint_notice(frame, palette, card, radius, entire);
        if clipped {
            frame.pop_shape_clip();
        }
    }

    /// Barra de progresso com bolinha na ponta e/ou o tempo tocado e a
    /// duração embaixo (a barra fica no alto do espaço).
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn paint_progress_full(
        &self,
        frame: &Frame<'_>,
        palette: &Palette,
        area: Rect,
        frac: f32,
        pos_ms: i64,
        duration_ms: i64,
        opacity: f32,
        fx: Option<(progress::fx::ProgressFx, f32)>,
    ) {
        let p = &self.design.progress;
        // Com efeito, a cabeça dele marca a posição: sem o botão.
        let knob = p.knob && fx.is_none();
        let knob_r = if knob {
            6.0_f32.min(area.h / 2.0 + 2.0)
        } else {
            0.0
        };
        let bar_h = 14.0_f32.min(area.h);
        let bar = if p.times {
            Rect::new(area.x, area.y, area.w, bar_h)
        } else {
            area
        };
        progress::paint(frame, palette, bar, frac, opacity, &p.style, pos_ms, fx);
        if knob {
            let cy = bar.y + bar.h / 2.0;
            let cx = bar.x + bar.w * frac;
            frame.fill_circle(cx, cy, knob_r, palette.button.with_alpha(opacity));
        }
        if p.times && duration_ms > 0 {
            let clock = |ms: i64| {
                let s = (ms.max(0) / 1000) as i32;
                format!("{}:{:02}", s / 60, s % 60)
            };
            let style = &self.artist;
            let c = palette.secondary.with_alpha(palette.secondary.a * opacity);
            let y = bar.bottom() + 4.0;
            let th = (area.bottom() - y).max(12.0);
            // Cada um numa caixa do tamanho dele, presa à ponta da barra: o
            // estilo do artista pode ser centralizado e não deve mexer aqui.
            let now = clock(pos_ms);
            let nw = style.measure(&now, area.w).0 + 2.0;
            frame.text(&now, style, Rect::new(bar.x, y, nw, th), c);
            let end = clock(duration_ms);
            let ew = style.measure(&end, area.w).0 + 2.0;
            frame.text(&end, style, Rect::new(bar.right() - ew, y, ew, th), c);
        }
    }

    /// O efeito de progresso do desenho, com o mouse sobre o widget.
    fn progress_fx(&self, pointer: f32) -> Option<(progress::fx::ProgressFx, f32)> {
        self.design
            .effects
            .progress
            .as_ref()
            .and_then(progress::fx::ProgressFx::from_effect)
            .map(|fx| (fx, pointer))
    }
}

/// Sombra suave em volta de `card` (ou do contorno `shape`), um pouco
/// abaixo, com força `k` (0 a 1).
fn paint_shadow(
    frame: &Frame<'_>,
    card: Rect,
    radius: f32,
    shape: Option<&[(f32, f32)]>,
    k: f32,
    opacity: f32,
) {
    const STEPS: usize = 10;
    let spread = 6.0 + 14.0 * k;
    let drop = 2.0 + 4.0 * k;
    for i in 0..STEPS {
        let t = (i as f32 + 0.5) / STEPS as f32;
        let by = spread * t;
        let a = 0.22 * k * (1.0 - t) * (1.0 - t) * opacity;
        let c = Color::rgba(0, 0, 0, a);
        let w = spread / STEPS as f32 + 0.5;
        match shape {
            Some(points) => {
                let (cx, cy) = (card.x + card.w / 2.0, card.y + card.h / 2.0);
                let (sx, sy) = (1.0 + by / (card.w / 2.0), 1.0 + by / (card.h / 2.0));
                let grown: Vec<(f32, f32)> = points
                    .iter()
                    .map(|&(x, y)| (cx + (x - cx) * sx, cy + drop + (y - cy) * sy))
                    .collect();
                frame.stroke_polygon(&grown, w, c);
            }
            None => frame.stroke_round_rect(
                Rect::new(
                    card.x - by,
                    card.y - by + drop,
                    card.w + 2.0 * by,
                    card.h + 2.0 * by,
                ),
                radius + by,
                w,
                c,
            ),
        }
    }
}

/// Opacidade de um fundo `c` para quem mistura em luz linear, de modo que o
/// resultado pareça o da tela com `alpha`. A conta exata depende do que está
/// atrás; vale para um fundo preto e para um branco, e entre eles vai pela
/// claridade da cor.
fn linear_alpha(c: Color, alpha: f32) -> f32 {
    const GAMMA: f32 = 2.2;
    let a = alpha.clamp(0.0, 1.0);
    let light = (0.2126 * c.r + 0.7152 * c.g + 0.0722 * c.b).clamp(0.0, 1.0);
    let dark = 1.0 - (1.0 - a).powf(GAMMA);
    dark + (a.powf(GAMMA) - dark) * light
}

/// O mesmo para a opacidade do widget inteiro. Nunca abaixo da escolhida: com
/// fundo claro, a conta do fundo sozinha apagaria os textos.
fn linear_whole(c: Color, whole: f32) -> f32 {
    linear_alpha(c, whole).max(whole)
}

/// Opacidade do fundo dentro da camada de [`linear_whole`].
fn linear_inner(c: Color, alpha: f32, whole: f32) -> f32 {
    if whole >= 1.0 {
        return linear_alpha(c, alpha);
    }
    // A opacidade que o fundo teria na tela, tirada a que a camada já dá.
    let light = (0.2126 * c.r + 0.7152 * c.g + 0.0722 * c.b).clamp(0.0, 1.0);
    let dark = linear_alpha(c, alpha * whole) / linear_whole(c, whole).max(f32::EPSILON);
    (dark + (linear_alpha(c, alpha) - dark) * light).clamp(0.0, 1.0)
}

#[cfg(test)]
mod linear_tests {
    use super::*;

    #[test]
    fn fundo_compensado_para_mistura_linear() {
        let black = Color::rgba(0, 0, 0, 1.0);
        let white = Color::rgba(255, 255, 255, 1.0);
        for c in [black, white] {
            assert_eq!(linear_alpha(c, 0.0), 0.0);
            assert!((linear_alpha(c, 1.0) - 1.0).abs() < 1e-6);
        }
        // Widget inteiro a 50%: o fundo preto fica como um fundo a 50%, e o
        // claro não passa da opacidade escolhida para baixo.
        let total = linear_whole(black, 0.5) * linear_inner(black, 1.0, 0.5);
        assert!((total - linear_alpha(black, 0.5)).abs() < 1e-4);
        assert_eq!(linear_whole(white, 0.5), 0.5);
        assert!((linear_inner(white, 1.0, 0.5) - 1.0).abs() < 1e-4);
        // Preto a 50% sobre 190: na tela, 95.
        let a = linear_alpha(black, 0.5);
        let linear = (1.0 - a) * (190.0f32 / 255.0).powf(2.2);
        assert!((linear.powf(1.0 / 2.2) * 255.0 - 95.0).abs() < 1.0);
    }
}
