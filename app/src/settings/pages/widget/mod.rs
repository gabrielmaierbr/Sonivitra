//! Página de um widget: nome, onde ele fica e um cartão para cada parte
//! (Música, Lugar, Estilo e Comportamento), cada uma numa página com a
//! prévia no alto. O widget aberto de uma ilha mostra tudo numa página só.

use sonivitra_render::Rect;
use sonivitra_storage::Source as SourceConfig;

use crate::settings::modules::card::{card_height, card_text, nav_card, setting_card};
use crate::settings::modules::color::element_colors;
use crate::settings::modules::combo::combo_setting;
use crate::settings::modules::common::{
    animation_speed_setting, buttons_settings, controls_combo, fps_setting, hide_idle_setting,
    peek_seconds_setting,
};
use crate::settings::modules::heading::{crumb, crumbs, section};
use crate::settings::modules::hero::preview_hero_as;
use crate::settings::modules::lyrics_options::lyrics_options;
use crate::settings::modules::monitor::monitor_setting;
use crate::settings::modules::source::app_label;
use crate::settings::modules::toggle::{toggle_locked, toggle_setting};
use crate::settings::ui::{Ui, icon, id};
use crate::settings::{Model, Page, PageCtx, Part, parent_page, style};

pub(crate) mod place;

/// As partes da página do widget, na ordem.
const PARTS: [Part; 4] = [Part::Music, Part::Place, Part::Style, Part::Behavior];

pub(crate) fn page_widget(ui: &mut Ui, p: &mut PageCtx, model: &mut Model, wid: u32) {
    let s = model.strings;
    let Some(index) = model.config.widgets.iter().position(|w| w.id == wid) else {
        *p.target = Some(Page::Widgets);
        return;
    };
    // A ilha tem a página dela, com as mesmas partes.
    if model.config.widgets[index].placement.on_island() {
        *p.target = Some(Page::IslandOne(wid));
        return;
    }
    if model.config.widgets[index].placement.on_obs() {
        *p.target = Some(Page::ObsOne(wid));
        return;
    }
    // Trilha "Widgets > nome": o primeiro item volta à lista.
    let name = model.config.widgets[index].name.clone();
    if crumb(ui, p, s.get("widgets.title"), &name) {
        *p.target = Some(Page::Widgets);
    }
    let config = model.config.widgets[index].clone();
    preview_hero_as(p, &config, false);
    let hidden = model.config.widgets[index].hidden;
    if let Some(v) = toggle_setting(
        ui,
        p,
        "visible",
        icon::VIEW,
        s.get("visible.title"),
        s.get("visible.desc"),
        !hidden,
    ) {
        model.config.widgets[index].hidden = !v;
        p.changed();
    }
    // Nome e onde fica.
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
    place::surface_setting(ui, p, model, index);
    let on_bar = model.config.widgets[index].placement.on_taskbar();
    if on_bar {
        place::bar_place(ui, p, model, index);
    }

    // Um cartão por parte, cada uma na sua página.
    p.y += 16.0;
    for part in PARTS {
        // Na barra não há o que travar nem deixar passar.
        if on_bar && part == Part::Place {
            continue;
        }
        if nav_card(
            ui,
            p,
            &format!("{part:?}"),
            part.glyph(),
            s.get(part.title_key()),
            "",
        ) {
            *p.target = Some(Page::Part(wid, part));
        }
    }

    // Compartilhar e remover ficam à parte, longe das opções.
    p.y += 16.0;
    export_card(ui, p, model, index);
    remove_card(ui, p, model, wid);
}

/// Exportar o widget inteiro num arquivo (importa-se em "Adicionar widget").
pub(crate) fn export_card(ui: &mut Ui, p: &mut PageCtx, model: &mut Model, index: usize) {
    let s = model.strings;
    let label = s.get("share.export");
    let bw = ui.st.body.measure(label, 600.0).0 + 40.0;
    let desc = p.notice.clone().unwrap_or_default();
    let title = if model.config.widgets[index].placement.on_island() {
        s.get("widget_share.island")
    } else {
        s.get("widget_share.title")
    };
    let (_, c) = setting_card(ui, p, icon::SHARE, title, &desc, bw);
    let r = Rect::new(c.x, c.y + (c.h - 32.0) / 2.0, c.w, 32.0);
    if ui.button(id("widget_share.export"), r, label, false) {
        let w = &model.config.widgets[index];
        if let Some(path) = crate::settings::files::save_widget(
            p.hwnd,
            label,
            s.get("widget_share.kind"),
            &crate::settings::import::file_name(&w.name),
        ) {
            let done = sonivitra_storage::Config::widget_text(w)
                .map_err(|e| e.to_string())
                .and_then(|t| std::fs::write(&path, t).map_err(|e| e.to_string()));
            *p.notice = Some(match done {
                Ok(()) => s.fmt("share.exported", &[("file", &path.display().to_string())]),
                Err(e) => s.fmt("share.error", &[("error", &e)]),
            });
        }
    }
}

