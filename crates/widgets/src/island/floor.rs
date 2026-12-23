//! Espectro em toda a parte de baixo da ilha recolhida, atrás da capa e do
//! texto.

use sonivitra_render::{Frame, Rect};

use crate::modules::spectrum::{self, BarOrder, regroup};
use crate::palette::Palette;

/// O espectro de baixo: a forma da ilha (que o recorta) e como ele é.
pub struct Floor<'a> {
    pub look: &'a sonivitra_storage::FloorSpectrum,
    /// Contorno da ilha.
    pub outline: &'a [(f32, f32)],
    /// Sensibilidade (1 = o normal).
    pub gain: f32,
    /// Cor própria; `None` = as das barras da paleta.
    pub color: Option<sonivitra_render::Color>,
    pub order: BarOrder,
}

/// Desenha o espectro na largura inteira de `r`, a partir da borda de baixo.
pub fn paint_floor(
    frame: &Frame<'_>,
    palette: &Palette,
    levels: &[f32],
    r: Rect,
    floor: &Floor<'_>,
    alpha: f32,
) {
    if alpha <= 0.0 || r.h < 16.0 || floor.look.style.is_empty() {
        return;
    }
    let shown: Vec<f32> = regroup(levels, floor.look.bands as usize)
        .into_iter()
        .map(|v| (v * floor.gain).clamp(0.0, 1.0))
        .collect();
    let mut palette = *palette;
    if let Some(c) = floor.color {
        palette.bar_low = c;
        palette.bar_high = c;
    }
    let h = r.h * floor.look.height;
    let area = Rect::new(r.x, r.bottom() - h, r.w, h);
    let gap = (r.w / shown.len().max(1) as f32 * 0.3).min(3.0);
    let clipped = frame.push_shape_clip(floor.outline);
    let style = floor.look.style.as_str();
    // Um pouco apagado: a capa e o texto ficam por cima dele.
    let alpha = alpha * 0.8;
    spectrum::paint(
        style,
        frame,
        &palette,
        area,
        &shown,
        &[],
        gap,
        floor.order,
        alpha,
    );
    if clipped {
        frame.pop_shape_clip();
    }
}
