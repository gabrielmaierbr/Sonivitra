//! Página Ilha dinâmica: liga a ilha e escolhe como ela fica e abre.

use sonivitra_render::Rect;
use sonivitra_storage::portable::catalog;
use sonivitra_storage::{Source as SourceConfig, WidgetConfig};

use crate::settings::modules::card::setting_card;
use crate::settings::modules::color::{color_group, color_setting, draws_gap};
use crate::settings::modules::combo::combo_setting;
use crate::settings::modules::common::{
    animation_speed_setting, fps_setting, peek_seconds_setting, standard,
};
use crate::settings::modules::heading::{page_header, section};
use crate::settings::modules::hero::preview_hero;
use crate::settings::modules::list::{Row, RowAction, choice_card, item_row};
use crate::settings::modules::monitor::monitor_setting;
use crate::settings::modules::number::number_setting;
use crate::settings::modules::position::position_picker;
use crate::settings::modules::source::source_summary;
use crate::settings::modules::spectrum::sensitivity_setting;
use crate::settings::modules::toggle::{toggle_setting, toggle_unavailable};
use crate::settings::pages::island::share::island_share;
use crate::settings::ui::{Ui, icon, id};
use crate::settings::{Model, Page, PageCtx, Part};
use sonivitra_storage::{BUBBLE_SIZE, ISLAND_DELAY, ISLAND_GAP, ISLAND_TRACK};

pub(crate) mod share;
pub(crate) mod styles;

/// Cria uma ilha nova (num lugar livre da tela) e devolve o id.
fn new_island(model: &mut Model) -> Option<u32> {
    let s = model.strings;
    let n = model.config.islands().count() + 1;
    let name = if n == 1 {
        s.get("island.title").to_string()
    } else {
        s.fmt("island.name_n", &[("n", &n.to_string())])
    };
    let mut w = WidgetConfig::new(0, &name, "");
    w.source = SourceConfig::General;
    w.placement.surface = "island".into();
    w.design = sonivitra_storage::Design::island();
    w.appearance.controls = "inline".into();
    // Nasce com o estilo genérico (cores da capa).
    if let Some(e) = catalog::islands()
        .iter()
        .find(|e| e.key == catalog::NEW_ISLAND)
    {
        styles::start_with(&mut w, e);
    }
    model.config.add(w).ok()
}

/// Página Ilha dinâmica: a lista das ilhas (como a dos widgets); cada uma
/// abre na página dela.
pub(crate) fn page_island(ui: &mut Ui, p: &mut PageCtx, model: &mut Model) {
    use sonivitra_storage::MAX_ISLANDS;
    let s = model.strings;
    let islands: Vec<(u32, String)> = model
        .config
        .islands()
        .map(|w| (w.id, w.name.clone()))
        .collect();
    // Mais uma, enquanto houver lugar livre na tela.
    let can_add = islands.len() < MAX_ISLANDS
        && (islands.is_empty()
            || model
                .config
                .free_island_spot(u32::MAX, None, &standard().island, None)
                .is_some());
    let add = page_header(
        ui,
        p,
        s.get("island.title"),
        "",
        can_add.then(|| s.get("island.add")),
    );
    // "Adicionar ilha": uma nova ou de um arquivo exportado.
    if add {
        *p.confirm = Some("island.add".into());
    }
    if p.confirm.as_deref() == Some("island.add") {
        let labels = [
            s.get("island.add_new"),
            s.get("share.import"),
            s.get("hotkeys.cancel"),
        ];
        let title = s.get("island.add_how");
        if let Some(i) = choice_card(ui, p, "island.add", icon::ISLAND, title, &labels) {
            *p.confirm = None;
            match i {
                0 => {
                    if let Some(id) = new_island(model) {
                        *p.island = Some(id);
                        p.changed();
                        *p.target = Some(Page::IslandOne(id));
                    }
                }
                1 => crate::settings::pages::widgets::import_widget(p, model),
                _ => {}
            }
        }
    }
    if let Some(notice) = p.notice.clone().filter(|_| islands.is_empty()) {
        ui.text(
            &notice,
            &ui.st.body,
            Rect::new(p.x, p.y, p.w, 24.0),
            ui.theme.text2,
        );
        p.y += 32.0;
    }
    // Uma linha por ilha: abrir, mostrar ou esconder.
    let (mut toggle, mut duplicate, mut remove) = (None, None, None);
    for (wid, name) in &islands {
        let Some(index) = model.config.widgets.iter().position(|w| w.id == *wid) else {
            continue;
        };
        let w = &model.config.widgets[index];
        // Fonte, formato e estilo, para reconhecer cada uma.
        let mut caption = source_summary(&w.source, s);
        caption.push_str(" · ");
        caption.push_str(s.get(&format!("island.mode.{}", w.island.mode)));
        let style = crate::settings::pages::styles::current_label(model, index, true);
        if !style.is_empty() {
            caption.push_str(" · ");
            caption.push_str(&style);
        }
        if w.hidden {
            caption.push_str(" · ");
            caption.push_str(s.get("widgets.hidden"));
        }
        let row = Row {
            wid: *wid,
            glyph: icon::ISLAND,
            name,
            caption: &caption,
            hidden: w.hidden,
        };
        match item_row(ui, p, "island", &row, s.get("remove.confirm")) {
            Some(RowAction::Open) => {
                *p.island = Some(*wid);
                *p.target = Some(Page::IslandOne(*wid));
            }
            Some(RowAction::Toggle) => toggle = Some(index),
            Some(RowAction::Duplicate) => duplicate = Some(index),
            Some(RowAction::Remove) => remove = Some(*wid),
            None => {}
        }
    }
    if let Some(index) = toggle {
        let w = &mut model.config.widgets[index];
        w.hidden = !w.hidden;
        p.changed();
    }
    // A cópia vai para um lugar livre da tela (sem lugar, não copia).
    if let Some(index) = duplicate {
        let w = &model.config.widgets[index];
        let mut copy = w.clone();
        copy.id = 0;
        copy.name = s.fmt("widgets.copy_name", &[("name", &w.name)]);
        match model.config.add(copy) {
            Ok(new_id) => {
                p.changed();
                *p.island = Some(new_id);
                *p.target = Some(Page::IslandOne(new_id));
            }
            Err(e) => *p.notice = Some(s.fmt("share.error", &[("error", &e.to_string())])),
        }
    }
    if let Some(wid) = remove {
        model.config.widgets.retain(|w| w.id != wid);
        *p.confirm_remove = None;
        *p.island = None;
        p.changed();
    }
}

