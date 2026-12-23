//! Ilha: o widget recolhido (uma pílula no topo da tela ou só a capa) e a
//! passagem até o widget aberto, que cresce a partir dele.

use sonivitra_render::{Color, Frame, Rect};

use crate::modules::app_icon;
use crate::modules::easing::smoothstep;
use crate::modules::picture::Pictures;
use crate::modules::shapes::rounded_outline;
use crate::modules::spectrum::{regroup, ring};
use crate::palette::Palette;
use crate::widget::NowPlaying;
use sonivitra_storage::LINE_PICTURES;

pub mod bubble;
pub mod floor;
pub mod motion;
pub mod strip;

pub use bubble::open_from_bubble;
pub use floor::{Floor, paint_floor};
pub use strip::{NoLyrics, StripText};

/// Imagem na linha recolhida: lado, tamanho (1 = o normal), formato e a
/// proporção (largura pela altura) dela.
#[derive(Debug, Clone, Copy)]
pub struct LinePicture {
    pub left: bool,
    pub size: f32,
    pub shape: &'static str,
    pub aspect: f32,
}

/// As imagens da ilha `cfg`, carregadas em `loaded`, cada uma na vaga dela
/// (as escondidas ficam vazias).
pub fn line_pictures(
    cfg: &sonivitra_storage::Island,
    loaded: &Pictures,
) -> [Option<LinePicture>; LINE_PICTURES] {
    std::array::from_fn(|i| {
        let p = cfg.pictures.get(i).filter(|p| p.visible && !cfg.bubble())?;
        let shapes = sonivitra_storage::ISLAND_COVER_SHAPES;
        Some(LinePicture {
            left: p.left,
            size: p.size,
            shape: shapes.into_iter().find(|s| *s == p.shape)?,
            aspect: loaded.aspect(i),
        })
    })
}

/// Como a ilha recolhida aparece.
#[derive(Debug, Clone, Copy)]
pub struct Collapsed {
    /// Lugar da pílula ou da capa, em DIP da janela.
    pub rect: Rect,
    /// Só a capa (bolha) em vez da pílula.
    pub bubble: bool,
    /// Pílula com a capa pequena à esquerda.
    pub cover: bool,
    /// Pílula com o ícone do aplicativo na ponta direita (ou na esquerda).
    pub app_icon: bool,
    pub app_icon_left: bool,
    /// Tamanho do ícone (1 = o normal para a altura).
    pub app_icon_size: f32,
    /// Imagens da pílula, depois da capa e do ícone.
    pub pictures: [Option<LinePicture>; LINE_PICTURES],
    /// Giro do ícone e das imagens, em graus: o que o deixa de pé numa linha em pé.
    pub upright: f32,
    /// Pílula com o espectro pequeno à direita.
    pub spectrum: bool,
    /// Capa à direita e espectro à esquerda (cada um por si).
    pub cover_right: bool,
    pub spectrum_left: bool,
    /// Como é esse espectro.
    pub look: LineSpectrum,
    /// Sensibilidade do espectro, também em volta da capa (1 = o normal).
    pub gain: f32,
    /// Bolha com o espectro em volta.
    pub ring: bool,
    /// Linha: formato da capa (`circle`, `rounded` ou `square`) e o
    /// espectro em volta dela (só na redonda).
    pub cover_shape: &'static str,
    pub cover_ring: bool,
    /// Como é o espectro em volta da capa, na bolha e na linha.
    pub ring_look: sonivitra_storage::design::Ring,
    /// Tamanho da capa da linha (1 = o normal).
    pub cover_size: f32,
    /// Ângulo da capa girando, em graus (0 = parada).
    pub angle: f32,
}

impl Collapsed {
    /// A linha em pé: `rect` é como ela fica na tela; devolve a mesma linha
    /// deitada, para desenhar girada `degrees` em volta do meio
    /// ([`Frame::rotated`]). A capa continua em pé, e o que fica à esquerda
    /// vai para cima nos dois sentidos de leitura.
    pub fn turned(mut self, degrees: f32) -> Self {
        if degrees != 0.0 {
            let r = self.rect;
            self.rect = Rect::new(r.x + (r.w - r.h) / 2.0, r.y + (r.h - r.w) / 2.0, r.h, r.w);
            self.angle -= degrees;
            self.upright -= degrees;
            if degrees < 0.0 {
                self.cover_right = !self.cover_right;
                self.spectrum_left = !self.spectrum_left;
                self.app_icon_left = !self.app_icon_left;
                for p in self.pictures.iter_mut().flatten() {
                    p.left = !p.left;
                }
            }
        }
        self
    }

    /// Meio da linha: em volta dele ela gira.
    pub fn middle(&self) -> (f32, f32) {
        let r = self.rect;
        (r.x + r.w / 2.0, r.y + r.h / 2.0)
    }
}

/// O espectro pequeno da linha recolhida.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct LineSpectrum {
    pub bars: usize,
    /// `pill` (pílulas no meio), `rise` (sobem de baixo), `dots` (pontos
    /// que crescem) ou `blocks` (retos, no meio).
    pub style: &'static str,
    /// Cor própria; `None` = a das barras da paleta.
    pub color: Option<Color>,
}

impl Default for LineSpectrum {
    fn default() -> Self {
        Self {
            bars: 5,
            style: "pill",
            color: None,
        }
    }
}

impl LineSpectrum {
    const BAR: f32 = 3.0;
    const GAP: f32 = 2.5;

