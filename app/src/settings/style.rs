//! Seção "Estilo" da página de um widget: galeria de presets com prévias,
//! ajustes guiados (capa, espectro, fundo, tamanho) e o cartão de
//! compartilhar presets.

use sonivitra_render::Rect;
use sonivitra_storage::design::{Design, MAX_SIZE, MIN_SIZE};

use super::modules::card::setting_card;
use super::modules::combo::combo_setting;
use super::modules::heading::{radio_mark, section};
use super::modules::slider::slider_setting;
use super::modules::toggle::toggle_setting;
use super::ui::{Ui, icon, id};
use super::{Model, Page, PageCtx, import};

/// Altura da faixa de nome embaixo de cada prévia da galeria.
const LABEL_H: f32 = 34.0;

/// Tudo do estilo numa página só (o widget aberto da ilha): estilos prontos,
/// editor e cada componente com o seu título.
pub(crate) fn section_style(ui: &mut Ui, p: &mut PageCtx, model: &mut Model, index: usize) {
    let s = model.strings;
    section(ui, p, s.get("section.style"));
    style_header(ui, p, model, index);
    section(ui, p, s.get("section.cover"));
    cover_settings(ui, p, model, index);
    section(ui, p, s.get("section.picture"));
    picture_settings(ui, p, model, index);
    section(ui, p, s.get("section.text"));
    text_settings(ui, p, model, index);
    section(ui, p, s.get("section.spectrum"));
    spectrum_settings(ui, p, model, index);
    section(ui, p, s.get("section.background"));
    background_settings(ui, p, model, index);
    size_setting(ui, p, model, index);
}

/// Estilos prontos e o editor avançado.
pub(crate) fn style_header(ui: &mut Ui, p: &mut PageCtx, model: &mut Model, index: usize) {
    let s = model.strings;
    // Os estilos prontos abrem numa página só deles (numa ilha, os do
    // widget aberto; os do jeito recolhido ficam na aba dela).
    crate::settings::pages::styles::styles_card(ui, p, model, index, false);

    // Editor avançado.
    let (_, c) = setting_card(
        ui,
        p,
        icon::EDIT,
        s.get("editor.title"),
        s.get("editor.desc"),
        120.0,
    );
    let r = Rect::new(c.x, c.y + (c.h - 32.0) / 2.0, 120.0, 32.0);
    if ui.button(id("editor.open"), r, s.get("editor.open"), true) {
        let wid = model.config.widgets[index].id;
        p.editor.back = Some(if model.config.widgets[index].placement.on_island() {
            Page::Widget(wid)
        } else {
            Page::Part(wid, crate::settings::Part::Style)
        });
        *p.target = Some(Page::Editor(wid));
    }
}

