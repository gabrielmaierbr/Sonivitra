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
