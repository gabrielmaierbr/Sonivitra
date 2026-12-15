//! Material You: onda baixa no trecho tocado, intervalo junto à agulha e um
//! ponto de parada no fim do trilho.

use sonivitra_render::Rect;

use super::Ctx;

pub fn paint(x: &Ctx) {
    let gap = 11.0 * x.u;
    let th = (7.0 * x.u).clamp(3.0, 7.0);
    if x.head + gap < x.area.right() {
        x.frame.fill_round_rect(
            Rect::new(
                x.head + gap,
                x.mid - th / 2.0,
                x.area.right() - x.head - gap,
                th,
            ),
            th / 2.0,
            x.b.with_alpha(x.b.a * 0.38),
        );
    }
    // A onda vai até um pouco antes da agulha.
    let wave: Vec<(f32, f32)> = x
        .wave(x.v(4.4), 1.0, 0.5)
        .into_iter()
        .filter(|p| p.0 <= x.head - gap)
        .collect();
    x.polyline(&wave, (5.8 * x.u).max(2.5), x.a);
    let (nw, nh) = ((5.4 * x.u).max(2.5), x.v(15.0));
    x.frame.fill_round_rect(
        Rect::new(x.head - nw / 2.0, x.mid - nh, nw, nh * 2.0),
        nw / 2.0,
        x.a,
    );
    x.frame
        .fill_circle(x.area.right() - 3.0 * x.u, x.mid, (2.2 * x.u).max(1.0), x.a);
}