/// Capa: formato ou efeito, cores do efeito, girar e anel.
pub(crate) fn cover_settings(ui: &mut Ui, p: &mut PageCtx, model: &mut Model, index: usize) {
    let s = model.strings;
    let d = &model.config.widgets[index].design;
    // Formatos de sempre, os efeitos dos componentes (máscaras, guardadas
    // em `effects` com as cores delas) e, por último, esconder.
    let shapes = ["rounded", "square", "circle"];
    let effects = sonivitra_storage::effects::COVER;
    let hidden = shapes.len() + effects.len();
    let fx = d
        .effects
        .cover
        .as_ref()
        .and_then(|e| effects.iter().position(|(k, _, _)| *k == e.style));
    let sel = if !d.cover.visible {
        hidden
    } else if let Some(i) = fx {
        shapes.len() + i
    } else {
        shapes.iter().position(|v| *v == d.cover.shape).unwrap_or(0)
    };
    let mut options = labels(s, &["cover.rounded", "cover.square", "cover.circle"]);
    options.extend(
        effects
            .iter()
            .map(|(k, _, _)| s.get(&format!("fx_cover.{k}")).to_string()),
    );
    options.push(s.get("cover.hidden").to_string());
    if let Some(i) = combo_setting(
        ui,
        p,
        "cover",
        icon::PHOTO,
        s.get("cover.title"),
        "",
        &options,
        sel,
    ) {
        edit(model, index, |d| {
            d.cover.visible = i != hidden;
            if i < shapes.len() {
                d.cover.shape = shapes[i].into();
                d.effects.cover = None;
            } else if i < hidden {
                d.effects.cover =
                    sonivitra_storage::effects::Effect::cover(effects[i - shapes.len()].0);
            }
        });
        p.changed();
    }
    let fx = model.config.widgets[index].design.effects.cover.clone();
    if let Some(e) = crate::settings::modules::color::fx_colors(
        ui,
        p,
        s,
        "fx.cover",
        fx.as_ref(),
        &sonivitra_storage::effects::COVER,
    ) {
        edit(model, index, |d| d.effects.cover = Some(e));
        p.changed();
    }

    let d = &model.config.widgets[index].design;
    if d.cover.visible
        && let Some(v) = toggle_setting(
            ui,
            p,
            "cover_spin",
            icon::SYNC,
            s.get("cover.spin"),
            s.get("cover.spin.desc"),
            d.cover.spin,
        )
    {
        edit(model, index, |d| d.cover.spin = v);
        p.changed();
    }
    let d = &model.config.widgets[index].design;
    if d.cover.visible
        && d.round_cover()
        && let Some(v) = toggle_setting(
            ui,
            p,
            "cover_ring",
            icon::AUDIO,
            s.get("cover.ring"),
            s.get("cover.ring.desc"),
            d.cover.ring,
        )
    {
        edit(model, index, |d| d.cover.ring = v);
        p.changed();
    }
}

/// Fonte e tamanho dos textos.
pub(crate) fn text_settings(ui: &mut Ui, p: &mut PageCtx, model: &mut Model, index: usize) {
    let s = model.strings;
    static FONTS: std::sync::OnceLock<Vec<String>> = std::sync::OnceLock::new();
    let fonts = FONTS.get_or_init(|| p.graphics.font_families());
    let current = model.config.widgets[index].design.font.clone();
    let mut options = vec![s.get("font.default").to_string()];
    options.extend(fonts.iter().cloned());
    let sel = fonts
        .iter()
        .position(|f| f.eq_ignore_ascii_case(&current))
        .map_or(0, |i| i + 1);
    if let Some(i) = combo_setting(
        ui,
        p,
        "font",
        icon::FONT,
        s.get("font.title"),
        s.get("font.desc"),
        &options,
        sel,
    ) {
        let font = if i == 0 {
            String::new()
        } else {
            fonts[i - 1].clone()
        };
        edit(model, index, |d| d.font = font);
        p.changed();
    }
    // Tamanho dos textos: 60% a 160%, de 5 em 5. É escolha do usuário (como
    // a fonte): não tira o desenho da lista.
    let (lo, hi) = sonivitra_storage::design::TEXT_SCALE;
    let ts = model.config.widgets[index].design.text_scale;
    let label = format!("{:.0}%", ts * 100.0);
    if let Some(v) = slider_setting(
        ui,
        p,
        "text_scale",
        icon::FONT,
        s.get("text_scale.title"),
        &label,
        (ts - lo) / (hi - lo),
        0.05 / (hi - lo),
    ) {
        let v = ((lo + v * (hi - lo)) * 20.0).round() / 20.0;
        model.config.widgets[index].design.text_scale = v;
        p.changed();
    }
}

