//! Caixa de seleção.

use sonivitra_render::Rect;

use super::{Id, Ui, icon, inset, radius};

impl<'f, 'a> Ui<'f, 'a> {
    /// Caixa de seleção com texto à direita.
    pub fn checkbox(&mut self, id: Id, rect: Rect, label: &str, value: bool) -> Option<bool> {
        let t = self.theme;
        let r = self.interact(id, rect, true);
        let bx = Rect::new(rect.x, rect.y + (rect.h - 20.0) / 2.0, 20.0, 20.0);
        if value {
            let fill = if r.hovered { t.accent_hover } else { t.accent };
            self.frame.fill_round_rect(bx, radius::CONTROL, fill);
            self.text(icon::CHECK, &self.st.icon_small, bx, t.on_accent);
        } else {
            self.frame
                .fill_round_rect(bx, radius::CONTROL, self.control_fill(r));
            self.frame
                .stroke_round_rect(inset(bx, 0.5), 3.5, 1.0, t.text2);
        }
        let lr = Rect::new(rect.x + 30.0, rect.y, rect.w - 30.0, rect.h);
        self.text(label, &self.st.body, lr, t.text);
        self.focus_ring(r, bx, radius::CONTROL);
        r.clicked.then_some(!value)
    }
}