/// Uma ilha: o jeito de ficar e de abrir, o widget aberto e remover.
pub(crate) fn page_island_one(ui: &mut Ui, p: &mut PageCtx, model: &mut Model, wid: u32) {
    let s = model.strings;
    let Some(index) = model
        .config
        .widgets
        .iter()
        .position(|w| w.id == wid && w.placement.on_island())
    else {
        *p.target = Some(Page::Island);
        return;
    };
    *p.island = Some(wid);
    let name = model.config.widgets[index].name.clone();
    if crate::settings::modules::heading::crumb(ui, p, s.get("island.title"), &name) {
        *p.target = Some(Page::Island);
    }
    {
        let w = model.config.widgets[index].clone();
        preview_hero(p, &w);
    }
    // Ligar e desligar só esconde: as opções ficam guardadas.
    if let Some(v) = toggle_setting(
        ui,
        p,
        "island_on",
        icon::ISLAND,
        s.get("island.on"),
        "",
        !model.config.widgets[index].hidden,
    ) {
        model.config.widgets[index].hidden = !v;
        p.changed();
    }
    // Nome da ilha.
    let (_, c) = setting_card(ui, p, icon::RENAME, s.get("name.title"), "", 260.0);
    let r = Rect::new(c.x, c.y + (c.h - 32.0) / 2.0, c.w, 32.0);
    let name = model.config.widgets[index].name.clone();
    if let Some(new_name) = ui.text_box(id("island.name"), r, &name, 40) {
        model.config.widgets[index].name = new_name;
        p.changed();
    }
    fps_setting(ui, p, model, index);
    animation_speed_setting(ui, p, model, index);

    // Um cartão por parte, cada uma na sua página.
    p.y += 16.0;
    for part in [
        Part::Music,
        Part::IslandCollapsed,
        Part::Style,
        Part::IslandBehavior,
    ] {
        part_card(ui, p, s, wid, part);
    }
    p.y += 16.0;
    crate::settings::pages::widget::export_card(ui, p, model, index);

    // Remover: apaga a ilha e as opções dela (pede confirmação).
    let confirming = *p.confirm_remove == Some(wid);
    let label = if confirming {
        s.get("remove.confirm")
    } else {
        s.get("island.remove")
    };
    let bw = ui.st.body.measure(label, 500.0).0 + 40.0;
    let (_, c) = setting_card(
        ui,
        p,
        icon::DELETE,
        s.get("island.remove"),
        s.get("island.remove_desc"),
        bw,
    );
    if ui.button(
        id("island.remove"),
        Rect::new(c.x, c.y + (c.h - 32.0) / 2.0, c.w, 32.0),
        label,
        confirming,
    ) {
        if confirming {
            model.config.widgets.retain(|w| w.id != wid);
            *p.confirm_remove = None;
            *p.island = None;
            p.changed();
            *p.target = Some(Page::Island);
        } else {
            *p.confirm_remove = Some(wid);
        }
    }
}

/// As cores oferecidas: a "do estilo" só quando o widget tem essa cor (`own`)
/// ou ela já está escolhida em `current`; sem ela, valeria a da capa.
fn color_options<'a>(all: &[&'a str], own: &str, current: &str) -> Vec<&'a str> {
    all.iter()
        .copied()
        .filter(|c| *c != "style" || !own.is_empty() || current == "style")
        .collect()
}

/// Combo de uma opção da ilha: textos em `island.{key}.*`.
fn island_combo(
    ui: &mut Ui,
    p: &mut PageCtx,
    s: &crate::i18n::Strings,
    key: &str,
    glyph: &str,
    values: &[&str],
    current: &str,
) -> Option<usize> {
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
}

/// Recolhida e as partes dela, cada uma na sua página.
pub(crate) fn collapsed_settings(
    ui: &mut Ui,
    p: &mut PageCtx,
    model: &mut Model,
    index: usize,
    part: Part,
) {
    let before = model.config.widgets[index].island.clone();
    match part {
        Part::IslandPlace => place_settings(ui, p, model, index),
        Part::IslandCover => line_cover(ui, p, model, index),
        Part::IslandSpectrum => line_spectrum(ui, p, model, index),
        Part::IslandAppIcon => line_app_icon(ui, p, model, index),
        Part::IslandPicture => line_pictures(ui, p, model, index),
        Part::IslandLyrics => line_lyrics(ui, p, model, index),
        Part::IslandColors => line_colors(ui, p, model, index),
        _ => collapsed_options(ui, p, model, index),
    }
    // Mexeu em qualquer coisa da recolhida: deixa de ser o estilo pronto
    // (fica "personalizada").
    let isl = &mut model.config.widgets[index].island;
    if !isl.style.is_empty() {
        let mut now = isl.clone();
        now.style = before.style.clone();
        // O estilo não diz quanto ela anda na borda nem se fica em pé.
        now.slide = before.slide;
        now.turn = before.turn.clone();
        // Nem o que a linha faz com a letra.
        now.fit_text = before.fit_text;
        now.fit_width = before.fit_width;
        now.no_lyrics = before.no_lyrics.clone();
        // Nem se ela mostra o ícone do aplicativo.
        now.app_icon = before.app_icon;
        now.app_icon_left = before.app_icon_left;
        now.app_icon_size = before.app_icon_size;
        // Nem as imagens de quem usa.
        now.pictures = before.pictures.clone();
        if now != before {
            isl.style.clear();
        }
    }
}