/// Uma parte do widget, na página dela: "Widgets > nome > parte" (os
/// componentes ficam dentro de Estilo).
pub(crate) fn page_part(ui: &mut Ui, p: &mut PageCtx, model: &mut Model, wid: u32, part: Part) {
    let s = model.strings;
    let Some(index) = model.config.widgets.iter().position(|w| w.id == wid) else {
        *p.target = Some(Page::Widgets);
        return;
    };
    // Numa ilha: "Ilha dinâmica > nome > parte"; Estilo é a ilha aberta.
    let island = model.config.widgets[index].placement.on_island();
    let (root, root_page, home) = if island {
        (s.get("island.title"), Page::Island, Page::IslandOne(wid))
    } else if model.config.widgets[index].placement.on_obs() {
        (s.get("nav.obs"), Page::Obs, Page::ObsOne(wid))
    } else {
        (s.get("widgets.title"), Page::Widgets, Page::Widget(wid))
    };
    let name = model.config.widgets[index].name.clone();
    let mut parents = vec![root, name.as_str()];
    if let Some(parent) = part.parent() {
        parents.push(s.get(parent.title_key_in(island)));
    }
    match crumbs(ui, p, &parents, s.get(part.title_key_in(island))) {
        Some(0) => *p.target = Some(root_page),
        Some(1) => *p.target = Some(home),
        Some(_) => *p.target = part.parent().map(|up| Page::Part(wid, up)),
        None => {}
    }
    let config = model.config.widgets[index].clone();
    if island {
        *p.island = Some(wid);
    }
    // Na ilha, a prévia da aberta só no Estilo dela; no resto, a recolhida.
    if island && !(part == Part::Style || part.in_style()) {
        crate::settings::modules::hero::preview_hero(p, &config);
    } else {
        preview_hero_as(p, &config, island);
    }
    use crate::settings::pages::island as isl;
    match part {
        Part::IslandCollapsed
        | Part::IslandPlace
        | Part::IslandCover
        | Part::IslandSpectrum
        | Part::IslandAppIcon
        | Part::IslandPicture
        | Part::IslandLyrics
        | Part::IslandColors => isl::collapsed_settings(ui, p, model, index, part),
        Part::IslandBehavior => {
            isl::behavior_settings(ui, p, model, index);
            // A bolha se arrasta: pode travar. A linha cuida sozinha dos cliques.
            if model.config.widgets[index].island.bubble() {
                section(ui, p, s.get("section.mouse"));
                locked_setting(ui, p, model, index);
            }
            // A que não abre ignora o mouse, a roda também.
            if !model.config.widgets[index].island.never_opens() {
                crate::settings::modules::common::wheel_volume_settings(ui, p, model, index);
            }
        }
        Part::Music => music_part(ui, p, model, index),
        Part::Place if model.config.widgets[index].placement.on_taskbar() => {
            *p.target = Some(home);
        }
        Part::Place => place_part(ui, p, model, index),
        Part::Style => style_part(ui, p, model, index),
        Part::Behavior => behavior_part(ui, p, model, index),
        Part::Cover if model.config.widgets[index].placement.on_taskbar() => {
            place::bar_cover(ui, p, model, index);
        }
        Part::Text if model.config.widgets[index].placement.on_taskbar() => {
            place::bar_text(ui, p, model, index);
        }
        Part::Spectrum if model.config.widgets[index].placement.on_taskbar() => {
            place::bar_spectrum(ui, p, model, index);
        }
        Part::Cover => style::cover_settings(ui, p, model, index),
        Part::Text => style::text_settings(ui, p, model, index),
        Part::Spectrum => style::spectrum_settings(ui, p, model, index),
        Part::Picture => style::picture_settings(ui, p, model, index),
        Part::AppIcon => style::app_icon_settings(ui, p, model, index),
        Part::Background => style::background_settings(ui, p, model, index),
        Part::Colors => colors_settings(ui, p, model, index),
        Part::Buttons => buttons_part(ui, p, model, index),
    }
}

