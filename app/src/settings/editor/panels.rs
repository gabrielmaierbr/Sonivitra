//! Os painéis embaixo da tela do editor: teclado, lista de elementos,
//! posição em números, organizar (centralizar e camadas) e propriedades.

use sonivitra_render::Rect;
use sonivitra_storage::design::{Design, MAX_SIZE, MIN_SIZE, PartId};

use super::{bbox, bg_rect, change, editable, part_name, shift_inset};
use crate::settings::modules::combo::combo_setting;
use crate::settings::modules::common::{buttons_settings, controls_combo};
use crate::settings::modules::heading::section;
use crate::settings::modules::toggle::toggle_setting;
use crate::settings::ui::{Key, Ui, icon, id};
use crate::settings::{Model, PageCtx};

/// Setas movem os selecionados (Shift: 8 px); Delete os esconde.
pub(super) fn keyboard(ui: &mut Ui, p: &mut PageCtx, model: &mut Model, index: usize) {
    if ui.editing() {
        return;
    }
    let step = if ui.shift() { 8.0 } else { 1.0 };
    let (mut dx, mut dy) = (0.0, 0.0);
    if ui.key(Key::Left) {
        dx -= step;
    }
    if ui.key(Key::Right) {
        dx += step;
    }
    if ui.key(Key::Up) {
        dy -= step;
    }
    if ui.key(Key::Down) {
        dy += step;
    }
    let moved = dx != 0.0 || dy != 0.0;
    if p.editor.background {
        if moved {
            change(p, model, index, |d| {
                d.background.inset = shift_inset(d, dx, dy);
            });
        }
        return;
    }
    let d = &model.config.widgets[index].design;
    let parts: Vec<PartId> = p
        .editor
        .selection()
        .into_iter()
        .filter(|&q| !d.locked(q))
        .collect();
    if moved && let Some([bx, by, bw, bh]) = bbox(d, &parts) {
        // Todos juntos, sem passar da borda (a distância entre eles fica).
        let [sw, sh] = d.size;
        let ox = dx.max(-bx).min((sw - bx - bw).max(0.0));
        let oy = dy.max(-by).min((sh - by - bh).max(0.0));
        change(p, model, index, |d| {
            for &part in &parts {
                let r = d.rect_mut(part);
                r[0] += ox;
                r[1] += oy;
            }
        });
    }
    if ui.key(Key::Delete) && !parts.is_empty() {
        change(p, model, index, |d| {
            for &part in &parts {
                d.set_visible(part, false);
            }
        });
        p.editor.select(None);
    }
}

/// Lista de elementos, de cima para baixo nas camadas, e o fundo por último:
/// selecionar (Ctrl junta), mostrar/esconder, travar.
pub(super) fn elements(ui: &mut Ui, p: &mut PageCtx, model: &mut Model, index: usize) {
    let s = model.strings;
    section(ui, p, s.get("editor.elements"));
    let d = model.config.widgets[index].design.clone();
    // A janela do OBS não tem botões.
    let obs = model.config.widgets[index].placement.on_obs();
    let parts: Vec<PartId> = d
        .layers()
        .into_iter()
        .rev()
        .filter(|p| !(obs && is_button(*p)))
        .collect();
    let controls_on = model.config.widgets[index].appearance.controls != "none";
    let row_h = (36.0 * ui.st.k).max(40.0);
    let card = Rect::new(p.x, p.y, p.w, (parts.len() + 1) as f32 * row_h + 8.0);
    ui.card(card);
    let ctrl = ui.ctrl();
    let row_at = |i: usize| {
        Rect::new(
            card.x + 4.0,
            card.y + 4.0 + i as f32 * row_h,
            card.w - 8.0,
            row_h,
        )
    };
    let n = parts.len();
    for (i, part) in parts.into_iter().enumerate() {
        let row = row_at(i);
        let key = part_name(part);
        let visible = if is_button(part) {
            controls_on && d.visible(part)
        } else {
            d.visible(part)
        };
        let locked = d.locked(part);
        // Botões à direita: mostrar e travar.
        let lock_r = Rect::new(row.right() - 40.0, row.y + (row_h - 32.0) / 2.0, 36.0, 32.0);
        let eye_r = Rect::new(lock_r.x - 40.0, lock_r.y, 36.0, 32.0);
        let label_r = Rect::new(row.x, row.y, eye_r.x - row.x - 8.0, row.h);
        if ui.nav_item(
            id(&format!("el.{key}")),
            label_r,
            glyph(part),
            s.get(key),
            p.editor.is_selected(part),
        ) {
            if ctrl {
                p.editor.toggle(part);
            } else {
                p.editor.select(Some(part));
            }
        }
        let g = if visible { icon::VIEW } else { icon::HIDE };
        if ui.icon_button(id(&format!("eye.{key}")), eye_r, g) {
            if is_button(part) && !controls_on {
                // Ao mostrar de novo, ficam no próprio lugar, com o mouse.
                model.config.widgets[index].appearance.controls = "hover".into();
                change(p, model, index, |d| d.set_visible(part, true));
                p.changed();
            } else {
                change(p, model, index, |d| d.set_visible(part, !visible));
            }
        }
        let g = if locked { icon::LOCK } else { icon::UNLOCK };
        if ui.icon_button(id(&format!("lock.{key}")), lock_r, g) {
            change(p, model, index, |d| d.set_locked(part, !locked));
        }
    }
    let row = row_at(n);
    let label_r = Rect::new(row.x, row.y, row.w - 88.0, row.h);
    if ui.nav_item(
        id("el.background"),
        label_r,
        icon::BACKGROUND,
        s.get("section.background"),
        p.editor.background,
    ) {
        p.editor.select_background();
    }
    p.y += card.h + 8.0;
}

