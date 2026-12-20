//! Lista negra (aplicativos em que um widget sempre por cima ou a ilha some)
//! e lista branca (em que fica à vista): escolher entre os abertos e tirar.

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

/// Uma das duas listas.
#[derive(Clone, Copy, PartialEq)]
pub(crate) enum AppList {
    Hide,
    Show,
}

impl AppList {
    fn of(self, w: &mut sonivitra_storage::WidgetConfig) -> &mut Vec<String> {
        match self {
            AppList::Hide => &mut w.placement.hide_in,
            AppList::Show => &mut w.placement.show_in,
        }
    }
}

/// A lista `which` do widget `index`; devolve `true` se mudou. Um aplicativo
/// fica numa lista só: posto nesta, sai da outra.
pub(crate) fn app_list_setting(
    ui: &mut Ui,
    p: &mut PageCtx,
    model: &mut Model,
    index: usize,
    which: AppList,
) -> bool {
    let s = model.strings;
    let w = &mut model.config.widgets[index];
    let island = w.placement.on_island();
    let (key, glyph, other) = match which {
        AppList::Hide => ("hide_apps", icon::HIDE, AppList::Show),
        AppList::Show => ("show_apps", icon::VIEW, AppList::Hide),
    };
    let list = which.of(w).clone();
    let choices: Vec<String> = open_apps()
        .into_iter()
        .filter(|a| !list.contains(a))
        .collect();
    let mut options = vec![s.get("app_list.add").to_string()];
    options.extend(choices.iter().cloned());
    let mut changed = false;
    let desc = if island { "desc_island" } else { "desc" };
    if let Some(i) = combo_setting(
        ui,
        p,
        key,
        glyph,
        s.get(&format!("{key}.title")),
        s.get(&format!("{key}.{desc}")),
        &options,
        0,
    ) && i > 0
    {
        let app = choices[i - 1].clone();
        other.of(w).retain(|a| *a != app);
        which.of(w).push(app);
        changed = true;
    }
    let label = s.get("app_list.remove");
    let bw = ui.st.body.measure(label, 400.0).0 + 40.0;
    for app in &list {
        let (_, c) = setting_card(ui, p, icon::APPS, app, "", bw);
        if ui.button(
            id(&format!("{key}.remove.{app}")),
            Rect::new(c.x, c.y + (c.h - 32.0) / 2.0, c.w, 32.0),
            label,
            false,
        ) {
            which.of(w).retain(|a| a != app);
            changed = true;
        }
    }
    changed
}
