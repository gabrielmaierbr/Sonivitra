//! Estilos prontos da ilha, com a miniatura de cada um.

use sonivitra_render::{Color, Frame, Rect, TextStyle};

use crate::settings::modules::heading::radio_mark;
use crate::settings::ui::{Ui, id};
use crate::settings::{Model, PageCtx, ui};

/// A ilha recolhida de um estilo, pequena, no meio de `r` (a borda de cima
/// de `r` faz o papel da borda da tela).
#[allow(clippy::too_many_arguments)]
pub(crate) fn island_thumb(
    frame: &Frame<'_>,
    caption: &TextStyle,
    accent: Color,
    levels: &[f32],
    isl: &sonivitra_storage::Island,
    palette: &sonivitra_widgets::palette::Palette,
    r: Rect,
    zoom: f32,
) {
    use sonivitra_widgets::island;
    let k = 0.85 * zoom;
    let (w, h) = if isl.bubble() {
        (28.0 * zoom, 28.0 * zoom)
    } else if isl.style == "roman" {
        (220.0 * k, 30.0 * zoom)
    } else if isl.tall() {
        (210.0 * k, 26.0 * zoom)
    } else {
        (150.0 * k, 7.0 * zoom)
    };
    let notch = isl.notch();
    let y = if notch { r.y } else { r.y + 10.0 };
    let rect = Rect::new(r.x + (r.w - w) / 2.0, y, w, h);
    let fill = palette.background;
    if notch && !isl.bubble() {
        island::paint_notch(frame, rect, (h * 0.45).min(14.0), r.y, false, fill);
    } else if !isl.bubble() {
        frame.fill_round_rect(rect, h / 2.0, fill);
    }
    let look = crate::modules::island_line::line_spectrum(isl, palette, accent);
    let c = island::Collapsed {
        rect,
        bubble: isl.bubble(),
        cover: isl.cover,
        spectrum: isl.spectrum,
        cover_right: isl.cover_right,
        spectrum_left: isl.spectrum_left,
        look,
        ring: isl.bubble_ring,
        cover_shape: isl.cover_shape_static(),
        cover_ring: isl.cover_ring,
        ring_look: isl.ring_look,
        cover_size: isl.cover_size,
        angle: 0.0,
    };
    let now = sonivitra_widgets::widget::NowPlaying::default();
    island::paint_collapsed(frame, palette, &now, levels, &c, fill, 1.0);
    if isl.tall() && isl.line_text {
        let t = island::live_text_rect(&c);
        if isl.style == "roman" {
            frame.text(
                "夜の街に光が灯る",
                caption,
                Rect::new(t.x, t.y + 1.0, t.w, 15.0),
                palette.lyrics,
            );
            frame.text(
                "yoru no machi ni hikari",
                caption,
                Rect::new(t.x, t.y + 14.0, t.w, 15.0),
                palette.secondary,
            );
        } else {
            // Um traço no lugar da letra.
            let lr = Rect::new(t.x, t.y + t.h / 2.0 - 2.0, t.w * 0.8, 4.0);
            frame.fill_round_rect(lr, 2.0, palette.secondary.with_alpha(0.5));
        }
    }
}

