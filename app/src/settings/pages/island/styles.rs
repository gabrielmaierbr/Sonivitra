//! Estilos prontos da ilha, com a miniatura de cada um.

use sonivitra_render::Rect;

use crate::settings::modules::heading::radio_mark;
use crate::settings::ui::{Ui, id};
use crate::settings::{Model, PageCtx, ui};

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
                ui.card(tile);
                if r.hovered {
                    ui.frame.fill_round_rect(tile, 6.0, ui.theme.subtle_hover);
                }
                if current == name {
                    ui.frame
                        .stroke_round_rect(ui::inset(tile, 1.0), 6.0, 2.0, ui.theme.accent);
                }
                // Recolhida: a linha, o notch ou a bolha, no lugar e no
                // formato que o estilo deixa; o quadro faz o papel da tela.
                let screen = Rect::new(tile.x + 8.0, tile.y + 8.0, tile.w - 16.0, preview_h - 8.0);
                p.previews.set_lyrics_sample(s.get("preview.lyrics"));
                // Com a fonte da ilha: o estilo não troca a dela.
                let mut design = entry.file.design.clone();
                design.font = model.config.widgets[index].design.font.clone();
                p.previews.draw_island_thumb(
                    p.graphics,
                    ui.frame,
                    (1, n_all),
                    &entry.file.island,
                    &design,
                    &entry.file.appearance,
                    screen,
                    crate::settings::modules::hero::accent_rgb(ui),
                    s.get("preview.title"),
                    s.get("preview.artist"),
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
    let look = crate::settings::saved::Look::Island;
    crate::settings::saved::saved_styles(ui, p, model, index, cols, preview_h, look);
}

type IslandEntry =
    sonivitra_storage::portable::catalog::Entry<sonivitra_storage::portable::PortableIsland>;

/// Aplica um estilo oficial na ilha recolhida, com as cores dele; o tema da
/// ilha aberta, o lugar da bolha e o que o formato não leva continuam.
pub(crate) fn apply_island_style(w: &mut sonivitra_storage::WidgetConfig, e: &IslandEntry) {
    w.island = crate::settings::import::merge_island(&w.island, e.file.island.clone());
    w.island.own = sonivitra_storage::LineColors::of(&e.file.appearance.custom);
    w.island.style = sonivitra_storage::portable::catalog::full_key(e.key);
}

/// Uma ilha nova nasce com o estilo inteiro: o da recolhida e o da aberta.
pub(crate) fn start_with(w: &mut sonivitra_storage::WidgetConfig, e: &IslandEntry) {
    w.design = e.file.design.clone();
    w.appearance = e.file.appearance.clone();
    apply_island_style(w, e);
}

#[cfg(test)]
mod tests {
    use super::*;
    use sonivitra_storage::portable::catalog;

    #[test]
    fn estilo_da_recolhida_nao_muda_a_aberta() {
        let mut w = sonivitra_storage::WidgetConfig::new(1, "Ilha", "");
        w.placement.surface = "island".into();
        start_with(&mut w, &catalog::islands()[0]);
        crate::settings::style::apply_catalog(&mut w, &catalog::widgets()[3]);
        let (design, appearance) = (w.design.clone(), w.appearance.clone());
        for e in catalog::islands() {
            apply_island_style(&mut w, e);
            assert_eq!(
                (&w.design, &w.appearance),
                (&design, &appearance),
                "{}",
                e.key
            );
            // As cores do estilo vão com a recolhida.
            assert_eq!(w.island.own.background, e.file.appearance.custom.background);
        }
        // E o contrário: outro tema na aberta não mexe na recolhida.
        let island = w.island.clone();
        for e in catalog::widgets() {
            crate::settings::style::apply_catalog(&mut w, e);
            assert_eq!(w.island, island, "{}", e.key);
        }
    }
}
