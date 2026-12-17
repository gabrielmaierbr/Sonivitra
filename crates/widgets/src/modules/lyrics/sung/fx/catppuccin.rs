//! Catppuccin: varredura em A com fio em B (Macchiato), pílula atrás da
//! palavra (Frappé e Latte) e aura nas duas cores (Mocha).

use super::Ctx;
use sonivitra_render::Rect;

/// Pílula translúcida em `color` atrás da palavra cantada.
fn pill(x: &Ctx, color: sonivitra_render::Color, a: f32, (px, py): (f32, f32)) {
    if let Some(r) = x.word_rect() {
        let k = x.k();
        x.frame.fill_round_rect(
            Rect::new(
                r.x - px * k,
                r.y - py * k,
                r.w + 2.0 * px * k,
                r.h + 2.0 * py * k,
            ),
            (r.h / 2.0 + py * k).min(8.0 * k),
            color.with_alpha(color.a * a),
        );
    }
}

pub fn macchiato(x: &Ctx) {
    x.base(x.c.dim);
    x.done_in(x.c.lit);
    x.sweep_in(x.a);
    if let Some((m, r)) = x.mark() {
        let h = (2.5 * x.k()).max(1.5);
        let start = x.word_rect().map_or(r.x, |w| w.x);
        x.frame.fill_round_rect(
            Rect::new(start, r.bottom() + 2.0, (m - start).max(4.0), h),
            h / 2.0,
            x.b,
        );
    }
}

pub fn frappe(x: &Ctx) {
    x.base(x.c.dim);
    pill(x, x.a, 0.22, (5.0, 2.0));
    x.done_in(x.c.lit);
    x.sweep_in(x.b);
}

pub fn latte(x: &Ctx) {
    x.base(x.c.dim);
    pill(x, x.b, 0.18, (4.0, 1.0));
    x.done_in(x.c.lit);
    x.sweep_in(x.a);
}

pub fn mocha(x: &Ctx) {
    x.base(x.c.dim);
    x.done_in(x.c.lit);
    if let Some(word) = x.word_rect() {
        let a = if x.still {
            1.0
        } else {
            (x.frac * 3.0).min(1.0)
        };
        let (cx, cy) = (word.x + word.w / 2.0, word.y + word.h / 2.0);
        let (rx, ry) = (word.w * 0.7 + 6.0, word.h * 0.9);
        x.frame.fill_radial(
            Rect::new(cx - rx, cy - ry, rx * 2.0, ry * 2.0),
            (cx, cy),
            (rx, ry),
            &[
                (0.0, x.b.with_alpha(x.b.a * 0.3 * a)),
                (0.6, x.a.with_alpha(x.a.a * 0.18 * a)),
                (1.0, x.a.with_alpha(0.0)),
            ],
        );
    }
    x.sweep_in(x.a);
}
