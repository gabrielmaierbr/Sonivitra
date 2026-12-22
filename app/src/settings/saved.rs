//! "Meus estilos": os estilos salvos pelo usuário, com prévia, aplicar e
//! apagar, e o cartão para salvar o que está escolhido agora.

use sonivitra_render::Rect;
use sonivitra_storage::design::SAVED;
use sonivitra_storage::{MAX_STYLES, SavedStyle, WidgetConfig};

use super::modules::card::setting_card;
use super::modules::heading::section;
use super::ui::{Ui, icon, id};
use super::{Model, PageCtx};

/// Altura da faixa de nome embaixo de cada prévia.
const LABEL_H: f32 = 34.0;

/// De qual galeria a lista faz parte: cada uma mostra os estilos que servem
/// nela, com a prévia do que muda.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Look {
    /// O widget (ou a ilha aberta).
    Widget,
    /// O widget na barra de tarefas.
    Bar,
    /// A ilha recolhida.
    Island,
}

impl Look {
    fn shows(self, style: &SavedStyle) -> bool {
        match self {
            Self::Widget => style.surface() != "taskbar",
            Self::Bar => style.surface() == "taskbar",
            Self::Island => style.surface() == "island",
        }
    }
}

/// Nome do preset de um estilo salvo (marca o desenho aplicado).
fn saved_key(name: &str) -> String {
    format!("{SAVED}{name}")
}

/// O estilo salvo em uso no widget `w`, se ele está exatamente como foi
/// salvo.
pub(crate) fn current<'a>(
    styles: &'a [SavedStyle],
    w: &WidgetConfig,
    look: Look,
) -> Option<&'a SavedStyle> {
    if styles.is_empty() {
        return None;
    }
    let now = SavedStyle::of("", w);
    styles
        .iter()
        .filter(|s| look.shows(s))
        .find(|s| in_use(s, &now, w, look))
}

/// Na ilha, a recolhida e a aberta são escolhidas à parte: cada galeria olha
/// (e aplica) só a dela.
fn in_use(style: &SavedStyle, now: &SavedStyle, w: &WidgetConfig, look: Look) -> bool {
    if look == Look::Island {
        style.same_collapsed(now)
    } else if w.placement.on_island() && style.surface() == "island" {
        style.same_open(now)
    } else if style.options.is_empty() {
        // Salvo por uma versão anterior: só o desenho diz.
        w.design.preset == saved_key(&style.name)
    } else {
        style.same(now)
    }
}

