//! Pista: régua de precisão com marcas de tempo e uma agulha.

use sonivitra_render::Rect;

use super::Ctx;

pub fn paint(x: &Ctx) {
    let step = 5.0 * x.u;
    let n = (x.area.w / step).floor().max(1.0) as usize;
    let tw = (2.0 * x.u).max(1.0);
    for i in 0..=n {
        let xx = x.area.x + i as f32 * step;
        let h = x.v(if i % 6 == 0 { 15.0 } else { 6.0 });
        x.frame.fill_round_rect(
            Rect::new(xx - tw / 2.0, x.mid - h, tw, h * 2.0),
            tw / 2.0,
            if xx < x.head { x.a } else { x.rest },
        );
    }
    let nh = x.v(21.0);
    let nw = (3.0 * x.u).max(1.5);
    x.frame.fill_round_rect(
        Rect::new(x.head - nw / 2.0, x.mid - nh, nw, nh * 2.0),
        nw / 2.0,
        x.b,
    );
    // A ponta da agulha, um triângulo acima.
    let (top, s) = (x.mid - nh, 6.0 * x.u);
    x.frame.fill_polygon(
        &[
            (x.head, top + s * 0.6),
            (x.head - s, top - s),
            (x.head + s, top - s),
        ],
        x.b,
    );
}
