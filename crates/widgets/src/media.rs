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