    fn bar_w(&self) -> f32 {
        if self.style == "dots" { 4.0 } else { Self::BAR }
    }

    /// Largura ocupada, em DIP.
    pub fn width(&self) -> f32 {
        self.bars as f32 * (self.bar_w() + Self::GAP) - Self::GAP
    }

    #[allow(clippy::too_many_arguments)]
    fn paint(
        &self,
        frame: &Frame<'_>,
        palette: &Palette,
        levels: &[f32],
        gain: f32,
        r: Rect,
        x0: f32,
        alpha: f32,
    ) {
        let pad = (r.h * 0.18).max(3.0);
        let side = r.h - 2.0 * pad;
        let bars = regroup(levels, self.bars.max(1));
        let bw = self.bar_w();
        let mid = r.y + r.h / 2.0;
        let color = self.color.unwrap_or(palette.bar_high);
        let color = color.with_alpha(color.a * alpha);
        for (i, &v) in bars.iter().enumerate() {
            let v = (v * gain).clamp(0.0, 1.0);
            let x = x0 + i as f32 * (bw + Self::GAP);
            match self.style {
                "rise" => {
                    let h = 3.0 + v * (side - 3.0);
                    let bottom = mid + side / 2.0;
                    frame.fill_round_rect(Rect::new(x, bottom - h, bw, h), bw / 2.0, color);
                }
                "dots" => {
                    let d = 2.0 + v * (bw + 2.0);
                    frame.fill_circle(x + bw / 2.0, mid, d / 2.0, color);
                }
                "blocks" => {
                    let h = 3.0 + v * (side - 3.0);
                    frame.fill_rect(Rect::new(x, mid - h / 2.0, bw, h), color);
                }
                _ => {
                    let h = 3.0 + v * (side - 3.0);
                    frame.fill_round_rect(Rect::new(x, mid - h / 2.0, bw, h), bw / 2.0, color);
                }
            }
        }
    }
}

/// Contorno arredondado de `r` (para recortar o widget enquanto cresce).
pub fn outline_of(r: Rect, radius: f32) -> Vec<(f32, f32)> {
    rounded_outline(r.w, r.h, radius.min(r.w / 2.0).min(r.h / 2.0))
        .into_iter()
        .map(|(x, y)| (x + r.x, y + r.y))
        .collect()
}

/// Desenha a ilha recolhida. `alpha` some com ela enquanto o widget abre.
pub fn paint_collapsed(
    frame: &Frame<'_>,
    palette: &Palette,
    now: &NowPlaying,
    levels: &[f32],
    c: &Collapsed,
    fill: Color,
    alpha: f32,
) {
    if alpha <= 0.0 {
        return;
    }
    let r = c.rect;
    if c.bubble {
        let (cx, cy) = (r.x + r.w / 2.0, r.y + r.h / 2.0);
        let radius = r.w.min(r.h) / 2.0;
        // Como a ilha do celular, só que redonda: fundo da ilha e a capa
        // dentro, com uma borda.
        if fill.a > 0.0 {
            frame.fill_circle(cx, cy, radius, fill.with_alpha(fill.a * alpha));
        }
        let mut small = radius - (radius * 0.16).max(3.0);
        if c.ring {
            // O anel fica entre a capa e a borda: a capa encolhe mais.
            let room = radius * 0.94;
            let area = Rect::new(cx - room, cy - room, room * 2.0, room * 2.0);
            let (cover, len) = ring::fit(area, c.ring_look);
            small = cover.w / 2.0;
            ring::paint(
                frame,
                palette,
                cover,
                (c.ring_look, len),
                levels,
                c.gain,
                alpha,
            );
        }
        let cover = Rect::new(cx - small, cy - small, small * 2.0, small * 2.0);
        let rr = cover.w / 2.0;
        let draw = || match &now.cover {
            Some(image) => frame.image(image, cover, rr, alpha),
            None => frame.fill_round_rect(cover, rr, palette.placeholder.with_alpha(alpha)),
        };
        if c.angle != 0.0 {
            frame.rotated(c.angle, cx, cy, draw);
        } else {
            draw();
        }
        return;
    }
    frame.fill_round_rect(r, r.h / 2.0, fill.with_alpha(fill.a * alpha));
    if r.h < 16.0 {
        return;
    }
    // Capa pequena à esquerda e espectro à direita, como a ilha do celular
    // tocando música (ou trocados de lado).
    let slots = Slots::of(c);
    if let Some(slot) = slots.cover {
        let circle = c.cover_shape == "circle";
        let (cx, cy) = (slot.x + slot.w / 2.0, slot.y + slot.h / 2.0);
        // Com o anel, a capa encolhe e o espectro gira em volta dela.
        let cover = if circle && c.cover_ring {
            let (inner, len) = ring::fit(slot, c.ring_look);
            ring::paint(
                frame,
                palette,
                inner,
                (c.ring_look, len),
                levels,
                c.gain,
                alpha,
            );
            inner
        } else {
            slot
        };
        let radius = match c.cover_shape {
            "rounded" => cover.w * 0.22,
            "square" => cover.w * 0.06,
            _ => cover.w / 2.0,
        };
        let draw = || match &now.cover {
            Some(image) => frame.image(image, cover, radius, alpha),
            None => frame.fill_round_rect(cover, radius, palette.placeholder.with_alpha(alpha)),
        };
        if c.angle != 0.0 {
            frame.rotated(c.angle, cx, cy, draw);
        } else {
            draw();
        }
    }
    if let Some(area) = slots.app_icon {
        let icon = now.app_icon.as_ref();
        frame.rotated(
            c.upright,
            area.x + area.w / 2.0,
            area.y + area.h / 2.0,
            || app_icon::paint(frame, palette, icon, area, alpha),
        );
    }
    if let Some(x0) = slots.spectrum {
        c.look.paint(frame, palette, levels, c.gain, r, x0, alpha);
    }
}

