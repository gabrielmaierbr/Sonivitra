//! Cartão com controle deslizante e o valor escrito ao lado.

use sonivitra_render::Rect;

use crate::settings::PageCtx;
use crate::settings::modules::card::setting_card;
use crate::settings::ui::{Ui, id};

/// Cartão com um controle deslizante (valor de 0 a 1) e o valor escrito ao
/// lado; devolve o valor novo quando muda. O clique duplo no botão volta a
/// `default`.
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
    default: f32,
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
        default,
    )
}

/// Fora da faixa do controle: o clique duplo volta ao automático.
const BACK_TO_AUTO: f32 = -1.0;

/// O que mudou num [`auto_slider_setting`].
pub(crate) enum AutoSlider {
    /// O botão "Automático" foi ligado (`true`) ou desligado.
    Auto(bool),
    /// O controle foi arrastado: valor de 0 a 1 (deixa de ser automático).
    Value(f32),
}

/// Como [`slider_setting`], com um botão "Automático" à parte: o começo do
/// controle é um valor de verdade, não o automático. O clique duplo volta a
/// `default` (ausente = automático).
#[allow(clippy::too_many_arguments)]
pub(crate) fn auto_slider_setting(
    ui: &mut Ui,
    p: &mut PageCtx,
    key: &str,
    glyph: &str,
    title: &str,
    auto_label: &str,
    label: &str,
    auto: bool,
    value: f32,
    step: f32,
    default: Option<f32>,
) -> Option<AutoSlider> {
    let label_w = ui
        .st
        .body
        .measure("300 px", 500.0)
        .0
        .max(ui.st.body.measure(label, 500.0).0)
        + 8.0;
    let auto_w = ui.st.body.measure(auto_label, 500.0).0 + 28.0;
    let (_, c) = setting_card(ui, p, glyph, title, "", auto_w + 8.0 + 180.0 + label_w);
    let cy = c.y + c.h / 2.0;
    let mut out = None;
    if ui.button(
        id(&format!("{key}.auto")),
        Rect::new(c.x, cy - 16.0, auto_w, 32.0),
        auto_label,
        auto,
    ) {
        out = Some(AutoSlider::Auto(!auto));
    }
    let x = c.x + auto_w + 8.0;
    ui.text(
        if auto { "" } else { label },
        &ui.st.body,
        Rect::new(x, cy - 16.0, label_w, 32.0),
        ui.theme.text2,
    );
    // No automático o botão pode estar desenhado bem no padrão: um nada fora
    // dele, o clique duplo ainda conta como mudança.
    let value = if auto { value + 1e-4 } else { value };
    if let Some(v) = ui.slider(
        id(key),
        Rect::new(x + label_w + 4.0, cy - 16.0, 176.0, 32.0),
        value,
        step,
        default.unwrap_or(BACK_TO_AUTO),
    ) {
        out = Some(if v == BACK_TO_AUTO {
            AutoSlider::Auto(true)
        } else {
            AutoSlider::Value(v)
        });
    }
    out
}
