//! Widget de mídia padrão: capa arredondada à esquerda, título e artista à
//! direita e o espectro embaixo deles.

use sonivitra_render::{Color, FontWeight, Frame, Graphics, Image, Rect, TextStyle};

/// Tamanho do widget, em DIP.
pub const SIZE: (f32, f32) = (360.0, 136.0);

const RADIUS: f32 = 12.0;
const PADDING: f32 = 12.0;
const COVER_RADIUS: f32 = 8.0;
const BAR_GAP: f32 = 2.0;

const BACKGROUND: Color = Color::rgba(0x1C, 0x1C, 0x22, 0.86);
const SECONDARY: Color = Color::rgba(0xFF, 0xFF, 0xFF, 0.68);
const BRAND: Color = Color::rgba(0x5B, 0x3C, 0xF0, 1.0);
const BRAND_LIGHT: Color = Color::rgba(0x9A, 0x86, 0xFF, 1.0);
const PEAK: Color = Color::rgba(0xFF, 0xFF, 0xFF, 0.55);

/// O que o widget mostra.
#[derive(Default)]
pub struct NowPlaying {
    pub title: String,
    pub artist: String,
    pub cover: Option<Image>,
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

/// Botões de reprodução, mostrados sobre a capa ao passar o mouse.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Button {
    Previous,
    PlayPause,
    Next,
}

impl Button {
    const ALL: [Button; 3] = [Self::Previous, Self::PlayPause, Self::Next];

    /// Centro e raio do botão, em DIP.
    fn circle(self) -> (f32, f32, f32) {
        let c = PADDING + (SIZE.1 - 2.0 * PADDING) / 2.0;
        match self {
            Self::Previous => (c - 36.0, c, 15.0),
            Self::PlayPause => (c, c, 20.0),
            Self::Next => (c + 36.0, c, 15.0),
        }
    }
}

/// Botão sob o ponto `(x, y)` em DIP, se houver.
pub fn hit_test(x: f32, y: f32) -> Option<Button> {
    Button::ALL.into_iter().find(|b| {
        let (cx, cy, r) = b.circle();
        // Alvo um pouco maior que o desenho, para facilitar o clique.
        (x - cx).powi(2) + (y - cy).powi(2) <= (r + 3.0).powi(2)
    })
}

/// Estado dos botões num quadro.
#[derive(Debug, Clone, Copy, Default)]
pub struct ControlsView {
    /// 0 = escondidos, 1 = visíveis.
    pub reveal: f32,
    /// Tocando: o botão central mostra "pausar".
    pub playing: bool,
    /// Comandos aceitos pelo player agora.
    pub previous: bool,
    pub play_pause: bool,
    pub next: bool,
    pub hover: Option<Button>,
    pub pressed: Option<Button>,
}

impl ControlsView {
    pub fn enabled(&self, b: Button) -> bool {
        match b {
            Button::Previous => self.previous,
            Button::PlayPause => self.play_pause,
            Button::Next => self.next,
        }
    }
}

/// Recursos de desenho do widget (estilos de texto) e opções de aparência.
pub struct MediaWidget {
    title: TextStyle,
    artist: TextStyle,
    pub bar_order: BarOrder,
}

impl MediaWidget {
    pub fn new(graphics: &Graphics) -> windows::core::Result<Self> {
        Ok(Self {
            title: graphics.text_style("Segoe UI Variable Display", FontWeight::Semibold, 18.0)?,
            artist: graphics.text_style("Segoe UI Variable Text", FontWeight::Regular, 14.0)?,
            bar_order: BarOrder::default(),
        })
    }