/// Espectro: estilo, barras, sensibilidade e ordem.
pub(crate) fn spectrum_settings(ui: &mut Ui, p: &mut PageCtx, model: &mut Model, index: usize) {
    let s = model.strings;
    let d = &model.config.widgets[index].design;
    let styles = [
        "bars", "mirrored", "curve", "blocks", "dots", "wave", "line", "hidden",
    ];
    let sel = if d.spectrum.visible {
        styles
            .iter()
            .position(|v| *v == d.spectrum.style)
            .unwrap_or(0)
    } else {
        styles.len() - 1
    };
    let options = labels(
        s,
        &[
            "spectrum.bars",
            "spectrum.mirrored",
            "spectrum.curve",
            "spectrum.blocks",
            "spectrum.dots",
            "spectrum.wave",
            "spectrum.line",
            "spectrum.hidden",
        ],
    );
    if let Some(i) = combo_setting(
        ui,
        p,
        "spectrum",
        icon::AUDIO,
        s.get("spectrum.title"),
        "",
        &options,
        sel,
    ) {
        edit(model, index, |d| {
            let hidden = i == styles.len() - 1;
            d.spectrum.visible = !hidden;
            if !hidden {
                d.spectrum.style = styles[i].into();
            }
        });
        p.changed();
    }
    let d = &model.config.widgets[index].design;
    if d.spectrum.visible {
        const BANDS: [u32; 8] = [12, 16, 24, 32, 48, 64, 96, 128];
        let options: Vec<String> = BANDS
            .iter()
            .map(|n| s.fmt("bands.value", &[("n", &n.to_string())]))
            .collect();
        let sel = BANDS
            .iter()
            .position(|&n| n == d.spectrum.bands)
            .unwrap_or_else(|| {
                BANDS
                    .iter()
                    .position(|&n| n >= d.spectrum.bands)
                    .unwrap_or(BANDS.len() - 1)
            });
        if let Some(i) = combo_setting(
            ui,
            p,
            "bands",
            icon::BARS,
            s.get("bands.title"),
            "",
            &options,
            sel,
        ) {
            edit(model, index, |d| d.spectrum.bands = BANDS[i]);
            p.changed();
        }
        let d = &model.config.widgets[index].design;
        if d.spectrum.style == "bars"
            && let Some(v) = toggle_setting(
                ui,
                p,
                "peaks",
                icon::PEAK,
                s.get("peaks.title"),
                s.get("peaks.desc"),
                d.spectrum.peaks,
            )
        {
            edit(model, index, |d| d.spectrum.peaks = v);
            p.changed();
        }
        // Sensibilidade: 25% a 300%, de 5 em 5.
        let (lo, hi) = (0.25f32, 3.0f32);
        let sens = model.config.widgets[index].design.spectrum.sensitivity;
        let label = format!("{:.0}%", sens * 100.0);
        if let Some(v) = slider_setting(
            ui,
            p,
            "sensitivity",
            icon::BARS,
            s.get("sensitivity.title"),
            &label,
            (sens - lo) / (hi - lo),
            0.05 / (hi - lo),
        ) {
            let v = ((lo + v * (hi - lo)) * 20.0).round() / 20.0;
            edit(model, index, |d| d.spectrum.sensitivity = v);
            p.changed();
        }
        let orders = ["low-high", "high-low", "low-center"];
        let options = labels(s, &["bars.low_high", "bars.high_low", "bars.low_center"]);
        let sel = orders
            .iter()
            .position(|o| *o == model.config.widgets[index].appearance.bar_order)
            .unwrap_or(0);
        if let Some(i) = combo_setting(
            ui,
            p,
            "bars",
            icon::AUDIO,
            s.get("bars.title"),
            "",
            &options,
            sel,
        ) {
            model.config.widgets[index].appearance.bar_order = orders[i].into();
            p.changed();
        }
    }
}

