//! Efeitos de capa do formato `.rs` (componentes): máscaras que recortam a
//! capa num formato, com contorno e detalhes, cada estilo no seu arquivo.
//! No lugar do formato escolhido (arredondada, quadrada, círculo).
//!
//! As medidas seguem a demonstração do componente (a capa de -74 a 74), na
//! escala da capa do widget.

mod aqua;
mod arch;
mod catppuccin;
mod drop;
mod fluent;
mod gem;
mod material;
mod metro;
mod rosette;
mod ticket;
mod vinyl;

use sonivitra_render::{Color, Frame, Image, Rect};
use sonivitra_storage::effects::Effect;

/// Estilos de efeito de capa.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Style {
    Arch,
    Rosette,
    Gem,
    Drop,
    Ticket,
    Vinyl,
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
            "arch" => Self::Arch,
            "rosette" => Self::Rosette,
            "gem" => Self::Gem,
            "drop" => Self::Drop,
            "ticket" => Self::Ticket,
            "vinyl" => Self::Vinyl,
            "fluent11_cover" => Self::Fluent,
            "metro_cover" => Self::Metro,
            "material_cover" => Self::Material,
            "aqua_cover" => Self::Aqua,
            "ctp_macchiato_cover" => Self::CtpMacchiato,
            "ctp_frappe_cover" => Self::CtpFrappe,
            "ctp_latte_cover" => Self::CtpLatte,
            "ctp_mocha_cover" => Self::CtpMocha,
            _ => return None,
        })
    }
}

/// Efeito de capa pronto para desenhar.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CoverFx {
    pub style: Style,
    pub a: Color,
    pub b: Color,
}

impl CoverFx {
    /// O efeito guardado no desenho, se for de capa e válido.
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

/// Contorno feito de retas e curvas, achatado em pontos (coordenadas da
/// demonstração).
#[derive(Default)]
pub(crate) struct Path {
    pub pts: Vec<(f32, f32)>,
}

impl Path {
    pub fn new(x: f32, y: f32) -> Self {
        Self { pts: vec![(x, y)] }
    }

    fn last(&self) -> (f32, f32) {
        *self.pts.last().unwrap_or(&(0.0, 0.0))
    }

    pub fn l(mut self, x: f32, y: f32) -> Self {
        self.pts.push((x, y));
        self
    }

    /// Curva quadrática até `(x, y)`.
    pub fn q(mut self, cx: f32, cy: f32, x: f32, y: f32) -> Self {
        let (x0, y0) = self.last();
        for i in 1..=10 {
            let t = i as f32 / 10.0;
            let s = 1.0 - t;
            self.pts.push((
                s * s * x0 + 2.0 * s * t * cx + t * t * x,
                s * s * y0 + 2.0 * s * t * cy + t * t * y,
            ));
        }
        self
    }

    /// Curva cúbica até `(x, y)`.
    pub fn c(mut self, c1: (f32, f32), c2: (f32, f32), x: f32, y: f32) -> Self {
        let (x0, y0) = self.last();
        for i in 1..=16 {
            let t = i as f32 / 16.0;
            let s = 1.0 - t;
            let (a, b, c, d) = (s * s * s, 3.0 * s * s * t, 3.0 * s * t * t, t * t * t);
            self.pts.push((
                a * x0 + b * c1.0 + c * c2.0 + d * x,
                a * y0 + b * c1.1 + c * c2.1 + d * y,
            ));
        }
        self
    }

    /// Arco do círculo `(cx, cy, r)` de `from` a `to` (graus; 0 = direita,
    /// 90 = embaixo).
    pub fn arc(mut self, (cx, cy, r): (f32, f32, f32), from: f32, to: f32) -> Self {
        let n = ((to - from).abs() / 6.0).ceil().max(2.0) as usize;
        for i in 0..=n {
            let a = (from + (to - from) * i as f32 / n as f32).to_radians();
            self.pts.push((cx + r * a.cos(), cy + r * a.sin()));
        }
        self
    }

