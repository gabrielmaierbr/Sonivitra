//! Caixa de combinação (a lista aberta é desenhada em `popup`).

use sonivitra_render::Rect;

use super::{Id, Popup, Ui, icon, inset, radius};

impl<'f, 'a> Ui<'f, 'a> {
    /// Caixa de combinação: mostra a opção atual e abre a lista ao clicar.
    /// Devolve o índice escolhido quando muda.
    pub fn combo(
        &mut self,
        id: Id,
        rect: Rect,
        options: &[String],
        selected: usize,
    ) -> Option<usize> {
        let mut result = None;
        if let Some((rid, i)) = self.state.popup_result
            && rid == id
        {
            self.state.popup_result = None;
            if i != selected {
                result = Some(i);
            }
        }
        let r = self.interact(id, rect, true);
        let t = self.theme;
        let open = self.state.popup.as_ref().is_some_and(|p| p.id == id);
        let fill = if open {
            t.control_pressed
        } else {
            self.control_fill(r)
        };
        self.frame.fill_round_rect(rect, radius::CONTROL, fill);
        self.frame
            .stroke_round_rect(inset(rect, 0.5), radius::CONTROL, 1.0, t.control_stroke);
        let current = options.get(selected).map_or("", String::as_str);
        self.text(
            current,
            &self.st.body,
            Rect::new(rect.x + 11.0, rect.y, rect.w - 44.0, rect.h),
            t.text,
        );
        self.text(
            icon::CHEVRON_DOWN,
            &self.st.icon_small,
            Rect::new(rect.right() - 32.0, rect.y, 20.0, rect.h),
            t.text2,
        );
        self.focus_ring(r, rect, radius::CONTROL);
        if r.clicked && !open {
            self.state.popup = Some(Popup {
                id,
                anchor: rect,
                options: options.to_vec(),
                selected: selected.min(options.len().saturating_sub(1)),
                hover: selected.min(options.len().saturating_sub(1)),
                rect,
                fresh: true,
                mouse: None,
                first: None,
            });
            self.state.anims.insert(id ^ 0x9e37, 0.0);
        }
        result
    }
}
