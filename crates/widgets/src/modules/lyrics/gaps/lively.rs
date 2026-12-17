//! Trechos sem canto com movimento: ondas, barrinhas, anéis, contagem,
//! notas, pêndulo e corda. Os que usam `frac` avisam quando a voz volta.

use std::f32::consts::{PI, TAU};

use sonivitra_render::{Color, Frame, Rect};

use super::Spot;
use crate::palette::Palette;

fn accent(palette: &Palette) -> Color {
    palette.highlight.unwrap_or(palette.bar_high)
}

fn mix(a: Color, b: Color, k: f32) -> Color {
    Color {
        r: a.r + (b.r - a.r) * k,
        g: a.g + (b.g - a.g) * k,
        b: a.b + (b.b - a.b) * k,
        a: a.a,
    }
}

/// Cinco pontos em onda; perto da voz voltar, ganham a cor de destaque.
pub fn wave_dots(frame: &Frame<'_>, s: &Spot, palette: &Palette, frac: f32) {
    let r0 = (s.size * 0.14).clamp(2.2, 4.8);
    let step = r0 * 3.4;
    let x0 = s.start(4.0 * step + r0 * 2.0);
    let cue = ((frac - 0.78) / 0.22).clamp(0.0, 1.0);
    for i in 0..5 {
        let wave = if s.still {
            0.0
        } else {
            (s.sec * TAU / 1.5 - i as f32 * 0.65).sin()
        };
        let dy = -wave * r0 * 1.45 * (1.0 - cue * 0.45);
        let r = r0 * (0.82 + 0.28 * (0.5 + 0.5 * wave) + 0.18 * cue);
        let col = mix(palette.lyrics, accent(palette), cue);
        let a = (0.42 + 0.58 * (0.5 + 0.5 * wave)).max(cue);
        frame.fill_circle(
            x0 + r0 + i as f32 * step,
            s.cy + dy,
            r,
            col.with_alpha(col.a * s.alpha * a),
        );
    }
}

/// Sete barrinhas dançando, que baixam quando a voz vai voltar.
pub fn mini_eq(frame: &Frame<'_>, s: &Spot, palette: &Palette, frac: f32) {
    let bw = (s.size * 0.16).clamp(2.4, 4.0);
    let gap = bw * 1.15;
    let x0 = s.start(7.0 * bw + 6.0 * gap);
    let max_h = (s.line_h * 0.78).clamp(10.0, 22.0).min(s.room);
    let taper = 1.0 - ((frac - 0.88) / 0.12).clamp(0.0, 1.0) * 0.65;
    for i in 0..7 {
        let env = 1.0 - ((i as f32 - 3.0).abs() / 3.0) * 0.42;
        let osc = if s.still {
            0.55
        } else {
            let a = (s.sec * 4.4 + i as f32 * 0.95).sin();
            let b = (s.sec * 2.7 - i as f32 * 1.4).cos();
            0.25 + 0.75 * (0.5 + 0.35 * a + 0.15 * b)
        };
        let h = (max_h * env * osc * taper).max(bw);
        let col = if i % 2 == 0 {
            accent(palette)
        } else {
            palette.lyrics
        };
        frame.fill_round_rect(
            Rect::new(x0 + i as f32 * (bw + gap), s.cy - h / 2.0, bw, h),
            bw / 2.0,
            col.with_alpha(col.a * s.alpha * (0.55 + 0.45 * osc)),
        );
    }
}

/// Um ponto com dois anéis que se abrem como sonar (mais rápidos perto da
/// voz).
pub fn sonar_ring(frame: &Frame<'_>, s: &Spot, palette: &Palette, frac: f32) {
    let max_r = (s.line_h * 0.56).clamp(8.0, 16.0).min(s.room / 2.0);
    let cx = s.start(max_r * 2.0) + max_r;
    let sec = s.sec * (0.65 + frac * 0.35);
    let ring = accent(palette);
    for i in 0..2 {
        let p = if s.still {
            0.4 + i as f32 * 0.35
        } else {
            (sec + i as f32 * 0.5).fract()
        };
        let r = 3.0 + (max_r - 3.0).max(0.0) * p;
        let a = (1.0 - p).powf(1.3) * 0.72 * s.alpha;
        frame.stroke_round_rect(
            Rect::new(cx - r, s.cy - r, r * 2.0, r * 2.0),
            r,
            1.6,
            ring.with_alpha(ring.a * a),
        );
    }
    let core = (s.size * 0.17).clamp(2.8, 5.2);
    let c = palette.lyrics;
    frame.fill_circle(cx, s.cy, core, c.with_alpha(c.a * s.alpha));
}

/// Cinco pontos que acendem um a um até a próxima linha.
pub fn countdown_dots(frame: &Frame<'_>, s: &Spot, palette: &Palette, frac: f32) {
    let r0 = (s.size * 0.16).clamp(2.4, 5.0);
    let step = r0 * 3.5;
    let x0 = s.start(4.0 * step + r0 * 2.0);
    let lit = accent(palette);
    let dim = palette.lyrics_dim;
    let f = frac.clamp(0.0, 1.0) * 5.0;
    for i in 0..5 {
        let local = (f - i as f32).clamp(0.0, 1.0);
        let cx = x0 + r0 + i as f32 * step;
        frame.fill_circle(cx, s.cy, r0 * 0.82, dim.with_alpha(dim.a * s.alpha * 0.35));
        if local > 0.01 {
            let pop = if s.still {
                1.0
            } else {
                1.0 + 0.24 * (local * PI).sin()
            };
            let r = r0 * (0.45 + 0.55 * local) * pop;
            frame.fill_circle(
                cx,
                s.cy,
                r,
                lit.with_alpha(lit.a * s.alpha * (0.4 + 0.6 * local)),
            );
        }
    }
}

