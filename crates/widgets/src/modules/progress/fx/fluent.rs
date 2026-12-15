//! Fluent 11: trilho fino e botão de duas camadas, cujo miolo cresce com o
//! mouse sobre o widget.

use sonivitra_render::{Color, Rect};

use super::Ctx;

pub fn paint(x: &Ctx) {
    let th = (4.0 * x.u).clamp(2.0, 4.0);
    let y = x.mid - th / 2.0;
    x.frame
        .fill_round_rect(Rect::new(x.area.x, y, x.area.w, th), th / 2.0, x.rest);
    x.frame
        .fill_round_rect(Rect::new(x.area.x, y, x.head - x.area.x, th), th / 2.0, x.a);
    let r = (10.5 * x.u).clamp(6.0, 10.5);
    let o = x.opacity;
    x.frame.fill_circle(
        x.head,
        x.mid + 1.0,
        r * 1.14,
        Color::rgba(9, 11, 14, 0.33 * o),
    );
    x.frame
        .fill_circle(x.head, x.mid, r, Color::rgba(0x50, 0x55, 0x63, o));
    x.frame
        .fill_circle(x.head, x.mid, r * 0.9, Color::rgba(0x34, 0x39, 0x45, o));
    x.frame
        .fill_circle(x.head, x.mid, r * (0.54 + 0.22 * x.hover), x.a);
}
