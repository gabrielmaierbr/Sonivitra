//! Onde o widget fica: área de trabalho ou barra de tarefas, e os itens dele
//! na barra.

use crate::settings::modules::common::standard;
use sonivitra_render::Rect;

use crate::settings::modules::card::{card_height, card_text};
use crate::settings::modules::combo::combo_setting;
use crate::settings::modules::monitor::monitor_setting;
use crate::settings::modules::number::number_setting;
use crate::settings::modules::toggle::{toggle_setting, toggle_unavailable};
use crate::settings::ui::{Ui, icon, id};
use crate::settings::{Model, PageCtx};

/// Onde o widget fica: área de trabalho ou barra de tarefas (sobreposto a um
/// espaço livre, sem reservar espaço).
pub(crate) fn surface_setting(ui: &mut Ui, p: &mut PageCtx, model: &mut Model, index: usize) {
    let s = model.strings;
    let surfaces = ["desktop", "taskbar"];
    let options: Vec<String> = ["place.desktop", "place.taskbar"]
        .iter()
        .map(|k| s.get(k).to_string())
        .collect();
    let wp = &model.config.widgets[index].placement;
    let sel = surfaces.iter().position(|c| *c == wp.surface).unwrap_or(0);
    if let Some(i) = combo_setting(
        ui,
        p,
        "surface",
        icon::LOCATION,
        s.get("place.title"),
        s.get(if sel == 1 {
            "place.taskbar_desc"
        } else {
            "place.desktop_desc"
        }),
        &options,
        sel,
    ) {
        model.config.widgets[index].placement.surface = surfaces[i].into();
        p.changed();
    }
}

/// Largura na barra: adaptativa (do tamanho do nome e da letra) ou de 120 a
/// 800, de 10 em 10.
pub(crate) fn bar_width(ui: &mut Ui, p: &mut PageCtx, model: &mut Model, index: usize) {
    use crate::settings::modules::slider::{AutoSlider, auto_slider_setting};
    let s = model.strings;
    let wp = &model.config.widgets[index].placement;
    let (lo, hi) = sonivitra_storage::BAR_WIDTH;
    let width = wp.taskbar_width.clamp(lo, hi);
    let label = s.fmt("width.value", &[("n", &format!("{width:.0}"))]);
    let Some(change) = auto_slider_setting(
        ui,
        p,
        "bar_width",
        icon::RESIZE,
        s.get("width.title"),
        s.get("width.adaptive"),
        &label,
        wp.taskbar_adaptive,
        (width - lo) / (hi - lo),
        10.0 / (hi - lo),
        (!standard().placement.taskbar_adaptive)
            .then(|| (standard().placement.taskbar_width - lo) / (hi - lo)),
    ) else {
        return;
    };
    let wp = &mut model.config.widgets[index].placement;
    match change {
        AutoSlider::Auto(on) => wp.taskbar_adaptive = on,
        AutoSlider::Value(v) => {
            let w = ((lo + v * (hi - lo)) / 10.0).round() * 10.0;
            wp.taskbar_adaptive = false;
            wp.taskbar_width = w;
            // Abaixo da metade fica apertado demais: melhor sumir.
            wp.taskbar_min = (w * 0.5).max(120.0).min(w);
        }
    }
    p.changed();
}

/// Lugares na barra: o espaço livre, a ponta dele e o texto. Com os aplicativos
/// no centro há espaço dos dois lados deles; à esquerda, só até a bandeja.
const PLACES: [(&str, &str, &str); 3] = [
    ("after", "start", "bar_place.apps"),
    ("after", "center", "bar_place.middle"),
    ("after", "end", "bar_place.clock"),
];
const PLACES_CENTERED: [(&str, &str, &str); 6] = [
    ("before", "start", "bar_place.corner"),
    ("before", "center", "bar_place.left_middle"),
    ("before", "end", "bar_place.left_apps"),
    ("after", "start", "bar_place.right_apps"),
    ("after", "center", "bar_place.right_middle"),
    ("after", "end", "bar_place.clock"),
];