/// Desenha as imagens da linha recolhida (depois de [`paint_collapsed`]).
pub fn paint_pictures(
    frame: &Frame<'_>,
    c: &Collapsed,
    loaded: &Pictures,
    still: bool,
    alpha: f32,
) {
    if alpha <= 0.0 || c.bubble || c.rect.h < 16.0 {
        return;
    }
    let slots = Slots::of(c);
    for (i, (slot, p)) in slots.pictures.iter().zip(&c.pictures).enumerate() {
        let (Some(slot), Some(p)) = (slot, p) else {
            continue;
        };
        let Some(image) = loaded.frame(i, still) else {
            continue;
        };
        let (cx, cy) = (slot.x + slot.w / 2.0, slot.y + slot.h / 2.0);
        // Numa linha em pé ela é girada de volta: a vaga troca de lados.
        let (w, h) = if c.upright == 0.0 {
            (slot.w, slot.h)
        } else {
            (slot.h, slot.w)
        };
        let area = Rect::new(cx - w / 2.0, cy - h / 2.0, w, h);
        let radius = match p.shape {
            "circle" => w.min(h) / 2.0,
            "rounded" => w.min(h) * 0.22,
            _ => 0.0,
        };
        frame.rotated(c.upright, cx, cy, || {
            frame.image(image, area, radius, alpha)
        });
    }
}

/// Onde a capa e o espectro ficam na pílula e o espaço livre entre eles.
struct Slots {
    cover: Option<Rect>,
    app_icon: Option<Rect>,
    pictures: [Option<Rect>; LINE_PICTURES],
    /// Começo do espectro.
    spectrum: Option<f32>,
    text: Rect,
}

impl Slots {
    fn of(c: &Collapsed) -> Self {
        let r = c.rect;
        let pad = (r.h * 0.18).max(3.0);
        // A capa escolhida maior ou menor fica à mesma distância da ponta e
        // das bordas de cima e de baixo.
        let side = ((r.h - 2.0 * pad) * c.cover_size).clamp(4.0, (r.h - 3.0).max(4.0));
        let cover_pad = (r.h - side) / 2.0;
        let edge = r.h / 2.0;
        let (mut left, mut right) = (r.x + pad, r.right() - pad);
        let (mut cover, mut spectrum, mut app_icon) = (None, None, None);
        // A capa fica na ponta; o ícone, na outra ou depois dela; o espectro,
        // depois dos dois.
        if c.cover {
            if c.cover_right {
                let x = r.right() - cover_pad - side;
                cover = Some(Rect::new(x, r.y + cover_pad, side, side));
                right = x - 8.0;
            } else {
                let x = r.x + cover_pad;
                cover = Some(Rect::new(x, r.y + cover_pad, side, side));
                left = x + side + 8.0;
            }
        }
        if c.app_icon {
            // Um pouco menor que a capa: ele não é redondo e tem de caber na
            // curva da ponta.
            let side = ((r.h - 2.0 * pad) * 0.9 * c.app_icon_size).clamp(4.0, (r.h - 4.0).max(4.0));
            let y = r.y + (r.h - side) / 2.0;
            let tip = (r.h - side) / 2.0 + r.h * 0.05;
            let x = match (
                c.app_icon_left,
                c.cover && c.cover_right == !c.app_icon_left,
            ) {
                (true, true) => left,
                (true, false) => r.x + tip,
                (false, true) => right - side,
                (false, false) => r.right() - tip - side,
            };
            app_icon = Some(Rect::new(x, y, side, side));
            if c.app_icon_left {
                left = x + side + 8.0;
            } else {
                right = x - 8.0;
            }
        }
        let mut pictures = [None; LINE_PICTURES];
        // Já há algo na ponta esquerda e na direita?
        let mut ends = [left > r.x + pad, right < r.right() - pad];
        for (slot, p) in pictures.iter_mut().zip(c.pictures) {
            let Some(p) = p else { continue };
            let round = p.shape == "circle";
            let full = (r.h - 2.0 * pad) * if round { 1.0 } else { 0.9 };
            let h = (full * p.size).clamp(4.0, (r.h - 3.0).max(4.0));
            // Redonda, é cortada num círculo; nos outros formatos ela
            // aparece inteira, na proporção dela.
            let aspect = match (round, c.upright == 0.0) {
                (true, _) => 1.0,
                (_, true) => p.aspect,
                (_, false) => 1.0 / p.aspect.max(0.01),
            };
            let w = h * aspect.clamp(0.4, 3.0);
            let tip = (r.h - h) / 2.0 + if round { 0.0 } else { r.h * 0.05 };
            let x = if p.left {
                let x = if ends[0] { left } else { r.x + tip };
                left = x + w + 8.0;
                x
            } else {
                let end = if ends[1] { right } else { r.right() - tip };
                right = end - w - 8.0;
                end - w
            };
            ends[usize::from(!p.left)] = true;
            *slot = Some(Rect::new(x, r.y + (r.h - h) / 2.0, w, h));
        }
        if c.spectrum {
            let w = c.look.width() + 2.0;
            if c.spectrum_left {
                spectrum = Some(left + 2.0);
                left += w + 8.0;
            } else {
                spectrum = Some(right - w);
                right -= w + 8.0;
            }
        }
        // Sem nada numa ponta, o texto respeita a curva dela.
        if left <= r.x + pad {
            left = r.x + edge;
        }
        if right >= r.right() - pad {
            right = r.right() - edge;
        }
        Self {
            cover,
            app_icon,
            pictures,
            spectrum,
            text: Rect::new(left, r.y, (right - left).max(0.0), r.h),
        }
    }
}

