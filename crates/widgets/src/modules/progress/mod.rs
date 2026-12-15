//! Barra de progresso da faixa, um arquivo por desenho.

use sonivitra_render::{Color, Frame, Rect};

use crate::palette::Palette;

pub mod dots;
pub mod fx;
pub mod gradient;
pub mod plain;
pub mod segments;
pub mod thick;
pub mod wavy;

/// O que cada desenho recebe: área, fração tocada, meio da altura e as cores
/// já com a transparência do quadro.
#[derive(Debug, Clone, Copy)]
pub struct Track {
    pub area: Rect,
    pub frac: f32,
    pub mid: f32,
    /// Cor do trecho que falta tocar.
    pub rest: Color,
    /// Cor do trecho tocado.
    pub on: Color,
    pub opacity: f32,
    /// Posição na faixa, em ms (anima o desenho ondulado).
    pub pos_ms: i64,
}

/// Barra de progresso com o desenho escolhido (`style`, um de
/// `PROGRESS_STYLES`) ou, se houver, com o efeito do desenho (`fx`, com o
/// mouse sobre o widget de 0 a 1). `pos_ms` anda a onda e as partículas.
#[allow(clippy::too_many_arguments)]
pub fn paint(
    frame: &Frame<'_>,
    palette: &Palette,
    area: Rect,
    frac: f32,
    opacity: f32,
    style: &str,
    pos_ms: i64,
    fx: Option<(fx::ProgressFx, f32)>,
) {
    let frac = frac.clamp(0.0, 1.0);
    let rest = palette.secondary;
    let rest = rest.with_alpha(rest.a * 0.25 * opacity);
    let on = palette.bar_high.with_alpha(palette.bar_high.a * opacity);
    let mid = area.y + area.h / 2.0;
    let track = Track {
        area,
        frac,
        mid,
        rest,
        on,
        opacity,
        pos_ms,
    };
    if let Some((fx, hover)) = fx {
        fx::paint(frame, &track, fx, hover);
        return;
    }
    match style {
        "wavy" => wavy::paint(frame, palette, &track),
        "thick" => thick::paint(frame, palette, &track),
        "segments" => segments::paint(frame, palette, &track),
        "dots" => dots::paint(frame, palette, &track),
        "gradient" => gradient::paint(frame, palette, &track),
        _ => plain::paint(frame, palette, area, frac, opacity),
    }
}
