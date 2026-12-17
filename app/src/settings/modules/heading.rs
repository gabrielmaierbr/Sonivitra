//! Títulos de página e de seção e a trilha "pai > atual".

use sonivitra_render::Rect;

use crate::settings::PageCtx;
use crate::settings::ui::{Ui, icon, id, space};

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
    let sub_h = if subtitle.is_empty() {
        0.0
    } else {
        20.0 * ui.st.k
    };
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
    let gap = if sub_h > 0.0 { 2.0 } else { 0.0 };
    if let Some(label) = action {
        let block = title_h + gap + sub_h;
        let r = Rect::new(
            p.x + p.w - action_w,
            p.y + (block - 32.0) / 2.0,
            action_w,
            32.0,
        );
        clicked = ui.button(id(&format!("header.{label}")), r, label, true);
    }
    p.y += title_h + gap + sub_h + 24.0;
    clicked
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

/// Trilha com vários níveis, "avô > pai > atual": os anteriores são
/// clicáveis. Sem espaço, os primeiros saem. Devolve o índice clicado.
pub(crate) fn crumbs(
    ui: &mut Ui,
    p: &mut PageCtx,
    parents: &[&str],
    current: &str,
) -> Option<usize> {
    let title_h = 40.0 * ui.st.k;
    let chevron = 40.0;
    let width = |t: &str| ui.st.title.measure(t, 2000.0).0;
    let cur_w = width(current);
    let mut first = 0;
    while first + 1 < parents.len()
        && parents[first..]
            .iter()
            .map(|t| width(t) + chevron)
            .sum::<f32>()
            + cur_w
            > p.w
    {
        first += 1;
    }
    let mut x = p.x;
    let mut clicked = None;
    for (i, parent) in parents.iter().enumerate().skip(first) {
        let pw = width(parent).min(p.w * 0.5);
        let pr = Rect::new(x, p.y, pw, title_h);
        let r = ui.interact(id(&format!("crumb.{i}.{parent}")), pr, true);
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
            Rect::new(x + pw + 8.0, p.y, 24.0, title_h),
            ui.theme.text2,
        );
        if r.clicked {
            clicked = Some(i);
        }
        x += pw + chevron;
    }
    ui.text(
        current,
        &ui.st.title,
        Rect::new(x, p.y, (p.x + p.w - x).max(0.0), title_h),
        ui.theme.text,
    );
    p.y += 24.0 + title_h;
    clicked
}