/// Guarda a ilha mudada numa das partes.
fn apply(p: &mut PageCtx, model: &mut Model, index: usize, next: sonivitra_storage::Island) {
    let w = &mut model.config.widgets[index];
    if w.island != next {
        w.island = next;
        let id = w.id;
        // Presa à borda, ela pode ter de sair do meio do lado da tela.
        model.config.settle_island(id);
        p.changed();
    }
}

/// Lados da capa e do espectro na linha; em pé, em cima ou embaixo.
fn sides(isl: &sonivitra_storage::Island) -> [&'static str; 3] {
    if isl.vertical() {
        ["off", "top", "bottom"]
    } else {
        ["off", "left", "right"]
    }
}

/// A página Recolhida: estilos prontos, formato, um cartão por parte e a
/// aparência.
fn collapsed_options(ui: &mut Ui, p: &mut PageCtx, model: &mut Model, index: usize) {
    let s = model.strings;
    let wid = model.config.widgets[index].id;
    // Sempre aberta, a recolhida só passa rápido ao abrir.
    if model.config.widgets[index].island.open == "always" {
        let (title, desc) = (s.get("island.always.title"), s.get("island.always.desc"));
        setting_card(ui, p, icon::ISLAND, title, desc, 0.0);
    }
    crate::settings::pages::styles::styles_card(ui, p, model, index, true);
    p.y += 16.0;
    let modes = sonivitra_storage::ISLAND_MODES;
    let mode = model.config.widgets[index].island.mode.clone();
    if let Some(i) = island_combo(ui, p, s, "mode", icon::ISLAND, &modes, &mode) {
        let isl = &mut model.config.widgets[index].island;
        isl.mode = modes[i].into();
        isl.style.clear();
        // Saindo da bolha solta, ela pode cair no lugar de outra ilha.
        model.config.settle_island(wid);
        p.changed();
    }
    // A bolha é só a capa (com o espectro em volta dela).
    let parts: &[Part] = if model.config.widgets[index].island.bubble() {
        &[Part::IslandPlace, Part::IslandCover]
    } else {
        &[
            Part::IslandPlace,
            Part::IslandCover,
            Part::IslandSpectrum,
            Part::IslandAppIcon,
            Part::IslandPicture,
            Part::IslandLyrics,
        ]
    };
    for &part in parts {
        part_card(ui, p, s, wid, part);
    }
    section(ui, p, s.get("island.look"));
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
        standard().island.collapsed_opacity,
    ) {
        model.config.widgets[index].island.collapsed_opacity = v;
        p.changed();
    }
    // Em px, como os cantos do widget: o maior é o da pílula (ou o do
    // notch); guardado como fração dele.
    let isl_now = &model.config.widgets[index].island;
    let (lw, lh) = isl_now.collapsed_size();
    let most = if isl_now.notch() {
        (lh * 0.45).min(14.0)
    } else {
        lw.min(lh) / 2.0
    }
    .max(1.0);
    let px = (isl_now.roundness * most).round();
    if !isl_now.bubble()
        && let Some(v) = number_setting(
            ui,
            p,
            "island.roundness",
            icon::SHAPE,
            s.get("island.roundness"),
            &format!("{px:.0} px"),
            px,
            (0.0, most.round()),
            1.0,
            (standard().island.roundness * most).round(),
        )
    {
        model.config.widgets[index].island.roundness = (v.round() / most).clamp(0.0, 1.0);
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
    let fx = model.config.widgets[index].island.motion.clone();
    if let Some(e) = crate::settings::modules::color::fx_colors(
        ui,
        p,
        s,
        "fx.motion",
        fx.as_ref(),
        &sonivitra_storage::effects::MOTION,
    ) {
        model.config.widgets[index].island.motion = Some(e);
        p.changed();
    }
    bubble_way(ui, p, model, index);
    part_card(ui, p, s, wid, Part::IslandColors);
    p.y += 16.0;
    island_share(ui, p, model, index);
}

/// Para onde o widget sai da bolha ao abrir, entre os lados que existem no
/// lugar em que ela está.
fn bubble_way(ui: &mut Ui, p: &mut PageCtx, model: &mut Model, index: usize) {
    let s = model.strings;
    let isl = &model.config.widgets[index].island;
    if !isl.bubble() {
        return;
    }
    let ways = isl.bubble_ways();
    let free = isl.bubble_free();
    let options: Vec<String> = ways
        .iter()
        .map(|v| match *v {
            "center" if !free => s.get("island.grow.auto").to_string(),
            v => s.get(&format!("island.grow.{v}")).to_string(),
        })
        .collect();
    let now = isl.bubble_way();
    let sel = ways.iter().position(|v| *v == now).unwrap_or(0);
    if let Some(i) = combo_setting(
        ui,
        p,
        "island.grow",
        icon::RESIZE,
        s.get("island.grow.title"),
        s.get("island.grow.desc"),
        &options,
        sel,
    ) {
        model.config.widgets[index].island.bubble_open = ways[i].into();
        p.changed();
    }
}

/// Cartão que abre a página de uma parte da ilha.
fn part_card(ui: &mut Ui, p: &mut PageCtx, s: &crate::i18n::Strings, wid: u32, part: Part) {
    let key = format!("island.{part:?}");
    let title = s.get(part.title_key_in(true));
    if crate::settings::modules::card::nav_card(ui, p, &key, part.glyph(), title, "") {
        *p.target = Some(Page::Part(wid, part));
    }
}