/// Tamanho: o widget inteiro, nas mesmas proporções.
pub(crate) fn size_setting(ui: &mut Ui, p: &mut PageCtx, model: &mut Model, index: usize) {
    let s = model.strings;
    let d = &model.config.widgets[index].design;
    let size = s.fmt(
        "size.desc",
        &[
            ("w", &format!("{:.0}", d.size[0])),
            ("h", &format!("{:.0}", d.size[1])),
        ],
    );
    let (_, c) = setting_card(ui, p, icon::RESIZE, s.get("size.title"), &size, 248.0);
    let y = c.y + (c.h - 32.0) / 2.0;
    let smaller = Rect::new(c.x, y, 120.0, 32.0);
    let larger = Rect::new(c.x + 128.0, y, 120.0, 32.0);
    if ui.button(id("size.smaller"), smaller, s.get("size.smaller"), false)
        && scale(model, index, 0.9)
    {
        p.changed();
    }
    if ui.button(id("size.larger"), larger, s.get("size.larger"), false) && scale(model, index, 1.1)
    {
        p.changed();
    }
}

/// Opacidade, formato, cantos, além das bordas e desfoque do fundo (na
/// aparência do widget e no editor, com o fundo selecionado).
pub(crate) fn background_settings(ui: &mut Ui, p: &mut PageCtx, model: &mut Model, index: usize) {
    let s = model.strings;
    let opacity = model.config.widgets[index].design.background.opacity;
    let label = format!("{:.0}%", opacity * 100.0);
    if let Some(v) = slider_setting(
        ui,
        p,
        "background",
        icon::BACKGROUND,
        s.get("background.title"),
        &label,
        opacity,
        0.01,
    ) {
        edit(model, index, |d| {
            d.background.opacity = (v * 100.0).round() / 100.0
        });
        p.changed();
    }
    let shapes = sonivitra_storage::design::Background::SHAPES;
    let keys: Vec<String> = shapes.iter().map(|k| format!("shape.{k}")).collect();
    let options: Vec<String> = keys.iter().map(|k| s.get(k).to_string()).collect();
    let current = &model.config.widgets[index].design.background.shape;
    let sel = shapes.iter().position(|k| k == current).unwrap_or(0);
    if let Some(i) = combo_setting(
        ui,
        p,
        "bg_shape",
        icon::BACKGROUND,
        s.get("shape.title"),
        s.get("shape.desc"),
        &options,
        sel,
    ) {
        edit(model, index, |d| d.background.shape = shapes[i].into());
        p.changed();
    }
    // Cantos: no retângulo e nos cantos pequenos da folha. Com o fundo
    // desfocado o Windows fixa 8 px; mexer no slider desliga o desfoque.
    let bg = &model.config.widgets[index].design.background;
    if matches!(bg.shape.as_str(), "rounded" | "leaf") {
        let radius = if bg.blur {
            8.0
        } else {
            bg.radius.clamp(0.0, 64.0)
        };
        let label = format!("{radius:.0} px");
        if let Some(v) = slider_setting(
            ui,
            p,
            "bg_radius",
            icon::BACKGROUND,
            s.get("radius.title"),
            &label,
            radius / 64.0,
            1.0 / 64.0,
        ) {
            edit(model, index, |d| {
                d.background.radius = (v * 64.0).round();
                d.background.blur = false;
            });
            p.changed();
        }
    }
    // Borda e sombra (a barra não tem: ela parece parte da barra).
    if !model.config.widgets[index].placement.on_taskbar() {
        let bg = model.config.widgets[index].design.background.clone();
        let (lo, hi) = sonivitra_storage::design::BORDER_WIDTH;
        if let Some(v) = crate::settings::modules::number::number_setting(
            ui,
            p,
            "bg_border",
            icon::SHAPE,
            s.get("border.width"),
            &format!("{:.0} px", bg.border_width),
            bg.border_width,
            (lo, hi),
            1.0,
        ) {
            edit(model, index, |d| d.background.border_width = v.round());
            p.changed();
        }
        if bg.border_width > 0.0 {
            if let Some(v) = crate::settings::modules::color::color_setting(
                ui,
                p,
                s,
                "bg_border_color",
                s.get("border.color"),
                &bg.border_color,
            ) {
                edit(model, index, |d| d.background.border_color = v);
                p.changed();
            }
            let label = format!("{:.0}%", bg.border_opacity * 100.0);
            if let Some(v) = slider_setting(
                ui,
                p,
                "bg_border_opacity",
                icon::SHAPE,
                s.get("border.opacity"),
                &label,
                bg.border_opacity,
                0.01,
            ) {
                edit(model, index, |d| {
                    d.background.border_opacity = (v * 100.0).round() / 100.0
                });
                p.changed();
            }
        }
        let label = if bg.shadow > 0.0 {
            format!("{:.0}%", bg.shadow * 100.0)
        } else {
            s.get("shadow.off").to_string()
        };
        if let Some(v) = slider_setting(
            ui,
            p,
            "bg_shadow",
            icon::BACKGROUND,
            s.get("shadow.title"),
            &label,
            bg.shadow,
            0.05,
        ) {
            edit(model, index, |d| {
                d.background.shadow = (v * 20.0).round() / 20.0;
                // A sombra usa a margem, que o desfoque do Windows ocuparia.
                if d.background.shadow > 0.0 {
                    d.background.blur = false;
                }
            });
            p.changed();
        }
    }
    // O desfoque do Windows ocuparia a margem toda: um ou outro.
    let d = &model.config.widgets[index].design;
    let overflow = d.overflow;
    let desc = if d.background.blur {
        "overflow.blur"
    } else {
        "overflow.desc"
    };
    if !model.config.widgets[index].placement.on_taskbar()
        && let Some(v) = toggle_setting(
            ui,
            p,
            "overflow",
            icon::AUDIO,
            s.get("overflow.title"),
            s.get(desc),
            overflow,
        )
    {
        edit(model, index, |d| {
            d.overflow = v;
            if v {
                d.background.blur = false;
            }
        });
        p.changed();
    }
    // O acrílico do Windows é retangular: só com o formato de sempre. A
    // ilha não tem: ela abre e fecha mudando de forma.
    let island = model.config.widgets[index].placement.surface == "island";
    let bg = &model.config.widgets[index].design.background;
    let blur = bg.blur;
    if !bg.shaped()
        && !island
        && let Some(v) = toggle_setting(
            ui,
            p,
            "blur",
            icon::BACKGROUND,
            s.get("blur.title"),
            "",
            blur,
        )
    {
        edit(model, index, |d| {
            d.background.blur = v;
            if v {
                d.overflow = false;
                d.background.shadow = 0.0;
            }
        });
        p.changed();
    }
}

