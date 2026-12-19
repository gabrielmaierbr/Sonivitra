//! Cartão com interruptor.

use crate::settings::PageCtx;
use crate::settings::modules::card::setting_card;
use crate::settings::ui::{TOGGLE_W, Ui, id};

/// Opção com interruptor; devolve o novo valor.
pub(crate) fn toggle_setting(
    ui: &mut Ui,
    p: &mut PageCtx,
    key: &str,
    glyph: &str,
    title: &str,
    desc: &str,
    value: bool,
) -> Option<bool> {
    let (_, c) = setting_card(ui, p, glyph, title, desc, TOGGLE_W);
    ui.toggle(id(key), c.right(), c.y + c.h / 2.0, value, "")
}

/// Opção sempre ligada, que não dá para desligar (`desc` diz por quê).
pub(crate) fn toggle_locked(ui: &mut Ui, p: &mut PageCtx, glyph: &str, title: &str, desc: &str) {
    let (_, c) = setting_card(ui, p, glyph, title, desc, TOGGLE_W);
    ui.toggle_locked(c.right(), c.y + c.h / 2.0, true);
}

/// Opção que outra escolha impede de funcionar: desligada, sem responder
/// (`desc` diz qual é a outra). O valor guardado não muda.
pub(crate) fn toggle_unavailable(
    ui: &mut Ui,
    p: &mut PageCtx,
    glyph: &str,
    title: &str,
    desc: &str,
) {
    let (_, c) = setting_card(ui, p, glyph, title, desc, TOGGLE_W);
    ui.toggle_locked(c.right(), c.y + c.h / 2.0, false);
}
