//! Aqua: trilho leve e claro que engrossa com o mouse sobre o widget; a
//! bolinha aparece só enquanto isso.

use sonivitra_render::Rect;

use super::Ctx;

pub fn paint(x: &Ctx) {
    let h = ((5.0 + 3.0 * x.hover) * x.u).clamp(3.0, x.area.h.max(4.0) + 3.0 * x.hover);
    let y = x.mid - h / 2.0;
    x.frame.fill_round_rect(
        Rect::new(x.area.x, y, x.area.w, h),
        h / 2.0,
        x.rest.with_alpha((x.rest.a * 1.9).min(0.48 * x.opacity)),
    );
    x.frame.fill_round_rect(
        Rect::new(x.area.x, y, x.head - x.area.x, h),
        h / 2.0,
        x.white(0.93),
    );
    let show = super::ease(x.hover * 2.0);
    if show > 0.0 {
        x.frame
            .fill_circle(x.head, x.mid, h * 1.1, x.a.with_alpha(x.a.a * show));
    }
}