/// O lado dos aplicativos em que o widget está: o escolhido ou, sem escolha,
/// o do maior espaço livre.
pub(crate) fn bar_side(wp: &sonivitra_storage::Placement, centered: bool) -> &'static str {
    use sonivitra_platform::taskbar::{Side, latest, on_monitor};
    match wp.taskbar_side.as_str() {
        _ if !centered => "after",
        "before" => "before",
        "after" => "after",
        _ => {
            let bars = latest();
            let bar = on_monitor(&bars, wp.monitor.as_deref());
            let largest = bar.and_then(|b| Some((b.gaps.iter().max_by_key(|g| g.len())?, b.apps)));
            match largest {
                Some((gap, apps)) if Side::After.holds(gap, apps) => "after",
                _ => "before",
            }
        }
    }
}

/// Onde o widget fica na barra: o monitor, o lugar e o ajuste fino.
pub(crate) fn bar_place(ui: &mut Ui, p: &mut PageCtx, model: &mut Model, index: usize) {
    use sonivitra_platform::{monitor, taskbar};
    let s = model.strings;
    let wp = model.config.widgets[index].placement.clone();
    // O Windows só mostra a barra nos outros monitores com a opção dele ligada.
    let other = wp.monitor.as_deref().filter(|d| {
        let bars = taskbar::secondary(false);
        let on = |b: &taskbar::Taskbar| monitor::of_window(b.hwnd).is_some_and(|m| m.device == *d);
        monitor::by_device_or_primary(None).device != *d && !bars.iter().any(on)
    });
    let desc = if other.is_some() {
        s.get("monitor.no_bar")
    } else {
        ""
    };
    if let Some(m) = monitor_setting(ui, p, s, wp.monitor.as_deref(), desc) {
        model.config.widgets[index].placement.monitor = m;
        p.changed();
    }
    let centered = taskbar::centered();
    let places: &[(&str, &str, &str)] = if centered { &PLACES_CENTERED } else { &PLACES };
    let options: Vec<String> = places
        .iter()
        .map(|(_, _, k)| s.get(k).to_string())
        .collect();
    let side = bar_side(&wp, centered);
    let sel = places
        .iter()
        .position(|(b, a, _)| *b == side && *a == wp.taskbar_align)
        .unwrap_or(places.len() - 1);
    if let Some(i) = combo_setting(
        ui,
        p,
        "bar_place",
        icon::ALIGN,
        s.get("bar_place.title"),
        s.get(if centered {
            "bar_place.centered"
        } else {
            "bar_place.left"
        }),
        &options,
        sel,
    ) {
        let wp = &mut model.config.widgets[index].placement;
        wp.taskbar_side = places[i].0.into();
        wp.taskbar_align = places[i].1.into();
        wp.taskbar_shift = 0.0;
        p.changed();
    }
    // A partir desse lugar, até as pontas do espaço livre (ou o widget
    // vizinho).
    let Some((lo, hi)) = crate::instance::taskbar::travel(model.config.widgets[index].id) else {
        return;
    };
    if hi - lo < 2.0 {
        return;
    }
    let now = wp.taskbar_shift.clamp(lo, hi);
    let label = match now {
        n if n < 0.0 => format!("← {:.0} px", -n),
        n if n > 0.0 => format!("{n:.0} px →"),
        _ => "0 px".to_string(),
    };
    if let Some(v) = number_setting(
        ui,
        p,
        "bar_shift",
        icon::RESIZE,
        s.get("bar_shift.title"),
        &label,
        now,
        (lo, hi),
        1.0,
        0.0,
    ) {
        // Arrastando perto do lugar escolhido, volta para ele.
        let near = v.abs() < (hi - lo) * 0.012 && (v - now).abs() > 1.5;
        model.config.widgets[index].placement.taskbar_shift = if near { 0.0 } else { v.round() };
        p.changed();
    }
}

/// O widget na barra: itens e progresso.
pub(crate) fn bar_layout(ui: &mut Ui, p: &mut PageCtx, model: &mut Model, index: usize) {
    let s = model.strings;
    bar_items(ui, p, model, index);
    if let Some(v) = toggle_setting(
        ui,
        p,
        "bar_progress",
        icon::PROGRESS,
        s.get("bar_progress.title"),
        s.get("bar_progress.desc"),
        model.config.widgets[index].placement.taskbar_progress,
    ) {
        model.config.widgets[index].placement.taskbar_progress = v;
        p.changed();
    }
}

/// A capa está entre os itens da barra?
pub(crate) fn bar_has_cover(model: &Model, index: usize) -> bool {
    let wp = &model.config.widgets[index].placement;
    wp.taskbar_items.iter().any(|k| k == "cover")
}