/// ♪ e ♫ flutuando, com um brilho pequeno ao lado.
pub fn floating_notes(frame: &Frame<'_>, s: &Spot, palette: &Palette) {
    let (n1, n2) = ("\u{266A}", "\u{266B}");
    let (w1, nh) = s.style.measure(n1, 1_000.0);
    let (w2, _) = s.style.measure(n2, 1_000.0);
    let gap = (s.size * 0.42).clamp(6.0, 12.0);
    let x0 = s.start(w1 + gap + w2 + 12.0);
    let y0 = s.cy - nh * 0.56;
    let k = s.sec * 3.1;
    let (dy1, dy2, a1, a2) = if s.still {
        (0.0, 0.0, 0.9, 0.75)
    } else {
        (
            k.sin() * 2.8,
            (k - 1.35).sin() * 2.8,
            0.65 + 0.35 * k.cos().abs(),
            0.55 + 0.45 * (k - 1.35).cos().abs(),
        )
    };
    let lit = accent(palette);
    let c = palette.lyrics;
    frame.text(
        n1,
        s.style,
        Rect::new(x0, y0 + dy1, w1 + 2.0, nh + 2.0),
        c.with_alpha(c.a * s.alpha * a1),
    );
    frame.text(
        n2,
        s.style,
        Rect::new(x0 + w1 + gap, y0 + dy2, w2 + 2.0, nh + 2.0),
        lit.with_alpha(lit.a * s.alpha * a2),
    );
    let dot = if s.still {
        0.6
    } else {
        0.3 + 0.7 * (0.5 + 0.5 * (s.sec * 4.5).sin())
    };
    frame.fill_circle(
        x0 + w1 + gap + w2 + 6.0,
        y0 + nh * 0.45 - dy2 * 0.5,
        2.0,
        lit.with_alpha(lit.a * s.alpha * dot),
    );
}

/// Um ponto com rastro indo e vindo num trilho, como metrônomo; para no
/// meio quando a voz vai voltar.
pub fn pendulum(frame: &Frame<'_>, s: &Spot, palette: &Palette, frac: f32) {
    let w = s.width(0.36, 48.0, 128.0);
    let x0 = s.start(w);
    let r = (s.size * 0.16).clamp(2.5, 4.4);
    let dim = palette.lyrics_dim;
    frame.fill_round_rect(
        Rect::new(x0, s.cy - 1.0, w, 2.0),
        1.0,
        dim.with_alpha(dim.a * s.alpha * 0.28),
    );
    let amp = 1.0 - ((frac - 0.85) / 0.15).clamp(0.0, 1.0) * 0.75;
    let lit = accent(palette);
    for k in (0..=4).rev() {
        let u = if s.still {
            0.5
        } else {
            0.5 + 0.45 * amp * ((s.sec - k as f32 * 0.055) * TAU / 1.8).sin()
        };
        let col = if k == 0 { palette.lyrics } else { lit };
        frame.fill_circle(
            x0 + r + (w - 2.0 * r) * u,
            s.cy,
            r * (1.0 - k as f32 * 0.16),
            col.with_alpha(col.a * s.alpha * (1.0 - k as f32 * 0.21)),
        );
    }
}

/// Uma corda que vibra e assenta reta antes da voz; um ponto anda por ela
/// com o tempo do intervalo.
pub fn harmonic_wave(frame: &Frame<'_>, s: &Spot, palette: &Palette, frac: f32) {
    let w = s.width(0.46, 56.0, 168.0);
    let x0 = s.start(w);
    let calm = 1.0 - ((frac - 0.8) / 0.2).clamp(0.0, 1.0) * 0.8;
    let amp = if s.still {
        0.0
    } else {
        (s.line_h * 0.24).clamp(2.5, 6.0).min(s.room / 2.0) * calm
    };
    const STEPS: usize = 20;
    let pts: Vec<(f32, f32)> = (0..=STEPS)
        .map(|i| {
            let u = i as f32 / STEPS as f32;
            let env = (u * PI).sin();
            let y = s.cy + (u * TAU * 2.0 - s.sec * 5.2).sin() * amp * env;
            (x0 + u * w, y)
        })
        .collect();
    let lit = accent(palette);
    let line = lit.with_alpha(lit.a * s.alpha * 0.88);
    for pair in pts.windows(2) {
        frame.line(pair[0], pair[1], 2.0, line);
    }
    let idx = (frac.clamp(0.0, 1.0) * STEPS as f32).round() as usize;
    let (px, py) = pts[idx.min(STEPS)];
    let c = palette.lyrics;
    frame.fill_circle(px, py, 3.2, c.with_alpha(c.a * s.alpha));
}