    /// Círculo inteiro.
    pub fn circle(cx: f32, cy: f32, r: f32) -> Self {
        Self::default().arc((cx, cy, r), 0.0, 360.0)
    }
}

/// Menor contorno sem reentrâncias em volta dos pontos.
fn hull(mut pts: Vec<(f32, f32)>) -> Path {
    pts.sort_by(|a, b| a.0.total_cmp(&b.0).then(a.1.total_cmp(&b.1)));
    let half = |pts: &mut dyn Iterator<Item = (f32, f32)>| {
        let mut out: Vec<(f32, f32)> = Vec::new();
        for p in pts {
            while let [.., a, b] = out[..]
                && (b.0 - a.0) * (p.1 - a.1) - (b.1 - a.1) * (p.0 - a.0) <= 0.0
            {
                out.pop();
            }
            out.push(p);
        }
        out.pop();
        out
    };
    let mut out = half(&mut pts.iter().copied());
    out.extend(half(&mut pts.iter().rev().copied()));
    Path { pts: out }
}

/// Tudo o que um efeito precisa.
pub(crate) struct Ctx<'a, 'f> {
    pub frame: &'a Frame<'f>,
    pub cx: f32,
    pub cy: f32,
    /// Uma unidade da demonstração, em pixels.
    pub u: f32,
    pub a: Color,
    pub b: Color,
    pub opacity: f32,
    /// Segundos da faixa (o que gira ou balança).
    pub secs: f32,
    image: Option<&'a Image>,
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

    /// Pontos do contorno na tela.
    pub fn screen(&self, path: &Path) -> Vec<(f32, f32)> {
        path.pts.iter().map(|&(x, y)| self.p(x, y)).collect()
    }

    /// `c` com a opacidade `a` e a do quadro.
    pub fn col(&self, c: Color, a: f32) -> Color {
        c.with_alpha(c.a * a * self.opacity)
    }

    /// Balanço lento de -1 a 1 (um ciclo a cada 4 s).
    pub fn drift(&self) -> f32 {
        (std::f32::consts::TAU * self.secs / 4.0).sin()
    }

    /// A capa em `r` com cantos `radius`; sem capa, o degradê das duas
    /// cores (como a capa de exemplo do componente).
    pub fn art(&self, r: Rect, radius: f32) {
        match self.image {
            Some(image) => self.frame.image(image, r, radius, self.opacity),
            None => self.frame.fill_linear(
                r,
                radius,
                (r.x, r.y),
                (r.x, r.bottom()),
                &[(0.0, self.col(self.b, 1.0)), (1.0, self.col(self.a, 1.0))],
            ),
        }
    }

    /// A capa inteira, só dentro de `mask`.
    pub fn art_in(&self, mask: &Path) {
        let pts = self.screen(mask);
        let full = self.rect(-74.0, -74.0, 148.0, 148.0);
        if self.frame.push_shape_clip(&pts) {
            self.art(full, 0.0);
            self.frame.pop_shape_clip();
        } else {
            self.art(full, 0.0);
        }
    }

    /// Contorno branco da máscara.
    pub fn outline(&self, mask: &Path, width: f32, a: f32) {
        let pts = self.screen(mask);
        self.frame
            .stroke_polygon(&pts, width * self.u, self.col(Color::WHITE, a));
    }

    /// Polígono preenchido.
    pub fn fill(&self, path: &Path, color: Color, a: f32) {
        self.frame
            .fill_polygon(&self.screen(path), self.col(color, a));
    }

