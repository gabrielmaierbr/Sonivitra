//! Listas da central: a linha de um item (abrir, ligar ou desligar, duplicar
//! e remover) e o cartão que pergunta como criar um novo.

use sonivitra_render::Rect;

use crate::settings::PageCtx;
use crate::settings::modules::card::setting_card;
use crate::settings::ui::{Ui, icon, id};

/// O que foi clicado numa linha.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum RowAction {
    Open,
    Toggle,
    Duplicate,
    Remove,
}

/// Um item da lista.
pub(crate) struct Row<'a> {
    pub wid: u32,
    pub glyph: &'a str,
    pub name: &'a str,
    pub caption: &'a str,
    pub hidden: bool,
}

/// Desenha a linha e devolve o que foi clicado. Remover pede confirmação na
/// própria linha (`confirm` é o texto do botão).
pub(crate) fn item_row(
    ui: &mut Ui,
    p: &mut PageCtx,
    key: &str,
    row: &Row,
    confirm: &str,
) -> Option<RowAction> {
    let wid = row.wid;
    let mut action = None;
    let card = Rect::new(p.x, p.y, p.w, 68.0);
    // Mostrar/esconder, duplicar e remover, à direita, antes da seta.
    let confirming = *p.confirm_remove == Some(wid);
    let del_w = if confirming {
        ui.st.body.measure(confirm, 400.0).0 + 28.0
    } else {
        36.0
    };
    let actions_w = 36.0 + 4.0 + 36.0 + 4.0 + del_w + 8.0;
    let open_area = Rect::new(card.x, card.y, card.w - 40.0 - actions_w, card.h);
    let r = ui.interact(id(&format!("{key}.card.{wid}")), open_area, true);
    ui.card(card);
    if r.hovered {
        let fill = if r.held {
            ui.theme.subtle_pressed
        } else {
            ui.theme.subtle_hover
        };
        ui.frame.fill_round_rect(card, 6.0, fill);
    }
    ui.focus_ring(r, card, 6.0);
    ui.text(
        row.glyph,
        &ui.st.icon,
        Rect::new(p.x + 16.0, p.y, 24.0, 68.0),
        ui.theme.text,
    );
    let text_w = p.w - 56.0 - 48.0 - actions_w;
    ui.text(
        row.name,
        &ui.st.body,
        Rect::new(p.x + 56.0, p.y + 14.0, text_w, 20.0),
        ui.theme.text,
    );
    ui.text(
        row.caption,
        &ui.st.caption,
        Rect::new(p.x + 56.0, p.y + 34.0, text_w, 18.0),
        ui.theme.text2,
    );
    let eye = Rect::new(card.right() - 40.0 - actions_w, p.y + 16.0, 36.0, 36.0);
    let glyph = if row.hidden { icon::HIDE } else { icon::VIEW };
    if ui.icon_button(id(&format!("{key}.hide.{wid}")), eye, glyph) {
        action = Some(RowAction::Toggle);
    }
    let copy = Rect::new(eye.right() + 4.0, p.y + 16.0, 36.0, 36.0);
    if ui.icon_button(id(&format!("{key}.copy.{wid}")), copy, icon::COPY) {
        action = Some(RowAction::Duplicate);
    }
    let remove = id(&format!("{key}.remove.{wid}"));
    let del = Rect::new(copy.right() + 4.0, p.y + 18.0, del_w, 32.0);
    if confirming {
        if ui.button(remove, del, confirm, true) {
            *p.confirm_remove = None;
            action = Some(RowAction::Remove);
        }
    } else if ui.icon_button(
        remove,
        Rect::new(del.x, p.y + 16.0, 36.0, 36.0),
        icon::DELETE,
    ) {
        *p.confirm_remove = Some(wid);
    }
    ui.text(
        icon::CHEVRON_RIGHT,
        &ui.st.icon_small,
        Rect::new(card.right() - 40.0, p.y, 24.0, 68.0),
        ui.theme.text2,
    );
    if r.clicked {
        *p.confirm_remove = None;
        action = Some(RowAction::Open);
    }
    p.y += 68.0 + 8.0;
    action
}

/// Cartão com uma pergunta e um botão por resposta (o primeiro em
/// destaque); devolve a resposta clicada.
pub(crate) fn choice_card(
    ui: &mut Ui,
    p: &mut PageCtx,
    key: &str,
    glyph: &str,
    title: &str,
    labels: &[&str],
) -> Option<usize> {
    let widths: Vec<f32> = labels
        .iter()
        .map(|l| ui.st.body.measure(l, 400.0).0 + 32.0)
        .collect();
    let total = widths.iter().sum::<f32>() + 8.0 * labels.len().saturating_sub(1) as f32;
    let (_, c) = setting_card(ui, p, glyph, title, "", total);
    let mut x = c.x;
    let mut clicked = None;
    for (i, (label, w)) in labels.iter().zip(&widths).enumerate() {
        if ui.button(
            id(&format!("{key}.{i}")),
            Rect::new(x, c.y + (c.h - 32.0) / 2.0, *w, 32.0),
            label,
            i == 0 && labels.len() > 1,
        ) {
            clicked = Some(i);
        }
        x += w + 8.0;
    }
    clicked
}
