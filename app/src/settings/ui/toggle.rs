//! Interruptor (liga/desliga).

use sonivitra_render::Rect;

use super::{Id, Ui, inset};

impl<'f, 'a> Ui<'f, 'a> {
    /// Interruptor com o texto do estado à esquerda; `right` é a borda direita.
    /// Devolve o novo valor quando muda.
    pub fn toggle(
        &mut self,
        id: Id,
        right: f32,
        cy: f32,
        value: bool,
        on: &str,
        off: &str,
    ) -> Option<bool> {
        let t = self.theme;
        let label = if value { on } else { off };
        let label_w = self
            .st
            .body
            .measure(on, 500.0)
            .0
            .max(self.st.body.measure(off, 500.0).0);
        let track = Rect::new(right - 40.0, cy - 10.0, 40.0, 20.0);
        let hit = Rect::new(track.x - label_w - 12.0, cy - 16.0, label_w + 52.0, 32.0);
        let r = self.interact(id, hit, true);
        let pos = self.anim(id, if value { 1.0 } else { 0.0 }, 0.07);
        let knob = if r.held || r.hovered { 14.0 } else { 12.0 };
        if pos > 0.5 {
            let fill = if r.hovered { t.accent_hover } else { t.accent };
            self.frame.fill_round_rect(track, 10.0, fill);
        } else {
            let fill = if r.hovered {
                t.control_hover
            } else {
                t.control
            };
            self.frame.fill_round_rect(track, 10.0, fill);
            self.frame
                .stroke_round_rect(inset(track, 0.5), 9.5, 1.0, t.text2);
        }
        let x = track.x + 10.0 + pos * 20.0;
        let color = if pos > 0.5 { t.on_accent } else { t.text2 };
        self.frame.fill_circle(x, cy, knob / 2.0, color);
        self.text(
            label,
            &self.st.body,
            Rect::new(hit.x, hit.y, label_w + 4.0, hit.h),
            t.text,
        );
        self.focus_ring(r, track, 10.0);
        r.clicked.then_some(!value)
    }
}