/// O nome e o artista estão entre os itens da barra?
pub(crate) fn bar_has_text(model: &Model, index: usize) -> bool {
    let wp = &model.config.widgets[index].placement;
    wp.taskbar_items.iter().any(|k| k == "text")
}

/// Capa na barra: formato, giro, espectro em volta e tamanho.
pub(crate) fn bar_cover(ui: &mut Ui, p: &mut PageCtx, model: &mut Model, index: usize) {
    let s = model.strings;
    let wp = &model.config.widgets[index].placement;
    if wp.taskbar_items.iter().any(|k| k == "cover")
        && let Some(v) = toggle_setting(
            ui,
            p,
            "bar_round_cover",
            icon::MUSIC,
            s.get("bar_round_cover.title"),
            "",
            wp.taskbar_round_cover,
        )
    {
        model.config.widgets[index].placement.taskbar_round_cover = v;
        p.changed();
    }
    let wp = &model.config.widgets[index].placement;
    // Quadrada, os cantos sairiam da barra: só a redonda gira.
    if wp.taskbar_items.iter().any(|k| k == "cover")
        && wp.taskbar_round_cover
        && let Some(v) = toggle_setting(
            ui,
            p,
            "bar_spin_cover",
            icon::SYNC,
            s.get("bar_spin_cover.title"),
            "",
            wp.taskbar_spin_cover,
        )
    {
        model.config.widgets[index].placement.taskbar_spin_cover = v;
        p.changed();
    }
    let wp = &model.config.widgets[index].placement;
    if wp.taskbar_items.iter().any(|k| k == "cover")
        && wp.taskbar_round_cover
        && let Some(v) = toggle_setting(
            ui,
            p,
            "bar_cover_ring",
            icon::BARS,
            s.get("bar_cover_ring.title"),
            "",
            wp.taskbar_cover_ring,
        )
    {
        model.config.widgets[index].placement.taskbar_cover_ring = v;
        p.changed();
    }
    let wp = &model.config.widgets[index].placement;
    if wp.taskbar_items.iter().any(|k| k == "cover")
        && wp.taskbar_round_cover
        && wp.taskbar_cover_ring
        && let Some(v) = crate::settings::modules::ring::ring_settings(ui, p, s, wp.taskbar_ring)
    {
        model.config.widgets[index].placement.taskbar_ring = v;
        p.changed();
    }
    // A mesma da página Espectro: vale para os dois.
    let wp = &model.config.widgets[index].placement;
    if wp.bar_style().cover_ring
        && bar_has_cover(model, index)
        && let Some(v) = crate::settings::modules::spectrum::sensitivity_setting(
            ui,
            p,
            s,
            wp.taskbar_spectrum.sensitivity,
        )
    {
        model.config.widgets[index]
            .placement
            .taskbar_spectrum
            .sensitivity = v;
        p.changed();
    }
    // Tamanho da capa: automático, ou de 40% a 100%.
    let wp = &model.config.widgets[index].placement;
    if wp.taskbar_items.iter().any(|k| k == "cover") {
        let size = wp.taskbar_cover_size;
        if let Some(v) = bar_auto(
            ui,
            p,
            s,
            "bar_cover_size",
            icon::PICTURE,
            s.get("bar_cover_size.title"),
            size,
            sonivitra_storage::BAR_COVER,
            5.0,
            "%",
        ) {
            model.config.widgets[index].placement.taskbar_cover_size = v;
            p.changed();
        }
    }
}

