//! Estilos prontos da ilha, com a miniatura de cada um.

use sonivitra_render::Rect;

use crate::settings::modules::heading::{radio_mark, section};
use crate::settings::ui::{Ui, id};
use crate::settings::{Model, PageCtx, ui};

/// A ilha recolhida de um estilo, pequena, no meio de `r` (a borda de cima
/// de `r` faz o papel da borda da tela).
pub(crate) fn island_thumb(
    ui: &mut Ui,
    p: &PageCtx,
    isl: &sonivitra_storage::Island,
    palette: &sonivitra_widgets::palette::Palette,
    r: Rect,
) {
    use sonivitra_widgets::island;
    let k = 0.85;
    let (w, h) = if isl.bubble() {
        (28.0, 28.0)
    } else if isl.style == "roman" {
        (220.0 * k, 30.0)
    } else if isl.tall() {
        (210.0 * k, 26.0)
    } else {
        (150.0 * k, 7.0)
    };
    let notch = isl.notch();
    let y = if notch { r.y } else { r.y + 8.0 };
    let rect = Rect::new(r.x + (r.w - w) / 2.0, y, w, h);
    let fill = palette.background;
    if notch && !isl.bubble() {
        island::paint_notch(ui.frame, rect, (h * 0.45).min(14.0), r.y, false, fill);
    } else if !isl.bubble() {
        ui.frame.fill_round_rect(rect, h / 2.0, fill);
    }
    let look = crate::modules::island_line::line_spectrum(isl, palette, ui.theme.accent);
    let c = island::Collapsed {
        rect,
        bubble: isl.bubble(),
        cover: isl.cover,
        spectrum: isl.spectrum,
        look,
        ring: isl.bubble_ring,
        angle: 0.0,
    };
    let now = sonivitra_widgets::widget::NowPlaying::default();
    island::paint_collapsed(ui.frame, palette, &now, &p.previews.levels, &c, fill, 1.0);
    if isl.tall() && isl.line_text {
        let t = island::live_text_rect(rect, isl.cover, isl.spectrum.then_some(&look));
        if isl.style == "roman" {
            ui.text(
                "夜の街に光が灯る",
                &ui.st.caption_center,
                Rect::new(t.x, t.y + 1.0, t.w, 15.0),
                palette.lyrics,
            );
            ui.text(
                "yoru no machi ni hikari",
                &ui.st.caption_center,
                Rect::new(t.x, t.y + 14.0, t.w, 15.0),
                palette.secondary,
            );
        } else {
            // Um traço no lugar da letra.
            let lr = Rect::new(t.x, t.y + t.h / 2.0 - 2.0, t.w * 0.8, 4.0);
            ui.frame
                .fill_round_rect(lr, 2.0, palette.secondary.with_alpha(0.5));
        }
    }
}

