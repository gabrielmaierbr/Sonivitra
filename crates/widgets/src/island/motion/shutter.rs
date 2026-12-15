//! Persiana: lâminas descem da ilha em alturas escalonadas (as do meio
//! primeiro) e se fecham no painel.

use super::{OpenFrame, Paint, Step};
use crate::modules::easing::smoothstep;

/// Quantas lâminas.
const SLATS: usize = 9;

/// Quanto a lâmina `i` já desceu na abertura `t`.
fn slat(t: f32, i: usize) -> f32 {
    let dx = (i as f32 - (SLATS as f32 - 1.0) / 2.0).abs();
    let (l, h) = (0.065 * dx, 0.68 + 0.075 * dx);
    smoothstep(((t - l) / (h - l)).clamp(0.0, 1.0))
}

pub(super) fn frame(s: &Step) -> OpenFrame {
    let content = s.stage(0.82, 0.99);
    OpenFrame {
        t: s.raw,
        morph: false,
        rect: s.card,
        radius: s.card_radius,
        scale: 1.0,
        origin: (s.card.x, s.card.y + 10.0 * (1.0 - content)),
        // O painel inteiro só no fim; antes, as lâminas.
        fill: s.stage(0.78, 1.0),
        content,
        collapsed: 1.0 - s.stage(0.04, 0.42),
        collapsed_fill: 1.0 - s.stage(0.3, 0.6),
    }
}

pub(super) fn paint(p: &Paint) {
    let c = p.card;
    let w = c.w / SLATS as f32;
    let radius = (w * 0.25).min(p.card_radius);
    for i in 0..SLATS {
        let h = c.h * slat(p.t, i);
        if h > 1.0 {
            let x = c.x + w * i as f32;
            // Desce a partir do lado da ilha.
            let y = if c.y < p.from.y { c.bottom() - h } else { c.y };
            p.frame.fill_round_rect(
                sonivitra_render::Rect::new(x, y, w + 0.5, h),
                radius,
                p.fill,
            );
        }
    }
}
