//! Trechos sem canto: o que aparece no lugar da linha cantada enquanto
//! ninguém canta (símbolo, pontos, barra que enche e os outros efeitos).

mod lively;
mod neutral;

use sonivitra_render::{Frame, Rect, TextStyle};
use sonivitra_storage::design;

use super::options::Gaps;
use crate::modules::progress;
use crate::palette::Palette;

/// Onde e como desenhar o efeito: o espaço da letra, a altura do meio da
/// linha e o tempo.
pub(crate) struct Spot<'a> {
    style: &'a TextStyle,
    size: f32,
    align: &'a str,
    area: Rect,
    /// Altura de uma linha e o meio dela, onde o efeito fica.
    line_h: f32,
    cy: f32,
    /// Altura disponível (numa faixa baixa, o efeito não passa dela).
    room: f32,
    sec: f32,
    alpha: f32,
    still: bool,
}

impl Spot<'_> {
    /// Começo de algo de largura `total`, no alinhamento da letra.
    fn start(&self, total: f32) -> f32 {
        match self.align {
            "center" => self.area.x + (self.area.w - total) / 2.0,
            "right" => self.area.right() - total,
            _ => self.area.x,
        }
    }

    /// Largura de trilhos e cordas: uma parte do espaço, entre dois limites.
    fn width(&self, part: f32, min: f32, max: f32) -> f32 {
        (self.area.w * part).clamp(min, max).min(self.area.w)
    }
}

/// Desenha o efeito de `mode` no lugar da linha cantada. `frac` é quanto do
/// intervalo já passou (0 a 1). Devolve `false` nos modos que não desenham
/// nada (esconder, apagar, deixar como está).
#[allow(clippy::too_many_arguments)]
pub fn paint_gap(
    mode: Gaps,
    frame: &Frame<'_>,
    style: &TextStyle,
    t: &design::Text,
    palette: &Palette,
    area: Rect,
    pos: i64,
    frac: f32,
    alpha: f32,
    still: bool,
) -> bool {
    let palette = &match palette.gap {
        Some(c) => palette.in_one_color(c),
        None => *palette,
    };
    let (_, nh) = style.measure("\u{266A}", 1_000.0);
    let s = Spot {
        style,
        size: t.size,
        align: t.align.as_str(),
        area,
        line_h: nh,
        cy: gap_top(area, nh) + nh * 0.56,
        room: area.h.max(6.0),
        sec: pos as f32 / 1000.0,
        alpha,
        still,
    };
    match mode {
        Gaps::Note | Gaps::Dots => paint_note(
            frame,
            style,
            t,
            palette,
            area,
            pos,
            alpha,
            still,
            mode == Gaps::Note,
        ),
        Gaps::Countdown => paint_countdown(frame, style, t, palette, area, frac, alpha),
        Gaps::WaveDots => lively::wave_dots(frame, &s, palette, frac),
        Gaps::MiniEq => lively::mini_eq(frame, &s, palette, frac),
        Gaps::SonarRing => lively::sonar_ring(frame, &s, palette, frac),
        Gaps::CountdownDots => lively::countdown_dots(frame, &s, palette, frac),
        Gaps::FloatingNotes => lively::floating_notes(frame, &s, palette),
        Gaps::Pendulum => lively::pendulum(frame, &s, palette, frac),
        Gaps::HarmonicWave => lively::harmonic_wave(frame, &s, palette, frac),
        Gaps::NeutralBreathe => neutral::breathe(frame, &s, palette),
        Gaps::NeutralCountdownPill => neutral::countdown_pill(frame, &s, palette, frac),
        Gaps::NeutralTick => neutral::tick(frame, &s, palette),
        Gaps::Hide | Gaps::Dim | Gaps::Off => return false,
    }
    true
}

/// Símbolo dos intervalos: ♪ e três pontos que pulsam, onde ficaria a
/// linha cantada, com o alinhamento da letra.
#[allow(clippy::too_many_arguments)]
fn paint_note(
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
fn paint_countdown(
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
