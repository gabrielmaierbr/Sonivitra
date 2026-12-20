//! Página Integração OBS: as janelas que o OBS captura. Cada uma é um widget
//! à parte, novo ou copiado de outro, com o próprio estilo e tamanho.

use crate::settings::modules::common::standard;
use sonivitra_render::Rect;
use sonivitra_storage::portable::catalog;
use sonivitra_storage::{
    Config, MAX_OBS, OBS_SCALE, ObsWindow, Placement, Source as SourceConfig, WidgetConfig,
};

use crate::settings::import;
use crate::settings::modules::card::{block_card, nav_card, setting_card};
use crate::settings::modules::common::{animation_speed_setting, fps_setting, hide_idle_setting};
use crate::settings::modules::heading::{crumb, page_header, section};
use crate::settings::modules::hero::preview_hero;
use crate::settings::modules::list::{Row, RowAction, choice_card, item_row};
use crate::settings::modules::number::number_setting;
use crate::settings::modules::source::source_summary;
use crate::settings::modules::toggle::toggle_setting;
use crate::settings::ui::{Ui, icon, id};
use crate::settings::{Model, Page, PageCtx, Part};

/// Perguntas abertas na lista: como criar e de qual widget copiar.
const ASK_HOW: &str = "obs.add";
const ASK_WIDGET: &str = "obs.add.widget";
/// Na página de uma janela: de qual widget copiar o estilo.
const ASK_STYLE: &str = "obs.style.widget";

/// `base`, ou `base 2`, `base 3`…: o OBS acha a janela pelo nome, então
/// duas não podem ter o mesmo.
fn free_name(config: &Config, base: &str) -> String {
    let taken = |name: &str| config.obs_windows().any(|w| w.name == name);
    if !taken(base) {
        return base.to_string();
    }
    (2..)
        .map(|n| format!("{base} {n}"))
        .find(|name| !taken(name))
        .unwrap_or_default()
}

/// Janela nova, com o estilo genérico (cores da capa).
fn fresh(model: &Model) -> WidgetConfig {
    let s = model.strings;
    let name = (1..)
        .map(|n| s.fmt("obs.name_n", &[("n", &n.to_string())]))
        .find(|name| !model.config.obs_windows().any(|w| w.name == *name))
        .unwrap_or_default();
    let mut w = WidgetConfig::new(0, &name, "");
    w.source = SourceConfig::General;
    w.placement.surface = "obs".into();
    w.fps = 60;
    if let Some(e) = catalog::widgets()
        .iter()
        .find(|e| e.key == catalog::NEW_WIDGET)
    {
        crate::settings::style::apply_catalog(&mut w, e);
    }
    w
}

/// Cópia de um widget (ou do widget aberto de uma ilha) como janela para o
/// OBS: leva estilo, música e letra; o lugar e o jeito da ilha ficam.
fn copy_of(config: &Config, from: &WidgetConfig) -> WidgetConfig {
    let mut w = from.clone();
    w.id = 0;
    w.name = free_name(config, &from.name);
    w.hidden = false;
    w.placement = Placement {
        surface: "obs".into(),
        ..Default::default()
    };
    w.island = Default::default();
    if !from.placement.on_obs() {
        w.obs = ObsWindow::default();
        // A transmissão não acompanha a frequência da tela.
        w.fps = if from.fps == 30 { 30 } else { 60 };
    }
    w
}

/// Acrescenta a janela e abre a página dela.
fn add(p: &mut PageCtx, model: &mut Model, w: WidgetConfig) {
    match model.config.add(w) {
        Ok(wid) => {
            p.changed();
            *p.target = Some(Page::ObsOne(wid));
        }
        Err(e) => {
            let error = e.to_string();
            *p.notice = Some(model.strings.fmt("share.error", &[("error", &error)]));
        }
    }
}

/// Escolhe um arquivo de estilo (`legacy`: os formatos além do `.rs`).
fn pick_file(p: &PageCtx, model: &Model, legacy: &str) -> Option<std::path::PathBuf> {
    let s = model.strings;
    crate::settings::files::open_style(
        p.hwnd,
        s.get("share.import"),
        s.get("share.kind"),
        legacy,
        None,
    )
}

/// Janela nova com o estilo de um arquivo, ou com tudo de um widget
/// exportado.
fn add_from_file(p: &mut PageCtx, model: &mut Model) {
    let s = model.strings;
    let Some(path) = pick_file(p, model, "*.sonivitra-preset;*.sonivitra-widget") else {
        return;
    };
    match read_window(model, &path) {
        Ok(w) => add(p, model, w),
        Err(e) => *p.notice = Some(s.fmt("share.error", &[("error", &e)])),
    }
}

