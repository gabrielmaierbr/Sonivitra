//! Página Letras: fontes, fonte do texto, romanização, dicionários e
//! créditos.

use crate::settings::modules::common::standard;
use sonivitra_render::Rect;

use crate::i18n::Strings;
use crate::settings::modules::card::setting_card;
use crate::settings::modules::combo::combo_setting;
use crate::settings::modules::heading::{page_header, section};
use crate::settings::modules::toggle::toggle_setting;
use crate::settings::ui::{TOGGLE_W, Ui, icon, id};
use crate::settings::{Model, PackAction, PageCtx};

pub(crate) fn page_lyrics(ui: &mut Ui, p: &mut PageCtx, model: &mut Model) {
    let s = model.strings;
    page_header(ui, p, s.get("section.lyrics"), "", None);
    if let Some(v) = toggle_setting(
        ui,
        p,
        "lyrics",
        icon::LYRICS,
        s.get("lyrics.title"),
        s.get("lyrics.desc"),
        model.config.lyrics.enabled,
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
        // Atraso manual: para letras que chegam adiantadas ou atrasadas.
        let off = model.config.lyrics.offset_ms;
        let (lo, hi) = sonivitra_storage::LYRICS_OFFSET;
        let label = if off == 0 {
            s.get("lyrics_offset.none").to_string()
        } else {
            format!("{:+.1} s", off as f32 / 1000.0)
        };
        if let Some(v) = crate::settings::modules::number::number_setting(
            ui,
            p,
            "lyrics_offset",
            icon::STOPWATCH,
            s.get("lyrics_offset.title"),
            &label,
            off as f32 / 1000.0,
            (lo as f32 / 1000.0, hi as f32 / 1000.0),
            0.1,
            0.0,
        ) {
            model.config.lyrics.offset_ms = ((v * 10.0).round() * 100.0) as i32;
            p.changed();
        }
        defaults_section(ui, p, model);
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
            let tw = TOGGLE_W;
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
                "",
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

/// "Padrão dos widgets": efeito por sílaba, trechos sem canto e desfoque que
/// valem para quem segue o padrão; embaixo, um atalho para cada widget e
/// ilha (os que têm opções próprias aparecem marcados).
fn defaults_section(ui: &mut Ui, p: &mut PageCtx, model: &mut Model) {
    let s = model.strings;
    section(ui, p, s.get("lyrics_defaults.title"));
    let keys = sonivitra_widgets::widget::WordSync::KEYS;
    let options: Vec<String> = keys
        .iter()
        .map(|k| s.get(&format!("words.{k}")).to_string())
        .collect();
    let l = model.config.lyrics.clone();
    let sel = keys.iter().position(|k| *k == l.word_sync).unwrap_or(1);
    if let Some(i) = combo_setting(
        ui,
        p,
        "default_word_sync",
        icon::LYRICS,
        s.get("words.title"),
        s.get(if l.word_sync == "only" {
            "words.only.desc"
        } else {
            "words.desc"
        }),
        &options,
        sel,
    ) {
        model.config.lyrics.word_sync = keys[i].into();
        p.changed();
    }
    let modes = sonivitra_storage::LYRICS_GAPS;
    let options: Vec<String> = modes
        .iter()
        .map(|m| s.get(&format!("gaps.{m}")).to_string())
        .collect();
    let sel = modes.iter().position(|m| *m == l.gaps).unwrap_or(0);
    if let Some(i) = combo_setting(
        ui,
        p,
        "default_gaps",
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
        "default_blur",
        icon::LYRICS,
        s.get("lyrics_blur.title"),
        s.get("lyrics_blur.desc"),
        l.blur_neighbors,
    ) {
        model.config.lyrics.blur_neighbors = v;
        p.changed();
    }
    if l.blur_neighbors {
        let amount = l.blur_amount.clamp(0.05, 1.0);
        if let Some(v) = crate::settings::modules::slider::slider_setting(
            ui,
            p,
            "default_blur_amount",
            icon::LYRICS,
            s.get("lyrics_blur.amount"),
            &format!("{:.0}%", amount * 100.0),
            amount,
            0.05,
            standard().lyrics().blur_amount,
        ) {
            model.config.lyrics.blur_amount = ((v * 20.0).round() / 20.0).max(0.05);
            p.changed();
        }
    }
    // Atalhos: cada widget e cada ilha.
    let open = s.get("lyrics_defaults.open");
    let bw = ui.st.body.measure(open, 400.0).0 + 32.0;
    let items: Vec<(u32, String, bool, bool)> = model
        .config
        .widgets
        .iter()
        .filter(|w| !w.placement.on_obs())
        .map(|w| {
            (
                w.id,
                w.name.clone(),
                w.lyrics().standard,
                w.placement.on_island(),
            )
        })
        .collect();
    for (wid, name, standard, island) in items {
        let desc = if standard {
            s.get("lyrics_defaults.follows")
        } else {
            s.get("lyrics_defaults.own")
        };
        let glyph = if island { icon::ISLAND } else { icon::TILES };
        let (_, c) = setting_card(ui, p, glyph, &name, desc, bw);
        if ui.button(
            id(&format!("lyrics_defaults.open.{wid}")),
            Rect::new(c.x, c.y + (c.h - 32.0) / 2.0, c.w, 32.0),
            open,
            false,
        ) {
            *p.target = Some(crate::settings::Page::Widget(wid));
        }
    }
}