/// Lugar e tamanho: onde ela fica na tela e as medidas.
fn place_settings(ui: &mut Ui, p: &mut PageCtx, model: &mut Model, index: usize) {
    let s = model.strings;
    let wid = model.config.widgets[index].id;
    // Lugar na tela (a bolha solta fica onde o usuário arrastar). Os lugares
    // de outras ilhas no mesmo monitor ficam bloqueados.
    let isl = model.config.widgets[index].island.clone();
    if !isl.bubble_free() {
        let monitor = model.config.widgets[index].placement.monitor.clone();
        let free = |spot: &str| {
            model
                .config
                .free_island_spot(wid, monitor.as_deref(), &isl, Some(spot))
        };
        // Cheia é a borda sem vaga nem no meio nem nas pontas.
        let taken: Vec<&str> = sonivitra_storage::ISLAND_POSITIONS
            .into_iter()
            .filter(|spot| *spot != isl.position && free(spot).is_none())
            .collect();
        // O notch é preso em cima ou embaixo.
        let blocked: Vec<&str> = sonivitra_storage::ISLAND_POSITIONS
            .into_iter()
            .filter(|spot| isl.needs_edge() && sonivitra_storage::Island::on_side(spot))
            .collect();
        // A marca anda na borda com o deslocamento.
        let (lo, hi) = crate::instance::island::geometry::free_travel(model.config, wid);
        let slide = isl.slide.clamp(lo, hi);
        let along = slide / hi.max(-lo).max(1.0);
        let picked = position_picker(ui, p, s, (&isl.position, along), &taken, &blocked);
        if let Some(lane) = picked.and_then(free) {
            model.config.widgets[index].island.place(lane);
            p.changed();
        }
    }
    // Deitada ou em pé: só a linha tem as duas formas.
    if isl.mode == "line" {
        let turns = sonivitra_storage::ISLAND_TURNS;
        if let Some(i) = island_combo(ui, p, s, "turn", icon::SYNC, &turns, &isl.turn) {
            model.config.widgets[index].island.turn = turns[i].into();
            p.changed();
        }
    } else if isl.mode == "notch" {
        let (title, desc) = (s.get("island.turn.title"), s.get("island.turn.notch"));
        setting_card(ui, p, icon::SYNC, title, desc, 0.0);
    }
    // Distância até a borda (o notch fica sempre encostado).
    let gap = model.config.widgets[index].island.gap;
    if !isl.notch()
        && !isl.bubble_free()
        && let Some(v) = number_setting(
            ui,
            p,
            "island.gap",
            icon::RESIZE,
            s.get("island.gap"),
            &format!("{gap:.0} px"),
            gap,
            ISLAND_GAP,
            1.0,
            standard().island.gap,
        )
    {
        model.config.widgets[index].island.gap = v;
        p.changed();
    }
    // Ao longo da borda, a partir do lugar escolhido, até a ponta dela ou a
    // ilha vizinha.
    if !isl.bubble_free() {
        let (lo, hi) = crate::instance::island::geometry::free_travel(model.config, wid);
        let now = model.config.widgets[index].island.slide.clamp(lo, hi);
        let side = sonivitra_storage::Island::on_side(&isl.position);
        let label = match (now, side) {
            (0.0, _) => "0 px".to_string(),
            (n, false) if n < 0.0 => format!("← {:.0} px", -n),
            (n, false) => format!("{n:.0} px →"),
            (n, true) if n < 0.0 => format!("↑ {:.0} px", -n),
            (n, true) => format!("↓ {n:.0} px"),
        };
        if let Some(v) = number_setting(
            ui,
            p,
            "island.slide",
            icon::RESIZE,
            s.get(if side {
                "island.slide.vertical"
            } else {
                "island.slide"
            }),
            &label,
            now,
            (lo, hi),
            1.0,
            standard().island.slide,
        ) {
            // Arrastando perto do lugar de origem, volta para ele.
            let near = v.abs() < (hi - lo) * 0.012 && (v - now).abs() > 1.5;
            let w = &mut model.config.widgets[index];
            w.island.slide = if near {
                0.0
            } else {
                crate::instance::island::geometry::kept_slide(w, v)
            };
            p.changed();
        }
    }
    let vertical = model.config.widgets[index].island.vertical();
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
        standard().island.scale,
    ) {
        model.config.widgets[index].island.scale = v;
        p.changed();
    }
    // Largura: só a linha (ou o notch) recolhida; a bolha é redonda.
    // Acompanhando a letra, o controle é o da maior largura.
    let isl_w = &model.config.widgets[index].island;
    if !isl_w.bubble() && isl_w.line_text {
        let title = s.get(if vertical {
            "island.fit_text.length"
        } else {
            "island.fit_text"
        });
        let desc = s.get("island.fit_text.desc");
        let on = isl_w.fit_text;
        if let Some(v) = toggle_setting(ui, p, "island.fit_text", icon::LYRICS, title, desc, on) {
            model.config.widgets[index].island.fit_text = v;
            p.changed();
        }
    }
    let isl_w = &model.config.widgets[index].island;
    let fits = isl_w.fits_text();
    let (width, default) = if fits {
        (isl_w.fit_width, standard().island.fit_width)
    } else {
        (isl_w.width, standard().island.width)
    };
    if !model.config.widgets[index].island.bubble()
        && let Some(v) = number_setting(
            ui,
            p,
            "island.width",
            icon::RESIZE,
            s.get(match (vertical, fits) {
                (true, false) => "island.length",
                (true, true) => "island.length.max",
                (false, false) => "island.width",
                (false, true) => "island.width.max",
            }),
            &format!("{:.0}%", width * 100.0),
            width,
            sonivitra_storage::ISLAND_WIDTH,
            0.05,
            default,
        )
    {
        let isl = &mut model.config.widgets[index].island;
        if fits {
            isl.fit_width = v;
        } else {
            isl.width = v;
        }
        p.changed();
    }
    // Altura: a de sempre (automática) até a escolhida, em px.
    let isl_h = &model.config.widgets[index].island;
    if !isl_h.bubble() {
        let mut auto = isl_h.clone();
        auto.height = 0.0;
        let base = auto.collapsed_size().1;
        let now = isl_h.collapsed_size().1;
        let label = if isl_h.height > 0.0 {
            format!("{now:.0} px")
        } else {
            s.get("island.height.auto").to_string()
        };
        if let Some(v) = number_setting(
            ui,
            p,
            "island.height",
            icon::RESIZE,
            s.get(if vertical {
                "island.thickness"
            } else {
                "island.height"
            }),
            &label,
            now,
            (base, sonivitra_storage::ISLAND_HEIGHT.1),
            1.0,
            base,
        ) {
            let v = v.round();
            model.config.widgets[index].island.height = if v <= base { 0.0 } else { v };
            p.changed();
        }
    }
    let isl = model.config.widgets[index].island.clone();
    let mut next = isl.clone();
    if isl.bubble() {
        let docks = sonivitra_storage::BUBBLE_DOCKS;
        if let Some(i) = island_combo(ui, p, s, "dock", icon::LOCATION, &docks, &isl.bubble_dock) {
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
            standard().island.bubble_size,
        ) {
            next.bubble_size = v;
        }
        if isl.bubble_free() {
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
                    standard().island.bubble_pos[axis],
                ) {
                    next.bubble_pos[axis] = v;
                }
            }
        }
    }
    apply(p, model, index, next);
    // Monitor: o principal ou um escolhido.
    let current = model.config.widgets[index].placement.monitor.clone();
    if let Some(m) = monitor_setting(ui, p, s, current.as_deref(), "") {
        model.config.widgets[index].placement.monitor = m;
        model.config.settle_island(wid);
        p.changed();
    }
}