    /// Linha aberta (sem fechar o contorno).
    pub fn stroke_open(&self, path: &Path, width: f32, color: Color, a: f32) {
        let pts = self.screen(path);
        let c = self.col(color, a);
        for w in pts.windows(2) {
            self.frame.line(w[0], w[1], width * self.u, c);
        }
    }
}

/// Contorno da capa com o efeito, na tela (para o brilho em volta dela).
pub fn contour(style: Style, area: Rect) -> Vec<(f32, f32)> {
    let boxed = |inset: f32, r: f32| {
        let side = 148.0 - 2.0 * inset;
        let pts = crate::modules::shapes::rounded_outline(side, side, r);
        Path {
            pts: pts
                .into_iter()
                .map(|(x, y)| (x - side / 2.0, y - side / 2.0))
                .collect(),
        }
    };
    let path = match style {
        Style::Arch => arch::mask(),
        Style::Rosette => rosette::mask(),
        Style::Gem => gem::mask(),
        Style::Drop => drop::mask(),
        Style::Ticket => ticket::mask(),
        Style::Vinyl => vinyl::mask(),
        Style::Fluent => fluent::whole(),
        Style::Metro => boxed(2.0, 0.0),
        Style::Material => material::mask(),
        Style::Aqua => aqua::whole(),
        Style::CtpMacchiato => boxed(6.0, 22.0),
        Style::CtpFrappe => boxed(5.0, 31.0),
        Style::CtpLatte => boxed(4.0, 18.0),
        Style::CtpMocha => boxed(5.0, 24.0),
    };
    let u = area.w.min(area.h) / 148.0;
    let (cx, cy) = (area.x + area.w / 2.0, area.y + area.h / 2.0);
    path.pts
        .into_iter()
        .map(|(x, y)| (cx + x * u, cy + y * u))
        .collect()
}

/// Desenha a capa em `area` com o efeito. `image` é a capa da faixa.
pub fn paint(
    frame: &Frame<'_>,
    fx: &CoverFx,
    area: Rect,
    image: Option<&Image>,
    opacity: f32,
    secs: f32,
) {
    let side = area.w.min(area.h);
    let c = Ctx {
        frame,
        cx: area.x + area.w / 2.0,
        cy: area.y + area.h / 2.0,
        u: side / 148.0,
        a: fx.a,
        b: fx.b,
        opacity,
        secs,
        image,
    };
    match fx.style {
        Style::Arch => arch::paint(&c),
        Style::Rosette => rosette::paint(&c),
        Style::Gem => gem::paint(&c),
        Style::Drop => drop::paint(&c),
        Style::Ticket => ticket::paint(&c),
        Style::Vinyl => vinyl::paint(&c),
        Style::Fluent => fluent::paint(&c),
        Style::Metro => metro::paint(&c),
        Style::Material => material::paint(&c),
        Style::Aqua => aqua::paint(&c),
        Style::CtpMacchiato => catppuccin::macchiato(&c),
        Style::CtpFrappe => catppuccin::frappe(&c),
        Style::CtpLatte => catppuccin::latte(&c),
        Style::CtpMocha => catppuccin::mocha(&c),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn todos_os_estilos_do_formato() {
        for key in sonivitra_storage::portable::FxKind::Cover.styles() {
            assert!(Style::parse(key).is_some(), "{key}");
        }
        for (key, a, b) in sonivitra_storage::effects::COVER {
            let e = Effect::cover(key).unwrap();
            assert_eq!((e.a.as_str(), e.b.as_str()), (a, b));
            assert!(CoverFx::from_effect(&e).is_some(), "{key}");
        }
    }

    #[test]
    fn contorno_cerca_a_capa_de_cada_efeito() {
        let area = Rect::new(10.0, 20.0, 148.0, 180.0);
        for (key, _, _) in sonivitra_storage::effects::COVER {
            let style = Style::parse(key).unwrap();
            let pts = contour(style, area);
            assert!(pts.len() > 3, "{key}");
            // Em volta do meio da área, dentro da caixa.
            let xs = || pts.iter().map(|p| p.0);
            let (l, r) = (xs().fold(f32::MAX, f32::min), xs().fold(0.0, f32::max));
            assert!(l >= 7.0 && r <= 161.0 && r - l > 100.0, "{key}: {l} {r}");
            assert!(pts.iter().all(|p| (p.1 - 110.0).abs() <= 77.0), "{key}");
        }
    }

    #[test]
    fn mascaras_dentro_da_capa() {
        // Nenhuma máscara passa da caixa da capa (com folga do traço).
        for mask in [
            arch::mask(),
            rosette::mask(),
            gem::mask(),
            drop::mask(),
            ticket::mask(),
            vinyl::mask(),
            fluent::mask(),
            material::mask(),
            aqua::mask(),
        ] {
            assert!(mask.pts.len() > 3);
            for (x, y) in mask.pts {
                assert!(x.abs() <= 77.0 && y.abs() <= 77.0, "({x}, {y})");
            }
        }
    }
}
