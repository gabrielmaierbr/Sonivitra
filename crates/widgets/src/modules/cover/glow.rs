//! Brilho em volta da capa: segue o formato dela (o do efeito, se há um) e
//! acaba antes da borda do widget e do que está ao lado.

use sonivitra_render::{Color, Frame, Rect};
use sonivitra_storage::design::{Design, PartId};

use super::fx::{self, CoverFx};
use crate::modules::shapes::{rect, rounded_outline};

/// Quanto o brilho alcança: proporcional à capa.
const REACH: f32 = 0.2;
const LIMITS: (f32, f32) = (8.0, 26.0);
/// Força do brilho encostado na capa.
const STRENGTH: f32 = 0.5;

/// Desenha o brilho da capa em `cover` (cantos `radius`), na cor `color`.
/// Sem imagem na capa, `back` tapa o brilho por dentro dela. `outside` é quanto os efeitos podem passar da borda do widget.
#[allow(clippy::too_many_arguments)]
pub fn paint(
    frame: &Frame<'_>,
    d: &Design,
    fx: Option<&CoverFx>,
    cover: Rect,
    radius: f32,
    outside: f32,
    color: Color,
    back: Option<Color>,
) {
    let points = match fx {
        Some(fx) => fx::contour(fx.style, cover),
        None => rounded_outline(cover.w, cover.h, radius.min(cover.w.min(cover.h) / 2.0))
            .into_iter()
            .map(|(x, y)| (x + cover.x, y + cover.y))
            .collect(),
    };
    let spread = reach(d, &points, outside);
    frame.glow(&points, spread, color.with_alpha(color.a * STRENGTH));
    if let Some(back) = back {
        frame.fill_polygon(&points, back);
    }
}

/// Alcance do brilho em volta de `points`: o da proporção, sem passar da
/// borda do widget nem cobrir os textos e o espectro ao lado.
fn reach(d: &Design, points: &[(f32, f32)], outside: f32) -> f32 {
    let edge = |f: fn(f32, f32) -> f32, y: bool, start: f32| {
        points
            .iter()
            .map(|p| if y { p.1 } else { p.0 })
            .fold(start, f)
    };
    let (l, r) = (edge(f32::min, false, f32::MAX), edge(f32::max, false, 0.0));
    let (t, b) = (edge(f32::min, true, f32::MAX), edge(f32::max, true, 0.0));
    let mut most = ((r - l).min(b - t) * REACH).clamp(LIMITS.0, LIMITS.1);
    // Encostada num vizinho, o brilho fica só mais curto, não some.
    let parts = [
        PartId::Title,
        PartId::Artist,
        PartId::Lyrics,
        PartId::Spectrum,
    ];
    for part in parts.into_iter().filter(|&p| d.visible(p)) {
        let o = rect(d.rect(part));
        let dx = (o.x - r).max(l - o.right()).max(0.0);
        let dy = (o.y - b).max(t - o.bottom()).max(0.0);
        // Por cima da capa: o brilho não o atrapalha.
        if dx > 0.0 || dy > 0.0 {
            most = most.min(dx.hypot(dy).max(LIMITS.0 + 2.0));
        }
    }
    let [w, h] = d.size;
    let room = l.min(t).min(w - r).min(h - b).max(0.0) + outside;
    most.min(room)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn square(x: f32, y: f32, s: f32) -> Vec<(f32, f32)> {
        vec![(x, y), (x + s, y), (x + s, y + s), (x, y + s)]
    }

    #[test]
    fn brilho_nao_passa_da_borda_nem_cobre_os_vizinhos() {
        let mut d = Design::fluent();
        d.size = [400.0, 150.0];
        d.title.rect = [140.0, 16.0, 200.0, 24.0];
        d.title.visible = true;
        for p in [PartId::Artist, PartId::Lyrics, PartId::Spectrum] {
            d.set_visible(p, false);
        }
        // Longe de tudo: a proporção da capa.
        d.title.visible = false;
        assert_eq!(reach(&d, &square(150.0, 45.0, 60.0), 0.0), 12.0);
        // Perto da borda: até ela; com margem fora, mais um pouco.
        assert_eq!(reach(&d, &square(9.0, 9.0, 112.0), 0.0), 9.0);
        assert_eq!(reach(&d, &square(9.0, 9.0, 112.0), 4.0), 13.0);
        // Com o título ao lado: até ele.
        d.title.visible = true;
        assert_eq!(reach(&d, &square(18.0, 19.0, 110.0), 0.0), 12.0);
    }
}
