//! Letreiro: texto de uma linha que vai e volta quando não cabe.

use sonivitra_render::{Color, Frame, Rect, TextStyle};

use super::easing::smoothstep;

/// Texto numa linha que, sem caber, vai e volta devagar para mostrar o resto:
/// parado 2 s no começo, anda até o fim, parado 2 s e volta. `t` é o tempo
/// desde que o texto apareceu, em segundos. Velocidade 0: não rola (o que
/// não cabe termina em reticências).
pub fn marquee_text(
    frame: &Frame<'_>,
    text: &str,
    style: &TextStyle,
    r: Rect,
    color: Color,
    t: f32,
    (speed, pause): (f32, f32),
) {
    if speed <= 0.0 {
        frame.text(text, style, r, color);
        return;
    }
    let (speed, pause) = (speed.max(1.0), pause.max(0.0));
    let full = style.measure(text, 100_000.0).0;
    let overflow = full - r.w;
    if overflow <= 0.5 {
        frame.text(text, style, r, color);
        return;
    }
    let travel = overflow / speed;
    let period = 2.0 * (pause + travel);
    let p = t % period;
    let k = if p < pause {
        0.0
    } else if p < pause + travel {
        (p - pause) / travel
    } else if p < 2.0 * pause + travel {
        1.0
    } else {
        1.0 - (p - 2.0 * pause - travel) / travel
    };
    let k = smoothstep(k);
    frame.push_clip(r);
    frame.text(
        text,
        style,
        Rect::new(r.x - overflow * k, r.y, full + 2.0, r.h),
        color,
    );
    frame.pop_clip();
}
