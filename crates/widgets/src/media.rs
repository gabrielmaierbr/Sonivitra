//! Widget de mídia padrão: capa arredondada à esquerda, título e artista à
//! direita e o espectro embaixo deles.

use sonivitra_render::{Color, FontWeight, Frame, Graphics, Image, Rect, TextStyle};

use crate::palette::{Palette, mix};

/// Tamanho do widget, em DIP.
pub const SIZE: (f32, f32) = (360.0, 136.0);

const RADIUS: f32 = 12.0;
const PADDING: f32 = 12.0;
const COVER_RADIUS: f32 = 8.0;
const BAR_GAP: f32 = 2.0;

/// O que o widget mostra.
#[derive(Default)]
pub struct NowPlaying {
    pub title: String,
    pub artist: String,
    pub cover: Option<Image>,
    /// Cores tiradas da capa; `None` sem capa ou com capa sem cor marcante.
    pub palette: Option<Palette>,
}

/// Ordem das frequências no espectro, da esquerda para a direita.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum BarOrder {
    /// Graves à esquerda, agudos à direita (como um equalizador).
    #[default]
    LowToHigh,
    /// Agudos à esquerda, graves à direita.
    HighToLow,
}

impl BarOrder {
    pub fn parse(s: &str) -> Option<Self> {
        match s {
            "low-high" => Some(Self::LowToHigh),
            "high-low" => Some(Self::HighToLow),
            _ => None,
        }
    }
}

/// Botões de reprodução.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Button {
    Previous,
    PlayPause,
    Next,
}

impl Button {
    pub const ALL: [Button; 3] = [Self::Previous, Self::PlayPause, Self::Next];

    /// Posição em listas de três (anterior, tocar/pausar, próxima).
    pub fn index(self) -> usize {
        self as usize
    }
}

/// Onde ficam os botões de reprodução.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ControlsPlacement {
    /// Sobre a capa, aparecendo ao passar o mouse.
    #[default]
    Cover,
    /// Sempre visíveis, à direita do título.
    Inline,
    /// Sem botões.
    None,
}

impl ControlsPlacement {
    pub fn parse(s: &str) -> Option<Self> {
        match s {
            "cover" => Some(Self::Cover),
            "inline" => Some(Self::Inline),
            "none" => Some(Self::None),
            _ => None,
        }
    }

    /// Os botões só aparecem com o mouse sobre o widget?
    pub fn on_hover(self) -> bool {
        self == Self::Cover
    }
}

/// Largura reservada aos botões fixos, à direita do texto.
const INLINE_WIDTH: f32 = 100.0;

/// Estado dos botões num quadro. Os valores são contínuos (0..1) para que quem
/// chama possa animar cada transição.
#[derive(Debug, Clone, Copy, Default)]
pub struct ControlsView {
    /// 0 = escondidos, 1 = visíveis.
    pub reveal: f32,
    /// 0 = ícone de tocar, 1 = ícone de pausar; intermediários transformam um no outro.
    pub playing: f32,
    /// Por botão: 1 = o player aceita o comando, 0 = esmaecido.
    pub enabled: [f32; 3],
    /// Por botão: destaque do mouse.
    pub hover: [f32; 3],
    /// Por botão: afundado pelo clique.
    pub press: [f32; 3],
}

/// Recursos de desenho do widget (estilos de texto) e opções de aparência.
pub struct MediaWidget {
    title: TextStyle,
    artist: TextStyle,
    pub bar_order: BarOrder,
    pub controls: ControlsPlacement,
}

impl MediaWidget {
    pub fn new(graphics: &Graphics) -> windows::core::Result<Self> {
        Ok(Self {
            title: graphics.text_style("Segoe UI Variable Display", FontWeight::Semibold, 18.0)?,
            artist: graphics.text_style("Segoe UI Variable Text", FontWeight::Regular, 14.0)?,
            bar_order: BarOrder::default(),
            controls: ControlsPlacement::default(),
        })
    }