/// Espaço livre da pílula (entre a capa e o espectro, quando há): onde vai
/// a letra ou o nome da música.
pub fn live_text_rect(c: &Collapsed) -> Rect {
    Slots::of(c).text
}

/// Comprimento da linha `c` (já deitada) para um texto de largura `text`
/// caber junto da capa e do espectro, sem passar do dela. Com `middle`, o
/// texto fica no meio exato: os dois lados têm a mesma folga.
pub fn fitted_length(c: &Collapsed, text: f32, middle: bool) -> f32 {
    let (r, t) = (c.rect, Slots::of(c).text);
    let (left, right) = (t.x - r.x, r.right() - t.right());
    let sides = if middle {
        2.0 * left.max(right)
    } else {
        left + right
    };
    (sides + text + 2.0).max(r.h * 2.0).min(r.w)
}

/// Um quadro da abertura: onde fica o fundo, como o conteúdo é desenhado e
/// quanto de cada parte aparece.
#[derive(Debug, Clone, Copy)]
pub struct OpenFrame {
    /// Abertura limitada (pode passar um pouco de 1 com a mola).
    pub t: f32,
    /// O fundo cresce da linha (mola e desdobrar) em vez de aparecer.
    pub morph: bool,
    pub rect: Rect,
    pub radius: f32,
    /// Escala e canto do conteúdo (o widget aberto).
    pub scale: f32,
    pub origin: (f32, f32),
    /// Opacidades: do fundo do widget, do conteúdo, do recolhido e do fundo
    /// do recolhido (quando ele não vira o widget).
    pub fill: f32,
    pub content: f32,
    pub collapsed: f32,
    pub collapsed_fill: f32,
}

