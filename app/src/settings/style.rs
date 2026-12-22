//! Seção "Estilo" da página de um widget: galeria de presets com prévias,
//! ajustes guiados (capa, espectro, fundo, tamanho) e o cartão de
//! compartilhar presets.

use sonivitra_render::Rect;
use sonivitra_storage::design::{Design, MAX_SIZE, MIN_SIZE};

use super::modules::card::setting_card;
use super::modules::combo::combo_setting;
use super::modules::heading::{radio_mark, section};
use super::modules::slider::slider_setting;
use super::modules::toggle::{toggle_locked, toggle_setting, toggle_unavailable};
use super::ui::{Ui, icon, id};
use super::{Model, Page, PageCtx};

/// Altura da faixa de nome embaixo de cada prévia da galeria.
const LABEL_H: f32 = 34.0;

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
        p.editor.back = Some(Page::Part(wid, crate::settings::Part::Style));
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
    // O vinil gira sempre: a opção aparece ligada e travada. Os outros
    // efeitos não giram, e nela nada mudaria.
    if d.cover.visible && d.vinyl_cover() {
        toggle_locked(
            ui,
            p,
            icon::SYNC,
            s.get("cover.spin"),
            s.get("cover.spin.vinyl"),
        );
    } else if d.cover.visible
        && d.effects.cover.is_none()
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
    let d = &model.config.widgets[index].design;
    if d.cover.visible
        && d.round_cover()
        && d.cover.ring
        && let Some(v) = crate::settings::modules::ring::ring_settings(ui, p, s, d.cover.ring_look)
    {
        edit(model, index, |d| d.cover.ring_look = v);
        p.changed();
    }
    // A mesma da página Espectro: vale para os dois.
    let d = &model.config.widgets[index].design;
    if d.cover.visible
        && d.round_cover()
        && d.cover.ring
        && let Some(v) =
            super::modules::spectrum::sensitivity_setting(ui, p, s, d.spectrum.sensitivity)
    {
        edit(model, index, |d| d.spectrum.sensitivity = v);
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
        (1.0 - lo) / (hi - lo),
    ) {
        let v = ((lo + v * (hi - lo)) * 20.0).round() / 20.0;
        model.config.widgets[index].design.text_scale = v;
        p.changed();
    }
}

/// Espectro: estilo, barras, sensibilidade e ordem.
pub(crate) fn spectrum_settings(ui: &mut Ui, p: &mut PageCtx, model: &mut Model, index: usize) {
    use super::modules::spectrum::{Look, look_settings, order_setting};
    let s = model.strings;
    let d = &model.config.widgets[index].design.spectrum;
    let look = Look {
        visible: d.visible,
        style: d.style.clone(),
        bands: d.bands,
        peaks: d.peaks,
        sensitivity: d.sensitivity,
    };
    const BANDS: [u32; 8] = [12, 16, 24, 32, 48, 64, 96, 128];
    if let Some(v) = look_settings(ui, p, s, &look, &BANDS, "") {
        edit(model, index, |d| {
            let s = &mut d.spectrum;
            s.visible = v.visible;
            s.style = v.style;
            s.bands = v.bands;
            s.peaks = v.peaks;
            s.sensitivity = v.sensitivity;
        });
        p.changed();
    }
    let w = &mut model.config.widgets[index];
    if w.design.spectrum.visible
        && let Some(order) = order_setting(ui, p, s, &w.appearance.bar_order)
    {
        w.appearance.bar_order = order.into();
        p.changed();
    }
}

