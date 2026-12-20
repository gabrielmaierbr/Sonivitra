//! Controle deslizante.

use sonivitra_render::Rect;

use windows::Win32::UI::Input::KeyboardAndMouse::GetDoubleClickTime;

use super::{Id, Key, Ui};

/// Distância (DIP) do meio do botão que ainda é em cima dele.
const KNOB: f32 = 12.0;
/// Quanto o mouse pode andar entre os dois cliques.
const STILL: f32 = 4.0;

/// Último clique no botão de um controle, à espera do segundo.
pub(super) struct KnobClick {
    id: Id,
    at: std::time::Instant,
    x: f32,
}

impl<'f, 'a> Ui<'f, 'a> {
    /// Controle deslizante em `rect` (trilho na horizontal), valor de 0 a 1
    /// em passos de `step`. Arrastar, clicar no trilho ou usar as setas;
    /// devolve o valor novo quando muda. O clique duplo no botão devolve
    /// `default`.
    pub fn slider(
        &mut self,
        id: Id,
        rect: Rect,
        value: f32,
        step: f32,
        default: f32,
    ) -> Option<f32> {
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
        let reset = self.knob_double_click(id, track.x + track.w * value);
        if reset {
            self.state.knob_reset = Some(id);
            new = default;
        }
        if !self.input.down && self.state.knob_reset == Some(id) {
            self.state.knob_reset = None;
        }
        // Depois do clique duplo, o botão só volta a seguir o mouse no
        // próximo clique.
        if self.state.active == Some(id)
            && self.state.knob_reset != Some(id)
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
        // Botão: miolo na cor de destaque com um anel da cor do cartão,
        // que o separa do trilho.
        let cy = track.y + 2.0;
        self.frame.fill_circle(x, cy, 10.0, t.card);
        let inner = if r.held {
            6.0
        } else if r.hovered {
            8.0
        } else {
            7.0
        };
        self.frame.fill_circle(x, cy, inner, t.accent);
        self.focus_ring(r, rect, 4.0);
        let moved = (new - value).abs() > step / 2.0;
        (moved || reset && new != value).then_some(new)
    }

    /// Segundo clique no botão do controle `id`, que está em `knob`?
    fn knob_double_click(&mut self, id: Id, knob: f32) -> bool {
        let Some((x, _)) = self.input.mouse else {
            return false;
        };
        let last = self.state.knob_click.take_if(|c| c.id == id);
        if !self.input.pressed || self.state.active != Some(id) {
            // Arrastou: o próximo clique é o primeiro.
            self.state.knob_click = match last {
                Some(c) if (c.x - x).abs() <= STILL || !self.input.down => Some(c),
                Some(_) => None,
                None => self.state.knob_click.take(),
            };
            return false;
        }
        if (x - knob).abs() > KNOB {
            return false;
        }
        let limit = std::time::Duration::from_millis(unsafe { GetDoubleClickTime() } as u64);
        if last.is_some_and(|c| c.at.elapsed() <= limit && (c.x - x).abs() <= STILL) {
            return true;
        }
        self.state.knob_click = Some(KnobClick {
            id,
            at: std::time::Instant::now(),
            x,
        });
        false
    }
}