    /// Centro e raio de cada botão, em DIP; `None` sem botões.
    fn button_circle(&self, b: Button) -> Option<(f32, f32, f32)> {
        let i = b.index() as f32 - 1.0;
        match self.controls {
            ControlsPlacement::Cover => {
                let c = PADDING + (SIZE.1 - 2.0 * PADDING) / 2.0;
                let r = if b == Button::PlayPause { 20.0 } else { 15.0 };
                Some((c + i * 36.0, c, r))
            }
            ControlsPlacement::Inline => {
                let cx = SIZE.0 - PADDING - INLINE_WIDTH / 2.0;
                let r = if b == Button::PlayPause { 16.0 } else { 13.0 };
                Some((cx + i * 34.0, 36.0, r))
            }
            ControlsPlacement::None => None,
        }
    }

    /// Botão sob o ponto `(x, y)` em DIP, se houver.
    pub fn hit_test(&self, x: f32, y: f32) -> Option<Button> {
        Button::ALL.into_iter().find(|&b| {
            self.button_circle(b).is_some_and(|(cx, cy, r)| {
                // Alvo um pouco maior que o desenho, para facilitar o clique.
                (x - cx).powi(2) + (y - cy).powi(2) <= (r + 3.0).powi(2)
            })
        })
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
        let fade = |c: Color| c.with_alpha(c.a * opacity);
        let (w, h) = SIZE;
        frame.fill_round_rect(Rect::new(0.0, 0.0, w, h), RADIUS, fade(palette.background));
        if palette.outline.a > 0.0 {
            frame.stroke_round_rect(
                Rect::new(1.0, 1.0, w - 2.0, h - 2.0),
                RADIUS - 1.0,
                2.0,
                fade(palette.outline),
            );
        }

        let cover_size = h - 2.0 * PADDING;
        let cover = Rect::new(PADDING, PADDING, cover_size, cover_size);
        match &now.cover {
            Some(image) => frame.image(image, cover, COVER_RADIUS, opacity),
            None => frame.fill_round_rect(cover, COVER_RADIUS, fade(palette.placeholder)),
        }

        let x = cover.right() + PADDING;
        let full_w = w - x - PADDING;
        let text_w = if self.controls == ControlsPlacement::Inline {
            full_w - INLINE_WIDTH - 4.0
        } else {
            full_w
        };
        let has_title = !now.title.is_empty();
        if has_title {
            frame.text(
                &now.title,
                &self.title,
                Rect::new(x, 14.0, text_w, 26.0),
                fade(palette.text),
            );
        }
        if !now.artist.is_empty() {
            let y = if has_title { 40.0 } else { 14.0 };
            frame.text(
                &now.artist,
                &self.artist,
                Rect::new(x, y, text_w, 20.0),
                fade(palette.secondary),
            );
        }

        let area = Rect::new(x, 70.0, full_w, h - PADDING - 70.0);
        paint_bars(frame, palette, area, levels, peaks, self.bar_order, opacity);

        if controls.reveal > 0.0 {
            if self.controls == ControlsPlacement::Cover {
                let a = controls.reveal * opacity;
                frame.fill_round_rect(cover, COVER_RADIUS, Color::rgba(0, 0, 0, 0.5 * a));
            }
            for b in Button::ALL {
                if let Some(circle) = self.button_circle(b) {
                    paint_button(frame, palette, b, circle, controls, opacity);
                }
            }
        }
    }
}

