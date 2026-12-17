//! Efeitos de progresso do formato `.rs` (componentes): cada estilo no seu
//! arquivo, com as duas cores do componente. No lugar do desenho escolhido
//! e do botão de posição: a cabeça do efeito marca onde a faixa está.
//!
//! As medidas seguem a demonstração do componente (uma barra de 366 de
//! largura), na escala da barra do widget; o que sobe e desce fica perto
//! da barra, sem invadir o resto do widget.

mod aqua;
mod braid;
mod catppuccin;
mod comet;
mod fluent;
mod material;
mod metro;
mod runway;
mod softwave;
mod stars;
mod terrain;

use sonivitra_render::{Color, Frame, Rect};
use sonivitra_storage::effects::Effect;

use super::Track;

/// Estilos de efeito de progresso.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Style {
    Comet,
    Terrain,
    Stars,
    Braid,
    Runway,
    Softwave,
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
            "comet" => Self::Comet,
            "terrain" => Self::Terrain,
            "stars" => Self::Stars,
            "braid" => Self::Braid,
            "runway" => Self::Runway,
            "softwave" => Self::Softwave,
            "fluent11_progress" => Self::Fluent,
            "metro_progress" => Self::Metro,
            "material_progress" => Self::Material,
            "aqua_progress" => Self::Aqua,
            "ctp_macchiato_progress" => Self::CtpMacchiato,
            "ctp_frappe_progress" => Self::CtpFrappe,
            "ctp_latte_progress" => Self::CtpLatte,
            "ctp_mocha_progress" => Self::CtpMocha,
            _ => return None,
        })
    }
}

/// Efeito de progresso pronto para desenhar.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ProgressFx {
    pub style: Style,
    pub a: Color,
    pub b: Color,
}

impl ProgressFx {
    /// O efeito guardado no desenho, se for de progresso e válido.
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

/// Tudo o que um efeito precisa.
pub(crate) struct Ctx<'a, 'f> {
    pub frame: &'a Frame<'f>,
    pub area: Rect,
    pub mid: f32,
    /// Onde a faixa está (x na tela).
    pub head: f32,
    /// Cores do efeito e do trecho que falta, com a opacidade do quadro.
    pub a: Color,
    pub b: Color,
    pub rest: Color,
    pub opacity: f32,
    /// Segundos da faixa (anima ondas e partículas).
    pub secs: f32,
    /// Mouse sobre o widget (0 a 1): os efeitos que crescem ao ajustar.
    pub hover: f32,
    /// Uma unidade da demonstração, em pixels.
    pub u: f32,
}

impl Ctx<'_, '_> {
    /// Uma altura da demonstração, sem passar muito da barra.
    pub fn v(&self, y: f32) -> f32 {
        let max = self.area.h / 2.0 + 6.0;
        (y * self.u).clamp(-max, max)
    }

    /// Branco com a opacidade do quadro.
    pub fn white(&self, a: f32) -> Color {
        Color::WHITE.with_alpha(a * self.opacity)
    }

    /// Linha quebrada pelos pontos.
    pub fn polyline(&self, pts: &[(f32, f32)], width: f32, color: Color) {
        for w in pts.windows(2) {
            self.frame.line(w[0], w[1], width, color);
        }
        // Juntas redondas, sem frestas entre os pedaços.
        for p in pts.iter().skip(1).take(pts.len().saturating_sub(2)) {
            self.frame.fill_circle(p.0, p.1, width / 2.0, color);
        }
    }

    /// Halo redondo em `color`.
    pub fn halo(&self, cx: f32, cy: f32, r: f32, color: Color, a: f32) {
        self.frame.fill_radial(
            Rect::new(cx - r, cy - r, r * 2.0, r * 2.0),
            (cx, cy),
            (r, r),
            &[
                (0.0, color.with_alpha(color.a * a)),
                (1.0, color.with_alpha(0.0)),
            ],
        );
    }

    /// Onda do trecho tocado: some nas pontas (começo da barra e cabeça).
    pub fn wave(&self, amp: f32, sign: f32, speed: f32) -> Vec<(f32, f32)> {
        let (l, x) = (self.area.x, self.head);
        let n = ((x - l) / 2.0).ceil().max(1.0) as usize;
        let tau = std::f32::consts::TAU;
        (0..=n)
            .map(|i| {
                let xx = l + (x - l) * i as f32 / n as f32;
                let fade = ease((xx - l) / (18.0 * self.u)) * ease((x - xx) / (23.0 * self.u));
                let yy = sign * fade * amp * (xx / self.u * 0.15 - tau * self.secs * speed).sin();
                (xx, self.mid + yy)
            })
            .collect()
    }
}

/// Suavização das pontas.
pub fn ease(t: f32) -> f32 {
    crate::modules::easing::smoothstep(t)
}

/// Desenha a barra com o efeito `fx`.
pub fn paint(frame: &Frame<'_>, track: &Track, fx: ProgressFx, hover: f32) {
    let Track {
        area,
        frac,
        mid,
        rest,
        opacity,
        pos_ms,
        ..
    } = *track;
    let ctx = Ctx {
        frame,
        area,
        mid,
        head: area.x + area.w * frac.clamp(0.0, 1.0),
        a: fx.a.with_alpha(fx.a.a * opacity),
        b: fx.b.with_alpha(fx.b.a * opacity),
        rest,
        opacity,
        secs: pos_ms as f32 / 1000.0,
        hover: hover.clamp(0.0, 1.0),
        u: (area.w / 366.0).clamp(0.4, 1.6),
    };
    match fx.style {
        Style::Comet => comet::paint(&ctx),
        Style::Terrain => terrain::paint(&ctx),
        Style::Stars => stars::paint(&ctx),
        Style::Braid => braid::paint(&ctx),
        Style::Runway => runway::paint(&ctx),
        Style::Softwave => softwave::paint(&ctx),
        Style::Fluent => fluent::paint(&ctx),
        Style::Metro => metro::paint(&ctx),
        Style::Material => material::paint(&ctx),
        Style::Aqua => aqua::paint(&ctx),
        Style::CtpMacchiato => catppuccin::macchiato(&ctx),
        Style::CtpFrappe => catppuccin::frappe(&ctx),
        Style::CtpLatte => catppuccin::latte(&ctx),
        Style::CtpMocha => catppuccin::mocha(&ctx),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn todos_os_estilos_do_formato() {
        for key in sonivitra_storage::portable::FxKind::Progress.styles() {
            assert!(Style::parse(key).is_some(), "{key}");
        }
    }
}
