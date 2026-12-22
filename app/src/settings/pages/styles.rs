//! Estilos prontos de um widget ou da ilha numa página só deles; as opções
//! de personalizar continuam na página de onde se chega.

use sonivitra_render::Rect;
use sonivitra_storage::portable::catalog;

use crate::settings::modules::card::setting_card;
use crate::settings::modules::heading::crumb;
use crate::settings::pages::island::styles::island_styles;
use crate::settings::ui::{Ui, icon, id};
use crate::settings::{Model, Page, PageCtx, saved, style};

/// Cartão "Estilos prontos", com o estilo em uso e o botão que abre a
/// página deles. Com `look`, os da ilha recolhida; sem, os do widget (numa
/// ilha, o widget aberto).
pub(crate) fn styles_card(
    ui: &mut Ui,
    p: &mut PageCtx,
    model: &mut Model,
    index: usize,
    look: bool,
) {
    let s = model.strings;
    let open = s.get("editor.open");
    let bw = ui.st.body.measure(open, 500.0).0 + 40.0;
    let current = current_label(model, index, look);
    let title = s.get(title_key(model, index));
    let (_, c) = setting_card(ui, p, icon::COLOR, title, &current, bw);
    if ui.button(
        id("styles.open"),
        Rect::new(c.x, c.y + (c.h - 32.0) / 2.0, c.w, 32.0),
        open,
        false,
    ) {
        *p.target = Some(Page::Styles(model.config.widgets[index].id, look));
    }
}

/// Na barra só há os estilos salvos.
fn title_key(model: &Model, index: usize) -> &'static str {
    if model.config.widgets[index].placement.on_taskbar() {
        "styles.title"
    } else {
        "island.styles"
    }
}

/// Nome do estilo em uso (vazio depois de mudar algo à mão).
pub(crate) fn current_label(model: &Model, index: usize, look: bool) -> String {
    let s = model.strings;
    let w = &model.config.widgets[index];
    let catalog_name = |key: &str| {
        key.strip_prefix(catalog::PREFIX)
            .map(|k| s.get(&format!("catalog.{k}")).to_string())
    };
    if w.placement.on_taskbar() {
        return saved::current(&model.config.styles, w, saved::Look::Bar)
            .map(|s| s.name.clone())
            .unwrap_or_default();
    }
    if look {
        let style = &w.island.style;
        if style.is_empty() {
            return saved::current(&model.config.styles, w, saved::Look::Island)
                .map(|s| s.name.clone())
                .unwrap_or_default();
        }
        return catalog_name(style)
            .unwrap_or_else(|| s.get(&format!("island.style.{style}")).into());
    }
    let preset = &w.design.preset;
    if let Some(name) = catalog_name(preset) {
        name
    } else if let Some(name) = preset.strip_prefix(sonivitra_storage::design::SAVED) {
        name.to_string()
    } else if sonivitra_storage::design::PRESETS.contains(&preset.as_str()) {
        s.get(&format!("preset.{preset}")).to_string()
    } else {
        String::new()
    }
}

/// Para onde a página dos estilos volta: a da ilha (jeito recolhido) ou a
/// do widget.
pub(crate) fn styles_back(config: &sonivitra_storage::Config, wid: u32, look: bool) -> Page {
    if look && config.islands().any(|w| w.id == wid) {
        Page::IslandOne(wid)
    } else {
        Page::Part(wid, crate::settings::Part::Style)
    }
}

pub(crate) fn page_styles(ui: &mut Ui, p: &mut PageCtx, model: &mut Model, wid: u32, look: bool) {
    let s = model.strings;
    let Some(index) = model.config.widgets.iter().position(|w| w.id == wid) else {
        *p.target = Some(Page::Widgets);
        return;
    };
    let island = look && model.config.widgets[index].placement.on_island();
    let parent = model.config.widgets[index].name.clone();
    if crumb(ui, p, &parent, s.get(title_key(model, index))) {
        *p.target = Some(styles_back(model.config, wid, look));
    }
    if island {
        island_styles(ui, p, model, index);
    } else if model.config.widgets[index].placement.on_taskbar() {
        // O desenho na barra segue a barra: não há estilos prontos, só os
        // que o usuário salvar.
        let cols = if p.w >= 640.0 { 2 } else { 1 };
        let look = saved::Look::Bar;
        saved::saved_styles(ui, p, model, index, cols, 84.0, look);
    } else {
        style::gallery(ui, p, model, index);
    }
}