fn labels(s: &crate::i18n::Strings, keys: &[&str]) -> Vec<String> {
    keys.iter().map(|k| s.get(k).to_string()).collect()
}

/// Ajuste guiado: altera o desenho e o marca como personalizado.
/// Imagem ou GIF do computador, como mais um elemento do widget.
pub(crate) fn picture_settings(ui: &mut Ui, p: &mut PageCtx, model: &mut Model, index: usize) {
    let s = model.strings;
    let pic = model.config.widgets[index].design.picture.clone();
    let has = !pic.file.is_empty();
    let (choose, remove) = (s.get("picture.choose"), s.get("picture.remove"));
    let bw = |ui: &Ui, t: &str| ui.st.body.measure(t, 500.0).0 + 32.0;
    let cw = bw(ui, choose);
    let rw = if has { bw(ui, remove) } else { 0.0 };
    let control = cw + if has { rw + 8.0 } else { 0.0 };
    let desc = if has {
        s.get("picture.chosen")
    } else {
        s.get("picture.desc")
    };
    let (_, c) = setting_card(ui, p, icon::PICTURE, s.get("picture.title"), desc, control);
    let y = c.y + (c.h - 32.0) / 2.0;
    if ui.button(
        id("picture.choose"),
        Rect::new(c.x, y, cw, 32.0),
        choose,
        !has,
    ) && let Some(path) =
        super::files::open_image(p.hwnd, s.get("picture.choose"), s.get("picture.kind"))
    {
        match sonivitra_storage::import_picture(&path) {
            Ok(name) => {
                edit(model, index, |d| {
                    d.picture.file = name;
                    d.picture.visible = true;
                });
                p.changed();
            }
            Err(e) => {
                eprintln!("imagem não copiada: {e}");
                *p.notice = Some(s.get("picture.error").to_string());
            }
        }
    }
    if has
        && ui.button(
            id("picture.remove"),
            Rect::new(c.x + cw + 8.0, y, rw, 32.0),
            remove,
            false,
        )
    {
        edit(model, index, |d| {
            d.picture.file.clear();
            d.picture.visible = false;
        });
        p.changed();
    }
    if !has {
        return;
    }
    if let Some(v) = toggle_setting(
        ui,
        p,
        "picture.visible",
        icon::VIEW,
        s.get("picture.show"),
        "",
        pic.visible,
    ) {
        edit(model, index, |d| d.picture.visible = v);
        p.changed();
    }
    let fits = ["contain", "cover"];
    let options = labels(s, &["picture.contain", "picture.cover"]);
    let sel = fits.iter().position(|f| *f == pic.fit).unwrap_or(0);
    if let Some(i) = combo_setting(
        ui,
        p,
        "picture.fit",
        icon::RESIZE,
        s.get("picture.fit"),
        "",
        &options,
        sel,
    ) {
        edit(model, index, |d| d.picture.fit = fits[i].into());
        p.changed();
    }
}