/// Espectro na barra: desenho, barras, picos, sensibilidade, ordem e
/// largura.
/// "Oculto" tira o item da barra, e qualquer desenho o põe de volta.
pub(crate) fn bar_spectrum(ui: &mut Ui, p: &mut PageCtx, model: &mut Model, index: usize) {
    use crate::settings::modules::spectrum::{Look, look_settings, order_setting};
    use sonivitra_storage::design::{BAR_BANDS, BAR_SPECTRUM};
    let s = model.strings;
    let wp = &model.config.widgets[index].placement;
    let b = &wp.taskbar_spectrum;
    let look = Look {
        visible: wp.taskbar_items.iter().any(|k| k == "spectrum"),
        style: b.style.clone(),
        bands: b.bands,
        peaks: b.peaks,
        sensitivity: b.sensitivity,
    };
    // Numa barra estreita o texto tem preferência.
    let drawn = sonivitra_storage::design::Design::taskbar(
        wp.taskbar_width,
        48.0,
        &wp.taskbar_items,
        wp.taskbar_lyrics,
        wp.bar_style(),
    )
    .spectrum;
    let cramped = look.visible && !wp.taskbar_adaptive && !drawn.visible;
    let note = if cramped {
        s.get("bar_spectrum.cramped")
    } else {
        ""
    };
    // Só as quantidades que cabem na largura do espectro.
    const BANDS: [u32; 9] = [4, 6, 8, 12, 16, 20, 24, 32, 48];
    let room = match (wp.taskbar_adaptive, b.width) {
        (false, _) => drawn.rect[2],
        (true, w) if w > 0.0 => w,
        (true, _) => 80.0,
    };
    let most = sonivitra_storage::design::BarLook {
        bands: BAR_BANDS.1,
        ..b.look()
    }
    .fit(room)
    .0;
    let bands: Vec<u32> = BANDS.into_iter().filter(|&n| n <= most).collect();
    if let Some(v) = look_settings(ui, p, s, &look, &bands, note) {
        let wp = &mut model.config.widgets[index].placement;
        if v.visible != look.visible {
            wp.taskbar_items.retain(|k| k != "spectrum");
            if v.visible {
                // Depois do texto, ou antes dos botões.
                let items = &wp.taskbar_items;
                let at = items
                    .iter()
                    .position(|k| k == "text")
                    .map(|i| i + 1)
                    .or_else(|| items.iter().position(|k| k == "controls"))
                    .unwrap_or(items.len());
                wp.taskbar_items.insert(at, "spectrum".into());
            }
        }
        let b = &mut wp.taskbar_spectrum;
        b.style = v.style;
        b.bands = v.bands;
        b.peaks = v.peaks;
        b.sensitivity = v.sensitivity;
        p.changed();
    }
    if !bar_has_spectrum(model, index) {
        return;
    }
    let width = model.config.widgets[index].placement.taskbar_spectrum.width;
    if let Some(v) = bar_auto(
        ui,
        p,
        s,
        "bar_spectrum_width",
        icon::RESIZE,
        s.get("bar_spectrum.width"),
        width,
        BAR_SPECTRUM,
        4.0,
        " DIP",
    ) {
        model.config.widgets[index].placement.taskbar_spectrum.width = v;
        p.changed();
    }
    let colors = &mut model.config.widgets[index].appearance;
    if let Some(order) = order_setting(ui, p, s, &colors.bar_order) {
        colors.bar_order = order.into();
        p.changed();
    }
}

/// O espectro está entre os itens da barra?
fn bar_has_spectrum(model: &Model, index: usize) -> bool {
    let wp = &model.config.widgets[index].placement;
    wp.taskbar_items.iter().any(|k| k == "spectrum")
}

/// Texto na barra: tamanhos e rolagem do que não cabe.
pub(crate) fn bar_text(ui: &mut Ui, p: &mut PageCtx, model: &mut Model, index: usize) {
    let s = model.strings;
    bar_fonts(ui, p, model, index);
    let w = &model.config.widgets[index];
    // Com a velocidade em zero, o texto também não rola.
    let on = w.placement.taskbar_marquee && w.appearance.marquee_speed > 0.0;
    if let Some(v) = toggle_setting(
        ui,
        p,
        "bar_marquee",
        icon::FONT,
        s.get("bar_marquee.title"),
        s.get("bar_marquee.desc"),
        on,
    ) {
        let w = &mut model.config.widgets[index];
        w.placement.taskbar_marquee = v;
        if v && w.appearance.marquee_speed <= 0.0 {
            w.appearance.marquee_speed = standard().appearance.marquee_speed;
        }
        p.changed();
    }
    if on {
        crate::settings::modules::common::marquee_settings(ui, p, model, index, false);
    }
}

