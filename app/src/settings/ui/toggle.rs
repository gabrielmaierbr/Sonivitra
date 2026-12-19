//! Interruptor (liga/desliga).

use sonivitra_render::Rect;

use super::{Id, Ui, inset};

/// Largura do trilho do interruptor.
pub const TOGGLE_W: f32 = 40.0;

impl<'f, 'a> Ui<'f, 'a> {
    /// Interruptor com a legenda `label` à esquerda (vazia nas opções, onde
    /// o título do cartão já diz o que é); `right` é a borda direita.
    /// Devolve o novo valor quando muda.
    pub fn toggle(
        &mut self,
        id: Id,
        right: f32,
        cy: f32,
        value: bool,
        label: &str,
    ) -> Option<bool> {
        let t = self.theme;
        let label_w = if label.is_empty() {
            0.0
        } else {
            self.st.body.measure(label, 500.0).0 + 12.0
        };
        let track = Rect::new(right - TOGGLE_W, cy - 10.0, TOGGLE_W, 20.0);
        let hit = Rect::new(
            track.x - label_w - 4.0,
            cy - 16.0,
            label_w + TOGGLE_W + 8.0,
            32.0,
        );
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
                .stroke_round_rect(inset(track, 0.75), 9.25, 1.5, t.text2);
        }
        let x = track.x + 10.0 + pos * 20.0;
        let color = if pos > 0.5 { t.on_accent } else { t.text2 };
        self.frame.fill_circle(x, cy, knob / 2.0, color);
        if !label.is_empty() {
            self.text(
                label,
                &self.st.body,
                Rect::new(hit.x, hit.y, label_w, hit.h),
                t.text,
            );
        }
        self.focus_ring(r, track, 10.0);
        r.clicked.then_some(!value)
    }

    /// Interruptor apagado, parado em `on`, que não responde ao mouse.
    pub fn toggle_locked(&mut self, right: f32, cy: f32, on: bool) {
        let track = Rect::new(right - TOGGLE_W, cy - 10.0, TOGGLE_W, 20.0);
        self.frame.push_fade(0.45);
        if on {
            self.frame.fill_round_rect(track, 10.0, self.theme.accent);
            self.frame
                .fill_circle(track.x + 30.0, cy, 6.0, self.theme.on_accent);
        } else {
            let line = super::inset(track, 0.5);
            self.frame
                .stroke_round_rect(line, 10.0, 1.0, self.theme.text2);
            self.frame
                .fill_circle(track.x + 10.0, cy, 6.0, self.theme.text2);
        }
        self.frame.pop_fade();
    }
}