/// Quadro da abertura `t` (0 = recolhida, 1 = aberta) com a animação `anim`.
pub fn open_frame(
    anim: &str,
    t: f32,
    from: Rect,
    card: Rect,
    from_radius: f32,
    card_radius: f32,
) -> OpenFrame {
    let tt = t.clamp(0.0, 1.08);
    let lin = t.clamp(0.0, 1.0);
    let ramp = |a: f32, b: f32| ((tt - a) / (b - a)).clamp(0.0, 1.0);
    let still = OpenFrame {
        t: tt,
        morph: false,
        rect: card,
        radius: card_radius,
        scale: 1.0,
        origin: (card.x, card.y),
        fill: lin,
        content: lin,
        collapsed: (1.0 - lin * 2.0).clamp(0.0, 1.0),
        collapsed_fill: (1.0 - lin * 1.5).clamp(0.0, 1.0),
    };
    // Centrado em `(cx, cy)` com escala `k`.
    let scaled = |cx: f32, cy: f32, k: f32| {
        let (w, h) = (card.w * k, card.h * k);
        let rect = Rect::new(cx - w / 2.0, cy - h / 2.0, w, h);
        OpenFrame {
            rect,
            radius: card_radius * k,
            scale: k,
            origin: (rect.x, rect.y),
            ..still
        }
    };
    match anim {
        "unfold" => {
            // Primeiro a largura, depois a altura.
            // Só a mola passa do tamanho; parada, é o do widget.
            let tw = (tt / 0.55).min(tt.max(1.0));
            let th = ((tt - 0.3) / 0.7).clamp(0.0, 1.08);
            let l = |a: f32, b: f32, k: f32| a + (b - a) * k;
            let rect = Rect::new(
                l(from.x, card.x, tw),
                l(from.y, card.y, th),
                l(from.w, card.w, tw).max(1.0),
                l(from.h, card.h, th).max(1.0),
            );
            OpenFrame {
                morph: true,
                rect,
                radius: from_radius + (card_radius - from_radius) * th.min(1.0),
                fill: 1.0,
                content: ramp(0.6, 1.0),
                collapsed: 1.0 - ramp(0.0, 0.3),
                collapsed_fill: 0.0,
                ..still
            }
        }
        "slide" => {
            // Vem do lado da linha (de cima, se ela fica em cima), aparecendo.
            let (dx, dy) = toward(from, card);
            let off = (1.0 - tt) * (card.h * 0.5 + 12.0);
            let (x, y) = (card.x - dx * off, card.y - dy * off);
            OpenFrame {
                rect: Rect::new(x, y, card.w, card.h),
                origin: (x, y),
                ..still
            }
        }
        "drop" => {
            // O contrário de desdobrar: primeiro a altura, depois a largura.
            // Só a mola passa do tamanho; parada, é o do widget.
            let th = (tt / 0.55).min(tt.max(1.0));
            let tw = ((tt - 0.3) / 0.7).clamp(0.0, 1.08);
            let l = |a: f32, b: f32, k: f32| a + (b - a) * k;
            let rect = Rect::new(
                l(from.x, card.x, tw),
                l(from.y, card.y, th),
                l(from.w, card.w, tw).max(1.0),
                l(from.h, card.h, th).max(1.0),
            );
            OpenFrame {
                morph: true,
                rect,
                radius: from_radius + (card_radius - from_radius) * tw.min(1.0),
                fill: 1.0,
                content: ramp(0.6, 1.0),
                collapsed: 1.0 - ramp(0.0, 0.3),
                collapsed_fill: 0.0,
                ..still
            }
        }
        "curtain" => {
            // Abre como cortina: logo no começo ganha a altura final; a
            // largura sai do meio. Fechada, é a própria linha.
            let th = ramp(0.0, 0.25);
            let l = |a: f32, b: f32, k: f32| a + (b - a) * k;
            let w = l(from.w, card.w, tt).max(1.0);
            let h = l(from.h, card.h, th).max(1.0);
            let mid = l(from.x + from.w / 2.0, card.x + card.w / 2.0, th);
            let rect = Rect::new(mid - w / 2.0, l(from.y, card.y, th), w, h);
            OpenFrame {
                morph: true,
                rect,
                radius: l(from_radius, card_radius, th),
                fill: 1.0,
                content: ramp(0.5, 1.0),
                collapsed: 1.0 - ramp(0.0, 0.25),
                collapsed_fill: 0.0,
                ..still
            }
        }
        "pop" => {
            // Salta da ilha para o lugar dele, passando um pouco do tamanho.
            let k = 0.25 + 0.75 * tt + 0.12 * (lin * std::f32::consts::PI).sin();
            let (fx, fy) = (from.x + from.w / 2.0, from.y + from.h / 2.0);
            let (tx, ty) = (card.x + card.w / 2.0, card.y + card.h / 2.0);
            scaled(fx + (tx - fx) * lin, fy + (ty - fy) * lin, k)
        }
        // Como a ilha do celular: a forma da ilha vira o widget e o
        // conteúdo cresce junto, dentro dela (não aparece pronto no lugar).
        "emerge" => {
            // Cresce por inteiro da ilha, com a mola.
            let rect = lerp_rect(from, card, tt);
            riding(
                OpenFrame {
                    morph: true,
                    rect,
                    radius: from_radius + (card_radius - from_radius) * tt.min(1.0),
                    fill: 1.0,
                    content: ramp(0.12, 0.55),
                    collapsed: 1.0 - ramp(0.0, 0.2),
                    collapsed_fill: 0.0,
                    ..still
                },
                card,
            )
        }
        "stretch" => {
            // Uma cápsula estreita desce da ilha até a altura do widget e só
            // então abre para os lados (com um pouco de sobra).
            let (cx, top) = (from.x + from.w / 2.0, from.y);
            let narrow = from.w.min(from.h).max(card.w * 0.22).min(card.w);
            // Antes, a ilha se recolhe na cápsula.
            let pinch = smoothstep(ramp(0.0, 0.2));
            let narrow = from.w + (narrow - from.w) * pinch;
            let down = smoothstep(ramp(0.12, 0.5));
            let open = ramp(0.4, 1.0);
            let open = 1.0 - (1.0 - open).powi(3) + 0.06 * (std::f32::consts::PI * open).sin();
            let w = narrow + (card.w - narrow) * open;
            let h = from.h + (card.h - from.h) * down;
            let x = cx + (card.x + card.w / 2.0 - cx) * open - w / 2.0;
            let y = top + (card.y - top) * down;
            // Sai dos cantos da ilha recolhida e fica redonda ao se recolher.
            let round = from_radius + (w.min(h) / 2.0 - from_radius) * pinch;
            riding(
                OpenFrame {
                    morph: true,
                    rect: Rect::new(x, y, w.max(1.0), h.max(1.0)),
                    radius: round + (card_radius - round) * ramp(0.6, 1.0),
                    fill: 1.0,
                    content: ramp(0.55, 0.9),
                    collapsed: 1.0 - ramp(0.0, 0.15),
                    collapsed_fill: 0.0,
                    ..still
                },
                card,
            )
        }
        "bloom" => {
            // Uma gota: um círculo sai do centro da ilha, incha até a altura
            // do widget descendo para o lugar dele e só então se alarga.
            let (ic, cc) = (
                (from.x + from.w / 2.0, from.y + from.h / 2.0),
                (card.x + card.w / 2.0, card.y + card.h / 2.0),
            );
            let grow = smoothstep(ramp(0.12, 0.6));
            let dot = from.w.min(from.h);
            let side = dot + (card.h - dot) * grow;
            let widen = ramp(0.5, 1.0);
            let widen = 1.0 - (1.0 - widen).powi(3);
            // Antes, a ilha se recolhe no círculo.
            let pinch = smoothstep(ramp(0.0, 0.2));
            let side0 = from.w + (side - from.w) * pinch;
            let w = side0 + (card.w - side0) * widen;
            // Em pé, é a altura que se recolhe.
            let h = side + (from.h - dot) * (1.0 - pinch);
            let (x, y) = (ic.0 + (cc.0 - ic.0) * grow, ic.1 + (cc.1 - ic.1) * grow);
            // Sai dos cantos da ilha recolhida e vira o círculo.
            let round = from_radius + (w.min(side) / 2.0 - from_radius) * pinch;
            riding(
                OpenFrame {
                    morph: true,
                    rect: Rect::new(x - w / 2.0, y - h / 2.0, w.max(1.0), h.max(1.0)),
                    radius: round + (card_radius - round) * ramp(0.75, 1.0),
                    fill: 1.0,
                    content: ramp(0.6, 0.95),
                    collapsed: 1.0 - ramp(0.0, 0.2),
                    collapsed_fill: 0.0,
                    ..still
                },
                card,
            )
        }
        "capsule" => {
            // A ilha incha como cápsula (dos cantos dela às pontas redondas) e só
            // então vira o widget, passando um pouco do tamanho e voltando;
            // o conteúdo cresce junto, dentro dela.
            let l = |a: f32, b: f32, k: f32| a + (b - a) * k;
            let swell = smoothstep(ramp(0.0, 0.35));
            let pw = l(from.w, from.w + (card.w - from.w).max(0.0) * 0.4, swell);
            let ph = l(from.h, (from.h * 1.6).min(card.h.max(from.h)), swell);
            let o = ramp(0.28, 1.0);
            // Saída com folga: passa uns 10 % e assenta em 1.
            let (c1, c3) = (1.70158f32, 2.70158f32);
            let back = 1.0 + c3 * (o - 1.0).powi(3) + c1 * (o - 1.0).powi(2);
            let settle = smoothstep(o);
            let w = l(pw, card.w, back).max(1.0);
            let h = l(ph, card.h, back).max(1.0);
            let mid = l(from.x + from.w / 2.0, card.x + card.w / 2.0, settle);
            // Presa ao lado da ilha: cresce para baixo (ou para cima).
            let y = if card.y + card.h / 2.0 >= from.y + from.h / 2.0 {
                l(from.y, card.y, settle)
            } else {
                l(from.bottom(), card.bottom(), settle) - h
            };
            let round = l(from_radius, w.min(h) / 2.0, swell);
            riding(
                OpenFrame {
                    morph: true,
                    rect: Rect::new(mid - w / 2.0, y, w, h),
                    radius: l(round, card_radius, settle),
                    fill: 1.0,
                    content: ramp(0.35, 0.8),
                    collapsed: 1.0 - ramp(0.0, 0.2),
                    collapsed_fill: 0.0,
                    ..still
                },
                card,
            )
        }
        "zoom" => {
            // Cresce do centro da linha (ou da bolha) até o lugar dele.
            let (fx, fy) = (from.x + from.w / 2.0, from.y + from.h / 2.0);
            let (tx, ty) = (card.x + card.w / 2.0, card.y + card.h / 2.0);
            scaled(fx + (tx - fx) * lin, fy + (ty - fy) * lin, 0.55 + 0.45 * tt)
        }
        "fade" => scaled(
            card.x + card.w / 2.0,
            card.y + card.h / 2.0,
            0.97 + 0.03 * lin,
        ),
        _ => OpenFrame {
            // Mola: o fundo cresce da linha (ou da bolha) até o widget.
            morph: true,
            rect: lerp_rect(from, card, tt),
            radius: from_radius + (card_radius - from_radius) * tt.min(1.0),
            fill: 1.0,
            content: ramp(0.4, 1.0),
            collapsed: 1.0 - ramp(0.0, 0.35),
            collapsed_fill: 0.0,
            ..still
        },
    }
}

