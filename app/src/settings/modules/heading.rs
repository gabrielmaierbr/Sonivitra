//! Títulos de página e de seção e a trilha "pai > atual".

use sonivitra_render::Rect;

use crate::settings::PageCtx;
use crate::settings::ui::{Ui, icon, id, radius, space};

/// Título com subtítulo e, se houver, um botão de ação à direita; devolve
/// `true` ao clicar no botão.
pub(crate) fn page_header(
    ui: &mut Ui,
    p: &mut PageCtx,
    title: &str,
    subtitle: &str,
    action: Option<&str>,
) -> bool {
    let title_h = 40.0 * ui.st.k;
    let sub_h = 20.0 * ui.st.k;
    let action_w = action.map_or(0.0, |a| ui.st.body.measure(a, 500.0).0 + 40.0);
    let text_w = p.w - if action_w > 0.0 { action_w + 16.0 } else { 0.0 };
    ui.text(
        title,
        &ui.st.title,
        Rect::new(p.x, p.y, text_w, title_h),
        ui.theme.text,
    );
    ui.text(
        subtitle,
        &ui.st.body,
        Rect::new(p.x, p.y + title_h + 2.0, text_w, sub_h),
        ui.theme.text2,
    );
    let mut clicked = false;
    if let Some(label) = action {
        let block = title_h + 2.0 + sub_h;
        let r = Rect::new(
            p.x + p.w - action_w,
            p.y + (block - 32.0) / 2.0,
            action_w,
            32.0,
        );
        clicked = ui.button(id(&format!("header.{label}")), r, label, true);
    }
    p.y += title_h + 2.0 + sub_h + 24.0;
    clicked
}

/// Aviso em destaque: ícone de informação e o texto, num cartão tingido
/// pelo destaque.
pub(crate) fn info_banner(ui: &mut Ui, p: &mut PageCtx, text: &str) {
    let text_w = p.w - 56.0 - 20.0;
    let h = ui.st.caption_wrap.measure(text, text_w).1.max(20.0) + 28.0;
    let r = Rect::new(p.x, p.y, p.w, h);
    let tint = ui.theme.accent;
    ui.frame
        .fill_round_rect(r, radius::CARD, tint.with_alpha(0.12));
    ui.frame
        .stroke_round_rect(r, radius::CARD, 1.0, tint.with_alpha(0.35));
    ui.text(
        icon::INFO,
        &ui.st.icon,
        Rect::new(r.x + 16.0, r.y, 24.0, h),
        tint,
    );
    ui.text(
        text,
        &ui.st.caption_wrap,
        Rect::new(r.x + 56.0, r.y + 14.0, text_w, h - 28.0),
        ui.theme.text,
    );
    p.y += h + 8.0;
    p.group_end = None;
}

/// Marca de opção (círculo; cheio no meio quando escolhida), centrada em
/// `(cx, cy)`.
pub(crate) fn radio_mark(ui: &Ui, cx: f32, cy: f32, selected: bool) {
    let t = ui.theme;
    if selected {
        ui.frame.fill_circle(cx, cy, 9.0, t.accent);
        ui.frame.fill_circle(cx, cy, 4.0, t.on_accent);
    } else {
        ui.frame.fill_circle(cx, cy, 9.0, t.control_stroke);
        ui.frame.fill_circle(cx, cy, 8.0, t.control);
    }
}

pub(crate) fn section(ui: &mut Ui, p: &mut PageCtx, title: &str) {
    p.y += space::SECTION;
    ui.text(
        title,
        &ui.st.body_strong,
        Rect::new(p.x, p.y, p.w, 20.0 * ui.st.k),
        ui.theme.text,
    );
    p.y += 10.0 + 20.0 * ui.st.k;
}

/// Título em trilha "pai > atual"; devolve `true` ao clicar no pai.
pub(crate) fn crumb(ui: &mut Ui, p: &mut PageCtx, parent: &str, current: &str) -> bool {
    let title_h = 40.0 * ui.st.k;
    let pw = ui.st.title.measure(parent, 2000.0).0.min(p.w * 0.6);
    let pr = Rect::new(p.x, p.y, pw, title_h);
    let r = ui.interact(id(&format!("crumb.{parent}")), pr, true);
    let color = if r.hovered {
        ui.theme.text
    } else {
        ui.theme.text2
    };
    ui.text(parent, &ui.st.title, pr, color);
    ui.focus_ring(r, pr, 4.0);
    ui.text(
        icon::CHEVRON_RIGHT,
        &ui.st.icon,
        Rect::new(p.x + pw + 8.0, p.y, 24.0, title_h),
        ui.theme.text2,
    );
    ui.text(
        current,
        &ui.st.title,
        Rect::new(p.x + pw + 40.0, p.y, p.w - pw - 40.0, title_h),
        ui.theme.text,
    );
    p.y += 24.0 + title_h;
    r.clicked
}