/// Capa: lado, formato, tamanho, espectro em volta e girar.
fn line_cover(ui: &mut Ui, p: &mut PageCtx, model: &mut Model, index: usize) {
    let s = model.strings;
    let isl = model.config.widgets[index].island.clone();
    let mut next = isl.clone();
    let toggle = |ui: &mut Ui, p: &mut PageCtx, key: &str, glyph: &str, desc: &str, on: bool| {
        toggle_setting(ui, p, key, glyph, s.get(key), desc, on)
    };
    if isl.bubble() {
        if let Some(v) = toggle(ui, p, "island.spin", icon::SYNC, "", isl.spin) {
            next.spin = v;
        }
        if let Some(v) = toggle(ui, p, "island.ring", icon::BARS, "", isl.bubble_ring) {
            next.bubble_ring = v;
        }
        if isl.bubble_ring
            && let Some(v) = crate::settings::modules::ring::ring_settings(ui, p, s, isl.ring_look)
        {
            next.ring_look = v;
        }
        if isl.bubble_ring
            && let Some(v) = sensitivity_setting(ui, p, s, isl.spectrum_sensitivity)
        {
            next.spectrum_sensitivity = v;
        }
    } else {
        // Capa: sem, à esquerda ou à direita, num lugar só.
        let sides = sides(&isl);
        let side = match (isl.cover, isl.cover_right) {
            (false, _) => sides[0],
            (true, false) => sides[1],
            (true, true) => sides[2],
        };
        if let Some(i) = island_combo(ui, p, s, "cover_side", icon::PICTURE, &sides, side) {
            next.cover = i != 0;
            if i != 0 {
                next.cover_right = i == 2;
            }
        }
        if isl.cover {
            let shapes = sonivitra_storage::ISLAND_COVER_SHAPES;
            if let Some(i) = island_combo(
                ui,
                p,
                s,
                "cover_shape",
                icon::PICTURE,
                &shapes,
                &isl.cover_shape,
            ) {
                next.cover_shape = shapes[i].into();
            }
            if let Some(v) = number_setting(
                ui,
                p,
                "island.cover_size",
                icon::RESIZE,
                s.get("bar_cover_size.title"),
                &format!("{:.0}%", isl.cover_size * 100.0),
                isl.cover_size,
                sonivitra_storage::ISLAND_COVER_SIZE,
                0.05,
                standard().island.cover_size,
            ) {
                next.cover_size = (v * 20.0).round() / 20.0;
            }
            if isl.cover_shape == "circle"
                && let Some(v) = toggle(ui, p, "island.cover_ring", icon::BARS, "", isl.cover_ring)
            {
                next.cover_ring = v;
            }
            if isl.cover_shape == "circle"
                && isl.cover_ring
                && let Some(v) =
                    crate::settings::modules::ring::ring_settings(ui, p, s, isl.ring_look)
            {
                next.ring_look = v;
            }
            // Quadrada, os cantos sairiam da linha: só a redonda gira.
            if isl.cover_shape == "circle"
                && let Some(v) = toggle(ui, p, "island.spin", icon::SYNC, "", isl.spin)
            {
                next.spin = v;
            }
        }
        // O espectro em volta da capa tem a mesma sensibilidade do da linha,
        // que fica na página dele.
        if !isl.line_spectrum()
            && isl.cover
            && isl.cover_shape == "circle"
            && isl.cover_ring
            && let Some(v) = sensitivity_setting(ui, p, s, isl.spectrum_sensitivity)
        {
            next.spectrum_sensitivity = v;
        }
    }
    apply(p, model, index, next);
}

/// Espectro da linha: lado, barras, estilo e sensibilidade.
fn line_spectrum(ui: &mut Ui, p: &mut PageCtx, model: &mut Model, index: usize) {
    let s = model.strings;
    let isl = model.config.widgets[index].island.clone();
    let mut next = isl.clone();
    // Espectro: sem, à esquerda ou à direita, como a capa, ou em toda a
    // parte de baixo.
    let [off, left, right] = sides(&isl);
    let places = [off, left, right, "floor"];
    let place = match (isl.floors(), isl.spectrum, isl.spectrum_left) {
        (true, ..) => places[3],
        (_, false, _) => places[0],
        (_, true, true) => places[1],
        (_, true, false) => places[2],
    };
    if let Some(i) = island_combo(ui, p, s, "spectrum_side", icon::BARS, &places, place) {
        next.spectrum = matches!(i, 1 | 2);
        if next.spectrum {
            next.spectrum_left = i == 1;
        }
        if i != 3 {
            next.floor.style.clear();
        } else if !isl.floors() {
            next.floor.style = sonivitra_storage::FLOOR_STYLE.into();
        }
    }
    if isl.floors() {
        floor_settings(ui, p, s, &mut next.floor);
    }
    if isl.spectrum && !isl.floors() {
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
            standard().island.spectrum_bars as f32,
        ) {
            next.spectrum_bars = v.round() as u32;
        }
        let styles = sonivitra_storage::ISLAND_SPECTRUM_STYLES;
        if let Some(i) = island_combo(
            ui,
            p,
            s,
            "spectrum_style",
            icon::BARS,
            &styles,
            &isl.spectrum_style,
        ) {
            next.spectrum_style = styles[i].into();
        }
    }
    if isl.line_spectrum()
        && let Some(v) = sensitivity_setting(ui, p, s, isl.spectrum_sensitivity)
    {
        next.spectrum_sensitivity = v;
    }
    apply(p, model, index, next);
}

