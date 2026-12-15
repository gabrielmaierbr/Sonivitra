//! Metro: linha reta com cursor retangular alto, sem cantos arredondados.

use sonivitra_render::Rect;

use super::Ctx;

pub fn paint(x: &Ctx) {
    let th = (3.0 * x.u).clamp(2.0, 3.0);
    let y = x.mid - th / 2.0;
    x.frame
        .fill_rect(Rect::new(x.area.x, y, x.area.w, th), x.rest);
    x.frame
        .fill_rect(Rect::new(x.area.x, y, x.head - x.area.x, th), x.b);
    let (cw, ch) = ((8.0 * x.u).max(4.0), x.v(13.0));
    x.frame
        .fill_rect(Rect::new(x.head - cw / 2.0, x.mid - ch, cw, ch * 2.0), x.a);
}
