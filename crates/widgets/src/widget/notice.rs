//! Aviso por cima do widget (o lembrete para beber água): imagem, título e
//! mensagem por alguns segundos.

use std::time::{Duration, Instant};

use sonivitra_render::{Frame, Image, Rect};

use crate::modules::easing::smoothstep;
use crate::palette::Palette;
use crate::widget::MediaWidget;

/// Tempo de aparecer e de sumir.
const FADE: f32 = 0.35;

pub struct Notice {
    pub title: String,
    pub text: String,
    pub image: Option<Image>,
    pub since: Instant,
    pub until: Instant,
}

impl Notice {
    /// Quanto dele aparece agora, de 0 a 1.
    fn amount(&self, now: Instant) -> f32 {
        let secs = |d: Duration| d.as_secs_f32();
        let up = secs(now.saturating_duration_since(self.since)) / FADE;
        let down = secs(self.until.saturating_duration_since(now)) / FADE;
        smoothstep(up.min(down))
    }

    /// Título e mensagem numa linha só.
    pub(crate) fn line(&self) -> String {
        match (self.title.is_empty(), self.text.is_empty()) {
            (false, false) => format!("{} · {}", self.title, self.text),
            (false, true) => self.title.clone(),
            _ => self.text.clone(),
        }
    }
}

/// Onde ficam a imagem e os textos num espaço `w` × `h`, já na escala em que
/// são desenhados: ao lado ou, num widget em pé, um embaixo do outro.
fn layout(w: f32, h: f32, image: Option<f32>) -> (Option<Rect>, Rect) {
    let pad = (h * 0.12).clamp(4.0, 16.0);
    let (iw, ih) = (w - 2.0 * pad, h - 2.0 * pad);
    let Some(aspect) = image else {
        return (None, Rect::new(pad, pad, iw, ih));
    };
    if w >= h * 1.3 {
        // Até 45% da largura, para sobrar texto.
        let pw = (ih * aspect).min(iw * 0.45);
        let ph = pw / aspect;
        let x = pad + pw + pad.max(8.0);
        let picture = Rect::new(pad, (h - ph) / 2.0, pw, ph);
        (Some(picture), Rect::new(x, pad, (w - pad - x).max(1.0), ih))
    } else {
        let ph = (iw / aspect).min(ih * 0.55);
        let pw = ph * aspect;
        let y = pad + ph + 8.0;
        let picture = Rect::new((w - pw) / 2.0, pad, pw, ph);
        (Some(picture), Rect::new(pad, y, iw, (h - pad - y).max(1.0)))
    }
}

impl MediaWidget {
    /// Mostra um aviso no lugar do conteúdo.
    pub fn show_notice(&self, notice: Notice) {
        *self.notice.borrow_mut() = Some(notice);
    }

    /// Há um aviso à mostra?
    pub fn noticing(&self) -> bool {
        self.notice
            .borrow()
            .as_ref()
            .is_some_and(|n| Instant::now() < n.until)
    }

    /// Tira o aviso agora (some suavemente).
    pub fn dismiss_notice(&self) {
        if let Some(n) = self.notice.borrow_mut().as_mut() {
            let soon = Instant::now() + Duration::from_secs_f32(FADE);
            n.until = n.until.min(soon);
        }
    }

    /// Quanto do aviso aparece agora (0 = nenhum).
    pub(crate) fn notice_amount(&self) -> f32 {
        let now = Instant::now();
        let k = self.notice.borrow().as_ref().map_or(0.0, |n| n.amount(now));
        if self.lyrics_at.get().still {
            k.ceil()
        } else {
            k
        }
    }

    /// Desenha o aviso em `card`, sobre um fundo cheio (`fill` = o raio dos
    /// cantos dele; `None` = sem fundo próprio, na barra de tarefas).
    pub(crate) fn paint_notice(
        &self,
        frame: &Frame<'_>,
        palette: &Palette,
        card: Rect,
        fill: Option<f32>,
        opacity: f32,
    ) {
        let notice = self.notice.borrow();
        let k = self.notice_amount();
        let Some(n) = notice.as_ref().filter(|_| k > 0.0) else {
            return;
        };
        let alpha = k * opacity;
        if let Some(radius) = fill {
            frame.fill_round_rect(card, radius, palette.background.with_alpha(alpha));
        }
        // Os textos têm um tamanho só; o conjunto cresce com o widget.
        let scale = (card.w / 300.0).min(card.h / 92.0).clamp(0.8, 2.2);
        let scale = if card.h < 60.0 { 1.0 } else { scale };
        let before = frame.push_scale(scale, card.x, card.y);
        let (w, h) = (card.w / scale, card.h / scale);
        let image = n.image.as_ref();
        let aspect =
            image.map(|i| (i.width.max(1) as f32 / i.height.max(1) as f32).clamp(0.5, 2.5));
        let (picture, text) = layout(w, h, aspect);
        if let (Some(r), Some(image)) = (picture, image) {
            let r = Rect::new(card.x + r.x, card.y + r.y, r.w, r.h);
            frame.image(image, r, 6.0, alpha);
        }
        let title_h = if n.title.is_empty() {
            0.0
        } else {
            self.notice_title.measure(&n.title, text.w).1.min(text.h)
        };
        let room = (text.h - title_h).max(0.0);
        let text_h = self.notice_text.measure(&n.text, text.w).1.min(room);
        let y = card.y + text.y + (text.h - title_h - text_h) / 2.0;
        let x = card.x + text.x;
        let title = Rect::new(x, y, text.w, title_h);
        frame.text(
            &n.title,
            &self.notice_title,
            title,
            palette.text.with_alpha(palette.text.a * alpha),
        );
        if text_h > 8.0 {
            let c = palette.secondary;
            frame.push_clip(Rect::new(x, y + title_h, text.w, text_h + 1.0));
            frame.text(
                &n.text,
                &self.notice_text,
                Rect::new(x, y + title_h, text.w, text_h + 1.0),
                c.with_alpha(c.a * alpha),
            );
            frame.pop_clip();
        }
        frame.restore(before);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn aparece_fica_e_some() {
        let since = Instant::now();
        let n = Notice {
            title: "Água".into(),
            text: String::new(),
            image: None,
            since,
            until: since + Duration::from_secs(5),
        };
        let at = |ms: u64| n.amount(since + Duration::from_millis(ms));
        assert_eq!(at(0), 0.0);
        assert_eq!(at(2_000), 1.0);
        assert!(at(4_900) > 0.0 && at(4_900) < 1.0);
        assert_eq!(at(5_001), 0.0);
        assert_eq!(n.line(), "Água");
    }

    #[test]
    fn imagem_e_textos_cabem_sem_se_cobrir() {
        for (w, h) in [(420.0, 48.0), (360.0, 150.0), (150.0, 300.0), (90.0, 90.0)] {
            for aspect in [0.5, 1.0, 2.5] {
                let (p, t) = layout(w, h, Some(aspect));
                let p = p.unwrap();
                assert!(p.x >= 0.0 && p.y >= 0.0 && p.right() <= w && p.bottom() <= h);
                assert!(t.right() <= w + 0.01 && t.bottom() <= h + 0.01, "{w}×{h}");
                assert!(p.right() <= t.x || p.bottom() <= t.y, "{w}×{h} {aspect}");
            }
        }
    }
}
