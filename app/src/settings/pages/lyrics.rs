//! Página Letras: fontes, fonte do texto, romanização, dicionários e
//! créditos.

use sonivitra_render::Rect;

use crate::i18n::Strings;
use crate::settings::modules::card::setting_card;
use crate::settings::modules::combo::combo_setting;
use crate::settings::modules::heading::{page_title, section};
use crate::settings::modules::slider::slider_setting;
use crate::settings::modules::toggle::toggle_setting;
use crate::settings::ui::{Ui, icon, id};
use crate::settings::{Model, PackAction, PageCtx};

pub(crate) fn page_lyrics(ui: &mut Ui, p: &mut PageCtx, model: &mut Model) {
    let s = model.strings;
    page_title(ui, p, s.get("section.lyrics"));
    if let Some(v) = toggle_setting(
        ui,
        p,
        "lyrics",
        icon::LYRICS,
        s.get("lyrics.title"),
        s.get("lyrics.desc"),
        model.config.lyrics.enabled,
        s,
    ) {
        model.config.lyrics.enabled = v;
        p.changed();
    }
    if model.config.lyrics.enabled {
        let keys = sonivitra_lyrics::Provider::KEYS;
        let options: Vec<String> = keys
            .iter()
            .map(|k| s.get(&format!("source.{k}")).to_string())
            .collect();
        let sel = keys
            .iter()
            .position(|k| *k == model.config.lyrics.source)
            .unwrap_or(0);
        if let Some(i) = combo_setting(
            ui,
            p,
            "lyrics_source",
            icon::LYRICS,
            s.get("source.title"),
            s.get("source.desc"),
            &options,
            sel,
        ) {
            model.config.lyrics.source = keys[i].into();
            p.changed();
        }
        let keys = sonivitra_widgets::widget::WordSync::KEYS;
        let options: Vec<String> = keys
            .iter()
            .map(|k| s.get(&format!("words.{k}")).to_string())
            .collect();
        let sel = keys
            .iter()
            .position(|k| *k == model.config.lyrics.word_sync)
            .unwrap_or(1);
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
            model.config.lyrics.word_sync = keys[i].into();
            p.changed();
        }
        let modes = ["note", "dots", "countdown", "dim", "hide", "off"];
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
        let sel = modes
            .iter()
            .position(|m| *m == model.config.lyrics.gaps)
            .unwrap_or(0);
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
            model.config.lyrics.gaps = modes[i].into();
            p.changed();
        }
        if let Some(v) = toggle_setting(
            ui,
            p,
            "blur_neighbors",
            icon::LYRICS,
            s.get("lyrics_blur.title"),
            s.get("lyrics_blur.desc"),
            model.config.lyrics.blur_neighbors,
            s,
        ) {
            model.config.lyrics.blur_neighbors = v;
            p.changed();
        }
        if model.config.lyrics.blur_neighbors {
            let amount = model.config.lyrics.blur_amount.clamp(0.05, 1.0);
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
                model.config.lyrics.blur_amount = ((v * 20.0).round() / 20.0).max(0.05);
                p.changed();
            }
        }
        romanization_section(ui, p, model);
    }
    lyrics_credits(ui, p, s);
}

/// Seção "Romanização": como mostrar e as línguas. Japonês e chinês pedem
/// um dicionário, baixado à parte; coreano e cirílico vêm no programa.
pub(crate) fn romanization_section(ui: &mut Ui, p: &mut PageCtx, model: &mut Model) {
    let s = model.strings;
    section(ui, p, s.get("roman.title"));
    let modes = ["off", "both", "only"];
    let options: Vec<String> = ["roman.off", "roman.both", "roman.only"]
        .iter()
        .map(|k| s.get(k).to_string())
        .collect();
    let sel = modes
        .iter()
        .position(|m| *m == model.config.lyrics.romanization)
        .unwrap_or(0);
    if let Some(i) = combo_setting(
        ui,
        p,
        "romanization",
        icon::GLOBE,
        s.get("roman.show"),
        s.get("roman.desc"),
        &options,
        sel,
    ) {
        model.config.lyrics.romanization = modes[i].into();
        p.changed();
    }
    use crate::packs::{CHINESE, CYRILLIC, JAPANESE, KOREAN};
    pack_setting(ui, p, model, JAPANESE, "japanese");
    pack_setting(ui, p, model, CHINESE, "chinese");
    pack_setting(ui, p, model, KOREAN, "korean");
    pack_setting(ui, p, model, CYRILLIC, "cyrillic");
}

