//! Cartão com slider de números inteiros (DIP).

use crate::settings::PageCtx;
use crate::settings::modules::slider::slider_setting;
use crate::settings::ui::Ui;

/// Cartão com um slider em DIP inteiros entre `lo` e `hi` (passo `step`);
/// o clique duplo volta a `default`.
#[allow(clippy::too_many_arguments)]
pub(crate) fn number_setting(
    ui: &mut Ui,
    p: &mut PageCtx,
    key: &str,
    glyph: &str,
    title: &str,
    label: &str,
    value: f32,
    (lo, hi): (f32, f32),
    step: f32,
    default: f32,
) -> Option<f32> {
    let span = (hi - lo).max(step);
    slider_setting(
        ui,
        p,
        key,
        glyph,
        title,
        label,
        ((value - lo) / span).clamp(0.0, 1.0),
        step / span,
        ((default - lo) / span).clamp(0.0, 1.0),
    )
    .map(|v| (((lo + v * span) / step).round() * step).clamp(lo, hi))
}
