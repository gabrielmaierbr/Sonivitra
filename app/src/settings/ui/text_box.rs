//! Campo de texto de uma linha.

use sonivitra_render::{Color, Rect};

use super::{Edit, Id, Key, Ui, inset, radius};

impl<'f, 'a> Ui<'f, 'a> {
    /// Campo de texto de uma linha. Devolve o novo valor ao confirmar (Enter
    /// ou ao sair do campo); Esc desfaz.
    pub fn text_box(
        &mut self,
        id: Id,
        rect: Rect,
        value: &str,
        max_chars: usize,
    ) -> Option<String> {
        self.text_field(id, rect, value, None, max_chars)
    }

    /// Como [`Self::text_box`], mas pode ficar vazio: aí aparece
    /// `placeholder`, apagado.
    pub fn text_box_or(
        &mut self,
        id: Id,
        rect: Rect,
        value: &str,
        placeholder: &str,
        max_chars: usize,
    ) -> Option<String> {
        self.text_field(id, rect, value, Some(placeholder), max_chars)
    }

    fn text_field(
        &mut self,
        id: Id,
        rect: Rect,
        value: &str,
        placeholder: Option<&str>,
        max_chars: usize,
    ) -> Option<String> {
        let empty_ok = placeholder.is_some();
        let r = self.interact(id, rect, true);
        let mut result = None;
        let mine = self.state.edit.as_ref().is_some_and(|e| e.id == id);
        if r.focused && !mine {
            let n = value.chars().count();
            self.state.edit = Some(Edit {
                id,
                text: value.to_string(),
                caret: n,
                all: true,
                entered_by_press: self.input.down,
            });
        } else if !r.focused && mine {
            // Saiu do campo: confirma.
            let e = self.state.edit.take().unwrap();
            let t = e.text.trim();
            if (empty_ok || !t.is_empty()) && t != value {
                result = Some(t.to_string());
            }
        }
        let t = self.theme;
        let mut shown = value.to_string();
        let mut caret = None;
        let mut all = false;
        if let Some(e) = self.state.edit.as_mut().filter(|e| e.id == id) {
            // Clique num campo já em edição: cursor no fim (o clique que entra
            // no campo mantém tudo selecionado).
            let entered_by_press = e.entered_by_press;
            if self.input.released {
                e.entered_by_press = false;
            }
            if mine && r.clicked && !entered_by_press {
                e.all = false;
                e.caret = e.text.chars().count();
            }
            let byte =
                |text: &str, i: usize| text.char_indices().nth(i).map_or(text.len(), |(b, _)| b);
            for &c in &self.input.chars {
                if c.is_control() || e.text.chars().count() >= max_chars && !e.all {
                    continue;
                }
                if e.all {
                    e.text.clear();
                    e.caret = 0;
                    e.all = false;
                }
                let at = byte(&e.text, e.caret);
                e.text.insert(at, c);
                e.caret += 1;
            }
            for k in &self.input.keys {
                let len = e.text.chars().count();
                match k {
                    Key::Back if e.all => {
                        e.text.clear();
                        e.caret = 0;
                        e.all = false;
                    }
                    Key::Back if e.caret > 0 => {
                        let at = byte(&e.text, e.caret - 1);
                        e.text.remove(at);
                        e.caret -= 1;
                    }
                    Key::Delete if e.all => {
                        e.text.clear();
                        e.caret = 0;
                        e.all = false;
                    }
                    Key::Delete if e.caret < len => {
                        let at = byte(&e.text, e.caret);
                        e.text.remove(at);
                    }
                    Key::Left => {
                        e.caret = if e.all { 0 } else { e.caret.saturating_sub(1) };
                        e.all = false;
                    }
                    Key::Right => {
                        e.caret = if e.all { len } else { (e.caret + 1).min(len) };
                        e.all = false;
                    }
                    Key::Home => {
                        e.caret = 0;
                        e.all = false;
                    }
                    Key::End => {
                        e.caret = len;
                        e.all = false;
                    }
                    Key::SelectAll => e.all = true,
                    Key::Enter => {
                        let v = e.text.trim();
                        if (empty_ok || !v.is_empty()) && v != value {
                            result = Some(v.to_string());
                        }
                        e.all = true;
                    }
                    Key::Escape => {
                        e.text = value.to_string();
                        e.caret = e.text.chars().count();
                        e.all = true;
                    }
                    _ => {}
                }
            }
            shown = e.text.clone();
            all = e.all;
            caret = Some(e.text.chars().take(e.caret).collect::<String>());
        }

        let editing = caret.is_some();
        let fill = if editing {
            if t.dark {
                Color::rgba(30, 30, 30, 0.7)
            } else {
                Color::WHITE
            }
        } else {
            self.control_fill(r)
        };
        self.frame.fill_round_rect(rect, radius::CONTROL, fill);
        self.frame
            .stroke_round_rect(inset(rect, 0.5), radius::CONTROL, 1.0, t.control_stroke);
        let (line_w, line_c) = if editing {
            (2.0, t.accent)
        } else {
            (1.0, t.text2.with_alpha(0.45))
        };
        self.frame.push_clip(rect);
        self.frame.fill_rect(
            Rect::new(rect.x, rect.bottom() - line_w, rect.w, line_w),
            line_c,
        );
        let text_rect = Rect::new(rect.x + 11.0, rect.y, rect.w - 22.0, rect.h);
        // Texto maior que o campo: anda para o cursor ficar à vista.
        let shift = caret.as_ref().filter(|_| !all).map_or(0.0, |c| {
            (self.st.body.measure(c, 4000.0).0 + 2.0 - text_rect.w).max(0.0)
        });
        let text_rect = Rect::new(
            text_rect.x - shift,
            text_rect.y,
            text_rect.w + shift,
            text_rect.h,
        );
        if let Some(hint) = placeholder.filter(|_| shown.is_empty()) {
            self.text(hint, &self.st.body, text_rect, t.text2.with_alpha(0.6));
        }
        if all && !shown.is_empty() {
            let w = self.st.body.measure(&shown, 4000.0).0;
            self.frame.fill_rect(
                Rect::new(text_rect.x, rect.y + 7.0, w.min(text_rect.w), rect.h - 14.0),
                t.accent.with_alpha(0.45),
            );
        }
        self.text(&shown, &self.st.body, text_rect, t.text);
        if let Some(prefix) = caret.filter(|_| !all) {
            let x = text_rect.x + self.st.body.measure(&prefix, 4000.0).0;
            self.frame
                .fill_rect(Rect::new(x, rect.y + 8.0, 1.0, rect.h - 16.0), t.text);
        }
        self.frame.pop_clip();
        self.focus_ring(r, rect, radius::CONTROL);
        result
    }
}