/// Língua com os dados baixados à parte: baixar, acompanhar o download e,
/// pronto, ligar e desligar ou remover.
pub(crate) fn pack_setting(ui: &mut Ui, p: &mut PageCtx, model: &mut Model, i: usize, key: &str) {
    use crate::packs::State;
    let s = model.strings;
    let title_key = format!("roman.{key}");
    let title = s.get(&title_key);
    // Tamanho do download: MB, ou KB para as tabelas pequenas.
    let bytes = sonivitra_update::packs::ALL[i].size as f32;
    let size = if bytes >= 1_000_000.0 {
        format!("{:.0} MB", bytes / 1_000_000.0)
    } else {
        format!("{:.0} KB", (bytes / 1000.0).max(1.0))
    };
    let button_w = |ui: &Ui, label: &str| ui.st.body.measure(label, 500.0).0 + 32.0;
    match &model.packs[i] {
        State::Missing | State::Failed(_) => {
            let desc = match &model.packs[i] {
                State::Failed(e) => s.fmt("roman.pack.failed", &[("error", e.as_str())]),
                _ => s.fmt("roman.pack.missing", &[("size", size.as_str())]),
            };
            let label = s.get("roman.pack.download");
            let w = button_w(ui, label);
            let (_, c) = setting_card(ui, p, icon::DOWNLOAD, title, &desc, w);
            let r = Rect::new(c.x, c.y + (c.h - 32.0) / 2.0, w, 32.0);
            if ui.button(id(&format!("pack.download.{key}")), r, label, true) {
                p.outcome.pack = Some(PackAction::Download(i));
            }
        }
        State::Downloading(frac) => {
            let pct = frac.map_or(String::new(), |f| format!(" {:.0}%", f * 100.0));
            let desc = s.fmt("roman.pack.downloading", &[("percent", pct.as_str())]);
            setting_card(ui, p, icon::DOWNLOAD, title, &desc, 0.0);
        }
        State::Installed => {
            let confirm_key = format!("pack.remove.{key}");
            let confirming = p.confirm.as_deref() == Some(confirm_key.as_str());
            let label = if confirming {
                s.get("remove.confirm")
            } else {
                s.get("roman.pack.remove")
            };
            let bw = button_w(ui, label);
            let on = s.get("common.on");
            let off = s.get("common.off");
            let tw = ui
                .st
                .body
                .measure(on, 500.0)
                .0
                .max(ui.st.body.measure(off, 500.0).0)
                + 52.0;
            let desc = s.fmt(&format!("roman.{key}.desc"), &[("size", size.as_str())]);
            let (_, c) = setting_card(ui, p, icon::GLOBE, title, &desc, bw + 16.0 + tw);
            let r = Rect::new(c.x, c.y + (c.h - 32.0) / 2.0, bw, 32.0);
            if ui.button(id(&confirm_key), r, label, confirming) {
                if confirming {
                    *p.confirm = None;
                    p.outcome.pack = Some(PackAction::Remove(i));
                } else {
                    *p.confirm = Some(confirm_key.clone());
                }
            }
            let l = &mut model.config.lyrics;
            let value = match i {
                crate::packs::JAPANESE => &mut l.roman_japanese,
                crate::packs::CHINESE => &mut l.roman_chinese,
                crate::packs::KOREAN => &mut l.roman_korean,
                _ => &mut l.roman_cyrillic,
            };
            if let Some(v) = ui.toggle(
                id(&format!("roman.{key}")),
                c.right(),
                c.y + c.h / 2.0,
                *value,
                on,
                off,
            ) {
                *value = v;
                p.changed();
            }
        }
    }
}

/// Créditos das fontes de letras, com o site de cada uma.
pub(crate) fn lyrics_credits(ui: &mut Ui, p: &mut PageCtx, s: &Strings) {
    const SITES: [(&str, &str); 3] = [
        ("Better Lyrics", "https://better-lyrics.boidu.dev/"),
        ("Unison", "https://docs.betterlyrics.org/unison"),
        ("LRCLIB", "https://lrclib.net/"),
    ];
    let button_w = |ui: &Ui, label: &str| ui.st.body.measure(label, 500.0).0 + 32.0;
    let widths: Vec<f32> = SITES.iter().map(|(n, _)| button_w(ui, n)).collect();
    let control_w = widths.iter().sum::<f32>() + 8.0 * (SITES.len() - 1) as f32;
    let (_, c) = setting_card(
        ui,
        p,
        icon::INFO,
        s.get("credits.title"),
        s.get("credits.desc"),
        control_w,
    );
    let y = c.y + (c.h - 32.0) / 2.0;
    let mut x = c.x;
    for ((name, url), w) in SITES.iter().zip(widths) {
        if ui.button(id(name), Rect::new(x, y, w, 32.0), name, false) {
            crate::modules::links::open_url(url);
        }
        x += w + 8.0;
    }
}
