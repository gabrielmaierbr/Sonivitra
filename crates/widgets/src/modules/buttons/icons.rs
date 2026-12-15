//! Ícones dos botões: tocar/pausar, anterior/próxima, aleatório e repetir.

use sonivitra_render::{Color, Frame, Rect};

use crate::modules::easing::smoothstep;

/// Ícone que se transforma de "tocar" (`t` = 0) em "pausar" (`t` = 1).
///
/// O triângulo é cortado ao meio em dois quadriláteros; cada um vira uma das
/// barras do "pausar", interpolando vértice a vértice.
pub fn paint_play_pause(frame: &Frame<'_>, cx: f32, cy: f32, s: f32, t: f32, color: Color) {
    let t = smoothstep(t);
    let h = s * 0.46;
    // Tocar: triângulo de (-l, ±h) até (r, 0), deslocado para parecer centrado.
    let (l, r) = (s * 0.32, s * 0.52);
    let m = (r - l) / 2.0;
    let play = [
        [(-l, -h), (m, -h / 2.0), (m, h / 2.0), (-l, h)],
        [(m, -h / 2.0), (r, 0.0), (r, 0.0), (m, h / 2.0)],
    ];
    // Pausar: duas barras.
    let (a, bw) = (s * 0.36, s * 0.26);
    let pause = [
        [(-a, -h), (-a + bw, -h), (-a + bw, h), (-a, h)],
        [(a - bw, -h), (a, -h), (a, h), (a - bw, h)],
    ];
    // Parado em "tocar": um triângulo só, sem a emenda das duas metades.
    if t <= 0.0 {
        frame.fill_polygon(&[(cx - l, cy - h), (cx + r, cy), (cx - l, cy + h)], color);
        return;
    }
    // Na transição, a primeira metade passa um pouco da segunda para a
    // suavização das bordas não deixar uma linha clara entre elas.
    let overlap = 0.75 * (1.0 - t);
    for (n, (p, q)) in play.iter().zip(&pause).enumerate() {
        let mut pts = [(0.0, 0.0); 4];
        for (k, pt) in pts.iter_mut().enumerate() {
            *pt = (
                cx + p[k].0 + (q[k].0 - p[k].0) * t,
                cy + p[k].1 + (q[k].1 - p[k].1) * t,
            );
        }
        if n == 0 {
            pts[1].0 += overlap;
            pts[2].0 += overlap;
        }
        frame.fill_polygon(&pts, color);
    }
}

/// Ícone de "próxima" (`next`) ou "anterior" (o espelho).
pub fn paint_skip(frame: &Frame<'_>, cx: f32, cy: f32, s: f32, next: bool, icon_color: Color) {
    // Desenhado como "próxima"; "anterior" é o espelho.
    let d = if next { 1.0 } else { -1.0 };
    frame.fill_polygon(
        &[
            (cx - d * s * 0.42, cy - s * 0.45),
            (cx - d * s * 0.42, cy + s * 0.45),
            (cx + d * s * 0.28, cy),
        ],
        icon_color,
    );
    let bw = s * 0.16;
    let bx = cx + d * (s * 0.28 + bw / 2.0) - bw / 2.0;
    frame.fill_round_rect(Rect::new(bx, cy - s * 0.45, bw, s * 0.9), 1.0, icon_color);
}

/// Ícone de ordem aleatória: duas setas que se cruzam.
pub fn paint_shuffle(frame: &Frame<'_>, cx: f32, cy: f32, s: f32, c: Color) {
    let (x0, x1) = (cx - s * 0.5, cx + s * 0.42);
    let (ya, yb) = (cy - s * 0.3, cy + s * 0.3);
    let w = (s * 0.11).max(1.4);
    frame.line((x0, yb), (cx - s * 0.1, yb), w, c);
    frame.line((cx - s * 0.1, yb), (cx + s * 0.15, ya), w, c);
    frame.line((cx + s * 0.15, ya), (x1, ya), w, c);
    frame.line((x0, ya), (cx - s * 0.1, ya), w, c);
    frame.line((cx - s * 0.1, ya), (cx + s * 0.15, yb), w, c);
    frame.line((cx + s * 0.15, yb), (x1, yb), w, c);
    for y in [ya, yb] {
        let a = s * 0.16;
        frame.fill_polygon(
            &[
                (x1 + a * 0.9, y),
                (x1 - a * 0.2, y - a),
                (x1 - a * 0.2, y + a),
            ],
            c,
        );
    }
}

/// Ícone de repetir: um laço com seta; `one` marca "repetir a faixa".
pub fn paint_repeat(frame: &Frame<'_>, cx: f32, cy: f32, s: f32, one: bool, c: Color) {
    let w = (s * 0.11).max(1.4);
    let r = Rect::new(cx - s * 0.45, cy - s * 0.3, s * 0.9, s * 0.6);
    frame.stroke_round_rect(r, s * 0.18, w, c);
    // Seta no alto, apontando para a direita, sobre o laço.
    let (ax, ay) = (cx + s * 0.12, r.y);
    let a = s * 0.17;
    frame.fill_polygon(
        &[(ax + a, ay), (ax - a * 0.3, ay - a), (ax - a * 0.3, ay + a)],
        c,
    );
    if one {
        frame.fill_circle(cx, cy, s * 0.12, c);
    }
}