/// A lista e o cartão de salvar, com prévias em `cols` colunas.
pub(crate) fn saved_styles(
    ui: &mut Ui,
    p: &mut PageCtx,
    model: &mut Model,
    index: usize,
    cols: usize,
    preview_h: f32,
    look: Look,
) {
    let s = model.strings;
    let gap = 8.0;
    let tile_w = (p.w - gap * (cols as f32 - 1.0)) / cols as f32;
    let tile_h = preview_h + LABEL_H;
    // Na barra, a página inteira é desta lista e já tem este título.
    if look != Look::Bar {
        section(ui, p, s.get("styles.title"));
    }
    let shown: Vec<usize> = (0..model.config.styles.len())
        .filter(|&i| look.shows(&model.config.styles[i]))
        .collect();
    let mut remove = None;
    let mut apply = None;
    if !shown.is_empty() {
        p.previews.set_lyrics_sample(s.get("preview.lyrics"));
    }
    let (title, artist) = (s.get("preview.title"), s.get("preview.artist"));
    let now = SavedStyle::of("", &model.config.widgets[index]);
    for (n, &i) in shown.iter().enumerate() {
        let (col, row) = (n % cols, n / cols);
        let tile = Rect::new(
            p.x + col as f32 * (tile_w + gap),
            p.y + row as f32 * (tile_h + gap),
            tile_w,
            tile_h,
        );
        let r = ui.interact(id(&format!("style.{i}")), tile, true);
        if !ui.visible(tile) {
            continue;
        }
        let style = &model.config.styles[i];
        ui.card(tile);
        if r.hovered {
            ui.frame.fill_round_rect(tile, 6.0, ui.theme.subtle_hover);
        }
        let selected = in_use(style, &now, &model.config.widgets[index], look);
        if selected {
            ui.frame
                .stroke_round_rect(super::ui::inset(tile, 1.0), 6.0, 2.0, ui.theme.accent);
        }
        let area = Rect::new(
            tile.x + 10.0,
            tile.y + 10.0,
            tile.w - 20.0,
            preview_h - 14.0,
        );
        match look {
            Look::Widget => {
                let palette = sonivitra_widgets::palette::Palette::brand()
                    .with_custom(&style.appearance.custom);
                let _ = p.previews.draw_saved(
                    p.graphics,
                    ui.frame,
                    i,
                    &style.design,
                    &palette,
                    area,
                    title,
                    artist,
                );
            }
            Look::Bar => {
                let mut w = model.config.widgets[index].clone();
                style.apply(&mut w);
                let _ = p.previews.draw_bar_tile(
                    p.graphics,
                    ui.frame,
                    &w,
                    area,
                    model.config.lyrics.enabled,
                    title,
                    artist,
                );
            }
            Look::Island => {
                let mut w = model.config.widgets[index].clone();
                style.apply_collapsed(&mut w);
                p.previews.draw_island_thumb(
                    p.graphics,
                    ui.frame,
                    (2, i),
                    &w.island,
                    &w.design,
                    &w.appearance,
                    area,
                    super::modules::hero::accent_rgb(ui),
                    title,
                    artist,
                );
            }
        }
        ui.text(
            &style.name,
            &ui.st.body_center,
            Rect::new(
                tile.x + 4.0,
                tile.bottom() - LABEL_H - 2.0,
                tile.w - 8.0,
                LABEL_H,
            ),
            ui.theme.text,
        );
        let del = Rect::new(tile.right() - 38.0, tile.y + 6.0, 32.0, 32.0);
        if (r.hovered || selected)
            && ui.icon_button(id(&format!("style.del.{i}")), del, icon::DELETE)
        {
            remove = Some(i);
        } else if r.clicked && !selected {
            apply = Some(i);
        }
        ui.focus_ring(r, tile, 6.0);
    }
    if !shown.is_empty() {
        p.y += shown.len().div_ceil(cols) as f32 * (tile_h + gap) + 4.0;
    }
    if let Some(i) = apply {
        let style = model.config.styles[i].clone();
        let w = &mut model.config.widgets[index];
        if look == Look::Island {
            style.apply_collapsed(w);
        } else {
            if w.placement.on_island() {
                style.apply_open(w);
            } else {
                style.apply(w);
            }
            w.design.preset = saved_key(&style.name);
        }
        let wid = w.id;
        // O lugar dela pode estar ocupado por outra ilha.
        model.config.settle_island(wid);
        *p.confirm = None;
        p.changed();
    }
    if let Some(i) = remove {
        let name = model.config.styles.remove(i).name;
        for w in &mut model.config.widgets {
            if w.design.preset == saved_key(&name) {
                w.design.preset = "custom".into();
            }
        }
        p.changed();
    }
    if model.config.styles.len() < MAX_STYLES {
        save_card(ui, p, model, index, look);
    }
}

/// Salvar o que está escolhido agora, com um nome.
fn save_card(ui: &mut Ui, p: &mut PageCtx, model: &mut Model, index: usize, look: Look) {
    let s = model.strings;
    let save = s.get("styles.save");
    let save_w = ui.st.body.measure(save, 500.0).0 + 32.0;
    let field_w = 200.0;
    let (_, c) = setting_card(
        ui,
        p,
        icon::SAVE,
        s.get("styles.save.title"),
        s.get("styles.save.desc"),
        field_w + 8.0 + save_w,
    );
    let y = c.y + (c.h - 32.0) / 2.0;
    let fallback = s.fmt(
        "styles.default_name",
        &[("n", &(model.config.styles.len() + 1).to_string())],
    );
    let typed = p
        .editor
        .style_name
        .clone()
        .unwrap_or_else(|| fallback.clone());
    if let Some(t) = ui.text_box(
        id("style.name"),
        Rect::new(c.x, y, field_w, 32.0),
        &typed,
        40,
    ) {
        p.editor.style_name = Some(t);
    }
    if !ui.button(
        id("style.save"),
        Rect::new(c.x + field_w + 8.0, y, save_w, 32.0),
        save,
        true,
    ) {
        return;
    }
    let name = p.editor.style_name.take().unwrap_or(fallback);
    let name = match name.trim() {
        "" => s.get("styles.title").to_string(),
        n => n.to_string(),
    };
    let style = SavedStyle::of(&name, &model.config.widgets[index]);
    // O mesmo nome substitui o anterior.
    match model.config.styles.iter().position(|x| x.name == name) {
        Some(k) => model.config.styles[k] = style,
        None => model.config.styles.push(style),
    }
    if look != Look::Island {
        model.config.widgets[index].design.preset = saved_key(&name);
    }
    *p.notice = Some(s.fmt("styles.saved", &[("name", &name)]));
    p.changed();
}
