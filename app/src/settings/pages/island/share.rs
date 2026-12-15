//! Exportar e importar a ilha.

use sonivitra_render::Rect;

use crate::settings::modules::card::setting_card;
use crate::settings::ui::{Ui, icon, id};
use crate::settings::{Model, PageCtx, files};

/// Exportar a ilha para um arquivo e importar uma salva (sugere a pasta
/// `dynamic_island` dos dados).
pub(crate) fn island_share(ui: &mut Ui, p: &mut PageCtx, model: &mut Model, index: usize) {
    let s = model.strings;
    let folder = sonivitra_storage::layout::island_dir(model.config_path);
    let desc = p
        .notice
        .clone()
        .unwrap_or_else(|| s.get("island.share_desc").to_string());
    let (_, c) = setting_card(ui, p, icon::SHARE, s.get("island.share"), &desc, 248.0);
    let y = c.y + (c.h - 32.0) / 2.0;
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
    ) && let Some(path) = files::open_toml(
        p.hwnd,
        s.get("share.import"),
        s.get("island.share_kind"),
        &folder,
    ) {
        let big = std::fs::metadata(&path).is_ok_and(|m| m.len() > 256 * 1024);
        let read = if big {
            Err(s.get("share.too_big").to_string())
        } else {
            sonivitra_storage::layout::import_island(&path).map_err(|e| match e {
                sonivitra_storage::Error::NewerVersion(_) => s.get("share.newer").to_string(),
                _ => s.get("island.share_invalid").to_string(),
            })
        };
        *p.notice = Some(match read {
            Ok(mut w) => {
                // Continua sendo a mesma ilha (mesmo id), com o resto do arquivo.
                w.id = model.config.widgets[index].id;
                let name = path
                    .file_stem()
                    .map(|n| n.to_string_lossy().into_owned())
                    .unwrap_or_default();
                model.config.widgets[index] = w;
                p.changed();
                s.fmt("island.imported", &[("name", &name)])
            }
            Err(e) => e,
        });
    }
}
