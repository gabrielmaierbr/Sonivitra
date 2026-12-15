//! Paisagem ao entardecer, desenhada à mão, para servir de fundo às
//! prévias (a ilha e os widgets ficam por cima, como na área de trabalho).
//! Sempre a mesma: nada é sorteado.

use sonivitra_render::{Color, Rect};

use crate::settings::ui::Ui;

fn rgb(hex: u32) -> Color {
    Color::rgba((hex >> 16) as u8, (hex >> 8) as u8, hex as u8, 1.0)
}

/// Retângulo de cantos arredondados como polígono (para recortar).
fn rounded_outline(r: Rect, radius: f32) -> Vec<(f32, f32)> {
    let radius = radius.min(r.w / 2.0).min(r.h / 2.0);
    let corners = [
        (r.right() - radius, r.y + radius, -90.0f32),
        (r.right() - radius, r.bottom() - radius, 0.0),
        (r.x + radius, r.bottom() - radius, 90.0),
        (r.x + radius, r.y + radius, 180.0),
    ];
    let mut points = Vec::with_capacity(4 * 7);
    for (cx, cy, start) in corners {
        for i in 0..=6 {
            let a = (start + i as f32 * 15.0).to_radians();
            points.push((cx + radius * a.cos(), cy + radius * a.sin()));
        }
    }
    points
}

/// Serra de montanhas: `peaks` são pares (x, altura) em fração da largura e
/// da altura de `r`, a partir de `base` (y).
fn ridge(r: Rect, base: f32, bottom: f32, peaks: &[(f32, f32)]) -> Vec<(f32, f32)> {
    let mut points = vec![(r.x, bottom)];
    points.extend(peaks.iter().map(|(x, h)| (r.x + x * r.w, base - h * r.h)));
    points.push((r.right(), bottom));
    points
}

/// Desenha a paisagem em `r`, de cantos com raio `radius`.
pub(crate) fn paint_scenery(ui: &Ui, r: Rect, radius: f32) {
    let f = &ui.frame;
    let clipped = f.push_shape_clip(&rounded_outline(r, radius));
    let horizon = r.y + r.h * 0.7;

    // Céu: noite em cima, rosa no horizonte.
    f.fill_linear(
        r,
        0.0,
        (r.x, r.y),
        (r.x, horizon),
        &[
            (0.0, rgb(0x15_10_38)),
            (0.55, rgb(0x46_2A_78)),
            (1.0, rgb(0xE0_7E_9C)),
        ],
    );
    // Estrelas fixas no alto.
    for (x, y, size) in [
        (0.08, 0.12, 1.2),
        (0.19, 0.28, 0.9),
        (0.31, 0.08, 1.0),
        (0.44, 0.2, 0.8),
        (0.57, 0.1, 1.1),
        (0.83, 0.16, 0.9),
        (0.93, 0.06, 1.2),
        (0.72, 0.3, 0.7),
    ] {
        f.fill_circle(
            r.x + x * r.w,
            r.y + y * r.h,
            size,
            Color::rgba(255, 255, 255, 0.7),
        );
    }
    // Sol baixo com brilho.
    let sun = (r.x + r.w * 0.68, horizon - r.h * 0.06);
    let glow = rgb(0xFF_C2_8A);
    f.fill_radial(
        r,
        sun,
        (r.w * 0.28, r.h * 0.45),
        &[(0.0, glow.with_alpha(0.75)), (1.0, glow.with_alpha(0.0))],
    );
    f.fill_circle(sun.0, sun.1, r.h * 0.07, rgb(0xFF_E1_B8));

    // Montanhas: as do fundo mais claras, as da frente mais escuras.
    let below = horizon + 6.0;
    f.fill_polygon(
        &ridge(
            r,
            horizon,
            below,
            &[
                (0.0, 0.18),
                (0.12, 0.3),
                (0.24, 0.2),
                (0.38, 0.36),
                (0.5, 0.22),
                (0.6, 0.27),
                (0.78, 0.14),
                (0.9, 0.25),
                (1.0, 0.17),
            ],
        ),
        rgb(0x5A_3A_7E),
    );
    f.fill_polygon(
        &ridge(
            r,
            horizon,
            below,
            &[
                (0.0, 0.1),
                (0.1, 0.16),
                (0.2, 0.08),
                (0.33, 0.2),
                (0.45, 0.06),
                (0.66, 0.1),
                (0.82, 0.04),
                (0.92, 0.13),
                (1.0, 0.08),
            ],
        ),
        rgb(0x2E_1F_52),
    );

    // Água com o reflexo do sol.
    f.fill_linear(
        Rect::new(r.x, horizon, r.w, r.bottom() - horizon),
        0.0,
        (r.x, horizon),
        (r.x, r.bottom()),
        &[(0.0, rgb(0x3B_28_66)), (1.0, rgb(0x14_0F_2E))],
    );
    let lines = [(0.08, 0.16), (0.2, 0.11), (0.34, 0.07), (0.5, 0.04)];
    for (i, (dy, half)) in lines.into_iter().enumerate() {
        let y = horizon + dy * (r.bottom() - horizon);
        f.fill_round_rect(
            Rect::new(sun.0 - half * r.w, y, 2.0 * half * r.w, 2.0),
            1.0,
            glow.with_alpha(0.55 - i as f32 * 0.1),
        );
    }
    if clipped {
        f.pop_shape_clip();
    }
}