fn edit(model: &mut Model, index: usize, f: impl FnOnce(&mut Design)) {
    let d = &mut model.config.widgets[index].design;
    f(d);
    d.preset = "custom".into();
}

/// Aumenta ou diminui tudo na mesma proporção; `false` se passaria dos limites.
fn scale(model: &mut Model, index: usize, k: f32) -> bool {
    let d = &model.config.widgets[index].design;
    let [w, h] = d.size;
    if (w * k).max(h * k) > MAX_SIZE || (w * k).min(h * k) < MIN_SIZE {
        return false;
    }
    edit(model, index, |d| scale_design(d, k));
    true
}

pub(super) fn scale_design(d: &mut Design, k: f32) {
    d.size = [d.size[0] * k, d.size[1] * k];
    for part in sonivitra_storage::PartId::ALL {
        for v in d.rect_mut(part).iter_mut() {
            *v *= k;
        }
    }
    d.background.radius *= k;
    d.cover.radius *= k;
    d.title.size *= k;
    d.artist.size *= k;
    d.spectrum.gap *= k;
    d.sanitize();
}

/// Galeria: uma prévia por estilo pronto do catálogo, por grupo; o atual
/// fica destacado.
pub(super) fn gallery(ui: &mut Ui, p: &mut PageCtx, model: &mut Model, index: usize) {
    use sonivitra_storage::portable::catalog;
    let s = model.strings;
    let cols = if p.w >= 640.0 { 4 } else { 2 };
    let gap = 8.0;
    let tile_w = (p.w - gap * (cols as f32 - 1.0)) / cols as f32;
    let preview_h = (tile_w * 0.62).clamp(90.0, 170.0);
    let tile_h = preview_h + LABEL_H;
    let current = model.config.widgets[index].design.preset.clone();
    for group in catalog::GROUPS {
        let entries: Vec<usize> = (0..catalog::widgets().len())
            .filter(|&j| catalog::widgets()[j].group == group)
            .collect();
        if entries.is_empty() {
            continue;
        }
        section(ui, p, s.get(&format!("catalog.group.{group}")));
        for (n, &j) in entries.iter().enumerate() {
            let entry = &catalog::widgets()[j];
            let (col, row) = (n % cols, n / cols);
            let tile = Rect::new(
                p.x + col as f32 * (tile_w + gap),
                p.y + row as f32 * (tile_h + gap),
                tile_w,
                tile_h,
            );
            // Identificador gravado no desenho e chave do nome traduzido.
            let preset = catalog::full_key(entry.key);
            let key = format!("catalog.{}", entry.key);
            let r = ui.interact(id(&key), tile, true);
            ui.card(tile);
            if r.hovered {
                ui.frame.fill_round_rect(tile, 6.0, ui.theme.subtle_hover);
            }
            let selected = current == preset;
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
            p.previews.set_lyrics_sample(s.get("preview.lyrics"));
            let tile_palette =
                super::preview::Previews::catalog_palette(&entry.file.appearance, ui.theme.dark);
            p.previews.draw(
                ui.frame,
                &p.previews.catalog_widgets[j],
                &tile_palette,
                area,
                s.get("preview.title"),
                s.get("preview.artist"),
                1.0,
            );
            let confirming = p.confirm.as_deref() == Some(key.as_str());
            let label = if confirming {
                s.get("preset.replace").to_string()
            } else {
                s.get(&key).to_string()
            };
            let color = if confirming {
                ui.theme.accent
            } else {
                ui.theme.text
            };
            let ly = tile.bottom() - LABEL_H - 4.0;
            radio_mark(ui, tile.x + 22.0, ly + LABEL_H / 2.0, selected);
            ui.text(
                &label,
                &ui.st.body,
                Rect::new(tile.x + 40.0, ly, tile.w - 48.0, LABEL_H),
                color,
            );
            ui.focus_ring(r, tile, 6.0);
            if r.clicked && !selected {
                // Um desenho editado só é trocado depois de confirmar.
                if current == "custom" && !confirming {
                    *p.confirm = Some(key.clone());
                } else {
                    apply_catalog(&mut model.config.widgets[index], entry);
                    *p.confirm = None;
                    p.changed();
                }
            }
        }
        p.y += entries.len().div_ceil(cols) as f32 * (tile_h + gap) + 4.0;
    }
    saved_styles(ui, p, model, index, cols, tile_w, preview_h);
}

