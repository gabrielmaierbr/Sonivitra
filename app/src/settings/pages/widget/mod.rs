//! Página de um widget: fonte, aparência, letra e comportamento.

use sonivitra_render::Rect;
use sonivitra_storage::Source as SourceConfig;

use crate::settings::modules::card::{card_height, card_text, setting_card};
use crate::settings::modules::color::element_colors;
use crate::settings::modules::combo::combo_setting;
use crate::settings::modules::common::{
    animation_speed_setting, buttons_settings, controls_combo, fps_setting, hide_idle_setting,
    peek_seconds_setting,
};
use crate::settings::modules::heading::{crumb, section};
use crate::settings::modules::hero::preview_hero_as;
use crate::settings::modules::lyrics_options::lyrics_options;
use crate::settings::modules::source::app_label;
use crate::settings::modules::toggle::toggle_setting;
use crate::settings::pages::widget::place::section_place;
use crate::settings::ui::{Ui, icon, id};
use crate::settings::{Model, Page, PageCtx, parent_page, style};

pub(crate) mod place;

pub(crate) fn page_widget(ui: &mut Ui, p: &mut PageCtx, model: &mut Model, wid: u32) {
    let s = model.strings;
    let Some(index) = model.config.widgets.iter().position(|w| w.id == wid) else {
        *p.target = Some(Page::Widgets);
        return;
    };

    // Trilha: "Widgets > nome" (ou "Ilha dinâmica > nome"); o primeiro
    // item volta à lista.
    let name = model.config.widgets[index].name.clone();
    let island = model.config.widgets[index].placement.on_island();
    // Numa ilha: "nome da ilha > Widget aberto".
    let (parent, here) = if island {
        (name.as_str(), s.get("island.opened"))
    } else {
        (s.get("widgets.title"), name.as_str())
    };
    if crumb(ui, p, parent, here) {
        *p.target = Some(parent_page(model.config, wid));
    }
    let config = model.config.widgets[index].clone();
    // Numa ilha, esta é a página do widget aberto: a prévia mostra ele.
    preview_hero_as(p, &config, island);
    if island {
        *p.island = Some(wid);
    } else {
        // Nome (o da ilha fica na aba dela).
        let (_, c) = setting_card(
            ui,
            p,
            icon::RENAME,
            s.get("name.title"),
            s.get("name.desc"),
            260.0,
        );
        let r = Rect::new(c.x, c.y + (c.h - 32.0) / 2.0, c.w, 32.0);
        if let Some(new_name) = ui.text_box(id("name"), r, &name, 40) {
            model.config.widgets[index].name = new_name;
            p.changed();
        }
    }

    // Fonte (a da ilha fica na página dela, à vista).
    if !island {
        source_section(ui, p, model, index);
    }

    // Na barra o desenho segue a altura da barra: sem galeria nem editor.
    let styled = island || !section_place(ui, p, model, index);
    if styled {
        style::section_style(ui, p, model, index);
    }

    // Cores.
    section(ui, p, s.get("section.colors"));
    let wc = &model.config.widgets[index];
    let schemes = ["cover", "accent", "wallpaper", "brand"];
    let options: Vec<String> = [
        "colors.cover",
        "colors.accent",
        "colors.wallpaper",
        "colors.brand",
    ]
    .iter()
    .map(|k| s.get(k).to_string())
    .collect();
    let sel = schemes
        .iter()
        .position(|c| *c == wc.appearance.colors)
        .unwrap_or(0);
    if let Some(i) = combo_setting(
        ui,
        p,
        "colors",
        icon::COLOR,
        s.get("colors.title"),
        s.get("colors.desc"),
        &options,
        sel,
    ) {
        model.config.widgets[index].appearance.colors = schemes[i].into();
        p.changed();
    }
    // Claro ou escuro (na ilha, o automático é escuro).
    {
        let themes = sonivitra_storage::THEMES;
        let options: Vec<String> = themes
            .iter()
            .map(|t| s.get(&format!("theme.{t}")).to_string())
            .collect();
        let current = &model.config.widgets[index].appearance.theme;
        let sel = themes.iter().position(|t| t == current).unwrap_or(0);
        if let Some(i) = combo_setting(
            ui,
            p,
            "theme",
            icon::THEME,
            s.get("theme.title"),
            "",
            &options,
            sel,
        ) {
            model.config.widgets[index].appearance.theme = themes[i].into();
            p.changed();
        }
    }
    element_colors(ui, p, model, index);

    // Botões de reprodução (na barra, são um item da lista "Itens na barra").
    let on_bar = model.config.widgets[index].placement.on_taskbar();
    if !on_bar {
        section(ui, p, s.get("section.controls"));
    }
    if !on_bar && let Some(c) = controls_combo(ui, p, model, index) {
        model.config.widgets[index].appearance.controls = c.into();
        p.changed();
    }
    if !on_bar
        && model.config.widgets[index].appearance.controls != "none"
        && let Some((b, fx)) = buttons_settings(ui, p, model, index)
    {
        let d = &mut model.config.widgets[index].design;
        d.buttons = b;
        d.effects.buttons = fx;
        p.changed();
    }
    // Na tela, mouse e música.
    let wc = &model.config.widgets[index];
    let (hidden, locked, through) = (wc.hidden, wc.placement.locked, wc.placement.click_through);
    // A ilha se mostra e se esconde na aba dela.
    if !island {
        section(ui, p, s.get("section.screen"));
    }
    if !island
        && let Some(v) = toggle_setting(
            ui,
            p,
            "visible",
            icon::VIEW,
            s.get("visible.title"),
            s.get("visible.desc"),
            !hidden,
        )
    {
        model.config.widgets[index].hidden = !v;
        p.changed();
    }
    let on_bar = model.config.widgets[index].placement.on_taskbar();
    let island_line = island && !model.config.widgets[index].island.bubble();
    // A ilha cuida dos cliques e fica sempre por cima.
    let on_bar = on_bar || island;
    let on_top = model.config.widgets[index].placement.on_top;
    if !on_bar
        && let Some(v) = toggle_setting(
            ui,
            p,
            "on_top",
            icon::PIN,
            s.get("on_top.title"),
            "",
            on_top,
        )
    {
        model.config.widgets[index].placement.on_top = v;
        p.changed();
    }
    // Por cima de tudo, ele pode atrapalhar um aplicativo: some nele.
    if !on_bar
        && on_top
        && crate::settings::modules::hide_apps::hide_apps_setting(ui, p, model, index)
    {
        p.changed();
    }
    let accept = model.config.widgets[index].placement.peek;
    if !on_bar
        && let Some(v) = toggle_setting(
            ui,
            p,
            "accept_peek",
            icon::VIEW,
            s.get("accept_peek.title"),
            "",
            accept,
        )
    {
        model.config.widgets[index].placement.peek = v;
        p.changed();
    }
    if !on_bar && model.config.widgets[index].placement.peek {
        peek_seconds_setting(ui, p, model, index);
    }
    // A ilha tem a sua na aba dela.
    if !island {
        fps_setting(ui, p, model, index);
        animation_speed_setting(ui, p, model, index);
    }

    // Mouse: a ilha em linha cuida sozinha dos cliques (sem nada aqui).
    let on_desktop = !model.config.widgets[index].placement.on_taskbar() && !island;
    if on_desktop || (island && !island_line) {
        section(ui, p, s.get("section.mouse"));
    }
    let on_bar = model.config.widgets[index].placement.on_taskbar();
    if !on_bar
        && !island_line
        && let Some(v) = toggle_setting(
            ui,
            p,
            "locked",
            icon::LOCK,
            s.get("locked.title"),
            s.get("locked.desc"),
            locked,
        )
    {
        model.config.widgets[index].placement.locked = v;
        p.changed();
    }
    let on_bar = on_bar || island;
    if !on_bar
        && let Some(v) = toggle_setting(
            ui,
            p,
            "clickthrough",
            icon::MOUSE,
            s.get("clickthrough.title"),
            s.get("clickthrough.desc"),
            through,
        )
    {
        model.config.widgets[index].placement.click_through = v;
        p.changed();
    }

    section(ui, p, s.get("section.music"));
    // Sem música: a ilha encolhe ou some pela aba dela.
    if !island {
        hide_idle_setting(ui, p, model, index);
    }
    // Romanização escolhida em Letras: este widget usa ou não.
    if model.config.lyrics.enabled
        && model.config.lyrics.romanization != "off"
        && let Some(v) = toggle_setting(
            ui,
            p,
            "widget_romanize",
            icon::GLOBE,
            s.get("widget_roman.title"),
            s.get("widget_roman.desc"),
            model.config.widgets[index].romanize,
        )
    {
        model.config.widgets[index].romanize = v;
        p.changed();
    }

    // Letra deste widget: efeito por sílaba, trechos sem canto e desfoque.
    if model.config.lyrics.enabled {
        section(ui, p, s.get("section.lyrics"));
        lyrics_options(ui, p, model, index);
    }

    // O widget da ilha é parte dela: compartilhar e remover ficam na
    // página da ilha.
    if island {
        return;
    }
    // Compartilhar por último, como na ilha (o da barra não tem estilo).
    if styled {
        section(ui, p, s.get("section.share"));
        style::share_card(ui, p, model, index);
    }
    // Remover fica à parte, longe das opções.
    p.y += 16.0;
    let confirming = *p.confirm_remove == Some(wid);
    let label = if confirming {
        s.get("remove.confirm")
    } else {
        s.get("remove.button")
    };
    let bw = ui.st.body.measure(label, 600.0).0 + 40.0;
    let (_, c) = setting_card(
        ui,
        p,
        icon::DELETE,
        s.get("remove.title"),
        s.get("remove.desc"),
        bw,
    );
    let r = Rect::new(c.x, c.y + (c.h - 32.0) / 2.0, c.w, 32.0);
    if ui.button(id("remove"), r, label, confirming) {
        if confirming {
            let back = parent_page(model.config, wid);
            model.config.widgets.retain(|w| w.id != wid);
            p.changed();
            *p.target = Some(back);
        } else {
            *p.confirm_remove = Some(wid);
        }
    }
}

