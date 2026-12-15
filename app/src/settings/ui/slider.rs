//! Controle deslizante.

use sonivitra_render::Rect;

use super::{Id, Key, Ui};

impl<'f, 'a> Ui<'f, 'a> {
    /// Controle deslizante em `rect` (trilho na horizontal), valor de 0 a 1
    /// em passos de `step`. Arrastar, clicar no trilho ou usar as setas;
    /// devolve o valor novo quando muda.
    pub fn slider(&mut self, id: Id, rect: Rect, value: f32, step: f32) -> Option<f32> {
        let t = self.theme;
        let r = self.interact(id, rect, true);
        let snap = |v: f32| ((v.clamp(0.0, 1.0) / step).round() * step).clamp(0.0, 1.0);
        let track = Rect::new(
            rect.x + 10.0,
            rect.y + rect.h / 2.0 - 2.0,
            rect.w - 20.0,
            4.0,
        );
        let mut new = value;
        if self.state.active == Some(id)
            && self.input.down
            && let Some((mx, _)) = self.input.mouse
        {
            new = snap((mx - track.x) / track.w);
        }
        if r.focused {
            if self.key(Key::Left) || self.key(Key::Down) {
                new = snap(value - step);
            }
            if self.key(Key::Right) || self.key(Key::Up) {
                new = snap(value + step);
            }
            if self.key(Key::Home) {
                new = 0.0;
            }
            if self.key(Key::End) {
                new = 1.0;
            }
        }
        let x = track.x + track.w * new.clamp(0.0, 1.0);
        self.frame
            .fill_round_rect(track, 2.0, t.text2.with_alpha(0.5));
        self.frame.fill_round_rect(
            Rect::new(track.x, track.y, x - track.x, track.h),
            2.0,
            t.accent,
        );
        // Botão: anel claro com o centro na cor de destaque, como no Windows.
        let cy = track.y + 2.0;
        self.frame.fill_circle(x, cy, 10.0, t.control_pressed);
        self.frame.fill_circle(x, cy, 9.0, t.card);
        let inner = if r.held {
            5.0
        } else if r.hovered {
            7.0
        } else {
            6.0
        };
        self.frame.fill_circle(x, cy, inner, t.accent);
        self.focus_ring(r, rect, 4.0);
        ((new - value).abs() > step / 2.0).then_some(new)
    }
}
