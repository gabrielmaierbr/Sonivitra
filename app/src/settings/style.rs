//! Seção "Estilo" da página de um widget: galeria de presets com prévias,
//! ajustes guiados (capa, espectro, fundo, tamanho) e compartilhar presets.

use sonivitra_render::Rect;
use sonivitra_storage::design::{Design, MAX_SIZE, MIN_SIZE, PRESETS};

use super::ui::{Ui, icon, id};
use super::{Model, Page, PageCtx, combo_setting, section, setting_card, toggle_setting};

/// Altura da faixa de nome embaixo de cada prévia da galeria.
const LABEL_H: f32 = 30.0;

pub(super) fn section_style(ui: &mut Ui, p: &mut PageCtx, model: &mut Model, index: usize) {
    let s = model.strings;
    section(ui, p, s.get("section.style"));
    gallery(ui, p, model, index);

    // Capa.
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
            s,
        )
    {
        edit(model, index, |d| d.cover.spin = v);
        p.changed();
    }

    // Fonte dos textos do widget.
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
        const BANDS: [u32; 6] = [12, 16, 24, 32, 48, 64];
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
                    .unwrap_or(5)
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
                s,
            )
        {
            edit(model, index, |d| d.spectrum.peaks = v);
            p.changed();
        }
    }

    // Fundo.
    let d = &model.config.widgets[index].design;
    const OPACITY: [u32; 6] = [100, 86, 70, 50, 35, 0];
    let options: Vec<String> = OPACITY
        .iter()
        .map(|n| s.fmt("background.value", &[("n", &n.to_string())]))
        .collect();
    let current = (d.background.opacity * 100.0).round() as u32;
    let sel = OPACITY
        .iter()
        .position(|&n| n <= current)
        .unwrap_or(OPACITY.len() - 1);
    if let Some(i) = combo_setting(
        ui,
        p,
        "background",
        icon::BACKGROUND,
        s.get("background.title"),
        s.get("background.desc"),
        &options,
        sel,
    ) {
        edit(model, index, |d| {
            d.background.opacity = OPACITY[i] as f32 / 100.0
        });
        p.changed();
    }
    let blur = model.config.widgets[index].design.background.blur;
    if let Some(v) = toggle_setting(
        ui,
        p,
        "blur",
        icon::BACKGROUND,
        s.get("blur.title"),
        s.get("blur.desc"),
        blur,
        s,
    ) {
        edit(model, index, |d| d.background.blur = v);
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
        *p.target = Some(Page::Editor(model.config.widgets[index].id));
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
}

fn labels(s: &crate::i18n::Strings, keys: &[&str]) -> Vec<String> {
    keys.iter().map(|k| s.get(k).to_string()).collect()
}

/// Ajuste guiado: altera o desenho e o marca como personalizado.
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
            &sonivitra_widgets::palette::Palette::brand(),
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
        ui.text(
            &label,
            &ui.st.body_center,
            Rect::new(
                tile.x + 4.0,
                tile.bottom() - LABEL_H - 2.0,
                tile.w - 8.0,
                LABEL_H,
            ),
            color,
        );
        ui.focus_ring(r, tile, 6.0);
        if r.clicked && !selected {
            // Um desenho editado só é trocado depois de confirmar.
            if current == "custom" && !confirming {
                *p.confirm = Some(key.clone());
            } else {
                let w = &mut model.config.widgets[index];
                // Fonte e capa girando são escolhas do usuário, não do preset.
                let (font, spin) = (w.design.font.clone(), w.design.cover.spin);
                w.design = Design::preset(name).unwrap_or_default();
                w.design.font = font;
                w.design.cover.spin = spin;
                // No Letras a capa é pequena: os botões vão para o canto.
                if *name == "lyrics" && w.appearance.controls == "cover" {
                    w.appearance.controls = "hover".into();
                }
                *p.confirm = None;
                p.changed();
            }
        }
    }
    let rows = PRESETS.len().div_ceil(cols);
    p.y += rows as f32 * (tile_h + gap) + 4.0;
    if current == "custom" {
        ui.text(
            s.get("preset.custom_note"),
            &ui.st.caption,
            Rect::new(p.x, p.y, p.w, 18.0 * ui.st.k),
            ui.theme.text2,
        );
        p.y += 18.0 * ui.st.k + 8.0;
    }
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