fn paint_button(
    frame: &Frame<'_>,
    palette: &Palette,
    b: Button,
    (cx, cy, r): (f32, f32, f32),
    view: &ControlsView,
    opacity: f32,
) {
    let i = b.index();
    let enabled = view.enabled[i];
    let alpha = view.reveal * opacity * (0.35 + 0.65 * enabled);
    let hover = view.hover[i] * enabled;
    // Afunda um pouco ao clicar e cresce levemente com o mouse em cima.
    let r = r * (1.0 + 0.06 * hover - 0.1 * view.press[i]);
    let icon_color = if b == Button::PlayPause {
        frame.fill_circle(
            cx,
            cy,
            r,
            palette.button.with_alpha((0.88 + 0.12 * hover) * alpha),
        );
        palette.on_button.with_alpha(alpha)
    } else {
        if hover > 0.0 {
            frame.fill_circle(cx, cy, r, palette.button.with_alpha(0.2 * hover * alpha));
        }
        palette.button.with_alpha(alpha)
    };
    let s = r * 0.8;
    match b {
        Button::PlayPause => paint_play_pause(frame, cx, cy, s, view.playing, icon_color),
        Button::Next | Button::Previous => {
            // Desenhado como "próxima"; "anterior" é o espelho.
            let d = if b == Button::Next { 1.0 } else { -1.0 };
            frame.fill_polygon(
                &[
                    (cx - d * s * 0.42, cy - s * 0.45),
                    (cx - d * s * 0.42, cy + s * 0.45),
                    (cx + d * s * 0.28, cy),
                ],
                icon_color,
            );
            let bw = s * 0.16;
            let bx = cx + d * (s * 0.28 + bw / 2.0) - bw / 2.0;
            frame.fill_round_rect(Rect::new(bx, cy - s * 0.45, bw, s * 0.9), 1.0, icon_color);
        }
    }
}

/// Ícone que se transforma de "tocar" (`t` = 0) em "pausar" (`t` = 1).
///
/// O triângulo é cortado ao meio em dois quadriláteros; cada um vira uma das
/// barras do "pausar", interpolando vértice a vértice.
fn paint_play_pause(frame: &Frame<'_>, cx: f32, cy: f32, s: f32, t: f32, color: Color) {
    let t = smoothstep(t);
    let h = s * 0.46;
    // Tocar: triângulo de (-l, ±h) até (r, 0), deslocado para parecer centrado.
    let (l, r) = (s * 0.32, s * 0.52);
    let m = (r - l) / 2.0;
    let play = [
        [(-l, -h), (m, -h / 2.0), (m, h / 2.0), (-l, h)],
        [(m, -h / 2.0), (r, 0.0), (r, 0.0), (m, h / 2.0)],
    ];
    // Pausar: duas barras.
    let (a, bw) = (s * 0.36, s * 0.26);
    let pause = [
        [(-a, -h), (-a + bw, -h), (-a + bw, h), (-a, h)],
        [(a - bw, -h), (a, -h), (a, h), (a - bw, h)],
    ];
    for (p, q) in play.iter().zip(&pause) {
        let mut pts = [(0.0, 0.0); 4];
        for (k, pt) in pts.iter_mut().enumerate() {
            *pt = (
                cx + p[k].0 + (q[k].0 - p[k].0) * t,
                cy + p[k].1 + (q[k].1 - p[k].1) * t,
            );
        }
        frame.fill_polygon(&pts, color);
    }
}

fn smoothstep(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// Barras de baixo para cima, com a cor da marca clareando nas mais altas.
fn paint_bars(
    frame: &Frame<'_>,
    palette: &Palette,
    area: Rect,
    levels: &[f32],
    peaks: &[f32],
    order: BarOrder,
    opacity: f32,
) {
    let n = levels.len();
    if n == 0 {
        return;
    }
    let bar_w = ((area.w - BAR_GAP * (n - 1) as f32) / n as f32).max(1.0);
    for (i, &level) in levels.iter().enumerate() {
        // A banda 0 é a mais grave.
        let slot = match order {
            BarOrder::LowToHigh => i,
            BarOrder::HighToLow => n - 1 - i,
        };
        let x = area.x + slot as f32 * (bar_w + BAR_GAP);
        // Um traço mínimo mantém o espectro visível no silêncio.
        let bar_h = (level.clamp(0.0, 1.0) * area.h).max(2.0);
        let color = mix(palette.bar_low, palette.bar_high, level);
        frame.fill_round_rect(
            Rect::new(x, area.bottom() - bar_h, bar_w, bar_h),
            (bar_w / 2.0).min(2.0),
            color.with_alpha(opacity),
        );
        if let Some(&peak) = peaks.get(i)
            && peak > 0.02
        {
            let y = area.bottom() - peak.clamp(0.0, 1.0) * area.h - 2.0;
            frame.fill_rect(
                Rect::new(x, y.max(area.y), bar_w, 1.5),
                palette.peak.with_alpha(palette.peak.a * opacity),
            );
        }
    }
}
