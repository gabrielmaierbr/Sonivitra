//! Anel do espectro em volta da capa redonda.

use sonivitra_render::{Frame, Rect};

use super::regroup;
use crate::palette::{Palette, mix};

/// Espaço entre a capa e o anel, e o comprimento máximo das barras em
/// relação ao raio da capa.
pub const RING_GAP: f32 = 3.0;
pub const RING_SHARE: f32 = 0.3;

/// Barras do espectro em círculo, saindo da borda da capa redonda. Metade de
/// um lado e o espelho do outro, com os graves embaixo.
pub fn paint(
    frame: &Frame<'_>,
    palette: &Palette,
    cover: Rect,
    len: f32,
    levels: &[f32],
    gain: f32,
    opacity: f32,
) {
    let (cx, cy) = (cover.x + cover.w / 2.0, cover.y + cover.h / 2.0);
    let r = cover.w.min(cover.h) / 2.0;
    const HALF: usize = 32;
    let shown = regroup(levels, HALF);
    let step = std::f32::consts::PI / HALF as f32;
    let width = (r * step * 0.55).clamp(1.5, 4.0);
    for (i, &v) in shown.iter().enumerate() {
        let v = (v * gain).clamp(0.0, 1.0);
        let l = 1.5 + v * (len - 1.5).max(0.0);
        let color = mix(palette.bar_low, palette.bar_high, v);
        let color = color.with_alpha(color.a * opacity);
        // De baixo (graves) para cima, dos dois lados.
        let a = (i as f32 + 0.5) * step;
        for side in [-1.0f32, 1.0] {
            let (dx, dy) = (side * a.sin(), a.cos());
            let r0 = r + RING_GAP;
            frame.line(
                (cx + dx * r0, cy + dy * r0),
                (cx + dx * (r0 + l), cy + dy * (r0 + l)),
                width,
                color,
            );
        }
    }
}