/// Aplica um estilo oficial do catálogo: desenho e cores dele (é um visual
/// completo); a fonte do usuário fica se o estilo não escolhe uma.
pub(crate) fn apply_catalog(
    w: &mut sonivitra_storage::WidgetConfig,
    entry: &sonivitra_storage::portable::catalog::Entry<
        sonivitra_storage::portable::PortableWidget,
    >,
) {
    let font = w.design.font.clone();
    let text_scale = w.design.text_scale;
    w.design = entry.file.design.clone();
    if w.design.font.is_empty() {
        w.design.font = font;
    }
    w.design.text_scale = text_scale;
    w.design.preset = sonivitra_storage::portable::catalog::full_key(entry.key);
    w.appearance = entry.file.appearance.clone();
}

/// Nome do preset de um estilo salvo (marca o desenho aplicado).
fn saved_key(name: &str) -> String {
    format!("saved:{name}")
}

/// "Meus estilos": os salvos pelo usuário, com prévia, aplicar e apagar, e o
/// cartão para salvar o estilo atual.
fn saved_styles(
    ui: &mut Ui,
    p: &mut PageCtx,
    model: &mut Model,
    index: usize,
    cols: usize,
    tile_w: f32,
    preview_h: f32,
) {
    use sonivitra_storage::{MAX_STYLES, SavedStyle};
    let s = model.strings;
    let gap = 8.0;
    let tile_h = preview_h + LABEL_H;
    ui.text(
        s.get("styles.title"),
        &ui.st.body_strong,
        Rect::new(p.x, p.y + 4.0, p.w, 24.0 * ui.st.k),
        ui.theme.text,
    );
    p.y += 24.0 * ui.st.k + 8.0;
    let current = model.config.widgets[index].design.preset.clone();
    let mut remove = None;
    let mut apply = None;
    let count = model.config.styles.len();
    for i in 0..count {
        let (col, row) = (i % cols, i / cols);
        let tile = Rect::new(
            p.x + col as f32 * (tile_w + gap),
            p.y + row as f32 * (tile_h + gap),
            tile_w,
            tile_h,
        );
        let style = model.config.styles[i].clone();
        let key = format!("style.{i}");
        let r = ui.interact(id(&key), tile, true);
        ui.card(tile);
        if r.hovered {
            ui.frame.fill_round_rect(tile, 6.0, ui.theme.subtle_hover);
        }
        let selected = current == saved_key(&style.name);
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
        let palette =
            sonivitra_widgets::palette::Palette::brand().with_custom(&style.appearance.custom);
        let (title, artist) = (s.get("preview.title"), s.get("preview.artist"));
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
    if count > 0 {
        p.y += count.div_ceil(cols) as f32 * (tile_h + gap) + 4.0;
    }
    if let Some(i) = apply {
        let st = model.config.styles[i].clone();
        let w = &mut model.config.widgets[index];
        w.design = st.design;
        w.design.preset = saved_key(&st.name);
        w.appearance = st.appearance;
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

    // Salvar o estilo atual com um nome.
    if model.config.styles.len() < MAX_STYLES {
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
        if ui.button(
            id("style.save"),
            Rect::new(c.x + field_w + 8.0, y, save_w, 32.0),
            save,
            true,
        ) {
            let name = p.editor.style_name.take().unwrap_or(fallback);
            let name = name.trim().to_string();
            let w = &model.config.widgets[index];
            let mut design = w.design.clone();
            design.preset = "custom".into();
            let style = SavedStyle {
                name: name.clone(),
                design,
                appearance: w.appearance.clone(),
            };
            // O mesmo nome substitui o anterior.
            match model.config.styles.iter().position(|x| x.name == name) {
                Some(k) => model.config.styles[k] = style,
                None => model.config.styles.push(style),
            }
            model.config.widgets[index].design.preset = saved_key(&name);
            *p.notice = Some(s.fmt("styles.saved", &[("name", &name)]));
            p.changed();
        }
    }
}

/// Compartilhar o estilo do widget: exportar para um arquivo ou importar um
/// (que aparece na prévia antes de valer). Fica por último na página, como
/// na ilha; o widget da ilha não tem, porque a ilha exporta tudo junto.
pub(super) fn share_card(ui: &mut Ui, p: &mut PageCtx, model: &mut Model, index: usize) {
    let s = model.strings;
    let wid = model.config.widgets[index].id;
    let waiting = import::pending_for(p, wid).map(|x| import::pending_notice(s, x));
    let desc = waiting
        .clone()
        .or_else(|| p.notice.clone())
        .unwrap_or_else(|| s.get("share.desc").to_string());
    let (_, c) = setting_card(ui, p, icon::SHARE, s.get("share.title"), &desc, 248.0);
    let y = c.y + (c.h - 32.0) / 2.0;
    if waiting.is_some() {
        import::pending_buttons(ui, p, model, index, y, c.x);
    } else if ui.button(
        id("share.export"),
        Rect::new(c.x, y, 120.0, 32.0),
        s.get("share.export"),
        false,
    ) {
        let w = &model.config.widgets[index];
        if let Some(path) = super::files::save_style(
            p.hwnd,
            s.get("share.export"),
            s.get("share.kind"),
            &import::file_name(&w.name),
            None,
        ) {
            *p.notice = Some(import::export(s, &path, w, import::Target::Widget));
        }
    }
    if waiting.is_none()
        && ui.button(
            id("share.import"),
            Rect::new(c.x + 128.0, y, 120.0, 32.0),
            s.get("share.import"),
            false,
        )
        && let Some(path) = super::files::open_style(
            p.hwnd,
            s.get("share.import"),
            s.get("share.kind"),
            "*.sonivitra-preset",
            None,
        )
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
