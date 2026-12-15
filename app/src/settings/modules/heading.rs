//! Títulos de página e de seção e a trilha "pai > atual".

use sonivitra_render::Rect;

use crate::settings::PageCtx;
use crate::settings::ui::{Ui, icon, id, space};

pub(crate) fn page_title(ui: &mut Ui, p: &mut PageCtx, title: &str) {
    ui.text(
        title,
        &ui.st.title,
        Rect::new(p.x, p.y, p.w, 40.0 * ui.st.k),
        ui.theme.text,
    );
    p.y += 24.0 + 40.0 * ui.st.k;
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