/// Um dos botões de reprodução?
fn is_button(part: PartId) -> bool {
    matches!(part, PartId::Previous | PartId::Play | PartId::Next)
}

fn glyph(part: PartId) -> &'static str {
    match part {
        PartId::Cover => icon::PHOTO,
        PartId::Title | PartId::Artist => icon::FONT,
        PartId::Spectrum => icon::BARS,
        PartId::Previous => icon::PREVIOUS,
        PartId::Play => icon::PLAY,
        PartId::Next => icon::NEXT,
        PartId::Lyrics => icon::LYRICS,
        PartId::Progress => icon::PROGRESS,
        PartId::Picture
        | PartId::Picture2
        | PartId::Picture3
        | PartId::Picture4
        | PartId::Picture5
        | PartId::Picture6 => icon::PICTURE,
        PartId::Shuffle => icon::SHUFFLE,
        PartId::Repeat => icon::REPEAT,
        PartId::AppIcon => icon::APPS,
    }
}

/// Número sem casas quando é inteiro.
fn number(v: f32) -> String {
    if (v - v.round()).abs() < 0.05 {
        format!("{v:.0}")
    } else {
        format!("{v:.1}")
    }
}

/// Posição, tamanho e giro em números (do elemento principal, do fundo ou
/// do widget).
pub(super) fn position(ui: &mut Ui, p: &mut PageCtx, model: &mut Model, index: usize) {
    let s = model.strings;
    let d = model.config.widgets[index].design.clone();
    let part = p
        .editor
        .selected
        .filter(|&part| editable(model, index, &d, part));
    let bg = p.editor.background;
    let (title, values, labels): (String, Vec<f32>, &[&str]) = match part {
        // O fundo: só largura e altura (o que fica dentro dele é que se
        // posiciona e centraliza).
        _ if bg => (
            s.get("section.background").to_string(),
            bg_rect(&d)[2..].to_vec(),
            &["editor.w", "editor.h"],
        ),
        Some(part) => {
            let mut v = d.rect(part).to_vec();
            v.push(d.rotation(part));
            (
                s.fmt("editor.position_of", &[("part", s.get(part_name(part)))]),
                v,
                &[
                    "editor.x",
                    "editor.y",
                    "editor.w",
                    "editor.h",
                    "editor.rotation",
                ],
            )
        }
        None => (
            s.get("editor.widget_size").to_string(),
            d.size.to_vec(),
            &["editor.w", "editor.h"],
        ),
    };
    section(ui, p, &title);
    let card = Rect::new(p.x, p.y, p.w, 76.0 * ui.st.k.max(1.0));
    ui.card(card);
    let n = labels.len() as f32;
    let field_w = ((card.w - 32.0 - 12.0 * (n - 1.0)) / n).min(160.0);
    let tag = if bg {
        "background"
    } else {
        part.map_or("widget", part_name)
    };
    for (i, key) in labels.iter().enumerate() {
        let x = card.x + 16.0 + i as f32 * (field_w + 12.0);
        ui.text(
            s.get(key),
            &ui.st.caption,
            Rect::new(x, card.y + 8.0, field_w, 18.0 * ui.st.k),
            ui.theme.text2,
        );
        let r = Rect::new(x, card.y + 8.0 + 20.0 * ui.st.k, field_w, 32.0);
        if let Some(new) = ui.text_box(id(&format!("num.{tag}.{key}")), r, &number(values[i]), 6)
            && let Ok(v) = new.trim().replace(',', ".").parse::<f32>()
        {
            change(p, model, index, |d| match part {
                // O widget cresce ou encolhe junto, mantendo o recuo (o
                // cartão não pode passar do widget).
                _ if bg => {
                    let inset = d.background.inset;
                    d.size[i] = (v + inset[i] + inset[i + 2]).clamp(MIN_SIZE, MAX_SIZE);
                }
                Some(part) if i == 4 => d.set_rotation(part, v),
                Some(part) => d.rect_mut(part)[i] = v,
                None => d.size[i] = v.clamp(MIN_SIZE, MAX_SIZE),
            });
        }
    }
    p.y += card.h + 8.0;
}