    /// Desenha o widget inteiro. `opacity` (0..1) permite aparecer e sumir suavemente.
    pub fn paint(
        &self,
        frame: &Frame<'_>,
        now: &NowPlaying,
        levels: &[f32],
        peaks: &[f32],
        controls: &ControlsView,
        opacity: f32,
    ) {
        let fade = |c: Color| c.with_alpha(c.a * opacity);
        let (w, h) = SIZE;
        frame.fill_round_rect(Rect::new(0.0, 0.0, w, h), RADIUS, fade(BACKGROUND));

        let cover_size = h - 2.0 * PADDING;
        let cover = Rect::new(PADDING, PADDING, cover_size, cover_size);
        match &now.cover {
            Some(image) => frame.image(image, cover, COVER_RADIUS, opacity),
            None => frame.fill_round_rect(cover, COVER_RADIUS, fade(BRAND.with_alpha(0.35))),
        }

        if controls.reveal > 0.0 {
            paint_controls(frame, cover, controls, opacity);
        }

        let x = cover.right() + PADDING;
        let text_w = w - x - PADDING;
        let has_title = !now.title.is_empty();
        if has_title {
            frame.text(
                &now.title,
                &self.title,
                Rect::new(x, 14.0, text_w, 26.0),
                fade(Color::WHITE),
            );
        }
        if !now.artist.is_empty() {
            let y = if has_title { 40.0 } else { 14.0 };
            frame.text(
                &now.artist,
                &self.artist,
                Rect::new(x, y, text_w, 20.0),
                fade(SECONDARY),
            );
        }

        let area = Rect::new(x, 70.0, text_w, h - PADDING - 70.0);
        paint_bars(frame, area, levels, peaks, self.bar_order, opacity);
    }
}

fn paint_controls(frame: &Frame<'_>, cover: Rect, view: &ControlsView, opacity: f32) {
    let a = view.reveal * opacity;
    frame.fill_round_rect(cover, COVER_RADIUS, Color::rgba(0, 0, 0, 0.5 * a));
    for b in Button::ALL {
        let (cx, cy, mut r) = b.circle();
        if view.pressed == Some(b) {
            r *= 0.9;
        }
        let alpha = if view.enabled(b) { a } else { a * 0.35 };
        let hovered = view.hover == Some(b) && view.enabled(b);
        let icon_color = if b == Button::PlayPause {
            let bg = if hovered { 1.0 } else { 0.9 };
            frame.fill_circle(cx, cy, r, Color::WHITE.with_alpha(bg * alpha));
            BACKGROUND.with_alpha(alpha)
        } else {
            if hovered {
                frame.fill_circle(cx, cy, r, Color::WHITE.with_alpha(0.2 * alpha));
            }
            Color::WHITE.with_alpha(alpha)
        };
        let s = r * 0.8;
        match b {
            Button::PlayPause if view.playing => {
                let (bw, bh) = (s * 0.26, s * 0.9);
                for dx in [-s * 0.22, s * 0.22] {
                    let rect = Rect::new(cx + dx - bw / 2.0, cy - bh / 2.0, bw, bh);
                    frame.fill_round_rect(rect, 1.0, icon_color);
                }
            }
            Button::PlayPause => {
                // Deslocado para a direita para parecer centrado.
                let x = cx + s * 0.08;
                frame.fill_polygon(
                    &[
                        (x - s * 0.38, cy - s * 0.48),
                        (x - s * 0.38, cy + s * 0.48),
                        (x + s * 0.45, cy),
                    ],
                    icon_color,
                );
            }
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
}

/// Barras de baixo para cima, com a cor da marca clareando nas mais altas.
fn paint_bars(
    frame: &Frame<'_>,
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
        let color = mix(BRAND, BRAND_LIGHT, level);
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
                PEAK.with_alpha(PEAK.a * opacity),
            );
        }
    }
}

fn mix(a: Color, b: Color, t: f32) -> Color {
    let t = t.clamp(0.0, 1.0);
    Color {
        r: a.r + (b.r - a.r) * t,
        g: a.g + (b.g - a.g) * t,
        b: a.b + (b.b - a.b) * t,
        a: a.a + (b.a - a.a) * t,
    }
}
