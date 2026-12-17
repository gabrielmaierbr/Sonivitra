//! Catppuccin (Macchiato, Frappé, Latte e Mocha): o principal num círculo
//! cheio em A com halo em B; os outros num disco da superfície do sabor
//! com aro em B.

use sonivitra_render::Color;

use super::Ctx;

/// Superfície dos botões secundários e tinta do principal de cada sabor.
fn flavor(c: &Ctx, surface: Color, ink: Color, light: bool) -> (Color, f32) {
    let (cx, cy) = c.p(0.0, 0.0);
    if c.main {
        c.frame.fill_circle(
            cx,
            cy,
            (38.0 + 3.0 * c.lift) * c.u,
            c.col(c.b, 0.22 + 0.12 * c.lift),
        );
        c.frame.fill_circle(cx, cy, 31.0 * c.u, c.col(c.a, 0.96));
        c.frame
            .fill_circle(cx, cy, 31.0 * c.u, c.col(c.b, 0.25 * c.press));
        return (ink, 0.8);
    }
    c.frame
        .fill_circle(cx, cy, 24.0 * c.u, c.col(surface, 0.82 + 0.1 * c.lift));
    let r = 24.0 * c.u;
    c.frame.stroke_round_rect(
        c.rect(-24.0, -24.0, 48.0, 48.0),
        r,
        1.5 * c.u,
        c.col(c.b, 0.48 + 0.3 * c.lift),
    );
    let icon = if light {
        Color::rgba(0x4C, 0x4F, 0x69, 1.0)
    } else {
        c.b
    };
    (icon, 0.78)
}

pub(super) fn macchiato(c: &Ctx) -> (Color, f32) {
    flavor(
        c,
        Color::rgba(0x36, 0x3A, 0x4F, 1.0),
        Color::rgba(0x18, 0x19, 0x26, 1.0),
        false,
    )
}

pub(super) fn frappe(c: &Ctx) -> (Color, f32) {
    flavor(
        c,
        Color::rgba(0x41, 0x45, 0x59, 1.0),
        Color::rgba(0x23, 0x26, 0x34, 1.0),
        false,
    )
}

pub(super) fn latte(c: &Ctx) -> (Color, f32) {
    flavor(
        c,
        Color::rgba(0xE6, 0xE9, 0xEF, 1.0),
        Color::rgba(0xEF, 0xF1, 0xF5, 1.0),
        true,
    )
}

pub(super) fn mocha(c: &Ctx) -> (Color, f32) {
    flavor(
        c,
        Color::rgba(0x31, 0x32, 0x44, 1.0),
        Color::rgba(0x11, 0x11, 0x1B, 1.0),
        false,
    )
}