fn read_window(model: &Model, path: &std::path::Path) -> Result<WidgetConfig, String> {
    let whole = path
        .extension()
        .is_some_and(|e| e.eq_ignore_ascii_case("sonivitra-widget"));
    if whole {
        let text = std::fs::read_to_string(path).map_err(|e| e.to_string())?;
        let w = Config::read_widget(&text).map_err(|e| e.to_string())?;
        return Ok(copy_of(model.config, &w));
    }
    let read = import::read(model.strings, path, &fresh(model), import::Target::Widget)?;
    let mut w = read.config;
    if !read.name.trim().is_empty() {
        w.name = free_name(model.config, &read.name);
    }
    Ok(w)
}

/// Lista dos widgets e das ilhas (e das outras janelas), para copiar de um
/// deles; `None` enquanto nada foi clicado, `Some(None)` ao cancelar.
fn widget_list(
    ui: &mut Ui,
    p: &mut PageCtx,
    model: &Model,
    except: Option<u32>,
) -> Option<Option<usize>> {
    let s = model.strings;
    let mut picked = None;
    let cancel = [s.get("hotkeys.cancel")];
    if choice_card(ui, p, "obs.from", icon::COPY, s.get("obs.from"), &cancel).is_some() {
        picked = Some(None);
    }
    for (i, w) in model.config.widgets.iter().enumerate() {
        if Some(w.id) == except {
            continue;
        }
        let (glyph, place) = if w.placement.on_island() {
            (icon::ISLAND, s.get("island.title"))
        } else if w.placement.on_obs() {
            (icon::STREAM, s.get("nav.obs"))
        } else if w.placement.on_taskbar() {
            (icon::TILES, s.get("place.taskbar"))
        } else {
            (icon::TILES, s.get("place.desktop"))
        };
        if nav_card(ui, p, &format!("obs.from.{}", w.id), glyph, &w.name, place) {
            picked = Some(Some(i));
        }
    }
    p.y += 12.0;
    picked
}

/// A lista das janelas, como adicionar e como colocar no OBS.
pub(crate) fn page_obs(ui: &mut Ui, p: &mut PageCtx, model: &mut Model) {
    let s = model.strings;
    let windows: Vec<usize> = (0..model.config.widgets.len())
        .filter(|&i| model.config.widgets[i].placement.on_obs())
        .collect();
    let can_add = windows.len() < MAX_OBS;
    if page_header(
        ui,
        p,
        s.get("nav.obs"),
        "",
        can_add.then(|| s.get("obs.add")),
    ) {
        *p.confirm = Some(ASK_HOW.into());
        *p.notice = None;
    }
    if p.confirm.as_deref() == Some(ASK_HOW) {
        let labels = [
            s.get("obs.add_new"),
            s.get("obs.from_widget"),
            s.get("obs.from_file"),
            s.get("hotkeys.cancel"),
        ];
        let title = s.get("obs.add_how");
        if let Some(i) = choice_card(ui, p, "obs.how", icon::STREAM, title, &labels) {
            *p.confirm = (i == 1).then(|| ASK_WIDGET.into());
            match i {
                0 => {
                    let w = fresh(model);
                    add(p, model, w);
                }
                2 => add_from_file(p, model),
                _ => {}
            }
        }
        p.y += 8.0;
    } else if p.confirm.as_deref() == Some(ASK_WIDGET)
        && let Some(picked) = widget_list(ui, p, model, None)
    {
        *p.confirm = None;
        if let Some(i) = picked {
            let w = copy_of(model.config, &model.config.widgets[i]);
            add(p, model, w);
        }
    }
    // Escolhendo o original, só a escolha fica na página.
    if p.confirm.as_deref() == Some(ASK_WIDGET) {
        return;
    }
    if let Some(notice) = p.notice.clone() {
        let h = ui.st.caption_wrap.measure(&notice, p.w).1;
        ui.text(
            &notice,
            &ui.st.caption_wrap,
            Rect::new(p.x, p.y, p.w, h + 2.0),
            ui.theme.text2,
        );
        p.y += h + 12.0;
    }
    let mut action = None;
    for &i in &windows {
        let Some(w) = model.config.widgets.get(i) else {
            continue;
        };
        // Música, tamanho em pixels e estilo, para reconhecer cada uma.
        let mut caption = format!("{} · {}", source_summary(&w.source, s), pixels(w));
        let style = crate::settings::pages::styles::current_label(model, i, false);
        if !style.is_empty() {
            caption.push_str(" · ");
            caption.push_str(&style);
        }
        if w.hidden {
            caption.push_str(" · ");
            caption.push_str(s.get("obs.off"));
        }
        let row = Row {
            wid: w.id,
            glyph: icon::STREAM,
            name: &w.name,
            caption: &caption,
            hidden: w.hidden,
        };
        if let Some(a) = item_row(ui, p, "obs", &row, s.get("remove.confirm")) {
            action = Some((i, a));
        }
    }
    how_to(ui, p, model);
    match action {
        Some((i, RowAction::Open)) => {
            *p.target = Some(Page::ObsOne(model.config.widgets[i].id));
        }
        Some((i, RowAction::Toggle)) => {
            let w = &mut model.config.widgets[i];
            w.hidden = !w.hidden;
            p.changed();
        }
        Some((i, RowAction::Duplicate)) if can_add => {
            let copy = copy_of(model.config, &model.config.widgets[i]);
            add(p, model, copy);
        }
        Some((i, RowAction::Remove)) => {
            model.config.widgets.remove(i);
            p.changed();
        }
        _ => {}
    }
}

