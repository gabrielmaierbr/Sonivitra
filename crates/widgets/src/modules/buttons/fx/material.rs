//! Material You: tons das duas cores; o principal vira cápsula enquanto
//! toca e volta a círculo pausado.

use sonivitra_render::Color;

use super::Ctx;

pub(super) fn paint(c: &Ctx) -> (Color, f32) {
    if c.main {
        let t = c.playing.clamp(0.0, 1.0);
        let (w, h, r) = (76.0 + 24.0 * t, 76.0 - 8.0 * t, 38.0 - 20.0 * t);
        c.frame
            .fill_round_rect(c.rect(-w / 2.0, -h / 2.0, w, h), r * c.u, c.col(c.a, 1.0));
        return (Color::rgba(0x34, 0x20, 0x5B, 1.0), 0.85);
    }
    c.frame.fill_round_rect(
        c.rect(-29.0, -29.0, 58.0, 58.0),
        29.0 * c.u,
        c.col(c.b, 0.28 + c.lift * 0.18),
    );
    (c.a, 0.64)
}
