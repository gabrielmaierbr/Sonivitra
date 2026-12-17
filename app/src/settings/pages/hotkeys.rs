//! Página Atalhos: teclas globais.

use sonivitra_render::Rect;

use crate::settings::modules::card::setting_card;
use crate::settings::modules::heading::{page_header, section};
use crate::settings::ui::{Ui, icon, id};
use crate::settings::{Model, PageCtx, ui};

/// Aba Atalhos: teclas globais, todas vazias até o usuário escolher.
pub(crate) fn page_hotkeys(ui: &mut Ui, p: &mut PageCtx, model: &mut Model) {
    let s = model.strings;
    page_header(ui, p, s.get("hotkeys.title"), "", None);
    let groups: [(&str, &[(&str, &str)]); 3] = [
        (
            "hotkeys.music",
            &[
                ("play_pause", icon::PLAY),
                ("next", icon::NEXT),
                ("previous", icon::PREVIOUS),
            ],
        ),
        (
            "hotkeys.widgets",
            &[
                ("peek", icon::VIEW),
                ("click_through", icon::MOUSE),
                ("show_hide", icon::HIDE),
            ],
        ),
        (
            "island.title",
            &[("island_peek", icon::VIEW), ("island", icon::ISLAND)],
        ),
    ];
    for (head, actions) in groups {
        section(ui, p, s.get(head));
        for &(action, glyph) in actions {
            let desc_key = format!("hotkey.{action}.desc");
            let taken = model.hotkeys_failed.contains(&action);
            let desc = if taken {
                s.get("hotkeys.taken")
            } else {
                s.get(&desc_key)
            };
            let (_, c) = setting_card(
                ui,
                p,
                glyph,
                s.get(&format!("hotkey.{action}.title")),
                desc,
                200.0,
            );
            let rect = Rect::new(c.x, c.y + (c.h - 32.0) / 2.0, c.w, 32.0);
            let value = model.config.hotkeys.get(action).to_string();
            match ui.hotkey_box(
                id(&format!("hotkey.{action}")),
                rect,
                &value,
                s.get("hotkeys.none"),
                s.get("hotkeys.waiting"),
                s.get("hotkeys.need_mod"),
            ) {
                Some(ui::HotkeyEdit::Set(mods, vk)) => {
                    let text = crate::hotkeys::format(mods, vk);
                    // Já usada por outra ação: pergunta antes de passar.
                    let owner = sonivitra_storage::Hotkeys::ACTIONS
                        .into_iter()
                        .find(|&o| o != action && model.config.hotkeys.get(o) == text);
                    if let Some(owner) = owner {
                        *p.confirm = Some(format!("hotkey\u{1}{action}\u{1}{owner}\u{1}{text}"));
                    } else {
                        *p.confirm = None;
                        model.config.hotkeys.set(action, text);
                        p.changed();
                    }
                }
                Some(ui::HotkeyEdit::Clear) => {
                    model.config.hotkeys.set(action, String::new());
                    p.changed();
                }
                None => {}
            }
            hotkey_conflict(ui, p, model, action);
        }
    }
}

/// Combinação já usada por outra ação: aviso com "passar para cá" e
/// "cancelar", embaixo da ação que pediu.
fn hotkey_conflict(ui: &mut Ui, p: &mut PageCtx, model: &mut Model, action: &str) {
    let s = model.strings;
    let Some(pending) = p.confirm.clone() else {
        return;
    };
    let parts: Vec<&str> = pending.split('\u{1}').collect();
    let [kind, who, owner, text] = parts[..] else {
        return;
    };
    if kind != "hotkey" || who != action {
        return;
    }
    let owner_name = s.get(&format!("hotkey.{owner}.title")).to_string();
    let desc = s.fmt(
        "hotkeys.conflict",
        &[("combo", text), ("action", &owner_name)],
    );
    let move_label = s.get("hotkeys.move");
    let cancel_label = s.get("hotkeys.cancel");
    let mw = ui.st.body.measure(move_label, 400.0).0 + 28.0;
    let cw = ui.st.body.measure(cancel_label, 400.0).0 + 28.0;
    let (_, c) = setting_card(
        ui,
        p,
        icon::WARNING,
        s.get("hotkeys.conflict_title"),
        &desc,
        mw + cw + 8.0,
    );
    let y = c.y + (c.h - 32.0) / 2.0;
    if ui.button(
        id(&format!("hotkey.move.{action}")),
        Rect::new(c.x, y, mw, 32.0),
        move_label,
        true,
    ) {
        model.config.hotkeys.set(owner, String::new());
        model.config.hotkeys.set(action, text.to_string());
        *p.confirm = None;
        p.changed();
    }
    if ui.button(
        id(&format!("hotkey.cancel.{action}")),
        Rect::new(c.x + mw + 8.0, y, cw, 32.0),
        cancel_label,
        false,
    ) {
        *p.confirm = None;
    }
}
