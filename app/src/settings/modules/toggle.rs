//! Cartão com interruptor.

use crate::i18n::Strings;
use crate::settings::PageCtx;
use crate::settings::modules::card::setting_card;
use crate::settings::ui::{Ui, id};

/// Opção com interruptor; devolve o novo valor.
#[allow(clippy::too_many_arguments)]
pub(crate) fn toggle_setting(
    ui: &mut Ui,
    p: &mut PageCtx,
    key: &str,
    glyph: &str,
    title: &str,
    desc: &str,
    value: bool,
    s: &Strings,
) -> Option<bool> {
    let label_w = ui
        .st
        .body
        .measure(s.get("common.on"), 500.0)
        .0
        .max(ui.st.body.measure(s.get("common.off"), 500.0).0);
    let (_, c) = setting_card(ui, p, glyph, title, desc, label_w + 52.0);
    ui.toggle(
        id(key),
        c.right(),
        c.y + c.h / 2.0,
        value,
        s.get("common.on"),
        s.get("common.off"),
    )
}