/// Espectro de baixo: desenho, barras e altura.
fn floor_settings(
    ui: &mut Ui,
    p: &mut PageCtx,
    s: &crate::i18n::Strings,
    floor: &mut sonivitra_storage::FloorSpectrum,
) {
    use sonivitra_storage::{FLOOR_BANDS, FLOOR_HEIGHT, design::SPECTRUM_STYLES};
    let normal = sonivitra_storage::FloorSpectrum::default();
    let options: Vec<String> = SPECTRUM_STYLES
        .iter()
        .map(|v| s.get(&format!("spectrum.{v}")).to_string())
        .collect();
    let sel = SPECTRUM_STYLES
        .iter()
        .position(|v| *v == floor.style)
        .unwrap_or(0);
    if let Some(i) = combo_setting(
        ui,
        p,
        "island.floor",
        icon::BARS,
        s.get("island.spectrum_style.title"),
        "",
        &options,
        sel,
    ) {
        floor.style = SPECTRUM_STYLES[i].into();
        p.changed();
    }
    if let Some(v) = number_setting(
        ui,
        p,
        "island.floor_bands",
        icon::BARS,
        s.get("island.spectrum_bars"),
        &floor.bands.to_string(),
        floor.bands as f32,
        (FLOOR_BANDS.0 as f32, FLOOR_BANDS.1 as f32),
        1.0,
        normal.bands as f32,
    ) {
        floor.bands = v.round() as u32;
        p.changed();
    }
    if let Some(v) = number_setting(
        ui,
        p,
        "island.floor_height",
        icon::RESIZE,
        s.get("island.floor_height"),
        &format!("{:.0}%", floor.height * 100.0),
        floor.height,
        FLOOR_HEIGHT,
        0.05,
        normal.height,
    ) {
        floor.height = (v * 20.0).round() / 20.0;
        p.changed();
    }
}

/// Ícone do aplicativo na linha: lado e tamanho.
fn line_app_icon(ui: &mut Ui, p: &mut PageCtx, model: &mut Model, index: usize) {
    let s = model.strings;
    let isl = model.config.widgets[index].island.clone();
    let mut next = isl.clone();
    let sides = sides(&isl);
    let side = match (isl.app_icon, isl.app_icon_left) {
        (false, _) => sides[0],
        (true, true) => sides[1],
        (true, false) => sides[2],
    };
    if let Some(i) = island_combo(ui, p, s, "app_icon_side", icon::APPS, &sides, side) {
        next.app_icon = i != 0;
        if i != 0 {
            next.app_icon_left = i == 1;
        }
    }
    if isl.app_icon
        && let Some(v) = number_setting(
            ui,
            p,
            "island.app_icon_size",
            icon::RESIZE,
            s.get("app_icon.size"),
            &format!("{:.0}%", isl.app_icon_size * 100.0),
            isl.app_icon_size,
            sonivitra_storage::ISLAND_COVER_SIZE,
            0.05,
            standard().island.app_icon_size,
        )
    {
        next.app_icon_size = (v * 20.0).round() / 20.0;
    }
    apply(p, model, index, next);
}

/// Imagens (ou GIFs) da linha: o arquivo, o lado, o tamanho e o formato de
/// cada uma.
fn line_pictures(ui: &mut Ui, p: &mut PageCtx, model: &mut Model, index: usize) {
    use crate::settings::style::{PictureChange, picture_card};
    let s = model.strings;
    let isl = model.config.widgets[index].island.clone();
    let mut next = isl.clone();
    let mut removed = None;
    let sides = sides(&isl);
    let side_names: Vec<String> = sides
        .iter()
        .map(|v| s.get(&format!("island.picture_side.{v}")).to_string())
        .collect();
    let shapes = sonivitra_storage::ISLAND_COVER_SHAPES;
    let shape_names: Vec<String> = shapes
        .iter()
        .map(|v| s.get(&format!("island.picture_shape.{v}")).to_string())
        .collect();
    for (i, pic) in isl.pictures.iter().enumerate() {
        let key = format!("island.picture.{i}");
        if isl.pictures.len() > 1 {
            section(ui, p, &s.fmt("picture.n", &[("n", &(i + 1).to_string())]));
        }
        match picture_card(ui, p, s, &key, (s.get("picture.title"), ""), true) {
            Some(PictureChange::File(name)) => next.pictures[i].file = name,
            Some(PictureChange::Remove) => removed = Some(i),
            None => {}
        }
        let side = match (pic.visible, pic.left) {
            (false, _) => 0,
            (true, true) => 1,
            (true, false) => 2,
        };
        if let Some(n) = combo_setting(
            ui,
            p,
            &format!("{key}.side"),
            icon::ALIGN,
            s.get("island.picture_side.title"),
            "",
            &side_names,
            side,
        ) {
            next.pictures[i].visible = n != 0;
            if n != 0 {
                next.pictures[i].left = n == 1;
            }
        }
        if !pic.visible {
            continue;
        }
        let sel = shapes.iter().position(|v| *v == pic.shape).unwrap_or(1);
        if let Some(n) = combo_setting(
            ui,
            p,
            &format!("{key}.shape"),
            icon::SHAPE,
            s.get("island.picture_shape.title"),
            "",
            &shape_names,
            sel,
        ) {
            next.pictures[i].shape = shapes[n].into();
        }
        if let Some(v) = number_setting(
            ui,
            p,
            &format!("{key}.size"),
            icon::RESIZE,
            s.get("picture.size"),
            &format!("{:.0}%", pic.size * 100.0),
            pic.size,
            sonivitra_storage::ISLAND_COVER_SIZE,
            0.05,
            1.0,
        ) {
            next.pictures[i].size = (v * 20.0).round() / 20.0;
        }
    }
    if let Some(i) = removed {
        next.pictures.remove(i);
    }
    if isl.pictures.len() < sonivitra_storage::LINE_PICTURES {
        let title = if isl.pictures.is_empty() {
            "picture.title"
        } else {
            p.y += 16.0;
            "picture.add"
        };
        let texts = (s.get(title), s.get("island.picture.desc"));
        if let Some(PictureChange::File(file)) =
            picture_card(ui, p, s, "island.picture.add", texts, false)
        {
            next.pictures.push(sonivitra_storage::LinePicture {
                file,
                ..Default::default()
            });
        }
    }
    apply(p, model, index, next);
}