/// A letra na barra: mostrar, por palavra, ao lado ou embaixo, alinhamento
/// e a largura do nome ao lado dela.
pub(crate) fn bar_lyrics(ui: &mut Ui, p: &mut PageCtx, model: &mut Model, index: usize) {
    let s = model.strings;
    // A letra acompanha o nome da música.
    if !bar_has_text(model, index) {
        let (title, desc) = (s.get("bar_lyrics.title"), s.get("bar_lyrics.no_text"));
        toggle_unavailable(ui, p, icon::LYRICS, title, desc);
        return;
    }
    let wp = &model.config.widgets[index].placement;
    if let Some(v) = toggle_setting(
        ui,
        p,
        "bar_lyrics",
        icon::LYRICS,
        s.get("bar_lyrics.title"),
        s.get("bar_lyrics.desc"),
        wp.taskbar_lyrics,
    ) {
        model.config.widgets[index].placement.taskbar_lyrics = v;
        p.changed();
    }
    // Onde a letra fica: escolha fixa, não muda com a largura.
    let wp = &model.config.widgets[index].placement;
    if wp.taskbar_lyrics
        && let Some(v) = toggle_setting(
            ui,
            p,
            "bar_lyrics_words",
            icon::LYRICS,
            s.get("bar_lyrics.words"),
            s.get("bar_lyrics.words_desc"),
            wp.taskbar_lyrics_words,
        )
    {
        model.config.widgets[index].placement.taskbar_lyrics_words = v;
        p.changed();
    }
    let wp = &model.config.widgets[index].placement;
    if wp.taskbar_lyrics {
        let places = ["beside", "below"];
        // Com a letra original e a romanização, as duas tomam o lugar do nome.
        let both =
            model.config.widgets[index].romanize && model.config.lyrics.romanization == "both";
        let below = if both {
            "bar_lyrics.over_title"
        } else {
            "bar_lyrics.below"
        };
        let options: Vec<String> = ["bar_lyrics.beside", below]
            .iter()
            .map(|k| s.get(k).to_string())
            .collect();
        let sel = places
            .iter()
            .position(|k| *k == wp.taskbar_lyrics_place)
            .unwrap_or(0);
        if let Some(i) = combo_setting(
            ui,
            p,
            "bar_lyrics_place",
            icon::LYRICS,
            s.get("bar_lyrics.place"),
            "",
            &options,
            sel,
        ) {
            model.config.widgets[index].placement.taskbar_lyrics_place = places[i].into();
            p.changed();
        }
        let wp = &model.config.widgets[index].placement;
        if wp.taskbar_lyrics_place != "below" {
            let aligns = ["center", "left"];
            let options: Vec<String> = ["bar_lyrics.center", "bar_lyrics.left"]
                .iter()
                .map(|k| s.get(k).to_string())
                .collect();
            let sel = aligns
                .iter()
                .position(|k| *k == wp.taskbar_lyrics_align)
                .unwrap_or(0);
            if let Some(i) = combo_setting(
                ui,
                p,
                "bar_lyrics_align",
                icon::ALIGN,
                s.get("bar_lyrics.align"),
                "",
                &options,
                sel,
            ) {
                model.config.widgets[index].placement.taskbar_lyrics_align = aligns[i].into();
                p.changed();
            }
            // Largura do título e do artista: automática, ou em px.
            let width = model.config.widgets[index].placement.taskbar_info_width;
            if let Some(v) = bar_auto(
                ui,
                p,
                s,
                "bar_info_width",
                icon::RESIZE,
                s.get("bar_info_width.title"),
                width,
                sonivitra_storage::BAR_INFO,
                10.0,
                " px",
            ) {
                model.config.widgets[index].placement.taskbar_info_width = v;
                p.changed();
            }
        }
    }
}

/// Fontes do nome, do artista e da letra: automáticas, ou de 8 a 22 px.
fn bar_fonts(ui: &mut Ui, p: &mut PageCtx, model: &mut Model, index: usize) {
    let s = model.strings;
    for (i, key) in ["bar_font.title", "bar_font.artist", "bar_font.lyrics"]
        .into_iter()
        .enumerate()
    {
        let wp = &model.config.widgets[index].placement;
        if i == 2 && !(wp.taskbar_lyrics && model.config.lyrics.enabled) {
            continue;
        }
        let size = wp.taskbar_fonts[i];
        if let Some(v) = bar_auto(
            ui,
            p,
            s,
            key,
            icon::FONT,
            s.get(key),
            size,
            sonivitra_storage::BAR_FONT,
            1.0,
            " px",
        ) {
            model.config.widgets[index].placement.taskbar_fonts[i] = v;
            p.changed();
        }
    }
}

