//! Constelação: estações estelares ligadas por uma linha quebrada; a
//! estrela da cabeça brilha.

use super::Ctx;

pub fn paint(x: &Ctx) {
    let n = 10;
    // As estrelas das pontas ficam inteiras dentro da barra.
    let pad = 6.0 * x.u;
    let (l, w) = (x.area.x + pad, x.area.w - pad * 2.0);
    let pt = |i: usize| {
        let xx = l + w * i as f32 / n as f32;
        (xx, x.mid + x.v(10.0 * (i as f32 * 1.7).sin()))
    };
    let lw = (2.0 * x.u).max(1.0);
    for i in 1..=n {
        let (p, q) = (pt(i - 1), pt(i));
        x.frame
            .line(p, q, lw, if q.0 <= x.head { x.b } else { x.rest });
        if x.head > p.0 && x.head < q.0 {
            let py = p.1 + (q.1 - p.1) * (x.head - p.0) / (q.0 - p.0);
            x.frame.line(p, (x.head, py), lw, x.a);
        }
    }
    for i in 0..=n {
        let (xx, yy) = pt(i);
        let c = if xx < x.head { x.a } else { x.rest };
        if i % 2 == 0 {
            star(x, xx, yy, 6.0 * x.u, c);
        } else {
            x.frame.fill_circle(xx, yy, (2.7 * x.u).max(1.0), c);
        }
    }
    // A cabeça, sobre a linha.
    let seg = ((x.head - l) / w * n as f32)
        .floor()
        .clamp(0.0, (n - 1) as f32) as usize;
    let (p, q) = (pt(seg), pt(seg + 1));
    let py = p.1 + (q.1 - p.1) * ((x.head - p.0) / (q.0 - p.0)).clamp(0.0, 1.0);
    x.halo(x.head, py, 20.0 * x.u, x.a, 0.8);
    star(x, x.head, py, 10.0 * x.u, x.white(1.0));
}

/// Estrela de quatro pontas.
pub fn star(x: &Ctx, cx: f32, cy: f32, size: f32, color: sonivitra_render::Color) {
    let s = size * 0.3;
    x.frame.fill_polygon(
        &[
            (cx, cy - size),
            (cx + s, cy - s),
            (cx + size, cy),
            (cx + s, cy + s),
            (cx, cy + size),
            (cx - s, cy + s),
            (cx - size, cy),
            (cx - s, cy - s),
        ],
        color,
    );
}
