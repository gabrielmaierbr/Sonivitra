//! Ilha: o widget recolhido (uma pílula no topo da tela ou só a capa) e a
//! passagem até o widget aberto, que cresce a partir dele.

use sonivitra_render::{Color, Frame, Rect};

use crate::media::{NowPlaying, paint_cover_ring, regroup, rounded_outline};
use crate::palette::Palette;

/// Como a ilha recolhida aparece.
#[derive(Debug, Clone, Copy)]
pub struct Collapsed {
    /// Lugar da pílula ou da capa, em DIP da janela.
    pub rect: Rect,
    /// Só a capa (bolha) em vez da pílula.
    pub bubble: bool,
    /// Pílula com capa e espectro pequenos dos lados.
    pub live: bool,
    /// Bolha com o espectro em volta.
    pub ring: bool,
    /// Ângulo da capa girando, em graus (0 = parada).
    pub angle: f32,
}

/// Fundo da ilha: a cor da pílula e do widget aberto.
pub fn fill_color(palette: &Palette, opacity_of_design: f32) -> Color {
    if palette.background.a >= 1.0 {
        palette.background
    } else {
        palette.background.with_alpha(opacity_of_design)
    }
}

/// Contorno arredondado de `r` (para recortar o widget enquanto cresce).
pub fn outline_of(r: Rect, radius: f32) -> Vec<(f32, f32)> {
    rounded_outline(r.w, r.h, radius.min(r.w / 2.0).min(r.h / 2.0))
        .into_iter()
        .map(|(x, y)| (x + r.x, y + r.y))
        .collect()
}

/// Desenha a ilha recolhida. `alpha` some com ela enquanto o widget abre.
pub fn paint_collapsed(
    frame: &Frame<'_>,
    palette: &Palette,
    now: &NowPlaying,
    levels: &[f32],
    c: &Collapsed,
    fill: Color,
    alpha: f32,
) {
    if alpha <= 0.0 {
        return;
    }
    let r = c.rect;
    if c.bubble {
        let (cx, cy) = (r.x + r.w / 2.0, r.y + r.h / 2.0);
        let radius = r.w.min(r.h) / 2.0;
        let mut cover = r;
        if c.ring {
            // O anel fica dentro do espaço da bolha: a capa encolhe.
            let small = radius * 0.78;
            cover = Rect::new(cx - small, cy - small, small * 2.0, small * 2.0);
            paint_cover_ring(
                frame,
                palette,
                cover,
                radius - small - 3.0,
                levels,
                1.0,
                alpha,
            );
        }
        let rr = cover.w / 2.0;
        let draw = || match &now.cover {
            Some(image) => frame.image(image, cover, rr, alpha),
            None => frame.fill_round_rect(cover, rr, palette.placeholder.with_alpha(alpha)),
        };
        if c.angle != 0.0 {
            frame.rotated(c.angle, cx, cy, draw);
        } else {
            draw();
        }
        return;
    }
    frame.fill_round_rect(r, r.h / 2.0, fill.with_alpha(fill.a * alpha));
    if !c.live || r.h < 16.0 {
        return;
    }
    // Capa pequena à esquerda e espectro à direita, como a ilha do celular
    // tocando música.
    let pad = (r.h * 0.18).max(3.0);
    let side = r.h - 2.0 * pad;
    let cover = Rect::new(r.x + pad, r.y + pad, side, side);
    match &now.cover {
        Some(image) => frame.image(image, cover, side / 2.0, alpha),
        None => frame.fill_round_rect(cover, side / 2.0, palette.placeholder.with_alpha(alpha)),
    }
    let bars = regroup(levels, 5);
    let bw = 3.0;
    let gap = 2.5;
    let total = bars.len() as f32 * (bw + gap) - gap;
    let x0 = r.right() - pad - total - 2.0;
    let mid = r.y + r.h / 2.0;
    for (i, &v) in bars.iter().enumerate() {
        let h = 3.0 + v.clamp(0.0, 1.0) * (side - 3.0);
        let color = palette.bar_high;
        frame.fill_round_rect(
            Rect::new(x0 + i as f32 * (bw + gap), mid - h / 2.0, bw, h),
            bw / 2.0,
            color.with_alpha(color.a * alpha),
        );
    }
}

/// Interpolação entre dois retângulos (`t` pode passar um pouco de 1: a mola
/// passa do ponto e volta).
pub fn lerp_rect(a: Rect, b: Rect, t: f32) -> Rect {
    let l = |x: f32, y: f32| x + (y - x) * t;
    Rect::new(
        l(a.x, b.x),
        l(a.y, b.y),
        l(a.w, b.w).max(1.0),
        l(a.h, b.h).max(1.0),
    )
}

/// Mola de abrir e fechar: avança `(t, v)` até `target` em `dt` segundos.
/// Devolve `true` quando parou.
pub fn spring(t: &mut f32, v: &mut f32, target: f32, dt: f32) -> bool {
    const K: f32 = 210.0;
    const DAMP: f32 = 22.0;
    // Passos pequenos: estável mesmo com quadros lentos.
    let steps = (dt / 0.004).ceil().clamp(1.0, 50.0) as usize;
    let h = dt / steps as f32;
    for _ in 0..steps {
        let a = -K * (*t - target) - DAMP * *v;
        *v += a * h;
        *t += *v * h;
    }
    if (*t - target).abs() < 0.002 && v.abs() < 0.01 {
        *t = target;
        *v = 0.0;
        true
    } else {
        false
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mola_chega_ao_alvo() {
        let (mut t, mut v) = (0.0, 0.0);
        let mut done = false;
        for _ in 0..120 {
            done = spring(&mut t, &mut v, 1.0, 1.0 / 60.0);
        }
        assert!(done);
        assert_eq!(t, 1.0);
        // Passa um pouco do ponto, sem exagero.
        let (mut t, mut v, mut max) = (0.0f32, 0.0f32, 0.0f32);
        for _ in 0..120 {
            spring(&mut t, &mut v, 1.0, 1.0 / 60.0);
            max = max.max(t);
        }
        assert!(max > 1.0 && max < 1.1, "{max}");
    }
}
