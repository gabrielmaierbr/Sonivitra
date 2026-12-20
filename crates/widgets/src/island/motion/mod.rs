//! Movimentos da ilha do formato `.rs` (componentes): como o widget sai da
//! ilha ao abrir, cada movimento no seu arquivo, com as duas cores do
//! componente nos detalhes (abas, onda, barra). Valem no lugar da animação
//! escolhida na central.
//!
//! As etapas seguem a demonstração do componente, na abertura `t` da mola
//! (0 = recolhida, 1 = aberta); ao fechar, o movimento volta.

mod aqua;
mod catppuccin;
mod damped;
mod eclipse;
mod fluent;
mod fold;
mod fusion;
mod horizon;
mod material;
mod metro;
mod shutter;

use sonivitra_render::{Color, Frame, Rect};
use sonivitra_storage::effects::Effect;

use super::OpenFrame;
use crate::modules::easing::smoothstep;

/// Estilos de movimento da ilha.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Style {
    Fusion,
    Horizon,
    Shutter,
    Eclipse,
    Fold,
    Damped,
    Fluent,
    Metro,
    Material,
    Aqua,
    CtpMacchiato,
    CtpFrappe,
    CtpLatte,
    CtpMocha,
}

impl Style {
    pub fn parse(key: &str) -> Option<Self> {
        Some(match key {
            "fusion" => Self::Fusion,
            "horizon" => Self::Horizon,
            "shutter" => Self::Shutter,
            "eclipse" => Self::Eclipse,
            "fold" => Self::Fold,
            "damped" => Self::Damped,
            "fluent11_motion" => Self::Fluent,
            "metro_motion" => Self::Metro,
            "material_motion" => Self::Material,
            "aqua_motion" => Self::Aqua,
            "ctp_macchiato_motion" => Self::CtpMacchiato,
            "ctp_frappe_motion" => Self::CtpFrappe,
            "ctp_latte_motion" => Self::CtpLatte,
            "ctp_mocha_motion" => Self::CtpMocha,
            _ => return None,
        })
    }
}

/// Movimento pronto para usar.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Motion {
    pub style: Style,
    pub a: Color,
    pub b: Color,
}

/// Uma etapa do movimento: a abertura e as medidas de onde sai e aonde
/// chega.
pub(crate) struct Step {
    /// Abertura de 0 a 1.
    pub raw: f32,
    /// A abertura suavizada.
    pub u: f32,
    pub from: Rect,
    pub card: Rect,
    pub from_radius: f32,
    pub card_radius: f32,
}

impl Step {
    /// Trecho `l..h` da abertura, suavizado (0 antes, 1 depois).
    pub fn stage(&self, l: f32, h: f32) -> f32 {
        smoothstep(((self.raw - l) / (h - l)).clamp(0.0, 1.0))
    }

    /// Fundo que cresce da ilha: `sx` da largura e `sy` da altura (podem
    /// passar um pouco de 1), saindo do meio da ilha para o do widget.
    pub fn grow(&self, sx: f32, sy: f32) -> Rect {
        let (f, c) = (self.from, self.card);
        let w = (f.w + (c.w - f.w) * sx).max(1.0);
        let h = (f.h + (c.h - f.h) * sy).max(1.0);
        let (fx, cx) = (f.x + f.w / 2.0, c.x + c.w / 2.0);
        let mid = fx + (cx - fx) * sx.min(1.0);
        // Para cima ou para baixo, conforme o lado em que o widget abre.
        let y = if c.y + c.h / 2.0 < f.y + f.h / 2.0 {
            f.bottom() + (c.bottom() - f.bottom()) * sy - h
        } else {
            f.y + (c.y - f.y) * sy.min(1.0)
        };
        Rect::new(mid - w / 2.0, y, w, h)
    }

    /// Cantos: da ilha aos do widget conforme `k`.
    pub fn radius(&self, k: f32) -> f32 {
        self.from_radius + (self.card_radius - self.from_radius) * k.clamp(0.0, 1.0)
    }

    /// Quadro com o fundo em `rect` (a ilha virando o widget), o conteúdo
    /// aparecendo com `content`, deslizando um pouco para o lugar, só
    /// dentro do fundo.
    pub fn morph(&self, rect: Rect, radius: f32, content: f32) -> OpenFrame {
        OpenFrame {
            t: self.raw,
            morph: true,
            rect,
            radius,
            scale: 1.0,
            origin: (self.card.x, self.card.y + 10.0 * (1.0 - content)),
            fill: 1.0,
            content,
            collapsed: 1.0 - self.stage(0.04, 0.42),
            collapsed_fill: 0.0,
        }
    }
}

/// O que os detalhes de um movimento recebem para desenhar.
pub struct Paint<'a, 'f> {
    pub frame: &'a Frame<'f>,
    /// Abertura de 0 a 1.
    pub t: f32,
    pub from: Rect,
    pub card: Rect,
    pub card_radius: f32,
    /// O quadro calculado e a cor do fundo (já com a opacidade).
    pub open: &'a OpenFrame,
    pub fill: Color,
    /// Opacidade da ilha.
    pub opacity: f32,
}

