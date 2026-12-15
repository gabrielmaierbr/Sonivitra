//! Exportar e importar a ilha.

use sonivitra_render::Rect;

use crate::settings::modules::card::setting_card;
use crate::settings::ui::{Ui, icon, id};
use crate::settings::{Model, PageCtx, files, import};

/// Exportar a ilha para um arquivo e importar uma salva (sugere a pasta
/// `dynamic_island` dos dados). O que se importa aparece na prévia antes
/// de valer.
pub(crate) fn island_share(ui: &mut Ui, p: &mut PageCtx, model: &mut Model, index: usize) {
    let s = model.strings;
    let folder = sonivitra_storage::layout::island_dir(model.config_path);
    let wid = model.config.widgets[index].id;
    let waiting = import::pending_for(p, wid).map(|x| import::pending_notice(s, x));
    let desc = waiting
        .clone()
        .or_else(|| p.notice.clone())
        .unwrap_or_else(|| s.get("island.share_desc").to_string());
    let (_, c) = setting_card(ui, p, icon::SHARE, s.get("island.share"), &desc, 248.0);
    let y = c.y + (c.h - 32.0) / 2.0;
    if waiting.is_some() {
        import::pending_buttons(ui, p, model, index, y, c.x);
        return;
    }
    if ui.button(
        id("island.export"),
        Rect::new(c.x, y, 120.0, 32.0),
        s.get("share.export"),
        false,
    ) && let Some(path) = files::save_toml(
        p.hwnd,
        s.get("share.export"),
        s.get("island.share_kind"),
        s.get("island.title"),
        &folder,
    ) {
        let w = &model.config.widgets[index];
        *p.notice = Some(match sonivitra_storage::layout::export_island(w, &path) {
            Ok(()) => s.fmt("share.exported", &[("file", &path.display().to_string())]),
            Err(e) => s.fmt("share.error", &[("error", &e.to_string())]),
        });
    }
    if ui.button(
        id("island.import"),
        Rect::new(c.x + 128.0, y, 120.0, 32.0),
        s.get("share.import"),
        false,
    ) && let Some(path) = files::open_style(
        p.hwnd,
        s.get("share.import"),
        s.get("island.share_kind"),
        "*.toml",
        Some(&folder),
    ) {
        let current = &model.config.widgets[index];
        match import::read(s, &path, current, import::Target::Island) {
            Ok(pending) => {
                *p.notice = None;
                *p.pending = Some(pending);
            }
            // Os avisos antigos da ilha já são frases inteiras.
            Err(e) if path.extension().is_some_and(|x| x == "toml") => *p.notice = Some(e),
            Err(e) => *p.notice = Some(s.fmt("share.error", &[("error", &e)])),
        }
    }
}
