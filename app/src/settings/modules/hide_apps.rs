//! Aplicativos em que um widget (sempre por cima) ou a ilha some: escolher
//! entre os abertos e tirar da lista.

use std::cell::RefCell;
use std::time::{Duration, Instant};

use sonivitra_render::Rect;

use crate::settings::modules::card::setting_card;
use crate::settings::modules::combo::combo_setting;
use crate::settings::ui::{Ui, icon, id};
use crate::settings::{Model, PageCtx};

thread_local! {
    /// Aplicativos abertos, lidos de tempos em tempos (não a cada quadro).
    static OPEN: RefCell<Option<(Instant, Vec<String>)>> = const { RefCell::new(None) };
}

fn open_apps() -> Vec<String> {
    OPEN.with(|cell| {
        let mut cell = cell.borrow_mut();
        let stale = cell
            .as_ref()
            .is_none_or(|(at, _)| at.elapsed() > Duration::from_secs(3));
        if stale {
            *cell = Some((Instant::now(), sonivitra_platform::apps::open()));
        }
        cell.as_ref().map(|(_, l)| l.clone()).unwrap_or_default()
    })
}

/// Lista de aplicativos em que o widget `index` some; devolve `true` se
/// mudou.
pub(crate) fn hide_apps_setting(
    ui: &mut Ui,
    p: &mut PageCtx,
    model: &mut Model,
    index: usize,
) -> bool {
    let s = model.strings;
    let list = model.config.widgets[index].placement.hide_in.clone();
    let choices: Vec<String> = open_apps()
        .into_iter()
        .filter(|a| !list.contains(a))
        .collect();
    let mut options = vec![s.get("hide_apps.add").to_string()];
    options.extend(choices.iter().cloned());
    let mut changed = false;
    if let Some(i) = combo_setting(
        ui,
        p,
        "hide_apps",
        icon::HIDE,
        s.get("hide_apps.title"),
        s.get("hide_apps.desc"),
        &options,
        0,
    ) && i > 0
    {
        model.config.widgets[index]
            .placement
            .hide_in
            .push(choices[i - 1].clone());
        changed = true;
    }
    let label = s.get("hide_apps.remove");
    let bw = ui.st.body.measure(label, 400.0).0 + 40.0;
    for app in &list {
        let (_, c) = setting_card(ui, p, icon::APPS, app, "", bw);
        if ui.button(
            id(&format!("hide_apps.remove.{app}")),
            Rect::new(c.x, c.y + (c.h - 32.0) / 2.0, c.w, 32.0),
            label,
            false,
        ) {
            model.config.widgets[index]
                .placement
                .hide_in
                .retain(|a| a != app);
            changed = true;
        }
    }
    changed
}