/// Música: o que seguir e tudo da letra deste widget.
fn music_part(ui: &mut Ui, p: &mut PageCtx, model: &mut Model, index: usize) {
    let s = model.strings;
    source_settings(ui, p, model, index);
    if !model.config.lyrics.enabled {
        return;
    }
    section(ui, p, s.get("section.lyrics"));
    if model.config.widgets[index].placement.on_taskbar() {
        place::bar_lyrics(ui, p, model, index);
    }
    // Sem letra à mostra, as opções dela não mudariam nada.
    if !model.config.widgets[index].shows_lyrics() {
        if !model.config.widgets[index].placement.on_taskbar() {
            let (title, desc) = (s.get("lyrics_hidden.title"), s.get("lyrics_hidden.desc"));
            setting_card(ui, p, icon::LYRICS, title, desc, 0.0);
        }
        return;
    }
    romanize_setting(ui, p, model, index);
    // Na ilha: a linha recolhida tem destaque e trechos próprios.
    if model.config.widgets[index].placement.on_island() {
        crate::settings::pages::island::line_lyrics_settings(ui, p, model, index);
    }
    lyrics_options(ui, p, model, index);
}

/// Romanização escolhida em Letras: este widget usa ou não.
fn romanize_setting(ui: &mut Ui, p: &mut PageCtx, model: &mut Model, index: usize) {
    let s = model.strings;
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
}

/// Lugar (só na área de trabalho): travar e passagem de cliques.
fn place_part(ui: &mut Ui, p: &mut PageCtx, model: &mut Model, index: usize) {
    let s = model.strings;
    let now = model.config.widgets[index].placement.monitor.clone();
    if let Some(m) = monitor_setting(ui, p, s, now.as_deref(), "") {
        model.config.widgets[index].placement.monitor = m;
        p.changed();
    }
    locked_setting(ui, p, model, index);
    let through = model.config.widgets[index].placement.click_through;
    if let Some(v) = toggle_setting(
        ui,
        p,
        "clickthrough",
        icon::MOUSE,
        s.get("clickthrough.title"),
        s.get("clickthrough.desc"),
        through,
    ) {
        model.config.widgets[index].placement.click_through = v;
        p.changed();
    }
    if through
        && let Some(v) = toggle_setting(
            ui,
            p,
            "through_all",
            icon::PLAY,
            s.get("through_all.title"),
            s.get("through_all.desc"),
            model.config.widgets[index].placement.click_through_all,
        )
    {
        model.config.widgets[index].placement.click_through_all = v;
        p.changed();
    }
}

/// Travar a posição (arrastar não move).
fn locked_setting(ui: &mut Ui, p: &mut PageCtx, model: &mut Model, index: usize) {
    let s = model.strings;
    // Com a passagem de cliques não há como arrastar: travada já está.
    if model.config.widgets[index].passes_clicks() {
        toggle_locked(
            ui,
            p,
            icon::LOCK,
            s.get("locked.title"),
            s.get("locked.through"),
        );
        return;
    }
    let locked = model.config.widgets[index].placement.locked;
    if let Some(v) = toggle_setting(
        ui,
        p,
        "locked",
        icon::LOCK,
        s.get("locked.title"),
        s.get("locked.desc"),
        locked,
    ) {
        model.config.widgets[index].placement.locked = v;
        p.changed();
    }
}

/// Estilo: estilos prontos, editor, um cartão por componente e
/// compartilhar. Na barra o desenho segue a barra: a largura, os itens e
/// só a capa, o texto e as cores.
fn style_part(ui: &mut Ui, p: &mut PageCtx, model: &mut Model, index: usize) {
    let s = model.strings;
    if model.config.widgets[index].placement.on_island()
        && model.config.widgets[index].island.never_opens()
    {
        let (title, desc) = (s.get("island.never.title"), s.get("island.never.desc"));
        setting_card(ui, p, icon::ISLAND, title, desc, 0.0);
    }
    let on_bar = model.config.widgets[index].placement.on_taskbar();
    if on_bar {
        crate::settings::pages::styles::styles_card(ui, p, model, index, false);
        place::bar_width(ui, p, model, index);
        place::bar_layout(ui, p, model, index);
    } else {
        style::style_header(ui, p, model, index);
        style::opacity_setting(ui, p, model, index);
        style::size_setting(ui, p, model, index);
    }
    section(ui, p, s.get("part.components"));
    let wid = model.config.widgets[index].id;
    for part in Part::COMPONENTS {
        // Ninguém clica na janela do OBS: ela não tem botões.
        if part == Part::Buttons && model.config.widgets[index].placement.on_obs() {
            continue;
        }
        // Na barra, o resto segue a barra.
        if on_bar
            && !(part == Part::Cover && place::bar_has_cover(model, index)
                || part == Part::Text && place::bar_has_text(model, index)
                || matches!(part, Part::Spectrum | Part::Colors))
        {
            continue;
        }
        if nav_card(
            ui,
            p,
            &format!("{part:?}"),
            part.glyph(),
            s.get(part.title_key()),
            "",
        ) {
            *p.target = Some(Page::Part(wid, part));
        }
    }
}

