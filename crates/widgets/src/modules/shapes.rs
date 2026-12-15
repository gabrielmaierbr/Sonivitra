//! Contornos: formatos do fundo, cantos arredondados e teste de ponto dentro
//! de um polígono.

use sonivitra_render::Rect;

/// Retângulo a partir de `[x, y, w, h]`, como o desenho guarda.
pub fn rect([x, y, w, h]: [f32; 4]) -> Rect {
    Rect::new(x, y, w, h)
}

/// O ponto está dentro do polígono (regra par-ímpar)?
pub fn point_in(poly: &[(f32, f32)], (x, y): (f32, f32)) -> bool {
    let mut inside = false;
    let mut j = poly.len() - 1;
    for i in 0..poly.len() {
        let (xi, yi) = poly[i];
        let (xj, yj) = poly[j];
        if (yi > y) != (yj > y) && x < (xj - xi) * (y - yi) / (yj - yi) + xi {
            inside = !inside;
        }
        j = i;
    }
    inside
}

/// Contorno do widget `w × h` num formato além do retângulo arredondado
/// (`None` para ele). Usado no desenho e na área que recebe cliques.
pub fn outline(shape: &str, w: f32, h: f32, radius: f32) -> Option<Vec<(f32, f32)>> {
    use std::f32::consts::TAU;
    let m = w.min(h);
    let ring = |n: usize, f: &dyn Fn(f32) -> (f32, f32)| -> Vec<(f32, f32)> {
        (0..n).map(|i| f(i as f32 * TAU / n as f32)).collect()
    };
    let (cx, cy, a, b) = (w / 2.0, h / 2.0, w / 2.0, h / 2.0);
    Some(match shape {
        "pill" => corners(w, h, [m / 2.0; 4]),
        "leaf" => {
            let big = m * 0.45;
            let small = radius.clamp(0.0, m * 0.2);
            corners(w, h, [big, small, big, small])
        }
        "squircle" => ring(128, &|t| {
            // Superelipse de expoente 4: lados retos e cantos bem suaves.
            let (c, s) = (t.cos(), t.sin());
            (
                cx + a * c.signum() * c.abs().sqrt(),
                cy + b * s.signum() * s.abs().sqrt(),
            )
        }),
        "hexagon" => {
            let k = (h * 0.29).min(w * 0.25);
            vec![
                (k, 0.0),
                (w - k, 0.0),
                (w, h / 2.0),
                (w - k, h),
                (k, h),
                (0.0, h / 2.0),
            ]
        }
        _ => return None,
    })
}

/// Contorno do retângulo arredondado de sempre.
pub fn rounded_outline(w: f32, h: f32, radius: f32) -> Vec<(f32, f32)> {
    corners(w, h, [radius; 4])
}

/// Retângulo `w × h` com raio próprio em cada canto (superior esquerdo,
/// superior direito, inferior direito, inferior esquerdo).
pub fn corners(w: f32, h: f32, r: [f32; 4]) -> Vec<(f32, f32)> {
    use std::f32::consts::FRAC_PI_2;
    let lim = w.min(h) / 2.0;
    let r = r.map(|v| v.clamp(0.0, lim));
    // Centro de cada arco e o ângulo onde ele começa (sentido horário).
    let arcs = [
        (r[0], r[0], 2.0 * FRAC_PI_2, r[0]),
        (w - r[1], r[1], 3.0 * FRAC_PI_2, r[1]),
        (w - r[2], h - r[2], 0.0, r[2]),
        (r[3], h - r[3], FRAC_PI_2, r[3]),
    ];
    let mut points = Vec::new();
    for (cx, cy, start, radius) in arcs {
        let n = if radius > 0.0 { 16 } else { 1 };
        for i in 0..n {
            let t = start + FRAC_PI_2 * i as f32 / (n - 1).max(1) as f32;
            points.push((cx + radius * t.cos(), cy + radius * t.sin()));
        }
    }
    points
}
