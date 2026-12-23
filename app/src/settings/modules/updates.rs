//! Cartões de atualização (na página Geral e na lista de widgets).

use sonivitra_render::Rect;

use crate::settings::modules::card::setting_card;
use crate::settings::ui::{Ui, icon, id};
use crate::settings::{Model, PageCtx, UpdateAction};

/// Cartões de atualização. Na página Widgets só aparecem a pergunta da
/// primeira vez e uma versão nova não ignorada; em Geral, sempre o estado.
pub(crate) fn update_cards(ui: &mut Ui, p: &mut PageCtx, model: &mut Model, general: bool) {
    use crate::updater::Status;
    let s = model.strings;
    let version = env!("CARGO_PKG_VERSION");
    let button_w = |ui: &Ui, label: &str| ui.st.body.measure(label, 500.0).0 + 32.0;

    // Pergunta da primeira vez (só fora de Geral, onde o botão já responde).
    if !general && model.config.updates.check == "ask" {
        let (allow, deny) = (s.get("update.allow"), s.get("update.deny"));
        let (wa, wd) = (button_w(ui, allow), button_w(ui, deny));
        let (_, c) = setting_card(
            ui,
            p,
            icon::UPDATE,
            s.get("update.ask.title"),
            s.get("update.desc"),
            wa + wd + 8.0,
        );
        let y = c.y + (c.h - 32.0) / 2.0;
        if ui.button(id("update.allow"), Rect::new(c.x, y, wa, 32.0), allow, true) {
            model.config.updates.check = "on".into();
            p.changed();
            p.outcome.update = Some(UpdateAction::Check);
        }
        if ui.button(
            id("update.deny"),
            Rect::new(c.x + wa + 8.0, y, wd, 32.0),
            deny,
            false,
        ) {
            model.config.updates.check = "off".into();
            p.changed();
        }
        p.y += 8.0;
    }

    let skipped = |v: &str| model.config.updates.skip == v;
    let (title, desc, buttons): (String, String, Vec<(&str, &str, bool)>) = match model.update {
        Status::Available(r) if general || !skipped(&r.version) => {
            let mut b = Vec::new();
            if r.installable() {
                b.push(("update.install", s.get("update.install"), true));
            } else {
                b.push(("update.page", s.get("update.page"), true));
            }
            b.push(("update.notes", s.get("update.notes"), false));
            if !skipped(&r.version) {
                b.push(("update.skip", s.get("update.skip"), false));
            }
            // Só o aviso: as notas ficam no botão "Novidades".
            let desc = if r.installable() {
                String::new()
            } else {
                s.get("update.manual").to_string()
            };
            (
                s.fmt("update.available", &[("version", r.version.as_str())]),
                desc,
                b,
            )
        }
        Status::Downloading(r, frac) => {
            let pct = frac.map_or(String::new(), |f| format!(" {:.0}%", f * 100.0));
            (
                s.fmt(
                    "update.downloading",
                    &[("version", r.version.as_str()), ("percent", &pct)],
                ),
                s.get("update.downloading.desc").to_string(),
                Vec::new(),
            )
        }
        Status::Installing(r) | Status::Installed(r) => (
            s.fmt("update.installing", &[("version", r.version.as_str())]),
            s.get("update.installing.desc").to_string(),
            Vec::new(),
        ),
        Status::Failed(e) if general => (
            s.get("update.failed").to_string(),
            if e.starts_with("HTTP 403") || e.starts_with("HTTP 429") {
                s.get("update.busy").to_string()
            } else {
                e.clone()
            },
            vec![("update.check", s.get("update.check"), false)],
        ),
        Status::Checking if general => (
            s.get("update.checking").to_string(),
            String::new(),
            Vec::new(),
        ),
        Status::UpToDate if general => (
            s.fmt("update.uptodate", &[("version", version)]),
            String::new(),
            vec![("update.check", s.get("update.check"), false)],
        ),
        Status::Idle if general => (
            s.fmt("update.current", &[("version", version)]),
            String::new(),
            vec![("update.check", s.get("update.check"), false)],
        ),
        _ => return,
    };
    let widths: Vec<f32> = buttons.iter().map(|b| button_w(ui, b.1)).collect();
    let control_w = widths.iter().sum::<f32>() + 8.0 * buttons.len().saturating_sub(1) as f32;
    let (_, c) = setting_card(ui, p, icon::UPDATE, &title, &desc, control_w);
    let y = c.y + (c.h - 32.0) / 2.0;
    let mut x = c.x;
    for ((key, label, accent), w) in buttons.into_iter().zip(widths) {
        if ui.button(id(key), Rect::new(x, y, w, 32.0), label, accent) {
            match (key, model.update) {
                ("update.install", _) => p.outcome.update = Some(UpdateAction::Install),
                ("update.check", _) => p.outcome.update = Some(UpdateAction::Check),
                ("update.page" | "update.notes", Status::Available(r)) => {
                    crate::modules::links::open_url(&r.page)
                }
                ("update.skip", Status::Available(r)) => {
                    model.config.updates.skip = r.version.clone();
                    p.changed();
                }
                _ => {}
            }
        }
        x += w + 8.0;
    }
    if !general {
        p.y += 8.0;
    }
}