#[derive(Clone, Copy, PartialEq)]
enum Arrange {
    Center(usize),
    /// Camadas: (subir, até o fim).
    Layer(bool, bool),
}

/// Centralizar no widget (a seleção inteira, com as distâncias entre os
/// elementos) e mudar de camada.
pub(super) fn arrange(ui: &mut Ui, p: &mut PageCtx, model: &mut Model, index: usize) {
    let s = model.strings;
    let d = &model.config.widgets[index].design;
    let sel: Vec<PartId> = p
        .editor
        .selection()
        .into_iter()
        .filter(|&q| editable(model, index, d, q))
        .collect();
    // O fundo não se centraliza: as coisas é que se centralizam nele.
    if sel.is_empty() || p.editor.background {
        return;
    }
    section(ui, p, s.get("editor.arrange"));
    let acts = [
        (Arrange::Center(0), "editor.center_h"),
        (Arrange::Center(1), "editor.center_v"),
        (Arrange::Layer(true, true), "editor.to_front"),
        (Arrange::Layer(true, false), "editor.forward"),
        (Arrange::Layer(false, false), "editor.backward"),
        (Arrange::Layer(false, true), "editor.to_back"),
    ];
    // Centralizar numa linha, camadas na outra (e quebra se não couber).
    let (pad, gap, bh) = (16.0, 8.0, 32.0);
    let inner = p.w - 2.0 * pad;
    let mut spots = Vec::new();
    let (mut x, mut y) = (0.0, 0.0);
    for (i, (_, key)) in acts.iter().enumerate() {
        let w = ui.st.body.measure(s.get(key), 400.0).0 + 32.0;
        if (x > 0.0 && x + w > inner) || i == 2 {
            x = 0.0;
            y += bh + gap;
        }
        spots.push((x, y, w));
        x += w + gap;
    }
    let card = Rect::new(p.x, p.y, p.w, y + bh + 24.0);
    ui.card(card);
    let mut chosen = None;
    for ((act, key), (x, y, w)) in acts.iter().zip(spots) {
        let r = Rect::new(card.x + pad + x, card.y + 12.0 + y, w, bh);
        if ui.button(id(&format!("arrange.{key}")), r, s.get(key), false) {
            chosen = Some(*act);
        }
    }
    p.y += card.h + 8.0;
    match chosen {
        Some(Arrange::Center(axis)) => change(p, model, index, |d| {
            let movable: Vec<PartId> = sel.iter().copied().filter(|&q| !d.locked(q)).collect();
            if let Some(b) = bbox(d, &movable) {
                let off = d.size[axis] / 2.0 - (b[axis] + b[axis + 2] / 2.0);
                for &q in &movable {
                    d.rect_mut(q)[axis] += off;
                }
            }
        }),
        Some(Arrange::Layer(up, to_end)) => change(p, model, index, |d| {
            let mut order = d.layers();
            restack(&mut order, &sel, up, to_end, &|q| d.visible(q));
            d.set_layers(&order);
        }),
        None => {}
    }
}

