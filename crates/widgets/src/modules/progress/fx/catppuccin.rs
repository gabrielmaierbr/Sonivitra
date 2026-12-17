//! Catppuccin: trilho na superfície do sabor, trecho tocado em A e ponta
//! em B (pérola no Macchiato, pílula no Latte, aura no Mocha).

use sonivitra_render::{Color, Rect};

use super::Ctx;

fn track(x: &Ctx, rest: Color, th: f32, done: f32) {
    let th = (th * x.u).clamp(2.0, th);
    let done = (done * x.u).clamp(2.0, done);
    let rest = rest.with_alpha(rest.a * x.opacity);
    x.frame.fill_round_rect(
        Rect::new(x.area.x, x.mid - th / 2.0, x.area.w, th),
        th / 2.0,
        rest,
    );
    x.frame.fill_round_rect(
        Rect::new(x.area.x, x.mid - done / 2.0, x.head - x.area.x, done),
        done / 2.0,
        x.a,
    );
}

fn knob(x: &Ctx, r: f32) -> f32 {
    (r * x.u).clamp(r * 0.6, r) * (1.0 + 0.15 * x.hover)
}

pub fn macchiato(x: &Ctx) {
    track(x, Color::rgba(0x36, 0x3A, 0x4F, 0.75), 5.0, 6.0);
    x.frame.fill_circle(x.head, x.mid, knob(x, 6.0), x.b);
    x.frame
        .fill_circle(x.head, x.mid, knob(x, 2.5), x.white(1.0));
}

pub fn frappe(x: &Ctx) {
    track(x, Color::rgba(0x41, 0x45, 0x59, 0.8), 6.0, 6.0);
    // Pontos no trecho tocado.
    let step = 14.0 * x.u.max(0.6);
    let mut px = x.area.x + step;
    while px < x.head - step / 2.0 {
        x.frame.fill_circle(px, x.mid, 1.2, x.white(0.55));
        px += step;
    }
    x.frame.fill_circle(x.head, x.mid, knob(x, 5.5), x.b);
}

pub fn latte(x: &Ctx) {
    track(x, Color::rgba(0xCC, 0xD0, 0xDA, 0.95), 4.0, 5.0);
    let (w, h) = (knob(x, 4.0) * 2.0, knob(x, 6.0) * 2.0);
    x.frame.fill_round_rect(
        Rect::new(x.head - w / 2.0, x.mid - h / 2.0, w, h),
        w / 2.0,
        x.b,
    );
}

pub fn mocha(x: &Ctx) {
    track(x, Color::rgba(0x31, 0x32, 0x44, 0.9), 6.0, 7.0);
    x.halo(x.head, x.mid, knob(x, 11.0), x.b, 0.5);
    x.frame.fill_circle(x.head, x.mid, knob(x, 5.5), x.b);
}
