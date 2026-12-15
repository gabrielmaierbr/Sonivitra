//! Botões de reprodução: o estado de cada um e o desenho, um arquivo por
//! estilo. Os ícones ficam em [`icons`].

use sonivitra_render::Frame;

use crate::palette::Palette;

pub mod capsule;
pub mod fluent;
pub mod fx;
pub mod glass;
pub mod icons;
pub mod minimal;
pub mod outline;
pub mod terminal;

/// Botões de reprodução.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Button {
    Previous,
    PlayPause,
    Next,
    Shuffle,
    Repeat,
}

impl Button {
    pub const ALL: [Button; 5] = [
        Self::Previous,
        Self::PlayPause,
        Self::Next,
        Self::Shuffle,
        Self::Repeat,
    ];

    /// Posição nas listas de [`ControlsView`].
    pub fn index(self) -> usize {
        self as usize
    }

    /// Lugar na fileira dos botões de reprodução, a partir do centro.
    pub fn slot(self) -> f32 {
        match self {
            Self::Previous => -1.0,
            Self::Next => 1.0,
            _ => 0.0,
        }
    }
}

/// Estado dos botões num quadro. Os valores são contínuos (0..1) para que quem
/// chama possa animar cada transição.
#[derive(Debug, Clone, Copy, Default)]
pub struct ControlsView {
    /// 0 = escondidos, 1 = visíveis.
    pub reveal: f32,
    /// 0 = ícone de tocar, 1 = ícone de pausar; intermediários transformam um no outro.
    pub playing: f32,
    /// Por botão: 1 = o player aceita o comando, 0 = esmaecido.
    pub enabled: [f32; 5],
    /// Por botão: destaque do mouse.
    pub hover: [f32; 5],
    /// Por botão: afundado pelo clique.
    pub press: [f32; 5],
    /// Ordem aleatória ligada (0..1, animado).
    pub shuffle: f32,
    /// Repetição: 0 = não, 1 = a faixa, 2 = a lista.
    pub repeat: u8,
    /// Mouse sobre o widget (mostra o crédito da letra).
    pub pointer: f32,
}

/// O que cada estilo recebe para desenhar o fundo de um botão: o círculo, se é
/// o principal (tocar/pausar) e o destaque do mouse, do clique e a opacidade.
#[derive(Debug, Clone, Copy)]
pub struct Face {
    pub cx: f32,
    pub cy: f32,
    pub r: f32,
    pub play: bool,
    pub hover: f32,
    pub press: f32,
    pub alpha: f32,
}

/// Visual dos botões de reprodução.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ButtonStyle {
    Fluent,
    Glass,
    Outline,
    Minimal,
    Capsule,
    Terminal,
}

impl ButtonStyle {
    pub fn of(name: &str) -> Self {
        match name {
            "glass" => Self::Glass,
            "outline" => Self::Outline,
            "minimal" => Self::Minimal,
            "capsule" => Self::Capsule,
            "terminal" => Self::Terminal,
            _ => Self::Fluent,
        }
    }
}

/// Desenha o botão `b` no círculo `(cx, cy, r)` com o estilo escolhido ou,
/// com `fx`, com o efeito do desenho (e os segundos da faixa, que animam).
#[allow(clippy::too_many_arguments)]
pub fn paint(
    frame: &Frame<'_>,
    palette: &Palette,
    b: Button,
    (cx, cy, r): (f32, f32, f32),
    view: &ControlsView,
    opacity: f32,
    style: ButtonStyle,
    fx: Option<(&fx::ButtonsFx, f32)>,
) {
    let i = b.index();
    let enabled = view.enabled[i];
    let alpha = view.reveal * opacity * (0.35 + 0.65 * enabled);
    let hover = view.hover[i] * enabled;
    let press = view.press[i];
    let play = b == Button::PlayPause;
    let face = Face {
        cx,
        cy,
        r,
        play,
        hover,
        press,
        alpha,
    };
    // Fundo de cada estilo; devolve a cor do ícone e o tamanho dele.
    let (icon_color, s) = match (fx, style) {
        (Some((fx, secs)), _) => fx::paint(frame, fx, b, &face, view.playing, secs),
        (None, ButtonStyle::Fluent) => fluent::paint(frame, palette, &face),
        (None, ButtonStyle::Glass) => glass::paint(frame, palette, &face),
        (None, ButtonStyle::Outline) => outline::paint(frame, palette, &face),
        (None, ButtonStyle::Minimal) => minimal::paint(frame, palette, &face),
        (None, ButtonStyle::Capsule) => capsule::paint(frame, palette, &face),
        (None, ButtonStyle::Terminal) => {
            terminal::paint(frame, palette, b, (cx, cy, r), view, hover, press, alpha);
            return;
        }
    };
    match b {
        Button::PlayPause => icons::paint_play_pause(frame, cx, cy, s, view.playing, icon_color),
        Button::Shuffle => {
            let c = if view.shuffle > 0.5 {
                palette.bar_high.with_alpha(alpha)
            } else {
                icon_color.with_alpha(icon_color.a * 0.75)
            };
            icons::paint_shuffle(frame, cx, cy, s * 1.5, c);
        }
        Button::Repeat => {
            let c = if view.repeat > 0 {
                palette.bar_high.with_alpha(alpha)
            } else {
                icon_color.with_alpha(icon_color.a * 0.75)
            };
            icons::paint_repeat(frame, cx, cy, s * 1.5, view.repeat == 1, c);
        }
        Button::Next | Button::Previous => {
            icons::paint_skip(frame, cx, cy, s, b == Button::Next, icon_color)
        }
    }
}
