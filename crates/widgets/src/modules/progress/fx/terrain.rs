//! Paisagem: a silhueta da gravação em barrinhas, com um cursor vertical.

use sonivitra_render::Rect;

use super::Ctx;

pub fn paint(x: &Ctx) {
    let step = 4.0 * x.u;
    let n = (x.area.w / step).floor().max(1.0) as usize;
    let bw = (2.6 * x.u).max(1.0);
    for i in 0..n {
        let q = i as f32;
        let xx = x.area.x + q * step + step / 2.0;
        let h =
            3.0 + ((q * 0.21).sin() * (q * 0.73).cos() * 18.0).abs() + 4.0 * (q * 3.4).sin().abs();
        let h = x.v(h).max(1.0);
        let color = if xx > x.head {
            x.rest
        } else if i % 3 == 0 {
            x.b
        } else {
            x.a
        };
        x.frame.fill_round_rect(
            Rect::new(xx - bw / 2.0, x.mid - h, bw, h * 2.0),
            bw / 2.0,
            color,
        );
    }
    let ch = x.v(28.0);
    let cw = (3.2 * x.u).max(1.5);
    let cream = sonivitra_render::Color::rgba(0xFF, 0xF7, 0xE2, x.opacity);
    x.frame.fill_round_rect(
        Rect::new(x.head - cw / 2.0, x.mid - ch, cw, ch * 2.0),
        cw / 2.0,
        cream,
    );
}
