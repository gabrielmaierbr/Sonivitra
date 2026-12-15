//! Botões: comum, só com ícone e de barra de ferramentas.

use sonivitra_render::{Color, Rect};

use super::{Id, Ui, inset, radius};

impl<'f, 'a> Ui<'f, 'a> {
    pub fn button(&mut self, id: Id, rect: Rect, label: &str, accent: bool) -> bool {
        let r = self.interact(id, rect, true);
        let t = self.theme;
        if accent {
            let fill = if r.hovered { t.accent_hover } else { t.accent };
            let fill = if r.held { fill.with_alpha(0.8) } else { fill };
            self.frame.fill_round_rect(rect, radius::CONTROL, fill);
            self.text(label, &self.st.body_center, rect, t.on_accent);
        } else {
            self.frame
                .fill_round_rect(rect, radius::CONTROL, self.control_fill(r));
            self.frame
                .stroke_round_rect(inset(rect, 0.5), radius::CONTROL, 1.0, t.control_stroke);
            let color = if r.held { t.text2 } else { t.text };
            self.text(label, &self.st.body_center, rect, color);
        }
        self.focus_ring(r, rect, radius::CONTROL);
        r.clicked
    }

    /// Botão sem fundo (só aparece ao passar o mouse), com ícone.
    pub fn icon_button(&mut self, id: Id, rect: Rect, glyph: &str) -> bool {
        let r = self.interact(id, rect, true);
        let fill = if r.held {
            self.theme.subtle_pressed
        } else if r.hovered {
            self.theme.subtle_hover
        } else {
            Color::TRANSPARENT
        };
        self.frame.fill_round_rect(rect, radius::CONTROL, fill);
        self.text(glyph, &self.st.icon, rect, self.theme.text);
        self.focus_ring(r, rect, radius::CONTROL);
        r.clicked
    }

    /// Botão de ícone com borda (barra de ferramentas); apagado e sem
    /// clique quando `enabled` é falso.
    pub fn tool_button(&mut self, id: Id, rect: Rect, glyph: &str, enabled: bool) -> bool {
        let r = self.interact(id, rect, enabled);
        let t = self.theme;
        let fill = if !enabled {
            t.control
        } else {
            self.control_fill(r)
        };
        self.frame.fill_round_rect(rect, radius::CONTROL, fill);
        self.frame
            .stroke_round_rect(inset(rect, 0.5), radius::CONTROL, 1.0, t.control_stroke);
        let ink = if enabled {
            t.text
        } else {
            t.text2.with_alpha(0.5)
        };
        self.text(glyph, &self.st.icon, rect, ink);
        self.focus_ring(r, rect, radius::CONTROL);
        enabled && r.clicked
    }
}
