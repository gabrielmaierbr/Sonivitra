//! Efeitos de botões do formato `.rs` (componentes): cada estilo no seu
//! arquivo, com as duas cores do componente. No lugar do fundo do estilo
//! escolhido; o ícone continua o de sempre, na cor que o efeito pede.
//!
//! As medidas seguem a demonstração do componente (o botão principal com
//! raio 36), na escala do círculo de cada botão.

mod aqua;
mod catppuccin;
mod facet;
mod fluent;
mod frost;
mod keys;
mod material;
mod metro;
mod ribbon;
mod satellite;
mod wing;

use sonivitra_render::{Color, Frame, Rect};
use sonivitra_storage::effects::Effect;

use super::{Button, Face};

/// Estilos de efeito de botões.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Style {
    Satellite,
    Keys,
    Wing,
    Ribbon,
    Facet,
    Frost,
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
            "satellite" => Self::Satellite,
            "keys" => Self::Keys,
            "wing" => Self::Wing,
            "ribbon" => Self::Ribbon,
            "facet" => Self::Facet,
            "frost" => Self::Frost,
            "fluent11_buttons" => Self::Fluent,
            "metro_buttons" => Self::Metro,
            "material_buttons" => Self::Material,
            "aqua_buttons" => Self::Aqua,
            "ctp_macchiato_buttons" => Self::CtpMacchiato,
            "ctp_frappe_buttons" => Self::CtpFrappe,
            "ctp_latte_buttons" => Self::CtpLatte,
            "ctp_mocha_buttons" => Self::CtpMocha,
            _ => return None,
        })
    }
}

/// Efeito de botões pronto para desenhar.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ButtonsFx {
    pub style: Style,
    pub a: Color,
    pub b: Color,
}

impl ButtonsFx {
    /// O efeito guardado no desenho, se for de botões e válido.
    pub fn from_effect(e: &Effect) -> Option<Self> {
        let color =
            |v: &str| sonivitra_storage::parse_hex(v).map(|(r, g, b)| Color::rgba(r, g, b, 1.0));
        Some(Self {
            style: Style::parse(&e.style)?,
            a: color(&e.a)?,
            b: color(&e.b)?,
        })
    }
}

/// Tinta escura e clara das demonstrações.
const DARK: Color = Color::rgba(0x14, 0x13, 0x23, 1.0);
const LIGHT: Color = Color::rgba(0xF6, 0xF8, 0xFF, 1.0);

/// Tudo o que um efeito precisa para um botão.
pub(crate) struct Ctx<'a, 'f> {
    pub frame: &'a Frame<'f>,
    pub cx: f32,
    pub cy: f32,
    /// Uma unidade da demonstração, em pixels.
    pub u: f32,
    /// O principal (tocar/pausar).
    pub main: bool,
    /// Lado do botão: -1 à esquerda (anterior, aleatório), 1 à direita.
    pub sign: f32,
    /// Mouse em cima ou clique (0 a 1) e só o clique.
    pub lift: f32,
    pub press: f32,
    /// 0 = tocar, 1 = pausar.
    pub playing: f32,
    pub a: Color,
    pub b: Color,
    /// Opacidade do botão (aparecer, esmaecido, quadro).
    pub alpha: f32,
    /// Segundos da faixa (o que gira ou passeia).
    pub secs: f32,
}

impl Ctx<'_, '_> {
    /// Ponto da demonstração na tela.
    pub fn p(&self, x: f32, y: f32) -> (f32, f32) {
        (self.cx + x * self.u, self.cy + y * self.u)
    }

    /// Retângulo da demonstração na tela.
    pub fn rect(&self, x: f32, y: f32, w: f32, h: f32) -> Rect {
        let (px, py) = self.p(x, y);
        Rect::new(px, py, w * self.u, h * self.u)
    }

    /// `c` com a opacidade `a` e a do botão.
    pub fn col(&self, c: Color, a: f32) -> Color {
        c.with_alpha(c.a * a * self.alpha)
    }