/// Estilos prontos da ilha (os do programa e os oficiais do catálogo):
/// formato, animação e desenho de uma vez.
pub(crate) fn island_styles(ui: &mut Ui, p: &mut PageCtx, model: &mut Model, index: usize) {
    use sonivitra_storage::portable::catalog;
    let s = model.strings;
    let cols = if p.w >= 640.0 { 3 } else { 2 };
    let gap = 8.0;
    let tile_w = (p.w - gap * (cols as f32 - 1.0)) / cols as f32;
    // Só a ilha recolhida, no alto de uma tela de exemplo (aberta, ela é o
    // widget, que tem a página dele).
    let preview_h = (tile_w * 0.36).clamp(84.0, 120.0);
    let label_h = 34.0;
    let tile_h = preview_h + label_h;
    let current = model.config.widgets[index].island.style.clone();
    for group in catalog::GROUPS {
        // Com o índice no catálogo (a prévia guardada de cada um).
        let entries: Vec<(usize, &catalog::Entry<_>)> = catalog::islands()
            .iter()
            .enumerate()
            .filter(|(_, e)| e.group == group)
            .collect();
        if entries.is_empty() {
            continue;
        }
        crate::settings::modules::heading::section(ui, p, s.get(&format!("catalog.group.{group}")));
        for (n, (n_all, entry)) in entries.iter().copied().enumerate() {
            // Identificador gravado na ilha e chave do nome traduzido.
            let name = catalog::full_key(entry.key);
            let key = format!("catalog.{}", entry.key);
            let (col, row) = (n % cols, n / cols);
            let tile = Rect::new(
                p.x + col as f32 * (tile_w + gap),
                p.y + row as f32 * (tile_h + gap),
                tile_w,
                tile_h,
            );
            let r = ui.interact(id(&key), tile, true);
            // Fora da parte rolada à vista, só a interação (o foco por
            // teclado rola até ele); desenhar as dezenas de prévias a cada
            // quadro deixava a página lenta.
            if ui.visible(tile) {
                let palette = crate::settings::preview::Previews::catalog_palette(
                    &entry.file.appearance,
                    true,
                )
                .with_island_black(entry.file.island.color == "black");
                ui.card(tile);
                if r.hovered {
                    ui.frame.fill_round_rect(tile, 6.0, ui.theme.subtle_hover);
                }
                if current == name {
                    ui.frame
                        .stroke_round_rect(ui::inset(tile, 1.0), 6.0, 2.0, ui.theme.accent);
                }
                // Recolhida: a linha, o notch ou a bolha, como o estilo deixa,
                // na tela de exemplo; a borda de cima dela faz o papel da borda
                // da tela (o notch passa dela e é cortado nela).
                let screen = Rect::new(tile.x + 8.0, tile.y + 8.0, tile.w - 16.0, preview_h - 8.0);
                let caption = &ui.st.caption_center;
                let accent = ui.theme.accent;
                let levels = p.previews.levels.clone();
                let isl = &entry.file.island;
                p.previews.cached(
                    p.graphics,
                    ui.frame,
                    (1, n_all),
                    &format!("{}", ui.theme.dark),
                    screen,
                    |f, r| {
                        crate::settings::modules::scenery::paint_scenery(f, r, 4.0);
                        let k = (r.w / 260.0).clamp(1.0, 1.4);
                        island_thumb(f, caption, accent, &levels, isl, &palette, r, k);
                    },
                );
                // Embaixo: a marca de opção e o nome.
                let ly = tile.bottom() - label_h - 4.0;
                radio_mark(ui, tile.x + 22.0, ly + label_h / 2.0, current == name);
                ui.text(
                    s.get(&key),
                    &ui.st.body,
                    Rect::new(tile.x + 40.0, ly, tile.w - 48.0, label_h),
                    ui.theme.text,
                );
                ui.focus_ring(r, tile, 6.0);
            }
            if r.clicked {
                let w = &mut model.config.widgets[index];
                apply_island_style(w, entry);
                let id = w.id;
                model.config.settle_island(id);
                p.changed();
            }
        }
        p.y += entries.len().div_ceil(cols) as f32 * (tile_h + gap) + 4.0;
    }
}

/// Aplica um estilo oficial de ilha: desenho, cores e ilha dele; o lugar
/// da bolha e o resto que o formato não leva continuam.
pub(crate) fn apply_island_style(
    w: &mut sonivitra_storage::WidgetConfig,
    e: &sonivitra_storage::portable::catalog::Entry<sonivitra_storage::portable::PortableIsland>,
) {
    let font = w.design.font.clone();
    let text_scale = w.design.text_scale;
    let opacity = w.design.opacity;
    w.design = e.file.design.clone();
    if w.design.font.is_empty() {
        w.design.font = font;
    }
    w.design.text_scale = text_scale;
    w.design.opacity = opacity;
    w.appearance = e.file.appearance.clone();
    w.island = crate::settings::import::merge_island(&w.island, e.file.island.clone());
    w.island.style = sonivitra_storage::portable::catalog::full_key(e.key);
}
