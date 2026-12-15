//! Página Atalhos: teclas globais.

use sonivitra_render::Rect;

use crate::settings::modules::card::setting_card;
use crate::settings::modules::heading::{page_header, section};
use crate::settings::ui::{Ui, icon, id};
use crate::settings::{Model, PageCtx, ui};

/// Aba Atalhos: teclas globais, todas vazias até o usuário escolher.
pub(crate) fn page_hotkeys(ui: &mut Ui, p: &mut PageCtx, model: &mut Model) {
    let s = model.strings;
    page_header(
        ui,
        p,
        s.get("hotkeys.title"),
        s.get("subtitle.hotkeys"),
        None,
    );
    let intro = s.get("hotkeys.intro");
    let h = ui.st.caption_wrap.measure(intro, p.w).1;
    ui.text(
        intro,
        &ui.st.caption_wrap,
        Rect::new(p.x, p.y, p.w, h + 2.0),
        ui.theme.text2,
    );
    p.y += h + 16.0;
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
                    // A mesma combinação não fica em duas ações.
                    for other in sonivitra_storage::Hotkeys::ACTIONS {
                        if model.config.hotkeys.get(other) == text {
                            model.config.hotkeys.set(other, String::new());
                        }
                    }
                    model.config.hotkeys.set(action, text);
                    p.changed();
                }
                Some(ui::HotkeyEdit::Clear) => {
                    model.config.hotkeys.set(action, String::new());
                    p.changed();
                }
                None => {}
            }
        }
    }
}
