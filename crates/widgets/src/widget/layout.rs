//! Layout do widget: tamanho, lugar dos botões e da capa, área do texto e
//! o encaixe no formato do fundo.

use sonivitra_render::Rect;
use sonivitra_storage::design::{self};

use crate::modules::buttons::Button;
use crate::modules::shapes::{outline, point_in, rect};
use crate::widget::{ControlsPlacement, MediaWidget};

impl MediaWidget {
    /// Tamanho do widget, em DIP.
    pub fn size(&self) -> (f32, f32) {
        (self.design.size[0], self.design.size[1])
    }

    /// Os botões ficam sobre a capa? (Sem capa visível, ficam no lugar fixo.)
    pub(crate) fn on_cover(&self) -> bool {
        self.controls == ControlsPlacement::Cover && self.design.cover.visible
    }

    /// Centro e raio de cada botão, em DIP; `None` sem botões.
    pub(crate) fn button_circle(&self, b: Button) -> Option<(f32, f32, f32)> {
        if matches!(b, Button::Shuffle | Button::Repeat) {
            // Cada um é um elemento à parte, com o seu lugar.
            let e = if b == Button::Shuffle {
                &self.design.shuffle
            } else {
                &self.design.repeat
            };
            if !e.visible || self.controls == ControlsPlacement::None {
                return None;
            }
            let a = rect(e.rect);
            let r = (a.w.min(a.h) / 2.0) * 0.8;
            return Some((a.x + a.w / 2.0, a.y + a.h / 2.0, r));
        }
        let i = b.slot();
        let play = b == Button::PlayPause;
        let bt = &self.design.buttons;
        let part = match b {
            Button::Previous => &bt.previous,
            Button::Next => &bt.next,
            _ => &bt.play,
        };
        if self.controls == ControlsPlacement::None || !part.visible {
            return None;
        }
        let size = bt.size / 100.0;
        if self.on_cover() {
            // Proporcional à capa, como no desenho original (capa de 112), e
            // sempre dentro dela.
            let mut area = rect(self.design.cover.rect);
            if self.design.cover.ring && self.design.round_cover() {
                area = crate::modules::spectrum::ring::fit(area, self.design.cover.ring_look).0;
            }
            let (cx, cy) = (area.x + area.w / 2.0, area.y + area.h / 2.0);
            let half = area.w.min(area.h) / 2.0;
            let k = (half / 56.0).clamp(0.4, 2.0);
            let side = (15.0 * k * size).min(half * 0.3);
            let r = if play {
                (20.0 * k * size).min(half * 0.42)
            } else {
                side
            };
            let step = (36.0 * k * size).min(half * 0.86 - side).max(r + side);
            Some((cx + i * step, cy, r))
        } else {
            let a = rect(part.rect);
            let max = a.w.min(a.h) / 2.0;
            let r = if play { max } else { max * 0.8 } * size;
            Some((a.x + a.w / 2.0, a.y + a.h / 2.0, r))
        }
    }

    /// Raio dos cantos da capa conforme o formato.
    pub(crate) fn cover_radius(&self) -> f32 {
        let c = &self.design.cover;
        match c.shape.as_str() {
            "square" => 0.0,
            "circle" => c.rect[2].min(c.rect[3]) / 2.0,
            _ => c.radius,
        }
    }

    /// Texto que não passa por baixo dos botões fixos à direita dele.
    pub(crate) fn text_rect(&self, t: &design::Text) -> Rect {
        let mut r = rect(t.rect);
        // Os que só aparecem com o mouse só tiram lugar do texto enquanto
        // estão à vista.
        let in_place = match self.controls {
            ControlsPlacement::Inline => true,
            ControlsPlacement::Hover => self.reveal.get() > 0.0,
            ControlsPlacement::Cover => !self.design.cover.visible && self.reveal.get() > 0.0,
            ControlsPlacement::None => false,
        };
        if in_place {
            let c = rect(self.design.controls.rect);
            let overlaps = c.y < r.bottom() && r.y < c.bottom();
            if overlaps && c.x > r.x && c.x < r.right() {
                r.w = c.x - 4.0 - r.x;
            }
        }
        // Nem por baixo do ícone do aplicativo, posto no fim da linha.
        let icon = rect(self.design.app_icon.rect);
        if self.design.app_icon.visible
            && icon.y < r.bottom()
            && r.y < icon.bottom()
            && icon.x > r.x + r.w / 2.0
            && icon.x < r.right()
        {
            r.w = icon.x - 6.0 - r.x;
        }
        r
    }

    /// Escala (e centro) que põe os elementos visíveis dentro do formato do
    /// fundo; `(1, ..)` quando já cabem ou o formato é o retângulo.
    pub(crate) fn content_fit(&self) -> (f32, f32, f32) {
        let d = &self.design;
        let (w, h) = self.size();
        let (cx, cy) = (w / 2.0, h / 2.0);
        let Some(poly) = (d.preset != "taskbar")
            .then(|| outline(&d.background.shape, w, h, d.background.radius))
            .flatten()
        else {
            return (1.0, cx, cy);
        };
        let mut samples = Vec::new();
        for part in sonivitra_storage::design::PartId::ALL {
            if !d.visible(part) {
                continue;
            }
            let [x, y, pw, ph] = d.rect(part);
            for (u, v) in [
                (0.0, 0.0),
                (1.0, 0.0),
                (0.0, 1.0),
                (1.0, 1.0),
                (0.5, 0.0),
                (0.5, 1.0),
                (0.0, 0.5),
                (1.0, 0.5),
            ] {
                samples.push((x + u * pw, y + v * ph));
            }
        }
        // Margem de 4 DIP até a borda do formato.
        let margin = 4.0;
        let inside = |k: f32| {
            samples.iter().all(|&(x, y)| {
                let p = (cx + (x - cx) * k, cy + (y - cy) * k);
                let (dx, dy) = (p.0 - cx, p.1 - cy);
                let len = (dx * dx + dy * dy).sqrt().max(1e-3);
                let q = (p.0 + dx / len * margin, p.1 + dy / len * margin);
                point_in(&poly, q)
            })
        };
        if inside(1.0) {
            return (1.0, cx, cy);
        }
        let (mut lo, mut hi) = (0.4f32, 1.0f32);
        for _ in 0..16 {
            let mid = (lo + hi) / 2.0;
            if inside(mid) {
                lo = mid;
            } else {
                hi = mid;
            }
        }
        (lo, cx, cy)
    }

    /// Ponto do mouse (DIP da janela) nas coordenadas do desenho, desfazendo
    /// a escala do formato.
    pub fn to_content(&self, x: f32, y: f32) -> (f32, f32) {
        let (k, cx, cy) = self.content_fit();
        (cx + (x - cx) / k, cy + (y - cy) / k)
    }
}
