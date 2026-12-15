//! Seção "Estilo" da página de um widget: galeria de presets com prévias,
//! ajustes guiados (capa, espectro, fundo, tamanho) e compartilhar presets.

use sonivitra_render::Rect;
use sonivitra_storage::design::{Design, MAX_SIZE, MIN_SIZE, PRESETS};

use super::modules::card::setting_card;
use super::modules::combo::combo_setting;
use super::modules::heading::{radio_mark, section};
use super::modules::slider::slider_setting;
use super::modules::toggle::toggle_setting;
use super::ui::{Ui, icon, id};
use super::{Model, Page, PageCtx};

/// Altura da faixa de nome embaixo de cada prévia da galeria.
const LABEL_H: f32 = 34.0;

pub(super) fn section_style(ui: &mut Ui, p: &mut PageCtx, model: &mut Model, index: usize) {
    let s = model.strings;
    section(ui, p, s.get("section.style"));
    gallery(ui, p, model, index);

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
        p.editor.back = Some(Page::Widget(wid));
        *p.target = Some(Page::Editor(wid));
    }

    // Compartilhar.
    let desc = p
        .notice
        .clone()
        .unwrap_or_else(|| s.get("share.desc").to_string());
    let (_, c) = setting_card(ui, p, icon::SHARE, s.get("share.title"), &desc, 248.0);
    let y = c.y + (c.h - 32.0) / 2.0;
    if ui.button(
        id("share.export"),
        Rect::new(c.x, y, 120.0, 32.0),
        s.get("share.export"),
        false,
    ) {
        *p.notice = export(p, model, index);
    }
    if ui.button(
        id("share.import"),
        Rect::new(c.x + 128.0, y, 120.0, 32.0),
        s.get("share.import"),
        false,
    ) {
        let (notice, changed) = import(p, model, index);
        *p.notice = notice;
        if changed {
            p.changed();
        }
    }

    // Capa.
    section(ui, p, s.get("section.cover"));
    let d = &model.config.widgets[index].design;
    let shapes = ["rounded", "square", "circle", "hidden"];
    let sel = if d.cover.visible {
        shapes.iter().position(|v| *v == d.cover.shape).unwrap_or(0)
    } else {
        3
    };
    let options = labels(
        s,
        &[
            "cover.rounded",
            "cover.square",
            "cover.circle",
            "cover.hidden",
        ],
    );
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
            d.cover.visible = i != 3;
            if i != 3 {
                d.cover.shape = shapes[i].into();
            }
        });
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
        && d.cover.shape == "circle"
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

    picture_section(ui, p, model, index);

    // Fonte dos textos do widget.
    section(ui, p, s.get("section.text"));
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

    // Espectro.
    section(ui, p, s.get("section.spectrum"));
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
        let orders = ["low-high", "high-low"];
        let options = labels(s, &["bars.low_high", "bars.high_low"]);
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

    // Fundo.
    section(ui, p, s.get("section.background"));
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
            }
        });
        p.changed();
    }

    // Tamanho: o widget inteiro, nas mesmas proporções.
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

fn labels(s: &crate::i18n::Strings, keys: &[&str]) -> Vec<String> {
    keys.iter().map(|k| s.get(k).to_string()).collect()
}