/// O conteúdo acompanha o fundo: na maior escala que cabe nele, no meio
/// (ao chegar, é o próprio widget no lugar dele).
fn riding(f: OpenFrame, card: Rect) -> OpenFrame {
    let k = (f.rect.w / card.w).min(f.rect.h / card.h).clamp(0.2, 1.1);
    let origin = (
        f.rect.x + (f.rect.w - card.w * k) / 2.0,
        f.rect.y + (f.rect.h - card.h * k) / 2.0,
    );
    OpenFrame {
        scale: k,
        origin,
        ..f
    }
}

/// Direção (unitária) do centro de `from` para o de `card`; de cima para
/// baixo quando eles coincidem.
fn toward(from: Rect, card: Rect) -> (f32, f32) {
    let dx = (card.x + card.w / 2.0) - (from.x + from.w / 2.0);
    let dy = (card.y + card.h / 2.0) - (from.y + from.h / 2.0);
    let len = (dx * dx + dy * dy).sqrt();
    if len < 1.0 {
        (0.0, 1.0)
    } else {
        (dx / len, dy / len)
    }
}

/// O retângulo do notch passando da borda (onde os cantos retos somem).
fn notch_body(r: Rect, radius: f32, edge: f32, bottom: bool) -> Rect {
    if bottom {
        Rect::new(r.x, r.y, r.w, edge - r.y + radius)
    } else {
        Rect::new(r.x, edge - radius, r.w, r.bottom() - edge + radius)
    }
}

/// Contorno do notch: cantos do lado da borda `edge` retos (presos a ela) e
/// os do outro lado arredondados. `bottom`: preso à borda de baixo.
pub fn notch_outline(r: Rect, radius: f32, edge: f32, bottom: bool) -> Vec<(f32, f32)> {
    let radius = radius.min(r.w / 2.0).min(r.h.max(1.0));
    outline_of(notch_body(r, radius, edge, bottom), radius)
}

