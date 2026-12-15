//! Item da navegação lateral.

use sonivitra_render::{Color, Rect};

use super::{Id, Ui, radius};

impl<'f, 'a> Ui<'f, 'a> {
    /// Item da navegação lateral. Recolhida, só o ícone.
    pub fn nav_item(
        &mut self,
        id: Id,
        rect: Rect,
        glyph: &str,
        label: &str,
        selected: bool,
    ) -> bool {
        let r = self.interact(id, rect, true);
        let t = self.theme;
        let fill = if selected {
            t.nav_selected
        } else if r.held {
            t.nav_hover.with_alpha(t.nav_hover.a * 0.7)
        } else if r.hovered {
            t.nav_hover
        } else {
            Color::TRANSPARENT
        };
        self.frame
            .fill_round_rect(rect, radius::CONTROL + 2.0, fill);
        let pill = self.anim(id ^ 1, if selected { 1.0 } else { 0.0 }, 0.08);
        if pill > 0.0 {
            let h = 18.0 * pill;
            self.frame.fill_round_rect(
                Rect::new(rect.x, rect.y + (rect.h - h) / 2.0, 3.0, h),
                1.5,
                t.accent,
            );
        }
        let ink = if selected { t.on_selection } else { t.text };
        self.text(
            glyph,
            &self.st.icon,
            Rect::new(rect.x + 4.0, rect.y, 36.0, rect.h),
            ink,
        );
        if rect.w > 60.0 {
            let lr = Rect::new(rect.x + 48.0, rect.y, rect.w - 56.0, rect.h);
            let style = if selected {
                &self.st.body_strong
            } else {
                &self.st.body
            };
            self.text(label, style, lr, ink);
        }
        self.focus_ring(r, rect, radius::CONTROL + 2.0);
        r.clicked
    }
}