impl Motion {
    /// O movimento guardado na ilha, se for válido.
    pub fn from_effect(e: &Effect) -> Option<Self> {
        let color =
            |v: &str| sonivitra_storage::parse_hex(v).map(|(r, g, b)| Color::rgba(r, g, b, 1.0));
        Some(Self {
            style: Style::parse(&e.style)?,
            a: color(&e.a)?,
            b: color(&e.b)?,
        })
    }

    /// Quadro da abertura `t`, como [`super::open_frame`].
    pub fn frame(
        &self,
        t: f32,
        from: Rect,
        card: Rect,
        from_radius: f32,
        card_radius: f32,
    ) -> OpenFrame {
        let raw = t.clamp(0.0, 1.0);
        let s = Step {
            raw,
            u: smoothstep(raw),
            from,
            card,
            from_radius,
            card_radius,
        };
        match self.style {
            Style::Fusion => fusion::frame(&s),
            Style::Horizon => horizon::frame(&s),
            Style::Shutter => shutter::frame(&s),
            Style::Eclipse => eclipse::frame(&s),
            Style::Fold => fold::frame(&s),
            Style::Damped => damped::frame(&s),
            Style::Fluent => fluent::frame(&s),
            Style::Metro => metro::frame(&s),
            Style::Material => material::frame(&s),
            Style::Aqua => aqua::frame(&s),
            Style::CtpMacchiato => catppuccin::macchiato(&s),
            Style::CtpFrappe => catppuccin::frappe(&s),
            Style::CtpLatte => catppuccin::latte(&s),
            Style::CtpMocha => catppuccin::mocha(&s),
        }
    }

    /// Detalhes do movimento, depois do fundo e antes do conteúdo.
    pub fn paint(&self, p: &Paint) {
        match self.style {
            Style::Fusion => fusion::paint(p),
            Style::Shutter => shutter::paint(p),
            Style::Eclipse => eclipse::paint(p, self.a),
            Style::Fold => fold::paint(p, self.a, self.b),
            Style::CtpFrappe => catppuccin::frappe_paint(p, self.a, self.b),
            _ => {}
        }
    }

    /// Detalhes que ficam por cima do conteúdo (bordas e barras).
    pub fn paint_over(&self, p: &Paint) {
        match self.style {
            Style::Fluent => fluent::paint(p),
            Style::Metro => metro::paint(p, self.a),
            Style::CtpMacchiato => catppuccin::macchiato_over(p, self.a, self.b),
            Style::CtpMocha => catppuccin::mocha_over(p, self.a, self.b),
            _ => {}
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn all() -> Vec<Motion> {
        sonivitra_storage::effects::MOTION
            .iter()
            .map(|(k, _, _)| Motion::from_effect(&Effect::motion(k).unwrap()).unwrap())
            .collect()
    }

    #[test]
    fn todos_os_estilos_do_formato() {
        for key in sonivitra_storage::portable::FxKind::Motion.styles() {
            assert!(Style::parse(key).is_some(), "{key}");
        }
        assert_eq!(all().len(), 14);
    }

    #[test]
    fn comeca_na_ilha_e_termina_no_widget() {
        // Deitada em cima e em pé na esquerda.
        let places = [
            (
                Rect::new(100.0, 8.0, 300.0, 36.0),
                Rect::new(60.0, 4.0, 380.0, 150.0),
            ),
            (
                Rect::new(5.0, 100.0, 30.0, 240.0),
                Rect::new(5.0, 145.0, 380.0, 150.0),
            ),
        ];
        for (m, (from, card)) in all().into_iter().flat_map(|m| places.map(|p| (m, p))) {
            let f = m.frame(0.0, from, card, 18.0, 28.0);
            assert_eq!(f.content, 0.0, "{:?}", m.style);
            if f.morph {
                let r = f.rect;
                assert!(
                    (r.x - from.x).abs() < 0.5
                        && (r.y - from.y).abs() < 0.5
                        && (r.w - from.w).abs() < 0.5
                        && (r.h - from.h).abs() < 0.5,
                    "{:?}: {r:?}",
                    m.style
                );
            }
            let e = m.frame(1.0, from, card, 18.0, 28.0);
            assert!((e.content - 1.0).abs() < 1e-4, "{:?}", m.style);
            let r = e.rect;
            assert!(
                (r.x - card.x).abs() < 0.5
                    && (r.y - card.y).abs() < 0.5
                    && (r.w - card.w).abs() < 0.5
                    && (r.h - card.h).abs() < 0.5,
                "{:?}: {r:?}",
                m.style
            );
            assert_eq!(e.origin, (card.x, card.y), "{:?}", m.style);
        }
    }
}
