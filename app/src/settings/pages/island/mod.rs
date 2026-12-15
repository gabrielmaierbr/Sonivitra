//! Página Ilha dinâmica: liga a ilha e escolhe como ela fica e abre.

use sonivitra_render::Rect;
use sonivitra_storage::{Source as SourceConfig, WidgetConfig};

use crate::settings::modules::card::setting_card;
use crate::settings::modules::color::{color_group, color_setting};
use crate::settings::modules::combo::combo_setting;
use crate::settings::modules::common::{
    animation_speed_setting, fps_setting, peek_seconds_setting,
};
use crate::settings::modules::heading::{page_header, section};
use crate::settings::modules::hero::preview_hero;
use crate::settings::modules::number::number_setting;
use crate::settings::modules::position::position_picker;
use crate::settings::modules::source::source_summary;
use crate::settings::modules::toggle::toggle_setting;
use crate::settings::pages::island::share::island_share;
use crate::settings::pages::island::styles::island_styles;
use crate::settings::ui::{Ui, icon, id};
use crate::settings::{Model, Page, PageCtx};

pub(crate) mod share;
pub(crate) mod styles;

/// Aba Ilha dinâmica: liga a ilha e escolhe como ela fica e abre.
pub(crate) fn page_island(ui: &mut Ui, p: &mut PageCtx, model: &mut Model) {
    use sonivitra_storage::{BUBBLE_SIZE, ISLAND_DELAY, ISLAND_TRACK};
    let s = model.strings;
    let island_id = model.config.island().map(|w| w.id);
    let edit = page_header(
        ui,
        p,
        s.get("island.title"),
        s.get("subtitle.island"),
        island_id.map(|_| s.get("island.edit_design")),
    );
    if let (true, Some(wid)) = (edit, island_id) {
        p.editor.back = Some(Page::Island);
        *p.target = Some(Page::Editor(wid));
    }
    if let Some(w) = model.config.island() {
        let w = w.clone();
        preview_hero(p, &w);
    }
    let exists = island_id.is_some();
    if let Some(v) = toggle_setting(
        ui,
        p,
        "island_on",
        icon::ISLAND,
        s.get("island.on"),
        "",
        exists,
    ) {
        if v {
            let mut w = WidgetConfig::new(0, s.get("island.title"), "");
            w.source = SourceConfig::General;
            w.placement.surface = "island".into();
            w.design = sonivitra_storage::Design::island();
            w.appearance.controls = "inline".into();
            let _ = model.config.add(w);
        } else {
            model.config.widgets.retain(|w| !w.placement.on_island());
        }
        p.changed();
    }
    let Some(index) = model
        .config
        .widgets
        .iter()
        .position(|w| w.placement.on_island())
    else {
        return;
    };
    let wid = model.config.widgets[index].id;
    if let Some(v) = toggle_setting(
        ui,
        p,
        "island.visible",
        icon::VIEW,
        s.get("island.visible"),
        s.get("island.visible_desc"),
        !model.config.widgets[index].hidden,
    ) {
        model.config.widgets[index].hidden = !v;
        p.changed();
    }
    island_styles(ui, p, model, index);

    section(ui, p, s.get("island.place"));
    let combo = |ui: &mut Ui,
                 p: &mut PageCtx,
                 key: &str,
                 glyph: &str,
                 values: &[&str],
                 current: &str|
     -> Option<usize> {
        let options: Vec<String> = values
            .iter()
            .map(|v| s.get(&format!("island.{key}.{v}")).to_string())
            .collect();
        let sel = values.iter().position(|v| *v == current).unwrap_or(0);
        combo_setting(
            ui,
            p,
            &format!("island.{key}"),
            glyph,
            s.get(&format!("island.{key}.title")),
            s.get(&format!("island.{key}.desc")),
            &options,
            sel,
        )
    };
    let modes = sonivitra_storage::ISLAND_MODES;
    let mode = model.config.widgets[index].island.mode.clone();
    if let Some(i) = combo(ui, p, "mode", icon::ISLAND, &modes, &mode) {
        let isl = &mut model.config.widgets[index].island;
        isl.mode = modes[i].into();
        isl.style.clear();
        p.changed();
    }
    // Lugar na tela (a bolha solta fica onde o usuário arrastar).
    let isl = model.config.widgets[index].island.clone();
    if !isl.bubble_free()
        && let Some(spot) = position_picker(ui, p, s, &isl.position)
    {
        model.config.widgets[index].island.position = spot.into();
        p.changed();
    }
    let scale = model.config.widgets[index].island.scale;
    if let Some(v) = number_setting(
        ui,
        p,
        "island.scale",
        icon::ZOOM,
        s.get("island.scale"),
        &format!("{:.0}%", scale * 100.0),
        scale,
        sonivitra_storage::ISLAND_SCALE,
        0.05,
    ) {
        model.config.widgets[index].island.scale = v;
        p.changed();
    }
    // Largura: só a linha (ou o notch) recolhida; a bolha é redonda.
    let width = model.config.widgets[index].island.width;
    if !model.config.widgets[index].island.bubble()
        && let Some(v) = number_setting(
            ui,
            p,
            "island.width",
            icon::RESIZE,
            s.get("island.width"),
            &format!("{:.0}%", width * 100.0),
            width,
            sonivitra_storage::ISLAND_WIDTH,
            0.05,
        )
    {
        model.config.widgets[index].island.width = v;
        p.changed();
    }
    let isl = model.config.widgets[index].island.clone();
    let mut next = isl.clone();
    let toggle = |ui: &mut Ui, p: &mut PageCtx, key: &str, glyph: &str, desc: &str, on: bool| {
        toggle_setting(ui, p, key, glyph, s.get(key), desc, on)
    };
    if isl.bubble() {
        let docks = sonivitra_storage::BUBBLE_DOCKS;
        if let Some(i) = combo(ui, p, "dock", icon::LOCATION, &docks, &isl.bubble_dock) {
            next.bubble_dock = docks[i].into();
        }
        let label = format!("{:.0} px", isl.bubble_size);
        if let Some(v) = number_setting(
            ui,
            p,
            "island.size",
            icon::RESIZE,
            s.get("island.size"),
            &label,
            isl.bubble_size,
            BUBBLE_SIZE,
            2.0,
        ) {
            next.bubble_size = v;
        }
        if let Some(v) = toggle(ui, p, "island.spin", icon::SYNC, "", isl.spin) {
            next.spin = v;
        }
        if let Some(v) = toggle(ui, p, "island.ring", icon::BARS, "", isl.bubble_ring) {
            next.bubble_ring = v;
        }
        if isl.bubble_free() {
            let opens = sonivitra_storage::BUBBLE_OPENS;
            if let Some(i) = combo(ui, p, "grow", icon::RESIZE, &opens, &isl.bubble_open) {
                next.bubble_open = opens[i].into();
            }
            if let Some(v) = toggle_setting(
                ui,
                p,
                "island.center",
                icon::ALIGN,
                s.get("island.center"),
                "",
                isl.bubble_center,
            ) {
                next.bubble_center = v;
            }
            // Até onde a bolha pode ir: a área útil do monitor dela.
            let m = sonivitra_platform::monitor::by_device_or_primary(
                model.config.widgets[index].placement.monitor.as_deref(),
            );
            let k = m.scale();
            let room = (
                ((m.work.right - m.work.left) as f32 / k - isl.bubble_size).max(0.0),
                ((m.work.bottom - m.work.top) as f32 / k - isl.bubble_size).max(0.0),
            );
            for (axis, key) in [(0usize, "island.x"), (1, "island.y")] {
                if axis == 0 && isl.bubble_center {
                    continue;
                }
                let v = isl.bubble_pos[axis].min(room.axis_value(axis));
                if let Some(v) = number_setting(
                    ui,
                    p,
                    key,
                    icon::LOCATION,
                    s.get(key),
                    &format!("{v:.0} px"),
                    v,
                    (0.0, room.axis_value(axis)),
                    1.0,
                ) {
                    next.bubble_pos[axis] = v;
                }
            }
        }
    } else {
        if let Some(v) = toggle(ui, p, "island.cover", icon::PICTURE, "", isl.cover) {
            next.cover = v;
        }
        if isl.cover
            && let Some(v) = toggle(ui, p, "island.spin", icon::SYNC, "", isl.spin)
        {
            next.spin = v;
        }
        if let Some(v) = toggle(ui, p, "island.spectrum", icon::BARS, "", isl.spectrum) {
            next.spectrum = v;
        }
        if isl.spectrum {
            let (lo, hi) = sonivitra_storage::ISLAND_SPECTRUM_BARS;
            if let Some(v) = number_setting(
                ui,
                p,
                "island.spectrum_bars",
                icon::BARS,
                s.get("island.spectrum_bars"),
                &isl.spectrum_bars.to_string(),
                isl.spectrum_bars as f32,
                (lo as f32, hi as f32),
                1.0,
            ) {
                next.spectrum_bars = v.round() as u32;
            }
            let styles = sonivitra_storage::ISLAND_SPECTRUM_STYLES;
            if let Some(i) = combo(
                ui,
                p,
                "spectrum_style",
                icon::BARS,
                &styles,
                &isl.spectrum_style,
            ) {
                next.spectrum_style = styles[i].into();
            }
            let colors = sonivitra_storage::ISLAND_SPECTRUM_COLORS;
            if let Some(i) = combo(
                ui,
                p,
                "spectrum_color",
                icon::COLOR,
                &colors,
                &isl.spectrum_color,
            ) {
                next.spectrum_color = colors[i].into();
            }
        }
        if let Some(v) = toggle(ui, p, "island.line_text", icon::LYRICS, "", isl.line_text) {
            next.line_text = v;
        }
        if isl.line_text
            && let Some(v) = toggle(
                ui,
                p,
                "island.line_center",
                icon::ALIGN,
                "",
                isl.line_center,
            )
        {
            next.line_center = v;
        }
        let desc = s.get("island.shift_desc");
        if let Some(v) = toggle(ui, p, "island.shift", icon::SYNC, desc, isl.shift) {
            next.shift = v;
        }
    }
    if next != isl {
        model.config.widgets[index].island = next;
        p.changed();
    }
    // Letra na linha recolhida: destaque próprio (a ilha aberta tem o dela,
    // na página do widget).
    if model.config.lyrics.enabled && !isl.bubble() && isl.line_text {
        let keys = sonivitra_widgets::widget::WordSync::KEYS;
        let mut options = vec![s.get("words.same").to_string()];
        options.extend(
            keys.iter()
                .map(|k| s.get(&format!("words.{k}")).to_string()),
        );
        let own = model.config.widgets[index].lyrics();
        let sel = keys
            .iter()
            .position(|k| *k == own.line_word_sync)
            .map_or(0, |i| i + 1);
        if let Some(i) = combo_setting(
            ui,
            p,
            "island.line_words",
            icon::LYRICS,
            s.get("island.line_words.title"),
            s.get("island.line_words.desc"),
            &options,
            sel,
        ) {
            model.config.widgets[index].lyrics_mut().line_word_sync = if i == 0 {
                String::new()
            } else {
                keys[i - 1].into()
            };
            p.changed();
        }
    }

    // Monitor: o principal ou um escolhido.
    let monitors = sonivitra_platform::monitor::all();
    if monitors.len() > 1 {
        let mut options = vec![s.get("island.monitor.primary").to_string()];
        options.extend(
            (1..=monitors.len()).map(|n| s.fmt("island.monitor.n", &[("n", &n.to_string())])),
        );
        let current = model.config.widgets[index].placement.monitor.clone();
        let sel = current
            .as_deref()
            .and_then(|d| monitors.iter().position(|m| m.device == d))
            .map_or(0, |i| i + 1);
        if let Some(i) = combo_setting(
            ui,
            p,
            "island.monitor",
            icon::FULL_SCREEN,
            s.get("island.monitor.title"),
            "",
            &options,
            sel,
        ) {
            model.config.widgets[index].placement.monitor =
                (i > 0).then(|| monitors[i - 1].device.clone());
            p.changed();
        }
    }

    section(ui, p, s.get("island.look"));
    let colors = sonivitra_storage::ISLAND_COLORS;
    let color = model.config.widgets[index].island.color.clone();
    if let Some(i) = combo(ui, p, "color", icon::COLOR, &colors, &color) {
        model.config.widgets[index].island.color = colors[i].into();
        p.changed();
    }
    let opacity = model.config.widgets[index].island.collapsed_opacity;
    if let Some(v) = number_setting(
        ui,
        p,
        "island.collapsed_opacity",
        icon::BACKGROUND,
        s.get("island.collapsed_opacity"),
        &format!("{:.0}%", opacity * 100.0),
        opacity,
        sonivitra_storage::ISLAND_OPACITY,
        0.05,
    ) {
        model.config.widgets[index].island.collapsed_opacity = v;
        p.changed();
    }
    // Cores da linha recolhida (o widget aberto tem as dele, na página dele),
    // num compartimento recolhido.
    let isl = &model.config.widgets[index].island;
    let (text_color, highlight_color) = (isl.text_color.clone(), isl.highlight_color.clone());
    if color_group(
        ui,
        p,
        s,
        "colors.island_line",
        s.get("island.colors"),
        &[text_color.clone(), highlight_color.clone()],
    ) {
        if let Some(v) = color_setting(
            ui,
            p,
            s,
            "island.text_color",
            s.get("island.text_color"),
            &text_color,
        ) {
            model.config.widgets[index].island.text_color = v;
            p.changed();
        }
        if let Some(v) = color_setting(
            ui,
            p,
            s,
            "island.highlight_color",
            s.get("island.highlight_color"),
            &highlight_color,
        ) {
            model.config.widgets[index].island.highlight_color = v;
            p.changed();
        }
    }
    let round = model.config.widgets[index].island.roundness;
    if let Some(v) = number_setting(
        ui,
        p,
        "island.roundness",
        icon::SHAPE,
        s.get("island.roundness"),
        &format!("{:.0}%", round * 100.0),
        round,
        (0.0, 1.0),
        0.05,
    ) {
        model.config.widgets[index].island.roundness = v;
        p.changed();
    }
    // Animações de sempre e, depois, os movimentos dos componentes (com as
    // cores deles, no lugar da animação).
    let anims = sonivitra_storage::ISLAND_ANIMS;
    let motions = sonivitra_storage::effects::MOTION;
    let isl = &model.config.widgets[index].island;
    let options: Vec<String> = anims
        .iter()
        .map(|v| s.get(&format!("island.anim.{v}")).to_string())
        .chain(
            motions
                .iter()
                .map(|(k, _, _)| s.get(&format!("fx_motion.{k}")).to_string()),
        )
        .collect();
    let sel = isl
        .motion
        .as_ref()
        .and_then(|m| motions.iter().position(|(k, _, _)| *k == m.style))
        .map(|i| anims.len() + i)
        .unwrap_or_else(|| anims.iter().position(|v| *v == isl.anim).unwrap_or(0));
    if let Some(i) = combo_setting(
        ui,
        p,
        "island.anim",
        icon::SYNC,
        s.get("island.anim.title"),
        s.get("island.anim.desc"),
        &options,
        sel,
    ) {
        let isl = &mut model.config.widgets[index].island;
        match anims.get(i) {
            Some(v) => {
                isl.anim = (*v).into();
                isl.motion = None;
            }
            None => {
                isl.motion = sonivitra_storage::effects::Effect::motion(motions[i - anims.len()].0)
            }
        }
        isl.style.clear();
        p.changed();
    }

    section(ui, p, s.get("island.open_close"));
    let opens = sonivitra_storage::ISLAND_OPENS;
    let open = model.config.widgets[index].island.open.clone();
    if let Some(i) = combo(ui, p, "open", icon::MOUSE, &opens, &open) {
        model.config.widgets[index].island.open = opens[i].into();
        p.changed();
    }
    let isl = model.config.widgets[index].island.clone();
    let secs = |v: f32| s.fmt("island.seconds", &[("n", &format!("{v:.1}"))]);
    if isl.open == "hover"
        && let Some(v) = number_setting(
            ui,
            p,
            "island.open_delay",
            icon::STOPWATCH,
            s.get("island.open_delay"),
            &secs(isl.open_delay),
            isl.open_delay,
            ISLAND_DELAY,
            0.1,
        )
    {
        model.config.widgets[index].island.open_delay = v;
        p.changed();
    }
    if isl.open != "always"
        && let Some(v) = number_setting(
            ui,
            p,
            "island.close_delay",
            icon::STOPWATCH,
            s.get("island.close_delay"),
            &secs(isl.close_delay),
            isl.close_delay,
            ISLAND_DELAY,
            0.1,
        )
    {
        model.config.widgets[index].island.close_delay = v;
        p.changed();
    }
    let track_label = if isl.track_seconds > 0.0 {
        s.fmt(
            "hotkeys.seconds",
            &[("n", &format!("{:.0}", isl.track_seconds))],
        )
    } else {
        s.get("island.track_off").to_string()
    };
    if isl.open != "always"
        && let Some(v) = number_setting(
            ui,
            p,
            "island.track",
            icon::MUSIC,
            s.get("island.track"),
            &track_label,
            isl.track_seconds,
            ISLAND_TRACK,
            1.0,
        )
    {
        model.config.widgets[index].island.track_seconds = v;
        p.changed();
    }

    peek_seconds_setting(ui, p, model, index);
    fps_setting(ui, p, model, index);
    animation_speed_setting(ui, p, model);
    if let Some(v) = toggle_setting(
        ui,
        p,
        "island.click_through",
        icon::MOUSE,
        s.get("island.click_through"),
        s.get("island.click_through_desc"),
        isl.click_through,
    ) {
        model.config.widgets[index].island.click_through = v;
        p.changed();
    }

    // Quando ela some ou encolhe.
    section(ui, p, s.get("island.fullscreen_section"));
    let idles = sonivitra_storage::ISLAND_IDLES;
    if let Some(i) = combo(ui, p, "idle", icon::HIDE, &idles, &isl.idle) {
        model.config.widgets[index].island.idle = idles[i].into();
        p.changed();
    }
    if isl.idle != "keep" {
        let label = s.fmt(
            "hotkeys.seconds",
            &[("n", &format!("{:.0}", isl.idle_seconds))],
        );
        if let Some(v) = number_setting(
            ui,
            p,
            "island.idle_seconds",
            icon::STOPWATCH,
            s.get("island.idle_seconds"),
            &label,
            isl.idle_seconds,
            sonivitra_storage::ISLAND_IDLE_SECONDS,
            1.0,
        ) {
            model.config.widgets[index].island.idle_seconds = v;
            p.changed();
        }
    }
    if let Some(v) = toggle_setting(
        ui,
        p,
        "island.fullscreen",
        icon::FULL_SCREEN,
        s.get("island.fullscreen"),
        "",
        isl.hide_fullscreen,
    ) {
        model.config.widgets[index].island.hide_fullscreen = v;
        p.changed();
    }
    if let Some(v) = toggle_setting(
        ui,
        p,
        "island.maximized",
        icon::CHROME_MAXIMIZE,
        s.get("island.maximized"),
        s.get("island.maximized_desc"),
        isl.hide_maximized,
    ) {
        model.config.widgets[index].island.hide_maximized = v;
        p.changed();
    }
    if crate::settings::modules::hide_apps::hide_apps_setting(ui, p, model, index) {
        p.changed();
    }

    section(ui, p, s.get("island.opened"));
    // Música, cores e o desenho do widget aberto: a página de sempre.
    let open_label = s.get("island.edit_open");
    let bw = ui.st.body.measure(open_label, 500.0).0 + 40.0;
    let (_, c) = setting_card(
        ui,
        p,
        icon::EDIT,
        s.get("island.edit"),
        &source_summary(&model.config.widgets[index].source, s),
        bw,
    );
    if ui.button(
        id("island.edit"),
        Rect::new(c.x, c.y + (c.h - 32.0) / 2.0, c.w, 32.0),
        open_label,
        false,
    ) {
        *p.target = Some(Page::Widget(wid));
    }
    island_share(ui, p, model, index);
}

/// Lado de um par (largura, altura) pelo índice.
pub(crate) trait AxisValue {
    fn axis_value(&self, axis: usize) -> f32;
}

impl AxisValue for (f32, f32) {
    fn axis_value(&self, axis: usize) -> f32 {
        if axis == 0 { self.0 } else { self.1 }
    }
}