/// O passo a passo no OBS. "Forçar SDR" só aparece com um monitor em HDR.
fn how_to(ui: &mut Ui, p: &mut PageCtx, model: &Model) {
    let s = model.strings;
    section(ui, p, s.get("obs.how.title"));
    let title = crate::host::obs_title(s.get("obs.how.name"));
    let mut steps = vec![
        s.get("obs.how.source").to_string(),
        s.fmt("obs.how.window", &[("window", &title)]),
    ];
    if sonivitra_render::hdr_on() {
        steps.push(s.get("obs.how.hdr").into());
    }
    steps.push(s.get("obs.how.game").into());
    for (i, step) in steps.iter().enumerate() {
        let text_w = p.w - 56.0 - 16.0;
        let text_h = ui.st.caption_wrap.measure(step, text_w).1;
        let card = block_card(ui, p, (text_h + 24.0).max(48.0));
        ui.text(
            &(i + 1).to_string(),
            &ui.st.body_strong,
            Rect::new(card.x + 22.0, card.y, 24.0, card.h),
            ui.theme.text,
        );
        let y = card.y + (card.h - text_h) / 2.0;
        ui.text(
            step,
            &ui.st.caption_wrap,
            Rect::new(card.x + 56.0, y, text_w, text_h + 2.0),
            ui.theme.text,
        );
    }
}

/// Tamanho da janela na transmissão, em pixels.
fn pixels(w: &WidgetConfig) -> String {
    let (w, h) = crate::instance::obs_pixels(&w.drawn_design(), w.obs.scale);
    format!("{w} × {h} px")
}

/// Uma janela: nome, tamanho, quadros, música, estilo e remover.
pub(crate) fn page_obs_one(ui: &mut Ui, p: &mut PageCtx, model: &mut Model, wid: u32) {
    let s = model.strings;
    let Some(index) = model
        .config
        .widgets
        .iter()
        .position(|w| w.id == wid && w.placement.on_obs())
    else {
        *p.target = Some(Page::Obs);
        return;
    };
    let name = model.config.widgets[index].name.clone();
    if crumb(ui, p, s.get("nav.obs"), &name) {
        *p.target = Some(Page::Obs);
    }
    preview_hero(p, &model.config.widgets[index].clone());

    let title = crate::host::obs_title(&name);
    let desc = s.fmt("obs.name_desc", &[("window", &title)]);
    let (_, c) = setting_card(ui, p, icon::RENAME, s.get("name.title"), &desc, 260.0);
    let r = Rect::new(c.x, c.y + (c.h - 32.0) / 2.0, c.w, 32.0);
    if let Some(new_name) = ui.text_box(id("obs.name"), r, &name, 40)
        && new_name != name
    {
        model.config.widgets[index].name = free_name(model.config, &new_name);
        p.changed();
    }
    if let Some(v) = toggle_setting(
        ui,
        p,
        "obs_on",
        icon::STREAM,
        s.get("obs.on"),
        s.get("obs.on_desc"),
        !model.config.widgets[index].hidden,
    ) {
        model.config.widgets[index].hidden = !v;
        p.changed();
    }

    p.y += 16.0;
    let scale = model.config.widgets[index].obs.scale;
    let size = pixels(&model.config.widgets[index]);
    if let Some(v) = number_setting(
        ui,
        p,
        "obs_scale",
        icon::RESIZE,
        s.get("obs.scale"),
        &format!("{:.0}% · {size}", scale * 100.0),
        scale,
        OBS_SCALE,
        0.25,
        standard().obs.scale,
    ) {
        model.config.widgets[index].obs.scale = v;
        p.changed();
    }
    fps_setting(ui, p, model, index);
    animation_speed_setting(ui, p, model, index);
    hide_idle_setting(ui, p, model, index);

    p.y += 16.0;
    for part in [Part::Music, Part::Style] {
        if nav_card(
            ui,
            p,
            &format!("obs.{part:?}"),
            part.glyph(),
            s.get(part.title_key()),
            "",
        ) {
            *p.target = Some(Page::Part(wid, part));
        }
    }
    import_style(ui, p, model, index);

    p.y += 16.0;
    let confirming = *p.confirm_remove == Some(wid);
    let label = if confirming {
        s.get("remove.confirm")
    } else {
        s.get("remove.button")
    };
    let bw = ui.st.body.measure(label, 500.0).0 + 40.0;
    let (_, c) = setting_card(
        ui,
        p,
        icon::DELETE,
        s.get("obs.remove"),
        s.get("obs.remove_desc"),
        bw,
    );
    if ui.button(
        id("obs.remove"),
        Rect::new(c.x, c.y + (c.h - 32.0) / 2.0, c.w, 32.0),
        label,
        confirming,
    ) {
        if confirming {
            model.config.widgets.retain(|w| w.id != wid);
            *p.confirm_remove = None;
            p.changed();
            *p.target = Some(Page::Obs);
        } else {
            *p.confirm_remove = Some(wid);
        }
    }
}