    /// Degradê das duas cores (de cima à esquerda para a direita, como no
    /// componente) em `r` com cantos `radius`.
    pub fn mix_rect(&self, r: Rect, radius: f32, a: f32) {
        self.frame.fill_linear(
            r,
            radius,
            (r.x, r.y),
            (r.right(), r.y + r.h * 0.4),
            &[(0.0, self.col(self.a, a)), (1.0, self.col(self.b, a))],
        );
    }

    /// Círculo com o degradê das duas cores.
    pub fn mix_dot(&self, x: f32, y: f32, radius: f32, a: f32) {
        let r = self.rect(x - radius, y - radius, radius * 2.0, radius * 2.0);
        self.mix_rect(r, r.w / 2.0, a);
    }

    /// Pontos da demonstração (espelhados pelo lado com `mirror`) na tela.
    pub fn points(&self, pts: &[(f32, f32)], mirror: bool) -> Vec<(f32, f32)> {
        let k = if mirror { self.sign } else { 1.0 };
        pts.iter().map(|&(x, y)| self.p(x * k, y)).collect()
    }

    /// Polígono com o degradê das duas cores.
    pub fn mix_poly(&self, pts: &[(f32, f32)], a: f32) {
        let (mut l, mut t, mut r, mut b) = (f32::MAX, f32::MAX, f32::MIN, f32::MIN);
        for &(x, y) in pts {
            (l, t, r, b) = (l.min(x), t.min(y), r.max(x), b.max(y));
        }
        if self.frame.push_shape_clip(pts) {
            self.mix_rect(Rect::new(l, t, r - l, b - t), 0.0, a);
            self.frame.pop_shape_clip();
        } else {
            self.frame.fill_polygon(pts, self.col(self.a, a));
        }
    }

    /// Mistura de duas cores.
    pub fn blend(from: Color, to: Color, t: f32) -> Color {
        crate::palette::mix(from, to, t.clamp(0.0, 1.0))
    }
}

/// Desenha o fundo do botão `b` com o efeito; devolve a cor e o tamanho do
/// ícone, como os estilos de sempre.
pub fn paint(
    frame: &Frame<'_>,
    fx: &ButtonsFx,
    b: Button,
    face: &Face,
    playing: f32,
    secs: f32,
) -> (Color, f32) {
    let sign = match b {
        Button::Previous | Button::Shuffle => -1.0,
        _ => 1.0,
    };
    let ctx = Ctx {
        frame,
        cx: face.cx,
        cy: face.cy,
        u: face.r / 36.0 * (1.0 - 0.065 * face.press),
        main: face.play,
        sign,
        lift: face.hover.max(face.press),
        press: face.press,
        playing,
        a: fx.a,
        b: fx.b,
        alpha: face.alpha,
        secs,
    };
    let (ink, size) = match fx.style {
        Style::Satellite => satellite::paint(&ctx),
        Style::Keys => keys::paint(&ctx),
        Style::Wing => wing::paint(&ctx),
        Style::Ribbon => ribbon::paint(&ctx),
        Style::Facet => facet::paint(&ctx),
        Style::Frost => frost::paint(&ctx),
        Style::Fluent => fluent::paint(&ctx),
        Style::Metro => metro::paint(&ctx),
        Style::Material => material::paint(&ctx),
        Style::Aqua => aqua::paint(&ctx),
        Style::CtpMacchiato => catppuccin::macchiato(&ctx),
        Style::CtpFrappe => catppuccin::frappe(&ctx),
        Style::CtpLatte => catppuccin::latte(&ctx),
        Style::CtpMocha => catppuccin::mocha(&ctx),
    };
    (ctx.col(ink, 1.0), face.r * size)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn todos_os_estilos_do_formato() {
        for key in sonivitra_storage::portable::FxKind::Buttons.styles() {
            assert!(Style::parse(key).is_some(), "{key}");
        }
        for (key, a, b) in sonivitra_storage::effects::BUTTONS {
            let e = Effect::buttons(key).unwrap();
            assert_eq!((e.a.as_str(), e.b.as_str()), (a, b));
            assert!(ButtonsFx::from_effect(&e).is_some(), "{key}");
        }
    }
}