/// Letra da linha: posição, deslocar de tempos em tempos e texto que rola.
fn line_lyrics(ui: &mut Ui, p: &mut PageCtx, model: &mut Model, index: usize) {
    let s = model.strings;
    let isl = model.config.widgets[index].island.clone();
    let mut next = isl.clone();
    let toggle = |ui: &mut Ui, p: &mut PageCtx, key: &str, glyph: &str, desc: &str, on: bool| {
        toggle_setting(ui, p, key, glyph, s.get(key), desc, on)
    };
    if let Some(v) = toggle(ui, p, "island.line_text", icon::LYRICS, "", isl.line_text) {
        next.line_text = v;
    }
    if isl.line_text {
        // Alinhamento: no começo, no meio do espaço livre ou no meio
        // exato da ilha.
        let aligns = ["start", "between", "middle"];
        let now = match (isl.line_center, isl.line_middle) {
            (false, _) => "start",
            (true, false) => "between",
            (true, true) => "middle",
        };
        if let Some(i) = island_combo(ui, p, s, "line_align", icon::ALIGN, &aligns, now) {
            next.line_center = i > 0;
            next.line_middle = i == 2;
        }
        let rests = sonivitra_storage::ISLAND_NO_LYRICS;
        if let Some(i) = island_combo(ui, p, s, "no_lyrics", icon::MUSIC, &rests, &isl.no_lyrics) {
            next.no_lyrics = rests[i].into();
        }
    }
    let desc = s.get("island.shift_desc");
    if let Some(v) = toggle(ui, p, "island.shift", icon::SYNC, desc, isl.shift) {
        next.shift = v;
    }
    apply(p, model, index, next);
    // Texto longo da linha recolhida: rola com a velocidade da ilha.
    if !isl.bubble() && isl.line_text {
        crate::settings::modules::common::marquee_settings(ui, p, model, index, true);
    }
}

/// Cores da recolhida: a da ilha, a do espectro e as do texto.
fn line_colors(ui: &mut Ui, p: &mut PageCtx, model: &mut Model, index: usize) {
    let s = model.strings;
    let color = model.config.widgets[index].island.color.clone();
    // As do estilo da recolhida ou, sem elas, as do widget aberto.
    let w = &model.config.widgets[index];
    let own = if w.island.own.is_empty() {
        sonivitra_storage::LineColors::of(&w.appearance.custom)
    } else {
        w.island.own.clone()
    };
    let colors = color_options(&sonivitra_storage::ISLAND_COLORS, &own.background, &color);
    if let Some(i) = island_combo(ui, p, s, "color", icon::COLOR, &colors, &color) {
        let w = &mut model.config.widgets[index];
        w.island.color = colors[i].into();
        w.island.keep_colors(&w.appearance.custom);
        p.changed();
    }
    let isl = model.config.widgets[index].island.clone();
    if isl.line_spectrum() {
        let mut next = isl.clone();
        let colors = color_options(
            &sonivitra_storage::ISLAND_SPECTRUM_COLORS,
            &own.spectrum,
            &isl.spectrum_color,
        );
        if let Some(i) = island_combo(
            ui,
            p,
            s,
            "spectrum_color",
            icon::COLOR,
            &colors,
            &isl.spectrum_color,
        ) {
            next.spectrum_color = colors[i].into();
            next.keep_colors(&model.config.widgets[index].appearance.custom);
        }
        apply(p, model, index, next);
    }
    // Cores da linha recolhida (o widget aberto tem as dele, na página dele),
    // num compartimento recolhido.
    let isl = &model.config.widgets[index].island;
    let (text_color, highlight_color) = (isl.text_color.clone(), isl.highlight_color.clone());
    // Só as cores do que aparece: a bolha não tem texto, e o destaque é da
    // letra.
    let line_text = isl.line_text;
    let has_text =
        !isl.bubble() && (line_text || isl.line_spectrum() && isl.spectrum_color == "text");
    let (rest_color, gap_color) = (isl.no_lyrics_color.clone(), isl.gap_color.clone());
    // Escondendo ou apagando a letra, não há símbolo; apagado, o nome da
    // música usa essa cor.
    let gaps = model
        .config
        .lyrics_of(&model.config.widgets[index])
        .line_gaps()
        .to_string();
    let has_gap = line_text && (draws_gap(&gaps) || gaps == "dim");
    // Com o destaque desligado, toda letra é sem destaque: vale a do texto.
    let has_plain = line_text
        && model
            .config
            .lyrics_of(&model.config.widgets[index])
            .line_words()
            != "off";
    let plain_color = isl.plain_color.clone();
    let mut values = vec![text_color.clone()];
    if line_text {
        values.push(highlight_color.clone());
        if has_plain {
            values.push(plain_color.clone());
        }
        values.push(rest_color.clone());
    }
    if has_gap {
        values.push(gap_color.clone());
    }
    if has_text
        && color_group(
            ui,
            p,
            s,
            "colors.island_line",
            s.get("island.colors"),
            &values,
            false,
        )
    {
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
        if line_text
            && let Some(v) = color_setting(
                ui,
                p,
                s,
                "island.highlight_color",
                s.get("island.highlight_color"),
                &highlight_color,
            )
        {
            model.config.widgets[index].island.highlight_color = v;
            p.changed();
        }
        if has_plain
            && let Some(v) = color_setting(
                ui,
                p,
                s,
                "island.plain_color",
                s.get("color.plain"),
                &plain_color,
            )
        {
            model.config.widgets[index].island.plain_color = v;
            p.changed();
        }
        if line_text
            && let Some(v) = color_setting(
                ui,
                p,
                s,
                "island.no_lyrics_color",
                s.get("island.no_lyrics_color"),
                &rest_color,
            )
        {
            model.config.widgets[index].island.no_lyrics_color = v;
            p.changed();
        }
        if has_gap
            && let Some(v) = color_setting(
                ui,
                p,
                s,
                "island.gap_color",
                s.get("island.gap_color"),
                &gap_color,
            )
        {
            model.config.widgets[index].island.gap_color = v;
            p.changed();
        }
    }
}