/// Comportamento: atalho, por cima, quadros, animações e pausa.
fn behavior_part(ui: &mut Ui, p: &mut PageCtx, model: &mut Model, index: usize) {
    let s = model.strings;
    // Na barra não há "por cima" nem atalho: ela já está sempre à vista.
    if !model.config.widgets[index].placement.on_taskbar() {
        let accept = model.config.widgets[index].placement.peek;
        if let Some(v) = toggle_setting(
            ui,
            p,
            "accept_peek",
            icon::VIEW,
            s.get("accept_peek.title"),
            "",
            accept,
        ) {
            model.config.widgets[index].placement.peek = v;
            p.changed();
        }
        if model.config.widgets[index].placement.peek {
            peek_seconds_setting(ui, p, model, index);
        }
        let on_top = model.config.widgets[index].placement.on_top;
        if let Some(v) = toggle_setting(
            ui,
            p,
            "on_top",
            icon::PIN,
            s.get("on_top.title"),
            "",
            on_top,
        ) {
            model.config.widgets[index].placement.on_top = v;
            p.changed();
        }
        // Atrás das janelas ele nunca fica por cima de um jogo.
        if on_top
            && let Some(v) = toggle_setting(
                ui,
                p,
                "fullscreen_mouse",
                icon::MOUSE,
                s.get("fullscreen_mouse.title"),
                s.get("fullscreen_mouse.desc"),
                model.config.widgets[index].placement.fullscreen_mouse,
            )
        {
            model.config.widgets[index].placement.fullscreen_mouse = v;
            p.changed();
        }
        // Por cima de tudo, ele pode atrapalhar um aplicativo: some nele.
        use crate::settings::modules::app_lists::{AppList, app_list_setting};
        if on_top && app_list_setting(ui, p, model, index, AppList::Hide) {
            p.changed();
        }
        if app_list_setting(ui, p, model, index, AppList::Show) {
            p.changed();
        }
    }
    if model.config.widgets[index].placement.on_taskbar() {
        let wp = &model.config.widgets[index].placement;
        let (flyout, open) = (wp.taskbar_flyout, wp.taskbar_open_player);
        if let Some(v) = toggle_setting(
            ui,
            p,
            "bar_flyout",
            icon::ALBUM,
            s.get("bar_flyout.title"),
            "",
            flyout,
        ) {
            model.config.widgets[index].placement.taskbar_flyout = v;
            p.changed();
        }
        // Quem recebe o clique é a capa ou o texto.
        let target = place::bar_has_cover(model, index) || place::bar_has_text(model, index);
        if target
            && let Some(v) = toggle_setting(
                ui,
                p,
                "bar_open",
                icon::MOUSE,
                s.get("bar_open.title"),
                "",
                open,
            )
        {
            model.config.widgets[index].placement.taskbar_open_player = v;
            p.changed();
        }
    }
    crate::settings::modules::common::wheel_volume_settings(ui, p, model, index);
    fps_setting(ui, p, model, index);
    animation_speed_setting(ui, p, model, index);
    hide_idle_setting(ui, p, model, index);
}

/// Cores: de onde vêm, claro ou escuro e as de cada parte.
fn colors_settings(ui: &mut Ui, p: &mut PageCtx, model: &mut Model, index: usize) {
    let s = model.strings;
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
    element_colors(ui, p, model, index);
}

/// Botões de reprodução: onde ficam e o estilo deles (na barra, são um item
/// da lista "Itens na barra").
fn buttons_part(ui: &mut Ui, p: &mut PageCtx, model: &mut Model, index: usize) {
    if model.config.widgets[index].placement.on_taskbar() {
        return;
    }
    if let Some(c) = controls_combo(ui, p, model, index) {
        model.config.widgets[index].appearance.controls = c.into();
        p.changed();
    }
    if model.config.widgets[index].appearance.controls != "none"
        && let Some((b, fx)) = buttons_settings(ui, p, model, index)
    {
        let d = &mut model.config.widgets[index].design;
        d.buttons = b;
        d.effects.buttons = fx;
        p.changed();
    }
}

/// Remover o widget, com confirmação.
fn remove_card(ui: &mut Ui, p: &mut PageCtx, model: &mut Model, wid: u32) {
    let s = model.strings;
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
fn source_settings(ui: &mut Ui, p: &mut PageCtx, model: &mut Model, index: usize) {
    let s = model.strings;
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
