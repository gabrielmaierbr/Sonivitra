//! Fim do quadro: a lista aberta por cima de tudo e o teclado do foco.

use sonivitra_render::{Color, Rect};

use super::{Key, Ui, contains, inset, radius};

impl<'f, 'a> Ui<'f, 'a> {
    /// Desenha a lista aberta (por cima de tudo) e trata o teclado do foco.
    /// `bounds` é a área da janela.
    /// Devolve `true` se ainda há animação (é preciso outro quadro).
    pub fn finish(mut self, bounds: Rect) -> bool {
        self.finish_popup(bounds);
        if self.input.released {
            self.state.active = None;
        }
        if !self.blocked && self.state.popup.is_none() && !self.order.is_empty() {
            let step = if self.input.keys.contains(&Key::Tab) {
                1
            } else if self.input.keys.contains(&Key::BackTab) {
                -1
            } else {
                0
            };
            if step != 0 {
                let n = self.order.len() as i32;
                let current = self
                    .state
                    .focus
                    .and_then(|f| self.order.iter().position(|&o| o == f));
                let next = match current {
                    Some(i) => (i as i32 + step).rem_euclid(n),
                    None if step > 0 => 0,
                    None => n - 1,
                };
                self.state.focus = Some(self.order[next as usize]);
                self.state.focus_visible = true;
                self.state.scroll_to_focus = true;
                // A posição do novo foco só se sabe no próximo quadro.
                self.state.focus_rect = None;
                self.animating = true;
            }
        }
        // Foco num controle que sumiu (troca de página).
        if let Some(f) = self.state.focus
            && !self.order.contains(&f)
            && self.state.popup.is_none()
        {
            self.state.focus = None;
        }
        self.animating
    }

    pub(crate) fn finish_popup(&mut self, bounds: Rect) {
        let Some(mut p) = self.state.popup.take() else {
            return;
        };
        let t = self.theme;
        const ROW: f32 = 36.0;
        let widest = p
            .options
            .iter()
            .map(|o| self.st.body.measure(o, 2000.0).0)
            .fold(0.0, f32::max);
        let w = (widest + 48.0).max(p.anchor.w).min(bounds.w - 16.0);
        let n = p.options.len();
        // Só as opções que cabem na janela; o resto rola (roda ou teclado).
        let rows = (((bounds.h - 24.0) / ROW).floor() as usize).clamp(1, n.max(1));
        let max_first = n.saturating_sub(rows);
        let mut first = p
            .first
            .unwrap_or_else(|| p.selected.saturating_sub(rows / 2))
            .min(max_first);
        if self.input.wheel != 0.0 {
            let delta = (self.input.wheel * 3.0).round() as isize;
            first = (first as isize - delta).clamp(0, max_first as isize) as usize;
        }
        let h = rows as f32 * ROW + 8.0;
        // A opção atual fica sobre o controle, como no Windows; sem espaço, encosta.
        let mut y = p.anchor.y + (p.anchor.h - ROW) / 2.0
            - 4.0
            - p.selected.saturating_sub(first).min(rows - 1) as f32 * ROW;
        y = y.clamp(
            bounds.y + 8.0,
            (bounds.bottom() - h - 8.0).max(bounds.y + 8.0),
        );
        let x = p.anchor.x.min(bounds.right() - w - 8.0).max(bounds.x + 8.0);
        p.rect = Rect::new(x, y, w, h);

        let mut close = false;
        let mut chosen = None;
        let mouse = self.input.mouse;
        // Parado, o mouse não tira a escolha feita pelo teclado.
        let used = mouse != p.mouse
            || self.input.wheel != 0.0
            || self.input.pressed
            || self.input.released;
        if let Some(m) = mouse
            && used
            && contains(p.rect, m)
        {
            let i = ((m.1 - p.rect.y - 4.0) / ROW).floor();
            if i >= 0.0 && (i as usize) < rows && first + (i as usize) < n {
                p.hover = first + i as usize;
            }
        }
        p.mouse = mouse;
        if !p.fresh {
            if self.input.pressed && !mouse.is_some_and(|m| contains(p.rect, m)) {
                close = true;
            }
            if self.input.released && mouse.is_some_and(|m| contains(p.rect, m)) {
                chosen = Some(p.hover);
            }
        }
        for k in &self.input.keys {
            match k {
                Key::Up => p.hover = p.hover.saturating_sub(1),
                Key::Down => p.hover = (p.hover + 1).min(p.options.len().saturating_sub(1)),
                Key::Home => p.hover = 0,
                Key::End => p.hover = p.options.len().saturating_sub(1),
                Key::Enter | Key::Space if !p.fresh => chosen = Some(p.hover),
                Key::Escape | Key::Tab | Key::BackTab => close = true,
                _ => {}
            }
        }
        // O teclado leva a vista junto.
        if !self.input.keys.is_empty() {
            if p.hover < first {
                first = p.hover;
            } else if p.hover >= first + rows {
                first = p.hover + 1 - rows;
            }
        }
        p.first = Some(first);
        p.fresh = false;

        let reveal = self.anim(p.id ^ 0x9e37, 1.0, 0.05);
        let shadow = Rect::new(p.rect.x, p.rect.y + 2.0, p.rect.w, p.rect.h + 2.0);
        self.frame
            .fill_round_rect(shadow, 8.0, Color::rgba(0, 0, 0, 0.18 * reveal));
        self.frame
            .fill_round_rect(p.rect, 8.0, t.popup.with_alpha(reveal));
        self.frame
            .stroke_round_rect(inset(p.rect, 0.5), 8.0, 1.0, t.popup_stroke);
        if rows < n {
            // Barra de rolagem fina à direita.
            let track = p.rect.h - 16.0;
            let thumb = (track * rows as f32 / n as f32).max(16.0);
            let ty = p.rect.y + 8.0 + (track - thumb) * first as f32 / max_first.max(1) as f32;
            self.frame.fill_round_rect(
                Rect::new(p.rect.right() - 6.0, ty, 3.0, thumb),
                1.5,
                t.text2.with_alpha(0.5 * reveal),
            );
        }
        for (i, option) in p.options.iter().enumerate().skip(first).take(rows) {
            let row = Rect::new(
                p.rect.x + 4.0,
                p.rect.y + 4.0 + (i - first) as f32 * ROW,
                p.rect.w - 8.0,
                ROW,
            );
            let ink = if i == p.hover { t.on_selection } else { t.text };
            if i == p.hover {
                self.frame
                    .fill_round_rect(row, radius::CONTROL, t.selection);
                self.frame.fill_round_rect(
                    Rect::new(row.x, row.y + 10.0, 3.0, ROW - 20.0),
                    1.5,
                    t.accent,
                );
            }
            self.text(
                option,
                &self.st.body,
                Rect::new(row.x + 12.0, row.y, row.w - 20.0, row.h),
                ink.with_alpha(ink.a * reveal),
            );
        }
        if let Some(i) = chosen {
            self.state.popup_result = Some((p.id, i));
            self.animating = true;
        } else if !close {
            self.state.popup = Some(p);
        } else {
            self.animating = true;
        }
    }
}
