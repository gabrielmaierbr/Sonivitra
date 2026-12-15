//! Opções de letra de um widget (ou da ilha aberta): efeito por sílaba,
//! trechos sem canto e desfoque das vizinhas.

use crate::settings::modules::combo::combo_setting;
use crate::settings::modules::slider::slider_setting;
use crate::settings::modules::toggle::toggle_setting;
use crate::settings::ui::{Ui, icon};
use crate::settings::{Model, PageCtx};

/// Seção "Letra" do widget `index`.
pub(crate) fn lyrics_options(ui: &mut Ui, p: &mut PageCtx, model: &mut Model, index: usize) {
    let s = model.strings;
    let own = model.config.widgets[index].lyrics();
    let keys = sonivitra_widgets::widget::WordSync::KEYS;
    let options: Vec<String> = keys
        .iter()
        .map(|k| s.get(&format!("words.{k}")).to_string())
        .collect();
    let sel = keys.iter().position(|k| *k == own.word_sync).unwrap_or(1);
    if let Some(i) = combo_setting(
        ui,
        p,
        "word_sync",
        icon::LYRICS,
        s.get("words.title"),
        s.get("words.desc"),
        &options,
        sel,
    ) {
        model.config.widgets[index].lyrics_mut().word_sync = keys[i].into();
        p.changed();
    }
    let modes = sonivitra_storage::LYRICS_GAPS;
    let options: Vec<String> = [
        "gaps.note",
        "gaps.dots",
        "gaps.countdown",
        "gaps.dim",
        "gaps.hide",
        "gaps.off",
    ]
    .iter()
    .map(|k| s.get(k).to_string())
    .collect();
    let sel = modes.iter().position(|m| *m == own.gaps).unwrap_or(0);
    if let Some(i) = combo_setting(
        ui,
        p,
        "gaps",
        icon::MUSIC,
        s.get("gaps.title"),
        s.get("gaps.desc"),
        &options,
        sel,
    ) {
        model.config.widgets[index].lyrics_mut().gaps = modes[i].into();
        p.changed();
    }
    if let Some(v) = toggle_setting(
        ui,
        p,
        "blur_neighbors",
        icon::LYRICS,
        s.get("lyrics_blur.title"),
        s.get("lyrics_blur.desc"),
        own.blur_neighbors,
        s,
    ) {
        model.config.widgets[index].lyrics_mut().blur_neighbors = v;
        p.changed();
    }
    if model.config.widgets[index].lyrics().blur_neighbors {
        let amount = own.blur_amount.clamp(0.05, 1.0);
        let label = format!("{:.0}%", amount * 100.0);
        if let Some(v) = slider_setting(
            ui,
            p,
            "blur_amount",
            icon::LYRICS,
            s.get("lyrics_blur.amount"),
            &label,
            amount,
            0.05,
        ) {
            model.config.widgets[index].lyrics_mut().blur_amount =
                ((v * 20.0).round() / 20.0).max(0.05);
            p.changed();
        }
    }
}
