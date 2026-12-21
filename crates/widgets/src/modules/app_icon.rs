//! Ícone do aplicativo que está tocando, igual no widget, na barra e na ilha.

use sonivitra_render::{Frame, Image, Rect};

use crate::palette::Palette;

/// Inteiro e centrado em `area`. Sem ícone (ainda carregando ou o Windows não
/// tem um), um quadrado na cor do lugar da capa que falta.
pub fn paint(frame: &Frame<'_>, palette: &Palette, icon: Option<&Image>, area: Rect, opacity: f32) {
    let side = area.w.min(area.h);
    let fit = |w: f32, h: f32| {
        Rect::new(
            area.x + (area.w - w) / 2.0,
            area.y + (area.h - h) / 2.0,
            w,
            h,
        )
    };
    match icon {
        Some(image) => {
            let (iw, ih) = (image.width.max(1) as f32, image.height.max(1) as f32);
            let k = side / iw.max(ih);
            frame.image(image, fit(iw * k, ih * k), 0.0, opacity);
        }
        None => {
            let c = palette.placeholder;
            frame.fill_round_rect(fit(side, side), side * 0.24, c.with_alpha(c.a * opacity));
        }
    }
}
