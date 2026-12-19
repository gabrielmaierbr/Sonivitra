//! O que está sob o mouse: botões, capa, letra, barra de progresso e links.

use sonivitra_render::Rect;

use crate::modules::buttons::Button;
use crate::modules::shapes::rect;
use crate::widget::MediaWidget;

impl MediaWidget {
    /// Fração da faixa sob o ponto (DIP) na barra de progresso; `loose`
    /// aceita qualquer altura (arrastando, o mouse pode sair da barra).
    pub fn progress_at(&self, x: f32, y: f32, loose: bool) -> Option<f32> {
        let p = &self.design.progress;
        if !p.visible {
            return None;
        }
        let area = rect(p.rect);
        let bar = if p.times {
            Rect::new(area.x, area.y, area.w, 14.0_f32.min(area.h))
        } else {
            area
        };
        // Na barra de tarefas, a linha fica colada na capa e no texto.
        let (side, above) = if self.design.preset == "taskbar" {
            (2.0, 3.0)
        } else {
            (6.0, 8.0)
        };
        let hit = loose
            || (x >= bar.x - side
                && x <= bar.right() + side
                && y >= bar.y - above
                && y <= bar.bottom() + 8.0);
        (hit && bar.w > 0.0).then(|| ((x - bar.x) / bar.w).clamp(0.0, 1.0))
    }

    /// O ponto (DIP) está sobre a capa, o título ou o artista?
    pub fn over_track(&self, x: f32, y: f32) -> bool {
        let d = &self.design;
        let on = |r: Rect| x >= r.x && x <= r.right() && y >= r.y && y <= r.bottom();
        (d.cover.visible && on(rect(d.cover.rect)))
            || [&d.title, &d.artist]
                .into_iter()
                .any(|t| t.visible && on(self.text_rect(t)))
    }

    /// O ponto (DIP) está sobre a letra?
    pub fn over_lyrics(&self, x: f32, y: f32) -> bool {
        let l = &self.design.lyrics;
        let r = rect(l.rect);
        l.visible && x >= r.x && x <= r.right() && y >= r.y && y <= r.bottom()
    }

    /// O ponto (em DIP do conteúdo) está sobre a capa com os botões em cima
    /// dela? Eles só aparecem com o mouse ali.
    pub fn over_cover(&self, x: f32, y: f32) -> bool {
        let r = rect(self.design.cover.rect);
        self.on_cover() && x >= r.x && x <= r.right() && y >= r.y && y <= r.bottom()
    }

    /// Botão sob o ponto `(x, y)` em DIP, se houver.
    pub fn hit_test(&self, x: f32, y: f32) -> Option<Button> {
        Button::ALL.into_iter().find(|&b| {
            self.button_circle(b).is_some_and(|(cx, cy, r)| {
                // Alvo um pouco maior que o desenho, para facilitar o clique.
                (x - cx).powi(2) + (y - cy).powi(2) <= (r + 3.0).powi(2)
            })
        })
    }

    /// O botão "voltar à linha cantada" está sob o ponto (DIP)?
    pub fn lyrics_return_at(&self, x: f32, y: f32) -> bool {
        self.lyrics_return.get().is_some_and(|r| {
            x >= r.x - 2.0 && x <= r.right() + 2.0 && y >= r.y - 2.0 && y <= r.bottom() + 2.0
        })
    }

    /// Link do crédito da letra sob o ponto (DIP), se houver.
    pub fn link_at(&self, x: f32, y: f32) -> Option<String> {
        self.credit_links
            .borrow()
            .iter()
            .find(|(r, _)| {
                x >= r.x - 2.0 && x <= r.right() + 2.0 && y >= r.y - 3.0 && y <= r.bottom() + 3.0
            })
            .map(|(_, u)| u.clone())
    }
}