/// Ajuste guiado: altera o desenho e o marca como personalizado.
/// Imagem ou GIF do computador, como mais um elemento do widget.
fn picture_section(ui: &mut Ui, p: &mut PageCtx, model: &mut Model, index: usize) {
    let s = model.strings;
    section(ui, p, s.get("section.picture"));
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

/// Galeria: uma prévia por preset; o atual fica destacado.
fn gallery(ui: &mut Ui, p: &mut PageCtx, model: &mut Model, index: usize) {
    let s = model.strings;
    let cols = if p.w >= 640.0 { 4 } else { 2 };
    let gap = 8.0;
    let tile_w = (p.w - gap * (cols as f32 - 1.0)) / cols as f32;
    let preview_h = (tile_w * 0.62).clamp(90.0, 170.0);
    let tile_h = preview_h + LABEL_H;
    let current = model.config.widgets[index].design.preset.clone();
    // As prévias no tema da central (no claro, as escuras ficariam apagadas
    // sobre o cartão branco).
    let palette = if ui.theme.dark {
        sonivitra_widgets::palette::Palette::brand()
    } else {
        sonivitra_widgets::palette::Palette::brand().light()
    };
    for (i, name) in PRESETS.iter().enumerate() {
        let (col, row) = (i % cols, i / cols);
        let tile = Rect::new(
            p.x + col as f32 * (tile_w + gap),
            p.y + row as f32 * (tile_h + gap),
            tile_w,
            tile_h,
        );
        let key = format!("preset.{name}");
        let r = ui.interact(id(&key), tile, true);
        ui.card(tile);
        if r.hovered {
            ui.frame.fill_round_rect(tile, 6.0, ui.theme.subtle_hover);
        }
        let selected = current == *name;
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
        p.previews.draw(
            ui.frame,
            &p.previews.presets[i],
            &palette,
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
                let w = &mut model.config.widgets[index];
                // A fonte é escolha do usuário, não do preset.
                let font = w.design.font.clone();
                let (style, size) = (w.design.buttons.style.clone(), w.design.buttons.size);
                w.design = Design::preset(name).unwrap_or_default();
                w.design.font = font;
                // O estilo dos botões também: vale para qualquer preset.
                w.design.buttons.style = style;
                w.design.buttons.size = size;
                // No Letras a capa é pequena: os botões vão para o canto.
                if *name == "lyrics" && w.appearance.controls == "cover" {
                    w.appearance.controls = "hover".into();
                }
                // Player, Letra e romanização e Fluent: os botões sobre a
                // capa, aparecendo com o mouse em cima dela.
                if matches!(*name, "player" | "roman" | "fluent") {
                    w.appearance.controls = "cover".into();
                }
                *p.confirm = None;
                p.changed();
            }
        }
    }
    let rows = PRESETS.len().div_ceil(cols);
    p.y += rows as f32 * (tile_h + gap) + 4.0;
    saved_styles(ui, p, model, index, cols, tile_w, preview_h);
}

/// Exporta o desenho e as cores do widget; devolve o aviso a mostrar.
fn export(p: &mut PageCtx, model: &Model, index: usize) -> Option<String> {
    let s = model.strings;
    let w = &model.config.widgets[index];
    let file_name: String = w
        .name
        .chars()
        .map(|c| {
            if c.is_alphanumeric() || c == ' ' || c == '-' {
                c
            } else {
                '_'
            }
        })
        .collect();
    let path = super::files::save(
        p.hwnd,
        s.get("share.export"),
        s.get("share.kind"),
        &file_name,
    )?;
    let file = sonivitra_storage::PresetFile::new(&w.name, &w.design, &w.appearance);
    let result = file
        .to_toml()
        .map_err(|e| e.to_string())
        .and_then(|text| std::fs::write(&path, text).map_err(|e| e.to_string()));
    Some(match result {
        Ok(()) => s.fmt("share.exported", &[("file", &path.display().to_string())]),
        Err(e) => s.fmt("share.error", &[("error", &e)]),
    })
}

/// Importa um preset para o widget; devolve o aviso e se algo mudou.
fn import(p: &mut PageCtx, model: &mut Model, index: usize) -> (Option<String>, bool) {
    let s = model.strings;
    let Some(path) = super::files::open(p.hwnd, s.get("share.import"), s.get("share.kind")) else {
        return (None, false);
    };
    // Arquivos de preset são pequenos; algo enorme não é um preset.
    let text = match std::fs::metadata(&path) {
        Ok(m) if m.len() > 256 * 1024 => Err(s.get("share.too_big").to_string()),
        _ => std::fs::read_to_string(&path).map_err(|e| e.to_string()),
    };
    // O detalhe do erro de leitura não ajuda quem importa: basta dizer que
    // o arquivo não é um preset válido.
    let parsed = text.and_then(|t| {
        sonivitra_storage::PresetFile::parse(&t).map_err(|e| match e {
            sonivitra_storage::Error::NewerVersion(_) => s.get("share.newer").to_string(),
            _ => s.get("share.invalid").to_string(),
        })
    });
    match parsed {
        Ok(preset) => {
            let w = &mut model.config.widgets[index];
            w.design = preset.design;
            w.design.preset = "custom".into();
            w.appearance = preset.appearance;
            (
                Some(s.fmt("share.imported", &[("name", &preset.name)])),
                true,
            )
        }
        Err(e) => (Some(s.fmt("share.error", &[("error", &e)])), false),
    }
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