/// Troca só o estilo da janela pelo de um widget ou de um arquivo: aparece
/// na prévia e vale ao aplicar.
fn import_style(ui: &mut Ui, p: &mut PageCtx, model: &mut Model, index: usize) {
    let s = model.strings;
    let wid = model.config.widgets[index].id;
    if p.confirm.as_deref() == Some(ASK_STYLE) {
        p.y += 8.0;
        if let Some(picked) = widget_list(ui, p, model, Some(wid)) {
            *p.confirm = None;
            if let Some(i) = picked {
                let from = &model.config.widgets[i];
                let mut config = model.config.widgets[index].clone();
                config.design = from.design.clone();
                config.appearance = from.appearance.clone();
                // A letra e as animações fazem parte de como ele aparece.
                sonivitra_storage::portable::Options::of(from).apply(&mut config);
                *p.notice = None;
                *p.pending = Some(import::Pending {
                    wid,
                    name: from.name.clone(),
                    config,
                    applied: s.fmt("obs.imported", &[("name", &from.name)]),
                });
            }
        }
        return;
    }
    let waiting = import::pending_for(p, wid).map(|x| import::pending_notice(s, x));
    let desc = waiting
        .clone()
        .or_else(|| p.notice.clone())
        .unwrap_or_else(|| s.get("obs.import_desc").into());
    let labels = [s.get("obs.from_widget"), s.get("obs.from_file")];
    let widths = labels.map(|l| ui.st.body.measure(l, 400.0).0 + 32.0);
    let total = if waiting.is_some() {
        248.0
    } else {
        widths[0] + widths[1] + 8.0
    };
    let title = s.get("obs.import_title");
    let (_, c) = setting_card(ui, p, icon::DOWNLOAD, title, &desc, total);
    let y = c.y + (c.h - 32.0) / 2.0;
    if waiting.is_some() {
        import::pending_buttons(ui, p, model, index, y, c.x);
        return;
    }
    let first = Rect::new(c.x, y, widths[0], 32.0);
    if ui.button(id("obs.import.widget"), first, labels[0], false) {
        *p.confirm = Some(ASK_STYLE.into());
    }
    let second = Rect::new(first.right() + 8.0, y, widths[1], 32.0);
    if ui.button(id("obs.import.file"), second, labels[1], false)
        && let Some(path) = pick_file(p, model, "*.sonivitra-preset")
    {
        let current = &model.config.widgets[index];
        match import::read(s, &path, current, import::Target::Widget) {
            Ok(pending) => {
                *p.notice = None;
                *p.pending = Some(pending);
            }
            Err(e) => *p.notice = Some(s.fmt("share.error", &[("error", &e)])),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn copia_de_ilha_vira_janela_independente() {
        let mut config = Config::default();
        let mut island = WidgetConfig::new(0, "Sala", "Spotify.exe");
        island.placement.surface = "island".into();
        island.design.background.opacity = 0.4;
        island.hidden = true;
        island.fps = 180;
        let id = config.add(island).unwrap();
        let from = config.widgets.iter().find(|w| w.id == id).unwrap().clone();

        let copy = copy_of(&config, &from);
        let first = config.add(copy).unwrap();
        let copy = copy_of(&config, &from);
        let second = config.add(copy).unwrap();
        let get = |i: u32| config.widgets.iter().find(|w| w.id == i).unwrap();
        assert!(get(first).placement.on_obs());
        assert!(!get(first).hidden);
        assert_eq!(get(first).fps, 60);
        assert_eq!(get(first).design, from.design);
        assert_eq!(get(first).source, from.source);
        // O OBS procura pelo nome: não se repete.
        assert_eq!(get(first).name, "Sala");
        assert_eq!(get(second).name, "Sala 2");
        assert!(config.islands().any(|w| w.id == id));
    }
}