/// "O que seguir": um app, alguns ou o que o Windows tocar (widget e ilha).
pub(crate) fn source_section(ui: &mut Ui, p: &mut PageCtx, model: &mut Model, index: usize) {
    let s = model.strings;
    section(ui, p, s.get("section.source"));
    let modes = [
        s.get("source.mode.fixed").to_string(),
        s.get("source.mode.filtered").to_string(),
        s.get("source.mode.general").to_string(),
    ];
    let source = model.config.widgets[index].source.clone();
    let mode = match source {
        SourceConfig::Fixed { .. } => 0,
        SourceConfig::Filtered { .. } => 1,
        SourceConfig::General => 2,
    };
    if let Some(m) = combo_setting(
        ui,
        p,
        "source.mode",
        icon::MUSIC,
        s.get("source.mode"),
        s.get("source.mode.desc"),
        &modes,
        mode,
    ) {
        // Ao trocar de modo, aproveita o que já estava escolhido.
        let current: Vec<String> = match &source {
            SourceConfig::Fixed { app } => vec![app.clone()],
            SourceConfig::Filtered { apps } => apps.clone(),
            SourceConfig::General => Vec::new(),
        };
        model.config.widgets[index].source = match m {
            0 => SourceConfig::Fixed {
                app: current
                    .first()
                    .or(model.apps.first())
                    .cloned()
                    .unwrap_or_else(|| "Spotify.exe".into()),
            },
            1 => SourceConfig::Filtered { apps: current },
            _ => SourceConfig::General,
        };
        p.changed();
    }

    // Aplicativos conhecidos: os abertos agora mais os já escolhidos.
    let mut known: Vec<(String, bool)> = model.apps.iter().map(|a| (a.clone(), true)).collect();
    let chosen: Vec<String> = match &model.config.widgets[index].source {
        SourceConfig::Fixed { app } => vec![app.clone()],
        SourceConfig::Filtered { apps } => apps.clone(),
        SourceConfig::General => Vec::new(),
    };
    for c in &chosen {
        if !known.iter().any(|(k, _)| k.eq_ignore_ascii_case(c)) {
            known.push((c.clone(), false));
        }
    }
    let label = |(app, open): &(String, bool)| {
        if *open {
            app_label(app)
        } else {
            s.fmt("source.not_open", &[("app", &app_label(app))])
        }
    };
    match model.config.widgets[index].source.clone() {
        SourceConfig::Fixed { app } => {
            let options: Vec<String> = known.iter().map(label).collect();
            let selected = known
                .iter()
                .position(|(k, _)| k.eq_ignore_ascii_case(&app))
                .unwrap_or(0);
            if let Some(i) = combo_setting(
                ui,
                p,
                "source.app",
                icon::APPS,
                s.get("source.app"),
                s.get("source.app.desc"),
                &options,
                selected,
            ) {
                model.config.widgets[index].source = SourceConfig::Fixed {
                    app: known[i].0.clone(),
                };
                p.changed();
            }
        }
        SourceConfig::Filtered { apps } => {
            let rows = known.len().max(1) as f32;
            let (head_h, text_w) = card_height(ui, p.w, s.get("source.apps.desc"), 0.0);
            // A lista entra no mesmo cartão, abaixo do texto.
            let full = Rect::new(p.x, p.y, p.w, head_h + rows * 36.0 + 12.0);
            ui.card(full);
            let card = Rect::new(p.x, p.y, p.w, head_h);
            card_text(
                ui,
                card,
                icon::APPS,
                s.get("source.apps"),
                s.get("source.apps.desc"),
                text_w,
            );
            let mut y = card.bottom();
            ui.frame.line(
                (card.x + 1.0, y),
                (card.right() - 1.0, y),
                1.0,
                ui.theme.divider,
            );
            y += 6.0;
            if known.is_empty() {
                ui.text(
                    s.get("source.none_open"),
                    &ui.st.body,
                    Rect::new(card.x + 56.0, y, card.w - 72.0, 36.0),
                    ui.theme.text2,
                );
            }
            for app in &known {
                let on = apps.iter().any(|a| a.eq_ignore_ascii_case(&app.0));
                let r = Rect::new(card.x + 56.0, y, card.w - 72.0, 36.0);
                if let Some(v) =
                    ui.checkbox(id(&format!("source.apps.{}", app.0)), r, &label(app), on)
                {
                    let mut list = apps.clone();
                    if v {
                        list.push(app.0.clone());
                    } else {
                        list.retain(|a| !a.eq_ignore_ascii_case(&app.0));
                    }
                    model.config.widgets[index].source = SourceConfig::Filtered { apps: list };
                    p.changed();
                }
                y += 36.0;
            }
            p.y = full.bottom() + 4.0;
        }
        SourceConfig::General => {}
    }
}
