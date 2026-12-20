//! Espectro em volta da capa redonda: quantas barras e a altura delas.

use sonivitra_storage::design::{RING_BARS, RING_HEIGHT, Ring};

use crate::i18n::Strings;
use crate::settings::PageCtx;
use crate::settings::modules::number::number_setting;
use crate::settings::ui::{Ui, icon};

/// Os dois controles; devolve o valor novo.
pub(crate) fn ring_settings(ui: &mut Ui, p: &mut PageCtx, s: &Strings, ring: Ring) -> Option<Ring> {
    let mut out = ring;
    if let Some(v) = number_setting(
        ui,
        p,
        "ring.bars",
        icon::BARS,
        s.get("ring.bars"),
        &ring.bars.to_string(),
        ring.bars as f32,
        (RING_BARS.0 as f32, RING_BARS.1 as f32),
        4.0,
        Ring::default().bars as f32,
    ) {
        out.bars = v.round() as u32;
    }
    if let Some(v) = number_setting(
        ui,
        p,
        "ring.height",
        icon::PEAK,
        s.get("ring.height"),
        &format!("{:.0}%", ring.height * 100.0),
        ring.height,
        RING_HEIGHT,
        0.05,
        Ring::default().height,
    ) {
        out.height = (v * 20.0).round() / 20.0;
    }
    out.sanitize();
    (out != ring).then_some(out)
}
