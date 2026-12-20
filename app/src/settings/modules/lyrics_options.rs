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
    // Seguir o padrão da página Letra: as opções abaixo somem (ficam
    // guardadas para quando deixar de seguir).
    let standard = model.config.widgets[index].lyrics().standard;
    // Um efeito de letra que veio com o estilo vale no lugar do padrão.
    let style_fx = model.config.widgets[index].design.effects.lyrics.is_some();
    if let Some(v) = toggle_setting(
        ui,
        p,
        "lyrics_standard",
        icon::LYRICS,
        s.get("lyrics_standard.title"),
        s.get(if standard && style_fx {
            "lyrics_standard.style"
        } else {
            "lyrics_standard.desc"
        }),
        standard,
    ) {
        let general = model.config.lyrics_of(&model.config.widgets[index]);
        let l = model.config.widgets[index].lyrics_mut();
        if !v {
            // Deixando de seguir: começa do padrão de agora.
            l.word_sync = general.word_sync;
            l.gaps = general.gaps;
            l.blur_neighbors = general.blur_neighbors;
            l.blur_amount = general.blur_amount;
        }
        l.standard = v;
        p.changed();
    }
    if standard {
        return;
    }
    let own = model.config.widgets[index].lyrics();
    // Os efeitos de sempre e, depois, os efeitos de letra dos componentes
    // (estes ficam no desenho, com as cores deles).
    let keys = sonivitra_widgets::widget::WordSync::KEYS;
    let styles = sonivitra_storage::effects::LYRICS;
    let options: Vec<String> = keys
        .iter()
        .map(|k| s.get(&format!("words.{k}")).to_string())
        .chain(
            styles
                .iter()
                .map(|(k, _, _)| s.get(&format!("fx_lyrics.{k}")).to_string()),
        )
        .collect();
    // Na barra sem a letra por palavra, não há o que destacar.
    let wp = &model.config.widgets[index].placement;
    let by_word = !wp.on_taskbar() || wp.taskbar_lyrics_words;
    let design_fx = model.config.widgets[index].design.effects.lyrics.as_ref();
    let sel = match design_fx {
        Some(e) if own.word_sync != "off" => styles
            .iter()
            .position(|(k, _, _)| *k == e.style)
            .map_or(1, |i| keys.len() + i),
        _ => keys.iter().position(|k| *k == own.word_sync).unwrap_or(1),
    };
    if by_word
        && let Some(i) = combo_setting(
            ui,
            p,
            "word_sync",
            icon::LYRICS,
            s.get("words.title"),
            s.get("words.desc"),
            &options,
            sel,
        )
    {
        let w = &mut model.config.widgets[index];
        match keys.get(i) {
            Some(k) => {
                w.lyrics_mut().word_sync = (*k).into();
                w.design.effects.lyrics = None;
            }
            None => {
                if w.lyrics().word_sync == "off" {
                    w.lyrics_mut().word_sync = "on".into();
                }
                w.design.effects.lyrics =
                    sonivitra_storage::effects::Effect::lyrics(styles[i - keys.len()].0);
            }
        }
        p.changed();
    }
    let modes = sonivitra_storage::LYRICS_GAPS;
    let options: Vec<String> = modes
        .iter()
        .map(|m| s.get(&format!("gaps.{m}")).to_string())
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
    // Na barra, ou com uma linha só, não há vizinhas.
    let w = &model.config.widgets[index];
    if w.placement.on_taskbar() || !w.design.lyrics.visible || w.design.lyrics.single {
        return;
    }
    if let Some(v) = toggle_setting(
        ui,
        p,
        "blur_neighbors",
        icon::LYRICS,
        s.get("lyrics_blur.title"),
        s.get("lyrics_blur.desc"),
        own.blur_neighbors,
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
            crate::settings::modules::common::standard()
                .lyrics()
                .blur_amount,
        ) {
            model.config.widgets[index].lyrics_mut().blur_amount =
                ((v * 20.0).round() / 20.0).max(0.05);
            p.changed();
        }
    }
}

/// Cor do efeito de letra dos componentes, na página Cores: só com o efeito
/// à mostra (letra ligada, por sílaba e com um efeito que tem cor).
pub(crate) fn lyrics_fx_color(ui: &mut Ui, p: &mut PageCtx, model: &mut Model, index: usize) {
    let s = model.strings;
    let w = &model.config.widgets[index];
    let wp = &w.placement;
    let shown = model.config.lyrics.enabled
        && w.shows_lyrics()
        && (!wp.on_taskbar() || wp.taskbar_lyrics_words)
        && model.config.lyrics_of(w).word_sync != "off";
    let fx = w.design.effects.lyrics.clone().filter(|_| shown);
    let Some(fx) = fx.filter(|e| sonivitra_storage::effects::colors_used(&e.style) > 0) else {
        return;
    };
    crate::settings::modules::heading::section(ui, p, s.get("words.title"));
    if let Some(e) = crate::settings::modules::color::fx_colors(
        ui,
        p,
        s,
        "fx.lyrics",
        Some(&fx),
        &sonivitra_storage::effects::LYRICS,
    ) {
        model.config.widgets[index].design.effects.lyrics = Some(e);
        p.changed();
    }
}
