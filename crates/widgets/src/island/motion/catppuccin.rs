//! Catppuccin: aberturas suaves dos quatro sabores, com um detalhe nas
//! cores do sabor (filete no Macchiato, halo no Frappé, anel no Mocha).

use sonivitra_render::{Color, Rect};

use super::{OpenFrame, Paint, Step};

/// Macchiato: abre a largura primeiro, depois a altura.
pub(super) fn macchiato(s: &Step) -> OpenFrame {
    let sx = s.stage(0.0, 0.72);
    let sy = s.stage(0.12, 1.0);
    s.morph(s.grow(sx, sy), s.radius(s.u), s.stage(0.42, 0.92))
}

/// Frappé: acolchoada, a largura passa um pouco e volta.
pub(super) fn frappe(s: &Step) -> OpenFrame {
    let k = s.u + 0.07 * (s.raw * std::f32::consts::PI).sin();
    s.morph(s.grow(k, s.u), s.radius(s.u), s.stage(0.38, 0.92))
}

/// Latte: desce serena, desacelerando.
pub(super) fn latte(s: &Step) -> OpenFrame {
    let u = 1.0 - (1.0 - s.raw).powi(4);
    s.morph(s.grow(u, u), s.radius(u), s.stage(0.35, 0.9))
}

/// Mocha: funde devagar, a altura depois.
pub(super) fn mocha(s: &Step) -> OpenFrame {
    let sx = s.stage(0.0, 0.65);
    let sy = s.stage(0.2, 1.0);
    s.morph(s.grow(sx, sy), s.radius(s.u), s.stage(0.45, 0.95))
}

/// Força do detalhe: aparece abrindo e some ao terminar.
fn pulse(p: &Paint) -> f32 {
    (std::f32::consts::PI * p.t.clamp(0.0, 1.0)).sin() * p.opacity
}

/// Macchiato: filete em A e B no alto do painel.
pub(super) fn macchiato_over(p: &Paint, a: Color, b: Color) {
    let r = p.open.rect;
    let k = p.open.radius;
    let w = r.w - 2.0 * k;
    if w <= 4.0 {
        return;
    }
    let o = 0.35 + 0.65 * pulse(p);
    let y = r.y + 1.0;
    p.frame.fill_linear(
        Rect::new(r.x + k, y, w, 2.0),
        1.0,
        (r.x + k, y),
        (r.right() - k, y),
        &[
            (0.0, a.with_alpha(0.0)),
            (0.3, a.with_alpha(0.8 * o * p.opacity)),
            (0.7, b.with_alpha(0.8 * o * p.opacity)),
            (1.0, b.with_alpha(0.0)),
        ],
    );
}

/// Frappé: halo nas duas cores em volta do painel enquanto abre.
pub(super) fn frappe_paint(p: &Paint, a: Color, b: Color) {
    let g = pulse(p);
    if g <= 0.01 {
        return;
    }
    let r = p.open.rect;
    for (i, c) in [a, b].into_iter().enumerate() {
        let by = 3.0 + 3.0 * i as f32;
        p.frame.stroke_round_rect(
            Rect::new(r.x - by, r.y - by, r.w + 2.0 * by, r.h + 2.0 * by),
            p.open.radius + by,
            2.0,
            c.with_alpha(0.28 * g),
        );
    }
}

/// Mocha: anel em A que passa a B ao abrir.
pub(super) fn mocha_over(p: &Paint, a: Color, b: Color) {
    let g = pulse(p);
    if g <= 0.01 {
        return;
    }
    let c = crate::palette::mix(a, b, p.t.clamp(0.0, 1.0));
    let r = p.open.rect;
    p.frame.stroke_round_rect(
        Rect::new(r.x + 1.0, r.y + 1.0, r.w - 2.0, r.h - 2.0),
        (p.open.radius - 1.0).max(0.0),
        2.0,
        c.with_alpha(0.7 * g),
    );
}