/// Fundo do notch: preso à borda, com a curva de encaixe dos dois lados
/// (como o recorte da câmera dos notebooks).
pub fn paint_notch(frame: &Frame<'_>, r: Rect, radius: f32, edge: f32, bottom: bool, color: Color) {
    let radius = radius.min(r.w / 2.0).min(r.h.max(1.0));
    frame.fill_round_rect(notch_body(r, radius, edge, bottom), radius, color);
    let e = (radius * 0.6).clamp(2.0, 10.0);
    // Para dentro da tela: para baixo (preso em cima) ou para cima.
    let dir = if bottom { -1.0 } else { 1.0 };
    for side in [-1.0f32, 1.0] {
        // Canto de dentro: à esquerda, a curva vai de (x - e, borda) até
        // (x, borda + e), por fora do notch.
        let x = if side < 0.0 { r.x } else { r.right() };
        let (cx, cy) = (x + side * e, edge + dir * e);
        let mut pts = vec![(x, edge), (x, edge + dir * e)];
        for i in 0..=8 {
            let a = std::f32::consts::FRAC_PI_2 * i as f32 / 8.0;
            pts.push((cx - side * e * a.cos(), cy - dir * e * a.sin()));
        }
        frame.fill_polygon(&pts, color);
    }
}

/// Interpolação entre dois retângulos (`t` pode passar um pouco de 1: a mola
/// passa do ponto e volta).
pub fn lerp_rect(a: Rect, b: Rect, t: f32) -> Rect {
    let l = |x: f32, y: f32| x + (y - x) * t;
    Rect::new(
        l(a.x, b.x),
        l(a.y, b.y),
        l(a.w, b.w).max(1.0),
        l(a.h, b.h).max(1.0),
    )
}

