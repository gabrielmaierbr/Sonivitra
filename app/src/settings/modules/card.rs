//! Cartão de opção: ícone, título e descrição à esquerda, controle à direita.

use sonivitra_render::Rect;

use crate::settings::PageCtx;
use crate::settings::ui::{Ui, space};

/// Altura de um cartão de opção e largura do texto, conforme a descrição.
pub(crate) fn card_height(ui: &Ui, w: f32, desc: &str, control_w: f32) -> (f32, f32) {
    let text_w = (w - 56.0 - control_w - space::CONTROL_INSET - 16.0).max(120.0);
    let desc_h = if desc.is_empty() {
        0.0
    } else {
        ui.st.caption_wrap.measure(desc, text_w).1
    };
    ((20.0 * ui.st.k + desc_h + 24.0).max(space::ROW), text_w)
}

/// Ícone, título e descrição de um cartão, centralizados na altura de `rect`.
pub(crate) fn card_text(ui: &Ui, rect: Rect, glyph: &str, title: &str, desc: &str, text_w: f32) {
    let desc_h = if desc.is_empty() {
        0.0
    } else {
        ui.st.caption_wrap.measure(desc, text_w).1
    };
    let text_x = rect.x + 56.0;
    ui.text(
        glyph,
        &ui.st.icon,
        Rect::new(rect.x + 16.0, rect.y, 24.0, rect.h),
        ui.theme.text,
    );
    let line = 20.0 * ui.st.k;
    let top = rect.y + (rect.h - line - desc_h) / 2.0;
    ui.text(
        title,
        &ui.st.body,
        Rect::new(text_x, top, text_w, line),
        ui.theme.text,
    );
    if !desc.is_empty() {
        ui.text(
            desc,
            &ui.st.caption_wrap,
            Rect::new(text_x, top + line, text_w, desc_h + 2.0),
            ui.theme.text2,
        );
    }
}

/// Cartão de uma opção: ícone, título e descrição à esquerda; devolve o
/// retângulo do cartão e a área do controle à direita (largura `control_w`).
/// Opções seguidas formam um bloco só, separadas por linhas finas; um
/// título de seção ou qualquer outra coisa no meio começa outro bloco.
pub(crate) fn setting_card(
    ui: &mut Ui,
    p: &mut PageCtx,
    glyph: &str,
    title: &str,
    desc: &str,
    control_w: f32,
) -> (Rect, Rect) {
    let (h, text_w) = card_height(ui, p.w, desc, control_w);
    let card = block_card(ui, p, h);
    card_text(ui, card, glyph, title, desc, text_w);
    let control = Rect::new(
        card.right() - space::CONTROL_INSET - control_w,
        card.y,
        control_w,
        h,
    );
    (card, control)
}

/// Fundo de uma linha de opção com altura `h`: emenda no bloco de cima se
/// a linha anterior terminou ali, e avança a página.
pub(crate) fn block_card(ui: &mut Ui, p: &mut PageCtx, h: f32) -> Rect {
    let joined = p.group_end == Some(p.y);
    let top = if joined { p.y - space::CARD_GAP } else { p.y };
    let card = Rect::new(p.x, top, p.w, h);
    if joined {
        ui.card_joined(card);
    } else {
        ui.card(card);
    }
    p.y = card.bottom() + space::CARD_GAP;
    p.group_end = Some(p.y);
    card
}
