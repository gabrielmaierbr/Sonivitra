//! Cartão com caixa de combinação.

use sonivitra_render::Rect;

use crate::settings::PageCtx;
use crate::settings::modules::card::setting_card;
use crate::settings::ui::{Ui, id};

/// Opção com caixa de combinação; devolve a nova escolha.
#[allow(clippy::too_many_arguments)]
pub(crate) fn combo_setting(
    ui: &mut Ui,
    p: &mut PageCtx,
    key: &str,
    glyph: &str,
    title: &str,
    desc: &str,
    options: &[String],
    selected: usize,
) -> Option<usize> {
    let widest = options
        .iter()
        .map(|o| ui.st.body.measure(o, 2000.0).0)
        .fold(0.0, f32::max);
    let control_w = (widest + 56.0).clamp(160.0, (p.w - 56.0 - 32.0 - 200.0).max(160.0));
    let (_, c) = setting_card(ui, p, glyph, title, desc, control_w);
    let rect = Rect::new(c.x, c.y + (c.h - 32.0) / 2.0, c.w, 32.0);
    ui.combo(id(key), rect, options, selected)
}
