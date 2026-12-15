//! Campo que grava um atalho de teclado.

use sonivitra_render::Rect;

use super::{HotkeyEdit, Id, Ui, inset, radius};

impl<'f, 'a> Ui<'f, 'a> {
    /// Campo que grava um atalho: clique e aperte a combinação. Esc cancela;
    /// Backspace ou Delete sozinhos apagam.
    pub fn hotkey_box(
        &mut self,
        id: Id,
        rect: Rect,
        value: &str,
        empty: &str,
        waiting: &str,
        need_mod: &str,
    ) -> Option<HotkeyEdit> {
        let was = self.state.listening == Some(id);
        let mut out = None;
        let mut listening = was;
        if was && let Some((mods, vk)) = self.input.combo {
            // Tecla que não vale sozinha: avisa e continua esperando.
            let lone =
                mods == 0 && !matches!(vk, 0x1B | 0x08 | 0x2E) && !crate::hotkeys::works_alone(vk);
            self.state.hotkey_hint = lone.then_some(id);
            match (mods, vk) {
                (0, 0x1B) => listening = false,
                (0, 0x08 | 0x2E) => {
                    listening = false;
                    out = Some(HotkeyEdit::Clear);
                }
                (m, k) if m != 0 || crate::hotkeys::works_alone(k) => {
                    listening = false;
                    out = Some(HotkeyEdit::Set(m, k));
                }
                _ => {}
            }
        }
        let r = self.interact(id, rect, true);
        // Só o clique do mouse começa a gravar (Espaço e Enter podem ser a
        // combinação).
        if r.clicked && self.input.released {
            listening = !was;
        } else if r.clicked && !was && out.is_none() {
            listening = true;
        }
        if was && self.input.pressed && !r.hovered {
            listening = false;
        }
        if !r.focused && self.state.focus.is_some() && self.state.focus != Some(id) {
            listening = false;
        }
        self.state.listening = match (listening, self.state.listening) {
            (true, _) => Some(id),
            (false, Some(l)) if l == id => None,
            (false, l) => l,
        };
        let t = self.theme;
        self.frame
            .fill_round_rect(rect, radius::CONTROL, self.control_fill(r));
        if listening {
            self.frame
                .stroke_round_rect(inset(rect, 1.0), radius::CONTROL, 2.0, t.accent);
            self.animating = true;
        } else {
            self.frame
                .stroke_round_rect(inset(rect, 0.5), radius::CONTROL, 1.0, t.control_stroke);
        }
        if !listening && self.state.hotkey_hint == Some(id) {
            self.state.hotkey_hint = None;
        }
        let held = crate::hotkeys::mods_text(self.input.held);
        let (text, color) = if listening && !held.is_empty() {
            (format!("{held}…"), t.text)
        } else if listening && self.state.hotkey_hint == Some(id) {
            (need_mod.to_string(), t.accent)
        } else if listening {
            (waiting.to_string(), t.text)
        } else if value.is_empty() {
            (empty.to_string(), t.text2)
        } else {
            (value.to_string(), t.text)
        };
        self.text(&text, &self.st.body_center, rect, color);
        self.focus_ring(r, rect, radius::CONTROL);
        out
    }
}