/// Estilos prontos da ilha (os do programa e os oficiais do catálogo):
/// formato, animação e desenho de uma vez.
pub(crate) fn island_styles(ui: &mut Ui, p: &mut PageCtx, model: &mut Model, index: usize) {
    use sonivitra_storage::ISLAND_STYLES;
    use sonivitra_storage::portable::catalog;
    let s = model.strings;
    section(ui, p, s.get("island.styles"));
    let cols = if p.w >= 640.0 { 3 } else { 2 };
    let gap = 8.0;
    let tile_w = (p.w - gap * (cols as f32 - 1.0)) / cols as f32;
    // Em cima, como ela fica recolhida; embaixo, aberta.
    let band = 40.0;
    let preview_h = (tile_w * 0.42).clamp(70.0, 130.0) + band;
    let label_h = 34.0;
    let tile_h = preview_h + label_h;
    let current = model.config.widgets[index].island.style.clone();
    let black = sonivitra_widgets::palette::Palette::brand().with_island_black(true);
    let builtins = ISLAND_STYLES.len();
    let total = builtins + catalog::islands().len();
    for i in 0..total {
        let entry = i.checked_sub(builtins).map(|j| &catalog::islands()[j]);
        // Identificador gravado na ilha e chave do nome traduzido.
        let (name, key) = match entry {
            None => {
                let n = ISLAND_STYLES.get(i).copied().unwrap_or_default();
                (n.to_string(), format!("island.style.{n}"))
            }
            Some(e) => (catalog::full_key(e.key), format!("catalog.{}", e.key)),
        };
        let palette = match entry {
            None => black,
            Some(e) => {
                crate::settings::preview::Previews::catalog_palette(&e.file.appearance, true)
                    .with_island_black(e.file.island.color == "black")
            }
        };
        let (col, row) = (i % cols, i / cols);
        let tile = Rect::new(
            p.x + col as f32 * (tile_w + gap),
            p.y + row as f32 * (tile_h + gap),
            tile_w,
            tile_h,
        );
        let r = ui.interact(id(&key), tile, true);
        ui.card(tile);
        if r.hovered {
            ui.frame.fill_round_rect(tile, 6.0, ui.theme.subtle_hover);
        }
        if current == name {
            ui.frame
                .stroke_round_rect(ui::inset(tile, 1.0), 6.0, 2.0, ui.theme.accent);
        }
        let area = Rect::new(
            tile.x + 12.0,
            tile.y + 12.0,
            tile.w - 24.0,
            preview_h - 16.0,
        );
        // Recolhida: a linha, o notch ou a bolha, como o estilo deixa.
        let isl = match entry {
            Some(e) => e.file.island.clone(),
            None => {
                let mut isl = sonivitra_storage::Island::default();
                let _ = isl.apply_style(&name);
                isl
            }
        };
        // A borda de cima do cartão faz o papel da borda da tela; nada sai
        // dele (o notch passa da borda e é cortado nela).
        ui.frame.push_clip(tile);
        island_thumb(
            ui,
            p,
            &isl,
            &palette,
            Rect::new(tile.x, tile.y, tile.w, band),
        );
        ui.frame.pop_clip();
        let area = Rect::new(area.x, area.y + band - 4.0, area.w, area.h - band + 4.0);
        p.previews.set_lyrics_sample(s.get("preview.lyrics"));
        p.previews.draw(
            ui.frame,
            match entry {
                None => &p.previews.island[i],
                Some(_) => &p.previews.catalog_islands[i - builtins],
            },
            &palette,
            area,
            s.get("preview.title"),
            s.get("preview.artist"),
            1.0,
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
        if r.clicked
            && let Some(e) = entry
        {
            // Estilo oficial: desenho, cores e ilha dele; o lugar da bolha e
            // o resto que o formato não leva continuam.
            let w = &mut model.config.widgets[index];
            let font = w.design.font.clone();
            let text_scale = w.design.text_scale;
            w.design = e.file.design.clone();
            if w.design.font.is_empty() {
                w.design.font = font;
            }
            w.design.text_scale = text_scale;
            w.appearance = e.file.appearance.clone();
            w.island = crate::settings::import::merge_island(&w.island, e.file.island.clone());
            w.island.style = name.clone();
            p.changed();
        } else if r.clicked {
            let name = name.as_str();
            let w = &mut model.config.widgets[index];
            if let Some(mut design) = w.island.apply_style(name) {
                // Fonte e botões são escolha do usuário, não do estilo.
                design.font = w.design.font.clone();
                design.text_scale = w.design.text_scale;
                design.buttons.style = w.design.buttons.style.clone();
                design.buttons.size = w.design.buttons.size;
                design.sanitize();
                w.design = design;
                w.appearance.controls = sonivitra_storage::Island::style_controls(name).into();
                // Letra com romanização: liga o que ela precisa.
                if name == "roman" {
                    w.romanize = true;
                    let lyrics = &mut model.config.lyrics;
                    lyrics.enabled = true;
                    if lyrics.romanization == "off" {
                        lyrics.romanization = "both".into();
                    }
                }
                p.changed();
            }
        }
    }
    p.y += total.div_ceil(cols) as f32 * (tile_h + gap) + 4.0;
}