/// Itens do widget na barra: mostrar, esconder e mudar a ordem.
pub(crate) fn bar_items(ui: &mut Ui, p: &mut PageCtx, model: &mut Model, index: usize) {
    use sonivitra_storage::BAR_ITEMS;
    let s = model.strings;
    let shown = model.config.widgets[index].placement.taskbar_items.clone();
    // Os visíveis na ordem escolhida; depois os escondidos.
    let mut rows: Vec<(String, bool)> = shown.iter().map(|k| (k.clone(), true)).collect();
    for k in BAR_ITEMS {
        if !shown.iter().any(|x| x == k) {
            rows.push((k.to_string(), false));
        }
    }
    let row_h = 40.0;
    let (head_h, text_w) = card_height(ui, p.w, s.get("bar_items.desc"), 0.0);
    let card = Rect::new(p.x, p.y, p.w, head_h + rows.len() as f32 * row_h + 8.0);
    ui.card(card);
    card_text(
        ui,
        Rect::new(card.x, card.y, card.w, head_h),
        icon::TILES,
        s.get("bar_items.title"),
        s.get("bar_items.desc"),
        text_w,
    );
    let mut action = None;
    for (i, (key, visible)) in rows.iter().enumerate() {
        let y = card.y + head_h + i as f32 * row_h;
        ui.frame.fill_rect(
            Rect::new(card.x + 56.0, y, card.w - 72.0, 1.0),
            ui.theme.divider,
        );
        let color = if *visible {
            ui.theme.text
        } else {
            ui.theme.text2
        };
        ui.text(
            s.get(&format!("bar_items.{key}")),
            &ui.st.body,
            Rect::new(card.x + 56.0, y, card.w - 220.0, row_h),
            color,
        );
        let right = card.right() - 16.0;
        let b = |n: f32| Rect::new(right - n * 36.0, y + 4.0, 32.0, 32.0);
        let eye = if *visible { icon::VIEW } else { icon::HIDE };
        if ui.icon_button(id(&format!("bar_items.eye.{key}")), b(1.0), eye) {
            action = Some((key.clone(), 0));
        }
        let last_shown = shown.len().saturating_sub(1);
        if *visible
            && i < last_shown
            && ui.icon_button(
                id(&format!("bar_items.down.{key}")),
                b(2.0),
                icon::CHEVRON_DOWN,
            )
        {
            action = Some((key.clone(), 1));
        }
        if *visible
            && i > 0
            && ui.icon_button(id(&format!("bar_items.up.{key}")), b(3.0), icon::CHEVRON_UP)
        {
            action = Some((key.clone(), -1));
        }
    }
    p.y += card.h + 4.0;
    if let Some((key, step)) = action {
        let items = &mut model.config.widgets[index].placement.taskbar_items;
        match items.iter().position(|k| *k == key) {
            Some(at) if step == 0 => {
                // Pelo menos um item fica na barra.
                if items.len() > 1 {
                    items.remove(at);
                }
            }
            Some(at) => {
                let to = (at as isize + step).clamp(0, items.len() as isize - 1) as usize;
                items.swap(at, to);
            }
            None => items.push(key),
        }
        p.changed();
    }
}

/// Um tamanho da barra que pode ser automático (`0`): botão "Automático" e o
/// controle de `lo` a `hi` em passos de `step`. Devolve o valor novo.
#[allow(clippy::too_many_arguments)]
fn bar_auto(
    ui: &mut Ui,
    p: &mut PageCtx,
    s: &crate::i18n::Strings,
    key: &str,
    glyph: &str,
    title: &str,
    value: f32,
    (lo, hi): (f32, f32),
    step: f32,
    unit: &str,
) -> Option<f32> {
    use crate::settings::modules::slider::{AutoSlider, auto_slider_setting};
    let auto = value <= 0.0;
    // Automático: o controle fica no meio, pronto para ajustar dali.
    let shown = if auto { (lo + hi) / 2.0 } else { value };
    let pos = ((shown - lo) / (hi - lo)).clamp(0.0, 1.0);
    let label = format!("{value:.0}{unit}");
    match auto_slider_setting(
        ui,
        p,
        key,
        glyph,
        title,
        s.get("bar_font.auto"),
        &label,
        auto,
        pos,
        step / (hi - lo),
        None,
    )? {
        AutoSlider::Auto(true) => Some(0.0),
        AutoSlider::Auto(false) => Some(((lo + hi) / 2.0 / step).round() * step),
        AutoSlider::Value(v) => Some((((lo + v * (hi - lo)) / step).round() * step).clamp(lo, hi)),
    }
}
