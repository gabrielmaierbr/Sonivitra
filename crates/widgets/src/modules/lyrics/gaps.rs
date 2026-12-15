//! Trechos sem canto: o símbolo ♪ com pontos que pulsam ou a barra que enche
//! até a próxima linha.

use sonivitra_render::{Frame, Rect, TextStyle};
use sonivitra_storage::design;

use crate::modules::progress;
use crate::palette::Palette;

/// Símbolo dos intervalos: ♪ e três pontos que pulsam, onde ficaria a
/// linha cantada, com o alinhamento da letra.
#[allow(clippy::too_many_arguments)]
pub fn paint_note(
    frame: &Frame<'_>,
    style: &TextStyle,
    t: &design::Text,
    palette: &Palette,
    area: Rect,
    pos: i64,
    alpha: f32,
    still: bool,
    with_note: bool,
) {
    let size = t.size;
    let note = "\u{266A}";
    let (mut nw, nh) = style.measure(note, 1_000.0);
    if !with_note {
        nw = -6.0;
    }
    let r = size * 0.13;
    let step = r * 3.2;
    let total = nw + 6.0 + 3.0 * step;
    let x0 = match t.align.as_str() {
        "center" => area.x + (area.w - total) / 2.0,
        "right" => area.right() - total,
        _ => area.x,
    };
    let y = gap_top(area, nh);
    let color = palette.lyrics;
    if with_note {
        frame.text(
            note,
            style,
            Rect::new(x0, y, nw + 2.0, nh + 2.0),
            color.with_alpha(color.a * alpha),
        );
    }
    let cy = y + nh * 0.58;
    let t = pos as f32 / 1000.0;
    for j in 0..3 {
        let pulse = if still {
            0.8
        } else {
            0.35 + 0.65 * (0.5 + 0.5 * (t * std::f32::consts::TAU / 1.4 - j as f32 * 0.9).sin())
        };
        frame.fill_circle(
            x0 + nw + 6.0 + r + j as f32 * step,
            cy,
            r,
            color.with_alpha(color.a * alpha * pulse),
        );
    }
}

/// Barra que enche até a próxima linha cantada.
#[allow(clippy::too_many_arguments)]
pub fn paint_countdown(
    frame: &Frame<'_>,
    style: &TextStyle,
    t: &design::Text,
    palette: &Palette,
    area: Rect,
    frac: f32,
    alpha: f32,
) {
    let (_, nh) = style.measure("\u{266A}", 1_000.0);
    let w = (area.w * 0.45).clamp(40.0, 180.0).min(area.w);
    let x = match t.align.as_str() {
        "center" => area.x + (area.w - w) / 2.0,
        "right" => area.right() - w,
        _ => area.x,
    };
    let y = gap_top(area, nh) + nh * 0.58 - 2.0;
    progress::plain::paint(frame, palette, Rect::new(x, y, w, 4.0), frac, alpha);
}

/// Altura do símbolo de intervalo: num espaço baixo (a barra), centrado; num
/// alto, perto do lugar da linha cantada.
pub fn gap_top(area: Rect, line_h: f32) -> f32 {
    if area.h < line_h * 2.0 {
        area.y + (area.h - line_h) / 2.0
    } else {
        area.y + area.h * 0.3
    }
}
