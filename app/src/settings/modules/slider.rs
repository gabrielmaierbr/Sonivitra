//! Cartão com controle deslizante e o valor escrito ao lado.

use sonivitra_render::Rect;

use crate::settings::PageCtx;
use crate::settings::modules::card::setting_card;
use crate::settings::ui::{Ui, id};

/// Cartão com um controle deslizante (valor de 0 a 1) e o valor escrito ao
/// lado; devolve o valor novo quando muda.
#[allow(clippy::too_many_arguments)]
pub(crate) fn slider_setting(
    ui: &mut Ui,
    p: &mut PageCtx,
    key: &str,
    glyph: &str,
    title: &str,
    label: &str,
    value: f32,
    step: f32,
) -> Option<f32> {
    let label_w = ui
        .st
        .body
        .measure("300%", 500.0)
        .0
        .max(ui.st.body.measure(label, 500.0).0)
        + 8.0;
    let (_, c) = setting_card(ui, p, glyph, title, "", 220.0 + label_w);
    let cy = c.y + c.h / 2.0;
    ui.text(
        label,
        &ui.st.body,
        Rect::new(c.x, cy - 16.0, label_w, 32.0),
        ui.theme.text2,
    );
    ui.slider(
        id(key),
        Rect::new(c.x + label_w + 4.0, cy - 16.0, 216.0, 32.0),
        value,
        step,
    )
}