/// Letra na linha recolhida: destaque e trechos sem canto dela.
pub(crate) fn line_lyrics_settings(ui: &mut Ui, p: &mut PageCtx, model: &mut Model, index: usize) {
    let s = model.strings;
    let isl = model.config.widgets[index].island.clone();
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
        // Trechos sem canto na linha recolhida.
        let modes = sonivitra_storage::LYRICS_GAPS;
        let mut options = vec![s.get("words.same").to_string()];
        options.extend(
            modes
                .iter()
                .map(|m| s.get(&format!("gaps.{m}")).to_string()),
        );
        let own = model.config.widgets[index].lyrics();
        let sel = modes
            .iter()
            .position(|m| *m == own.line_gaps)
            .map_or(0, |i| i + 1);
        if let Some(i) = combo_setting(
            ui,
            p,
            "island.line_gaps",
            icon::MUSIC,
            s.get("gaps.title"),
            s.get("island.line_gaps.desc"),
            &options,
            sel,
        ) {
            model.config.widgets[index].lyrics_mut().line_gaps = if i == 0 {
                String::new()
            } else {
                modes[i - 1].into()
            };
            p.changed();
        }
    }
}

/// Comportamento: abrir e fechar, quando some e o mouse.
pub(crate) fn behavior_settings(ui: &mut Ui, p: &mut PageCtx, model: &mut Model, index: usize) {
    let s = model.strings;
    section(ui, p, s.get("island.open_close"));
    let opens = sonivitra_storage::ISLAND_OPENS;
    let open = model.config.widgets[index].island.open.clone();
    if let Some(i) = island_combo(ui, p, s, "open", icon::MOUSE, &opens, &open) {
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
            standard().island.open_delay,
        )
    {
        model.config.widgets[index].island.open_delay = v;
        p.changed();
    }
    if !matches!(isl.open.as_str(), "always" | "never")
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
            standard().island.close_delay,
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
    if !matches!(isl.open.as_str(), "always" | "never")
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
            standard().island.track_seconds,
        )
    {
        model.config.widgets[index].island.track_seconds = v;
        p.changed();
    }

    if !isl.never_opens() {
        peek_seconds_setting(ui, p, model, index);
    }
    section(ui, p, s.get("section.mouse"));
    if let Some(v) = toggle_setting(
        ui,
        p,
        "island.click_through",
        icon::MOUSE,
        s.get("island.click_through"),
        s.get(match isl.open.as_str() {
            "click" => "island.click_through_click",
            "always" | "manual" | "never" => "island.click_through_only",
            _ => "island.click_through_desc",
        }),
        isl.click_through,
    ) {
        model.config.widgets[index].island.click_through = v;
        p.changed();
    }
    // Sem abrir, não há botões para clicar.
    if isl.click_through
        && !isl.never_opens()
        && let Some(v) = toggle_setting(
            ui,
            p,
            "island.through_all",
            icon::PLAY,
            s.get("through_all.title"),
            s.get("through_all.desc"),
            isl.click_through_all,
        )
    {
        model.config.widgets[index].island.click_through_all = v;
        p.changed();
    }
    if let Some(v) = toggle_setting(
        ui,
        p,
        "island.fullscreen_mouse",
        icon::MOUSE,
        s.get("fullscreen_mouse.title"),
        s.get("fullscreen_mouse.desc"),
        isl.fullscreen_mouse,
    ) {
        model.config.widgets[index].island.fullscreen_mouse = v;
        p.changed();
    }

    // Na frente das janelas, e quando ela some ou encolhe.
    section(ui, p, s.get("island.fullscreen_section"));
    if let Some(v) = toggle_setting(
        ui,
        p,
        "island.on_top",
        icon::PIN,
        s.get("island.on_top.title"),
        s.get("island.on_top.desc"),
        isl.on_top,
    ) {
        model.config.widgets[index].island.on_top = v;
        p.changed();
    }
    // Encolher só aparece quando muda alguma coisa.
    let idles: Vec<&str> = sonivitra_storage::ISLAND_IDLES
        .into_iter()
        .filter(|i| *i != "shrink" || isl.can_shrink())
        .collect();
    if let Some(i) = island_combo(ui, p, s, "idle", icon::HIDE, &idles, &isl.idle) {
        model.config.widgets[index].island.idle = idles[i].into();
        p.changed();
    }
    if isl.idle != "keep" && idles.contains(&isl.idle.as_str()) {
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
            standard().island.idle_seconds,
        ) {
            model.config.widgets[index].island.idle_seconds = v;
            p.changed();
        }
    }
    use crate::settings::modules::app_lists::{AppList, app_list_setting};
    if !isl.on_top {
        // Atrás das janelas, elas já a cobrem: não há o que esconder.
        for (glyph, key) in [
            (icon::FULL_SCREEN, "island.fullscreen"),
            (icon::CHROME_MAXIMIZE, "island.maximized"),
        ] {
            toggle_unavailable(ui, p, glyph, s.get(key), s.get("island.behind"));
        }
        if app_list_setting(ui, p, model, index, AppList::Show) {
            p.changed();
        }
        return;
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
        "",
        isl.hide_maximized,
    ) {
        model.config.widgets[index].island.hide_maximized = v;
        p.changed();
    }
    for list in [AppList::Hide, AppList::Show] {
        if app_list_setting(ui, p, model, index, list) {
            p.changed();
        }
    }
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