/// Mola de abrir e fechar: avança `(t, v)` até `target` em `dt` segundos.
/// Devolve `true` quando parou.
pub fn spring(t: &mut f32, v: &mut f32, target: f32, dt: f32) -> bool {
    const K: f32 = 210.0;
    const DAMP: f32 = 22.0;
    // Passos pequenos: estável mesmo com quadros lentos.
    let steps = (dt / 0.004).ceil().clamp(1.0, 50.0) as usize;
    let h = dt / steps as f32;
    for _ in 0..steps {
        let a = -K * (*t - target) - DAMP * *v;
        *v += a * h;
        *t += *v * h;
    }
    if (*t - target).abs() < 0.002 && v.abs() < 0.01 {
        *t = target;
        *v = 0.0;
        true
    } else {
        false
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fechada_nenhuma_animacao_passa_da_linha() {
        let flat = (
            Rect::new(100.0, 8.0, 300.0, 36.0),
            Rect::new(60.0, 4.0, 380.0, 150.0),
        );
        // Em pé, na esquerda.
        let tall = (
            Rect::new(5.0, 100.0, 30.0, 240.0),
            Rect::new(5.0, 145.0, 380.0, 150.0),
        );
        for (anim, (from, card)) in sonivitra_storage::ISLAND_ANIMS
            .into_iter()
            .flat_map(|a| [(a, flat), (a, tall)])
        {
            let f = open_frame(anim, 0.0, from, card, 18.0, 28.0);
            assert_eq!(f.content, 0.0, "{anim}");
            // O fundo do widget, se aparece, é a própria linha.
            if f.fill > 0.0 {
                let r = f.rect;
                assert!(
                    (r.x - from.x).abs() < 0.5
                        && (r.y - from.y).abs() < 0.5
                        && (r.w - from.w).abs() < 0.5
                        && (r.h - from.h).abs() < 0.5,
                    "{anim}: {r:?}"
                );
            }
            let r = open_frame(anim, 1.0, from, card, 15.0, 28.0).rect;
            assert!(
                (r.x - card.x).abs() < 0.5 && (r.h - card.h).abs() < 0.5,
                "{anim}: {r:?}"
            );
        }
    }

    #[test]
    fn em_pe_a_capa_fica_em_cima_nos_dois_sentidos() {
        let c = Collapsed {
            rect: Rect::new(5.0, 100.0, 30.0, 240.0),
            bubble: false,
            cover: true,
            spectrum: true,
            cover_right: false,
            spectrum_left: false,
            app_icon: true,
            app_icon_left: false,
            app_icon_size: 1.0,
            pictures: [None; LINE_PICTURES],
            upright: 0.0,
            look: LineSpectrum::default(),
            gain: 1.0,
            ring: false,
            cover_shape: "circle",
            cover_ring: false,
            ring_look: Default::default(),
            cover_size: 1.0,
            angle: 0.0,
        };
        let (mx, my) = c.middle();
        for degrees in [90.0f32, -90.0] {
            let t = c.turned(degrees);
            assert_eq!((t.rect.w, t.rect.h), (240.0, 30.0));
            assert_eq!(t.middle(), (mx, my));
            // O meio da capa, girado para a tela.
            let s = Slots::of(&t).cover.unwrap();
            let y = my + (s.x + s.w / 2.0 - mx) * degrees.signum();
            assert!(y < 130.0, "{degrees}: {y}");
            // E o ícone, na outra ponta, de pé.
            let s = Slots::of(&t).app_icon.unwrap();
            let y = my + (s.x + s.w / 2.0 - mx) * degrees.signum();
            assert!(y > 310.0, "{degrees}: {y}");
            assert_eq!(t.upright + degrees, 0.0);
            assert_eq!(t.angle + degrees, 0.0);
        }
        assert_eq!(c.turned(0.0).rect, c.rect);
    }

    #[test]
    fn capa_icone_e_espectro_nunca_se_cobrem() {
        for i in 0..64u32 {
            let on = |b: u32| i & (1 << b) != 0;
            let c = Collapsed {
                rect: Rect::new(10.0, 0.0, 300.0, 36.0),
                bubble: false,
                cover: on(0),
                spectrum: on(1),
                cover_right: on(2),
                spectrum_left: on(3),
                app_icon: on(4),
                app_icon_left: on(5),
                app_icon_size: 1.4,
                pictures: [None; LINE_PICTURES],
                upright: 0.0,
                look: LineSpectrum::default(),
                gain: 1.0,
                ring: false,
                cover_shape: "circle",
                cover_ring: false,
                ring_look: Default::default(),
                cover_size: 1.4,
                angle: 0.0,
            };
            let s = Slots::of(&c);
            let mut parts = vec![(s.text.x, s.text.right())];
            parts.extend(s.cover.map(|r| (r.x, r.right())));
            parts.extend(s.app_icon.map(|r| (r.x, r.right())));
            parts.extend(s.spectrum.map(|x| (x, x + c.look.width())));
            parts.sort_by(|a, b| a.0.total_cmp(&b.0));
            for w in parts.windows(2) {
                assert!(w[0].1 <= w[1].0 + 0.01, "{i}: {parts:?}");
            }
            assert!(parts[0].0 >= 10.0 && parts[parts.len() - 1].1 <= 310.0);
        }
    }

    #[test]
    fn fechada_mantem_os_cantos_da_ilha() {
        let from = Rect::new(100.0, 8.0, 300.0, 36.0);
        let card = Rect::new(60.0, 4.0, 380.0, 150.0);
        for anim in sonivitra_storage::ISLAND_ANIMS {
            for radius in [0.0, 6.0, 18.0] {
                let f = open_frame(anim, 0.0, from, card, radius, 28.0);
                if f.morph {
                    assert!((f.radius - radius).abs() < 1e-3, "{anim}: {}", f.radius);
                }
            }
        }
    }

    #[test]
    fn conteudo_cresce_com_a_ilha() {
        let from = Rect::new(100.0, 8.0, 300.0, 36.0);
        let card = Rect::new(60.0, 4.0, 380.0, 150.0);
        for anim in ["emerge", "stretch", "bloom", "capsule"] {
            let mid = open_frame(anim, 0.5, from, card, 18.0, 28.0);
            assert!(mid.scale < 1.0, "{anim}: {}", mid.scale);
            // O conteúdo fica dentro do fundo.
            assert!(mid.origin.0 >= mid.rect.x - 0.5 && mid.origin.1 >= mid.rect.y - 0.5);
            let end = open_frame(anim, 1.0, from, card, 18.0, 28.0);
            assert!((end.scale - 1.0).abs() < 1e-4, "{anim}");
            assert!((end.origin.0 - card.x).abs() < 0.5 && (end.origin.1 - card.y).abs() < 0.5);
            assert_eq!(end.content, 1.0, "{anim}");
        }
    }

    #[test]
    fn mola_chega_ao_alvo() {
        let (mut t, mut v) = (0.0, 0.0);
        let mut done = false;
        for _ in 0..120 {
            done = spring(&mut t, &mut v, 1.0, 1.0 / 60.0);
        }
        assert!(done);
        assert_eq!(t, 1.0);
        // Passa um pouco do ponto, sem exagero.
        let (mut t, mut v, mut max) = (0.0f32, 0.0f32, 0.0f32);
        for _ in 0..120 {
            spring(&mut t, &mut v, 1.0, 1.0 / 60.0);
            max = max.max(t);
        }
        assert!(max > 1.0 && max < 1.1, "{max}");
    }

    #[test]
    fn imagens_da_linha_ficam_depois_da_capa() {
        let pic = |left, shape, aspect| {
            Some(LinePicture {
                left,
                size: 1.0,
                shape,
                aspect,
            })
        };
        let cfg = sonivitra_storage::Island::default();
        let mut c = Collapsed {
            rect: Rect::new(10.0, 5.0, 300.0, 30.0),
            bubble: false,
            cover: true,
            spectrum: true,
            cover_right: false,
            app_icon: false,
            app_icon_left: false,
            app_icon_size: 1.0,
            pictures: [
                pic(true, "circle", 1.0),
                pic(false, "square", 2.0),
                pic(false, "rounded", 1.0),
            ],
            upright: 0.0,
            spectrum_left: false,
            look: LineSpectrum::default(),
            gain: 1.0,
            ring: false,
            cover_shape: "circle",
            cover_ring: false,
            ring_look: cfg.ring_look,
            cover_size: 1.0,
            angle: 0.0,
        };
        for degrees in [0.0, 90.0, -90.0] {
            if degrees != 0.0 {
                c.rect = Rect::new(10.0, 5.0, 30.0, 300.0);
            }
            let c = c.turned(degrees);
            let s = Slots::of(&c);
            let mut spans: Vec<(f32, f32)> = s
                .pictures
                .iter()
                .chain([&s.cover])
                .flatten()
                .map(|r| (r.x, r.right()))
                .collect();
            let x = s.spectrum.unwrap();
            spans.push((x, x + c.look.width()));
            spans.push((s.text.x, s.text.right()));
            spans.sort_by(|a, b| a.0.total_cmp(&b.0));
            assert_eq!(spans.len(), 6);
            for w in spans.windows(2) {
                assert!(w[0].1 <= w[1].0, "{degrees}: {spans:?}");
            }
            assert!(spans[0].0 >= c.rect.x && spans[5].1 <= c.rect.right());
        }
        // Inteira, ela mantém a proporção.
        c.rect = Rect::new(10.0, 5.0, 300.0, 30.0);
        let wide = Slots::of(&c).pictures[1].unwrap();
        assert!((wide.w / wide.h - 2.0).abs() < 0.01);
    }
}
