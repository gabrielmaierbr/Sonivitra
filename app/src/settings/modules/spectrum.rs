//! Opções do espectro, iguais na área de trabalho, na barra e no OBS.

use sonivitra_storage::design::{SENSITIVITY, SPECTRUM_STYLES};

use crate::i18n::Strings;
use crate::settings::PageCtx;
use crate::settings::modules::combo::combo_setting;
use crate::settings::modules::slider::slider_setting;
use crate::settings::modules::toggle::toggle_setting;
use crate::settings::ui::{Ui, icon};

/// O que se escolhe do espectro.
#[derive(Clone, PartialEq)]
pub(crate) struct Look {
    pub visible: bool,
    pub style: String,
    pub bands: u32,
    pub peaks: bool,
    pub sensitivity: f32,
}

/// Desenho (ou oculto), quantidade de barras, picos e sensibilidade;
/// devolve o que mudou. `note` explica por que ele não aparece.
pub(crate) fn look_settings(
    ui: &mut Ui,
    p: &mut PageCtx,
    s: &Strings,
    look: &Look,
    choices: &[u32],
    note: &str,
) -> Option<Look> {
    let mut out = look.clone();
    let hidden = SPECTRUM_STYLES.len();
    let options: Vec<String> = SPECTRUM_STYLES
        .into_iter()
        .chain(["hidden"])
        .map(|v| s.get(&format!("spectrum.{v}")).to_string())
        .collect();
    let sel = if look.visible {
        SPECTRUM_STYLES
            .iter()
            .position(|v| *v == look.style)
            .unwrap_or(0)
    } else {
        hidden
    };
    if let Some(i) = combo_setting(
        ui,
        p,
        "spectrum",
        icon::AUDIO,
        s.get("spectrum.title"),
        note,
        &options,
        sel,
    ) {
        out.visible = i != hidden;
        if i != hidden {
            out.style = SPECTRUM_STYLES[i].into();
        }
    }
    if look.visible {
        let options: Vec<String> = choices
            .iter()
            .map(|n| s.fmt("bands.value", &[("n", &n.to_string())]))
            .collect();
        let sel = choices
            .iter()
            .position(|&n| n >= look.bands)
            .unwrap_or(choices.len() - 1);
        if let Some(i) = combo_setting(
            ui,
            p,
            "bands",
            icon::BARS,
            s.get("bands.title"),
            "",
            &options,
            sel,
        ) {
            out.bands = choices[i];
        }
        // Só estes desenhos têm a marca do pico.
        if matches!(look.style.as_str(), "bars" | "led_matrix" | "lollipop")
            && let Some(v) = toggle_setting(
                ui,
                p,
                "peaks",
                icon::PEAK,
                s.get("peaks.title"),
                s.get("peaks.desc"),
                look.peaks,
            )
        {
            out.peaks = v;
        }
        if let Some(v) = sensitivity_setting(ui, p, s, look.sensitivity) {
            out.sensitivity = v;
        }
    }
    (out != *look).then_some(out)
}

/// Sensibilidade ao som: 25% a 300%, de 5 em 5.
pub(crate) fn sensitivity_setting(
    ui: &mut Ui,
    p: &mut PageCtx,
    s: &Strings,
    value: f32,
) -> Option<f32> {
    let (lo, hi) = SENSITIVITY;
    let label = format!("{:.0}%", value * 100.0);
    slider_setting(
        ui,
        p,
        "sensitivity",
        icon::BARS,
        s.get("sensitivity.title"),
        &label,
        (value - lo) / (hi - lo),
        0.05 / (hi - lo),
        (1.0 - lo) / (hi - lo),
    )
    .map(|v| ((lo + v * (hi - lo)) * 20.0).round() / 20.0)
}

/// De que lado ficam os graves.
pub(crate) fn order_setting(
    ui: &mut Ui,
    p: &mut PageCtx,
    s: &Strings,
    order: &str,
) -> Option<&'static str> {
    let orders = ["low-high", "high-low", "low-center"];
    let options: Vec<String> = ["bars.low_high", "bars.high_low", "bars.low_center"]
        .iter()
        .map(|k| s.get(k).to_string())
        .collect();
    let sel = orders.iter().position(|o| *o == order).unwrap_or(0);
    combo_setting(
        ui,
        p,
        "bars",
        icon::AUDIO,
        s.get("bars.title"),
        "",
        &options,
        sel,
    )
    .map(|i| orders[i])
}