/// Opacidade do widget inteiro, fundo e conteúdo juntos. É escolha do
/// usuário (como a fonte): não tira o desenho da lista.
pub(crate) fn opacity_setting(ui: &mut Ui, p: &mut PageCtx, model: &mut Model, index: usize) {
    let s = model.strings;
    let (lo, hi) = sonivitra_storage::design::OPACITY;
    let opacity = model.config.widgets[index].design.opacity;
    let label = format!("{:.0}%", opacity * 100.0);
    if let Some(v) = slider_setting(
        ui,
        p,
        "opacity",
        icon::BACKGROUND,
        s.get("opacity.title"),
        &label,
        (opacity - lo) / (hi - lo),
        0.01 / (hi - lo),
        (1.0 - lo) / (hi - lo),
    ) {
        let v = ((lo + v * (hi - lo)) * 100.0).round() / 100.0;
        model.config.widgets[index].design.opacity = v;
        p.changed();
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
    let base = &crate::settings::modules::common::standard()
        .design
        .background;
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
        base.opacity,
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
        edit(model, index, |d| {
            d.background.shape = shapes[i].into();
            // O desfoque do Windows é retangular.
            if d.background.shaped() {
                d.background.blur = false;
            }
        });
        p.changed();
    }
    // Cantos: no retângulo e nos cantos pequenos da folha. Com o fundo
    // desfocado o Windows fixa 8 px; mexer no slider desliga o desfoque.
    // Na ilha e na janela do OBS não há o desfoque do Windows: os cantos
    // são os gravados.
    let island = !model.config.widgets[index].placement.is_widget();
    let bg = &model.config.widgets[index].design.background;
    if matches!(bg.shape.as_str(), "rounded" | "leaf") {
        let radius = if bg.blur && !island {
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
            base.radius / 64.0,
        ) {
            edit(model, index, |d| {
                d.background.radius = (v * 64.0).round();
                if !island {
                    d.background.blur = false;
                }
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
            base.border_width,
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
                base.border_opacity,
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
            base.shadow,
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
    // Na ilha e no OBS o desfoque não existe: nada fica indisponível por ele.
    let desc = if d.background.blur && model.config.widgets[index].placement.is_widget() {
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
    // ilha não tem (ela abre e fecha mudando de forma), nem a janela do OBS
    // (ele só captura o desenho).
    let island = !model.config.widgets[index].placement.is_widget();
    let bg = &model.config.widgets[index].design.background;
    let blur = bg.blur;
    if island || bg.shaped() {
        return;
    }
    // Com o fundo menor que o widget, ele apareceria também fora do fundo.
    if bg.inset.iter().any(|&v| v > 0.0) {
        let (title, desc) = (s.get("blur.title"), s.get("blur.inset"));
        toggle_unavailable(ui, p, icon::BACKGROUND, title, desc);
    } else if let Some(v) = toggle_setting(
        ui,
        p,
        "blur",
        icon::BACKGROUND,
        s.get("blur.title"),
        "",
        blur,
    ) {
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

/// Pergunta a imagem e a copia para a pasta do programa; devolve o nome dela.
fn ask_picture(p: &mut PageCtx, s: &crate::i18n::Strings) -> Option<String> {
    let path = super::files::open_image(p.hwnd, s.get("picture.choose"), s.get("picture.kind"))?;
    match sonivitra_storage::import_picture(&path) {
        Ok(name) => Some(name),
        Err(e) => {
            eprintln!("imagem não copiada: {e}");
            *p.notice = Some(s.get("picture.error").to_string());
            None
        }
    }
}

/// O que foi pedido no cartão de uma imagem.
pub(crate) enum PictureChange {
    /// Outro arquivo (já na pasta do programa).
    File(String),
    Remove,
}

/// Cartão de uma imagem (`key` a distingue das outras): escolher o arquivo e,
/// se há um, trocar ou remover.
pub(crate) fn picture_card(
    ui: &mut Ui,
    p: &mut PageCtx,
    s: &crate::i18n::Strings,
    key: &str,
    (title, desc): (&str, &str),
    has: bool,
) -> Option<PictureChange> {
    let choose = s.get(if has {
        "picture.change"
    } else {
        "picture.choose"
    });
    let remove = s.get("picture.remove");
    let bw = |ui: &Ui, t: &str| ui.st.body.measure(t, 500.0).0 + 32.0;
    let cw = bw(ui, choose);
    let rw = if has { bw(ui, remove) } else { 0.0 };
    let control = cw + if has { rw + 8.0 } else { 0.0 };
    let (_, c) = setting_card(ui, p, icon::PICTURE, title, desc, control);
    let y = c.y + (c.h - 32.0) / 2.0;
    let pick = Rect::new(c.x, y, cw, 32.0);
    if ui.button(id(&format!("{key}.choose")), pick, choose, !has) {
        return ask_picture(p, s).map(PictureChange::File);
    }
    let del = Rect::new(c.x + cw + 8.0, y, rw, 32.0);
    (has && ui.button(id(&format!("{key}.remove")), del, remove, false))
        .then_some(PictureChange::Remove)
}

/// Imagens ou GIFs do computador, cada uma como mais um elemento do widget.
pub(crate) fn picture_settings(ui: &mut Ui, p: &mut PageCtx, model: &mut Model, index: usize) {
    let s = model.strings;
    let slots = sonivitra_storage::PartId::PICTURES;
    let design = &model.config.widgets[index].design;
    let used: Vec<usize> = (0..slots.len())
        .filter(|&i| !design.picture_at(i).file.is_empty())
        .collect();
    for &i in &used {
        let pic = model.config.widgets[index].design.picture_at(i).clone();
        let key = format!("picture.{i}");
        if used.len() > 1 {
            section(ui, p, &s.fmt("picture.n", &[("n", &(i + 1).to_string())]));
        }
        let texts = (s.get("picture.title"), s.get("picture.chosen"));
        match picture_card(ui, p, s, &key, texts, true) {
            Some(PictureChange::File(name)) => {
                edit(model, index, |d| d.picture_at_mut(i).file = name);
                p.changed();
            }
            Some(PictureChange::Remove) => {
                edit(model, index, |d| {
                    d.set_rotation(slots[i], 0.0);
                    let pic = d.picture_at_mut(i);
                    pic.file.clear();
                    pic.visible = false;
                });
                p.changed();
                continue;
            }
            None => {}
        }
        if let Some(v) = toggle_setting(
            ui,
            p,
            &format!("{key}.visible"),
            icon::VIEW,
            s.get("picture.show"),
            "",
            pic.visible,
        ) {
            edit(model, index, |d| d.picture_at_mut(i).visible = v);
            p.changed();
        }
        let fits = ["contain", "cover"];
        let options = labels(s, &["picture.contain", "picture.cover"]);
        let sel = fits.iter().position(|f| *f == pic.fit).unwrap_or(0);
        if let Some(n) = combo_setting(
            ui,
            p,
            &format!("{key}.fit"),
            icon::RESIZE,
            s.get("picture.fit"),
            "",
            &options,
            sel,
        ) {
            edit(model, index, |d| d.picture_at_mut(i).fit = fits[n].into());
            p.changed();
        }
    }
    let Some(free) = (0..slots.len()).find(|i| !used.contains(i)) else {
        return;
    };
    let texts = if used.is_empty() {
        (s.get("picture.title"), s.get("picture.desc"))
    } else {
        p.y += 16.0;
        (s.get("picture.add"), s.get("picture.desc"))
    };
    if let Some(PictureChange::File(name)) = picture_card(ui, p, s, "picture.add", texts, false) {
        edit(model, index, |d| {
            // Uma ao lado da outra, para a nova não cobrir a anterior.
            let mut pic = sonivitra_storage::design::Picture::corner(d.size);
            pic.rect[0] = (pic.rect[0] - used.len() as f32 * (pic.rect[2] + 6.0)).max(0.0);
            pic.file = name;
            pic.visible = true;
            *d.picture_at_mut(free) = pic;
        });
        p.changed();
    }
}

/// Ícone do aplicativo que está tocando: mostrar e tamanho (o lugar é no
/// editor).
pub(crate) fn app_icon_settings(ui: &mut Ui, p: &mut PageCtx, model: &mut Model, index: usize) {
    let s = model.strings;
    let d = &model.config.widgets[index].design;
    let (on, [_, _, w, h], size) = (d.app_icon.visible, d.app_icon.rect, d.size);
    if let Some(v) = toggle_setting(
        ui,
        p,
        "app_icon",
        icon::APPS,
        s.get("app_icon.title"),
        s.get("app_icon.desc"),
        on,
    ) {
        edit(model, index, |d| d.app_icon.visible = v);
        p.changed();
    }
    if !on {
        return;
    }
    let side = w.min(h);
    let most = size[0].min(size[1]).clamp(24.0, 128.0);
    if let Some(v) = crate::settings::modules::number::number_setting(
        ui,
        p,
        "app_icon.size",
        icon::RESIZE,
        s.get("app_icon.size"),
        &format!("{side:.0} px"),
        side,
        (12.0, most),
        1.0,
        sonivitra_storage::design::AppIcon::corner(size).rect[2].round(),
    ) {
        edit(model, index, |d| {
            // Cresce em volta do meio, sem sair do widget.
            let r = &mut d.app_icon.rect;
            for i in 0..2 {
                let at = r[i] + (r[i + 2] - v) / 2.0;
                r[i] = at.clamp(0.0, (size[i] - v).max(0.0));
                r[i + 2] = v;
            }
        });
        p.changed();
    }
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
            let selected = current == preset;
            let confirming = p.confirm.as_deref() == Some(key.as_str());
            // Fora da parte rolada à vista, só a interação (o foco por
            // teclado rola até ele); desenhar as dezenas de prévias a cada
            // quadro deixava a página lenta.
            if ui.visible(tile) {
                ui.card(tile);
                if r.hovered {
                    ui.frame.fill_round_rect(tile, 6.0, ui.theme.subtle_hover);
                }
                if selected {
                    ui.frame.stroke_round_rect(
                        super::ui::inset(tile, 1.0),
                        6.0,
                        2.0,
                        ui.theme.accent,
                    );
                }
                let area = Rect::new(
                    tile.x + 10.0,
                    tile.y + 10.0,
                    tile.w - 20.0,
                    preview_h - 14.0,
                );
                p.previews.set_lyrics_sample(s.get("preview.lyrics"));
                let tile_palette = p
                    .previews
                    .catalog_palette(&entry.file.appearance, ui.theme.dark);
                p.previews.draw_catalog(
                    p.graphics,
                    ui.frame,
                    j,
                    &tile_palette,
                    ui.theme.dark,
                    area,
                    s.get("preview.title"),
                    s.get("preview.artist"),
                );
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
            }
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
    let look = super::saved::Look::Widget;
    super::saved::saved_styles(ui, p, model, index, cols, preview_h, look);
}

/// Aplica um estilo oficial do catálogo: desenho e cores dele (é um visual
/// completo); a fonte do usuário fica se o estilo não escolhe uma.
pub(crate) fn apply_catalog(
    w: &mut sonivitra_storage::WidgetConfig,
    entry: &sonivitra_storage::portable::catalog::Entry<
        sonivitra_storage::portable::PortableWidget,
    >,
) {
    if w.placement.on_island() {
        // A recolhida que usava as cores deste tema fica com elas.
        w.island.keep_colors(&w.appearance.custom);
    }
    let font = w.design.font.clone();
    let text_scale = w.design.text_scale;
    let opacity = w.design.opacity;
    w.design = entry.file.design.clone();
    if w.design.font.is_empty() {
        w.design.font = font;
    }
    w.design.text_scale = text_scale;
    w.design.opacity = opacity;
    w.design.preset = sonivitra_storage::portable::catalog::full_key(entry.key);
    w.appearance = entry.file.appearance.clone();
}
