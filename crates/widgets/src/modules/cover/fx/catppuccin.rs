//! Catppuccin: a capa arredondada com molduras no tom do sabor (aro duplo
//! no Macchiato, aura no Frappé, porcelana no Latte, halo no Mocha).

use sonivitra_render::{Color, Rect};

use super::Ctx;

/// A capa em `inset` da caixa (unidades da demonstração), com cantos `r`.
fn art(c: &Ctx, inset: f32, r: f32) -> Rect {
    let rect = c.rect(
        -74.0 + inset,
        -74.0 + inset,
        148.0 - 2.0 * inset,
        148.0 - 2.0 * inset,
    );
    c.art(rect, r * c.u);
    rect
}

fn grow(r: Rect, by: f32) -> Rect {
    Rect::new(r.x - by, r.y - by, r.w + 2.0 * by, r.h + 2.0 * by)
}

pub(super) fn macchiato(c: &Ctx) {
    let r = art(c, 6.0, 22.0);
    c.frame
        .stroke_round_rect(r, 22.0 * c.u, 2.0 * c.u, c.col(c.a, 0.75));
    c.frame
        .stroke_round_rect(grow(r, -3.0 * c.u), 19.0 * c.u, 1.0 * c.u, c.col(c.b, 0.45));
}

pub(super) fn frappe(c: &Ctx) {
    let r = art(c, 8.0, 28.0);
    c.frame
        .stroke_round_rect(grow(r, 3.0 * c.u), 31.0 * c.u, 1.2 * c.u, c.col(c.b, 0.35));
    c.frame
        .stroke_round_rect(r, 28.0 * c.u, 3.0 * c.u, c.col(c.a, 0.55));
}

pub(super) fn latte(c: &Ctx) {
    let r = c.rect(-70.0, -70.0, 140.0, 140.0);
    c.frame.fill_round_rect(
        r,
        18.0 * c.u,
        c.col(Color::rgba(0xEF, 0xF1, 0xF5, 1.0), 0.96),
    );
    let inner = art(c, 9.0, 14.0);
    c.frame
        .stroke_round_rect(inner, 14.0 * c.u, 1.5 * c.u, c.col(c.a, 0.65));
}

pub(super) fn mocha(c: &Ctx) {
    let r = art(c, 7.0, 22.0);
    c.frame
        .stroke_round_rect(grow(r, 2.0 * c.u), 24.0 * c.u, 4.0 * c.u, c.col(c.b, 0.24));
    c.frame
        .stroke_round_rect(r, 22.0 * c.u, 1.8 * c.u, c.col(c.a, 0.85));
}
