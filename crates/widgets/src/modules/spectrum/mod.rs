//! Espectro: ordem e agrupamento das bandas e o desenho, um arquivo por
//! estilo.

use sonivitra_render::{Frame, Rect};

use crate::palette::Palette;

pub mod bars;
pub mod blocks;
pub mod curve;
pub mod dots;
pub mod line;
pub mod mirrored;
pub mod ring;
pub mod wave;

/// Ordem das frequências no espectro, da esquerda para a direita.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum BarOrder {
    /// Graves à esquerda, agudos à direita (como um equalizador).
    #[default]
    LowToHigh,
    /// Agudos à esquerda, graves à direita.
    HighToLow,
}

impl BarOrder {
    pub fn parse(s: &str) -> Option<Self> {
        match s {
            "low-high" => Some(Self::LowToHigh),
            "high-low" => Some(Self::HighToLow),
            _ => None,
        }
    }
}

/// Reagrupa as bandas da análise em `n` barras (o máximo de cada grupo; com
/// mais barras que bandas, repete as vizinhas).
pub fn regroup(levels: &[f32], n: usize) -> Vec<f32> {
    let m = levels.len();
    if m == 0 || n == 0 {
        return Vec::new();
    }
    (0..n)
        .map(|j| {
            let a = j * m / n;
            let b = ((j + 1) * m / n).max(a + 1).min(m);
            levels[a..b].iter().copied().fold(0.0, f32::max)
        })
        .collect()
}

/// Posição da barra `i` (banda 0 = a mais grave) conforme a ordem.
pub fn slot(i: usize, n: usize, order: BarOrder) -> usize {
    match order {
        BarOrder::LowToHigh => i,
        BarOrder::HighToLow => n - 1 - i,
    }
}

/// Pontos da curva suave (Catmull-Rom, 4 segmentos por intervalo): `(x, nível)`.
pub fn smooth(levels: &[f32], order: BarOrder, area: Rect) -> Vec<(f32, f32)> {
    let n = levels.len();
    let mut ordered = vec![0.0; n];
    for (i, &l) in levels.iter().enumerate() {
        ordered[slot(i, n, order)] = l.max(0.0);
    }
    let at = |i: isize| ordered[i.clamp(0, n as isize - 1) as usize];
    let step = area.w / (n - 1) as f32;
    let mut out = Vec::with_capacity(n * 4 + 1);
    for i in 0..n as isize - 1 {
        let (p0, p1, p2, p3) = (at(i - 1), at(i), at(i + 1), at(i + 2));
        for k in 0..4 {
            let t = k as f32 / 4.0;
            let (t2, t3) = (t * t, t * t * t);
            let v = 0.5
                * (2.0 * p1
                    + (-p0 + p2) * t
                    + (2.0 * p0 - 5.0 * p1 + 4.0 * p2 - p3) * t2
                    + (-p0 + 3.0 * p1 - 3.0 * p2 + p3) * t3);
            out.push((area.x + (i as f32 + t) * step, v.max(0.0)));
        }
    }
    out.push((area.right(), at(n as isize - 1)));
    out
}

/// Desenha o espectro com o estilo escolhido (`bars` quando desconhecido).
#[allow(clippy::too_many_arguments)]
pub fn paint(
    style: &str,
    frame: &Frame<'_>,
    palette: &Palette,
    area: Rect,
    shown: &[f32],
    peaks: &[f32],
    gap: f32,
    order: BarOrder,
    opacity: f32,
) {
    match style {
        "mirrored" => mirrored::paint(frame, palette, area, shown, gap, order, opacity),
        "curve" => curve::paint(frame, palette, area, shown, order, opacity),
        "blocks" => blocks::paint(frame, palette, area, shown, gap, order, opacity),
        "dots" => dots::paint(frame, palette, area, shown, order, opacity),
        "wave" => wave::paint(frame, palette, area, shown, order, opacity),
        "line" => line::paint(frame, palette, area, shown, order, opacity),
        _ => bars::paint(frame, palette, area, shown, peaks, gap, order, opacity),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reagrupa_bandas() {
        let l: Vec<f32> = (0..32).map(|i| i as f32 / 31.0).collect();
        let g = regroup(&l, 8);
        assert_eq!(g.len(), 8);
        assert_eq!(g[7], 1.0);
        assert!(g.windows(2).all(|p| p[0] <= p[1]));
        assert_eq!(regroup(&l, 64).len(), 64);
        assert!(regroup(&[], 8).is_empty());
    }
}
