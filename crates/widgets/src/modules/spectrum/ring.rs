//! Anel do espectro em volta da capa redonda.

use sonivitra_render::{Frame, Rect};

use super::regroup;
use crate::palette::{Palette, mix};

/// Comprimento máximo das barras em relação ao raio da capa.
const RING_SHARE: f32 = 0.25;

/// Espaço entre a capa de raio `r` e o anel.
fn gap(r: f32) -> f32 {
    (r * 0.14).clamp(1.5, 3.0)
}

/// Capa e anel no lugar de uma capa sozinha (`area`): a capa encolhe o
/// bastante para as barras não passarem dele e apertarem o que está em
/// volta. Devolve o lugar da capa e o comprimento máximo das barras.
pub fn fit(area: Rect) -> (Rect, f32) {
    let (cx, cy) = (area.x + area.w / 2.0, area.y + area.h / 2.0);
    let r = area.w.min(area.h) / 2.0;
    let small = (r - gap(r)) / (1.0 + RING_SHARE);
    let cover = Rect::new(cx - small, cy - small, small * 2.0, small * 2.0);
    (cover, r - small - gap(small))
}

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
            let r0 = r + gap(r);
            frame.line(
                (cx + dx * r0, cy + dy * r0),
                (cx + dx * (r0 + l), cy + dy * (r0 + l)),
                width,
                color,
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn anel_cabe_no_lugar_da_capa() {
        for side in [24.0, 38.0, 96.0, 300.0] {
            let (cover, len) = fit(Rect::new(10.0, 20.0, side, side));
            let r = cover.w / 2.0;
            assert!(r > side * 0.3 && len > 1.5, "{side}: {r} {len}");
            assert!(r + gap(r) + len <= side / 2.0 + 0.01);
            assert_eq!(cover.x + r, 10.0 + side / 2.0);
        }
    }
}