/// Muda de camada os elementos `sel` em `order` (de baixo para cima),
/// mantendo a ordem entre eles. Um passo pula os escondidos (subir atrás de
/// algo que não aparece não muda nada na tela).
fn restack(
    order: &mut Vec<PartId>,
    sel: &[PartId],
    up: bool,
    to_end: bool,
    shown: &dyn Fn(PartId) -> bool,
) {
    let mut moving: Vec<PartId> = order.iter().copied().filter(|q| sel.contains(q)).collect();
    if up != to_end {
        moving.reverse();
    }
    for part in moving {
        let Some(i) = order.iter().position(|&q| q == part) else {
            continue;
        };
        order.remove(i);
        let other = |k: &usize| shown(order[*k]) && !sel.contains(&order[*k]);
        let j = match (up, to_end) {
            (true, true) => order.len(),
            (false, true) => 0,
            (true, false) => (i..order.len()).find(other).map_or(i, |k| k + 1),
            (false, false) => (0..i).rev().find(other).unwrap_or(i),
        };
        order.insert(j, part);
    }
}

/// Propriedades do elemento selecionado (por enquanto, os textos).
pub(super) fn properties(ui: &mut Ui, p: &mut PageCtx, model: &mut Model, index: usize) {
    let s = model.strings;
    if p.editor.background {
        // As mesmas opções da aparência do widget, com desfazer.
        section(ui, p, s.get("section.background"));
        let before = model.config.widgets[index].design.clone();
        crate::settings::style::background_settings(ui, p, model, index);
        if model.config.widgets[index].design != before {
            p.editor.remember(before);
        }
        return;
    }
    if p.editor.selected.is_some_and(is_button) {
        section(ui, p, s.get("part.controls"));
        if let Some(c) = controls_combo(ui, p, model, index) {
            model.config.widgets[index].appearance.controls = c.into();
            p.changed();
        }
        if let Some((b, fx)) = buttons_settings(ui, p, model, index) {
            change(p, model, index, |d| {
                d.buttons = b;
                d.effects.buttons = fx;
            });
        }
        return;
    }
    if p.editor.selected == Some(PartId::Progress) {
        section(ui, p, s.get("part.progress"));
        let pr = model.config.widgets[index].design.progress.clone();
        // Os desenhos de sempre e, depois, os efeitos dos componentes (estes
        // ficam em `effects`, com as cores deles).
        let styles = sonivitra_storage::design::PROGRESS_STYLES;
        let effects = sonivitra_storage::effects::PROGRESS;
        let options: Vec<String> = styles
            .iter()
            .map(|v| s.get(&format!("progress_style.{v}")).to_string())
            .chain(
                effects
                    .iter()
                    .map(|(k, _, _)| s.get(&format!("fx_progress.{k}")).to_string()),
            )
            .collect();
        let current = if pr.style.is_empty() {
            "line"
        } else {
            pr.style.as_str()
        };
        let fx = model.config.widgets[index].design.effects.progress.as_ref();
        let sel = fx
            .and_then(|e| effects.iter().position(|(k, _, _)| *k == e.style))
            .map(|i| styles.len() + i)
            .unwrap_or_else(|| styles.iter().position(|v| *v == current).unwrap_or(0));
        if let Some(i) = combo_setting(
            ui,
            p,
            "progress_style",
            icon::PROGRESS,
            s.get("progress_style.title"),
            "",
            &options,
            sel,
        ) {
            match styles.get(i) {
                Some(v) => {
                    let v = if i == 0 { String::new() } else { v.to_string() };
                    change(p, model, index, move |d| {
                        d.progress.style = v;
                        d.effects.progress = None;
                    });
                }
                None => {
                    let e =
                        sonivitra_storage::effects::Effect::progress(effects[i - styles.len()].0);
                    change(p, model, index, move |d| d.effects.progress = e);
                }
            }
        }
        let fx = model.config.widgets[index].design.effects.progress.clone();
        if let Some(e) = crate::settings::modules::color::fx_colors(
            ui,
            p,
            s,
            "fx.progress",
            fx.as_ref(),
            &sonivitra_storage::effects::PROGRESS,
        ) {
            change(p, model, index, move |d| d.effects.progress = Some(e));
        }
        // Os efeitos têm a ponta deles.
        if fx.is_none()
            && let Some(v) = toggle_setting(
                ui,
                p,
                "progress_knob",
                icon::PROGRESS,
                s.get("progress_knob.title"),
                "",
                pr.knob,
            )
        {
            change(p, model, index, |d| d.progress.knob = v);
        }
        if let Some(v) = toggle_setting(
            ui,
            p,
            "progress_times",
            icon::STOPWATCH,
            s.get("progress_times.title"),
            s.get("progress_times.desc"),
            pr.times,
        ) {
            change(p, model, index, |d| d.progress.times = v);
        }
        return;
    }
    let Some(part @ (PartId::Title | PartId::Artist | PartId::Lyrics)) = p.editor.selected else {
        return;
    };
    let text = |d: &Design| match part {
        PartId::Title => d.title.clone(),
        PartId::Lyrics => d.lyrics.clone(),
        _ => d.artist.clone(),
    };
    let t = text(&model.config.widgets[index].design);
    section(ui, p, s.get("editor.text"));
    const ALIGN: [&str; 3] = ["left", "center", "right"];
    let options: Vec<String> = ["align.left", "align.center", "align.right"]
        .iter()
        .map(|k| s.get(k).to_string())
        .collect();
    let sel = ALIGN.iter().position(|a| *a == t.align).unwrap_or(0);
    fn pick(d: &mut Design, part: PartId) -> &mut sonivitra_storage::design::Text {
        match part {
            PartId::Title => &mut d.title,
            PartId::Lyrics => &mut d.lyrics,
            _ => &mut d.artist,
        }
    }
    if let Some(i) = combo_setting(
        ui,
        p,
        "align",
        icon::ALIGN,
        s.get("align.title"),
        "",
        &options,
        sel,
    ) {
        change(p, model, index, |d| pick(d, part).align = ALIGN[i].into());
    }
    const SIZES: [f32; 9] = [10.0, 12.0, 13.0, 14.0, 16.0, 18.0, 22.0, 28.0, 36.0];
    let options: Vec<String> = SIZES.iter().map(|v| format!("{v:.0}")).collect();
    let sel = SIZES
        .iter()
        .position(|&v| v >= t.size - 0.5)
        .unwrap_or(SIZES.len() - 1);
    if let Some(i) = combo_setting(
        ui,
        p,
        "font_size",
        icon::FONT,
        s.get("text.size"),
        "",
        &options,
        sel,
    ) {
        change(p, model, index, |d| pick(d, part).size = SIZES[i]);
    }
    if let Some(v) = toggle_setting(ui, p, "bold", icon::BOLD, s.get("text.bold"), "", t.bold) {
        change(p, model, index, |d| pick(d, part).bold = v);
    }
    if part == PartId::Lyrics
        && let Some(v) = toggle_setting(
            ui,
            p,
            "lyrics_single",
            icon::LYRICS,
            s.get("lyrics_single.title"),
            s.get("lyrics_single.desc"),
            t.single,
        )
    {
        change(p, model, index, |d| d.lyrics.single = v);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn camadas_mantem_a_ordem_entre_os_selecionados() {
        use PartId::*;
        let all = |_| true;
        let mut o = vec![Cover, Title, Artist, Lyrics];
        restack(&mut o, &[Cover, Title], true, true, &all);
        assert_eq!(o, [Artist, Lyrics, Cover, Title]);
        restack(&mut o, &[Cover, Title], false, true, &all);
        assert_eq!(o, [Cover, Title, Artist, Lyrics]);
        restack(&mut o, &[Cover, Title], true, false, &all);
        assert_eq!(o, [Artist, Cover, Title, Lyrics]);
        restack(&mut o, &[Title], false, false, &all);
        assert_eq!(o, [Artist, Title, Cover, Lyrics]);
        // Um passo pula o escondido.
        let mut o = vec![Cover, Title, Artist];
        restack(&mut o, &[Cover], true, false, &|q| q != Title);
        assert_eq!(o, [Title, Artist, Cover]);
    }
}
