//! Tema da central (visual Aurora): cores do tema escuro e do claro, fundo
//! em degradê violeta, raios, espaços e tipografia. Em alto contraste ficam
//! só as cores do Windows, opacas e sem degradê.

use sonivitra_platform::appearance::Appearance;
use sonivitra_render::{Align, Color, FontWeight, Graphics, TextStyle};

/// Raios dos cantos.
pub mod radius {
    /// Painel do conteúdo.
    pub const PANEL: f32 = 12.0;
    /// Cartões e blocos de opções.
    pub const CARD: f32 = 8.0;
    /// Botões, caixas e campos.
    pub const CONTROL: f32 = 4.0;
}

/// Espaços e medidas da página.
pub mod space {
    /// Entre dois cartões soltos (os de opção seguidos formam um bloco).
    pub const CARD_GAP: f32 = 4.0;
    /// Altura mínima de uma linha de opção.
    pub const ROW: f32 = 60.0;
    /// Do controle à borda direita do cartão.
    pub const CONTROL_INSET: f32 = 20.0;
    /// Acima do título de uma seção.
    pub const SECTION: f32 = 16.0;
    /// Margem do painel do conteúdo: em cima (abaixo da faixa que arrasta
    /// a janela), à direita e embaixo.
    pub const PANEL_TOP: f32 = 36.0;
    pub const PANEL_EDGE: f32 = 12.0;
}

/// Fundo da janela: base lisa com um brilho violeta no canto de cima à
/// esquerda e outro, azulado, embaixo à esquerda.
#[derive(Clone, Copy)]
pub struct Backdrop {
    pub base: Color,
    pub glow: Color,
    pub low_glow: Color,
}

pub struct Theme {
    pub dark: bool,
    pub text: Color,
    pub text2: Color,
    /// Cartões (opacos: os blocos de opções se emendam sem marca).
    pub card: Color,
    pub card_stroke: Color,
    pub control: Color,
    pub control_hover: Color,
    pub control_pressed: Color,
    pub control_stroke: Color,
    pub subtle_hover: Color,
    pub subtle_pressed: Color,
    /// Violeta da marca: só na seleção ativa e nas ações principais.
    pub accent: Color,
    pub accent_hover: Color,
    pub on_accent: Color,
    pub popup: Color,
    pub popup_stroke: Color,
    /// Linhas entre as opções de um bloco.
    pub divider: Color,
    /// Painel do conteúdo, sobre o fundo.
    pub panel: Color,
    pub panel_stroke: Color,
    /// Fundo em degradê; `None` em alto contraste.
    pub backdrop: Option<Backdrop>,
    /// Fundo sólido da janela (alto contraste).
    pub background: Option<Color>,
    /// Item selecionado (navegação, opção sob o mouse na lista) e o texto
    /// sobre ele; em alto contraste, as cores de realce do tema.
    pub selection: Color,
    pub on_selection: Color,
    /// Item da navegação escolhido e sob o mouse: tons do destaque, para
    /// aparecer sobre o brilho do fundo.
    pub nav_selected: Color,
    pub nav_hover: Color,
}

/// Cor opaca de `0xRRGGBB`.
const fn hex(v: u32) -> Color {
    Color {
        r: ((v >> 16) & 0xFF) as f32 / 255.0,
        g: ((v >> 8) & 0xFF) as f32 / 255.0,
        b: (v & 0xFF) as f32 / 255.0,
        a: 1.0,
    }
}

impl Theme {
    pub fn new(appearance: &Appearance) -> Self {
        let w = |a: f32| Color::rgba(255, 255, 255, a);
        let b = |a: f32| Color::rgba(0, 0, 0, a);
        if let Some(hc) = appearance.high_contrast {
            // Só as cores do tema escolhido, opacas.
            let c = |(r, g, b): (u8, u8, u8)| Color::rgba(r, g, b, 1.0);
            let (window, text) = (c(hc.window), c(hc.text));
            let (r, g, b) = hc.window;
            return Self {
                // Logotipo e barra de título pelo fundo do tema de contraste.
                dark: (r as u32 + g as u32 + b as u32) < 384,
                text,
                text2: text,
                card: window,
                card_stroke: text,
                control: c(hc.button),
                control_hover: window,
                control_pressed: window,
                control_stroke: text,
                subtle_hover: window,
                subtle_pressed: window,
                accent: c(hc.highlight),
                accent_hover: c(hc.hot),
                on_accent: c(hc.highlight_text),
                popup: window,
                popup_stroke: text,
                divider: text,
                panel: window,
                panel_stroke: text,
                backdrop: None,
                background: Some(window),
                selection: c(hc.highlight),
                on_selection: c(hc.highlight_text),
                nav_selected: c(hc.highlight),
                nav_hover: window,
            };
        }
        if appearance.dark {
            Self {
                dark: true,
                text: w(1.0),
                text2: hex(0xA9AABC),
                card: hex(0x21222C),
                card_stroke: Color::TRANSPARENT,
                control: hex(0x2B2C36),
                control_hover: hex(0x32333E),
                control_pressed: hex(0x272831),
                control_stroke: w(0.06),
                subtle_hover: w(0.06),
                subtle_pressed: w(0.04),
                accent: hex(0xC6B4FF),
                accent_hover: hex(0xD3C5FF),
                on_accent: hex(0x161431),
                popup: hex(0x2A2B37),
                popup_stroke: b(0.3),
                divider: hex(0x2D2E38),
                panel: hex(0x171824),
                panel_stroke: hex(0x242530),
                backdrop: Some(Backdrop {
                    base: hex(0x161722),
                    glow: hex(0x3A3562),
                    low_glow: hex(0x252949),
                }),
                background: None,
                selection: hex(0x373654),
                on_selection: w(1.0),
                nav_selected: hex(0xC6B4FF).with_alpha(0.22),
                nav_hover: hex(0xC6B4FF).with_alpha(0.10),
            }
        } else {
            Self {
                dark: false,
                text: b(0.896),
                text2: b(0.606),
                card: w(1.0),
                card_stroke: Color::TRANSPARENT,
                control: hex(0xF3F2F8),
                control_hover: hex(0xEBEAF2),
                control_pressed: hex(0xE4E3EC),
                control_stroke: b(0.08),
                subtle_hover: b(0.0373),
                subtle_pressed: b(0.0241),
                accent: hex(0x5B45D6),
                accent_hover: hex(0x6A55E0),
                on_accent: w(1.0),
                popup: hex(0xFBFAFE),
                popup_stroke: b(0.0578),
                divider: hex(0xECEAF3),
                panel: hex(0xF6F5FB),
                panel_stroke: b(0.06),
                backdrop: Some(Backdrop {
                    base: hex(0xECEAF5),
                    glow: hex(0xD8CEFA),
                    low_glow: hex(0xDDE2F8),
                }),
                background: None,
                selection: hex(0xE2DBFB),
                on_selection: b(0.896),
                nav_selected: hex(0x5B45D6).with_alpha(0.16),
                nav_hover: hex(0x5B45D6).with_alpha(0.08),
            }
        }
    }

    /// Cor da barra de título do Windows: a base do fundo, para emendar.
    pub fn caption(&self) -> Option<Color> {
        self.backdrop.map(|b| b.base)
    }
}

/// Estilos de texto da interface (escala tipográfica do Windows).
pub struct Styles {
    pub title: TextStyle,
    pub body: TextStyle,
    pub body_strong: TextStyle,
    pub body_center: TextStyle,
    pub caption: TextStyle,
    pub caption_center: TextStyle,
    pub caption_wrap: TextStyle,
    pub icon: TextStyle,
    pub icon_small: TextStyle,
    /// Ícones dos botões da janela.
    pub icon_tiny: TextStyle,
    /// Tamanho do texto do Windows (1.0 a 2.25): as alturas crescem junto.
    pub k: f32,
}

impl Styles {
    pub fn new(g: &Graphics, k: f32) -> windows::core::Result<Self> {
        // Windows 10: sem a Segoe UI Variable nem a Segoe Fluent Icons; as
        // de lá (Segoe UI e Segoe MDL2 Assets) têm os mesmos ícones.
        let variable = g.has_font("Segoe UI Variable Text");
        let (display, text, small) = if variable {
            (
                "Segoe UI Variable Display",
                "Segoe UI Variable Text",
                "Segoe UI Variable Small",
            )
        } else {
            ("Segoe UI", "Segoe UI", "Segoe UI")
        };
        let icons = if g.has_font("Segoe Fluent Icons") {
            "Segoe Fluent Icons"
        } else {
            "Segoe MDL2 Assets"
        };
        use Align::*;
        use FontWeight::*;
        Ok(Self {
            title: g.text_style_with(display, Semibold, 28.0 * k, Leading, false)?,
            body: g.text_style_with(text, Regular, 14.0 * k, Leading, false)?,
            body_strong: g.text_style_with(text, Semibold, 14.0 * k, Leading, false)?,
            body_center: g.text_style_with(text, Regular, 14.0 * k, Center, false)?,
            caption: g.text_style_with(small, Regular, 12.0 * k, Leading, false)?,
            caption_center: g.text_style_with(small, Regular, 12.0 * k, Center, false)?,
            caption_wrap: g.text_style_with(small, Regular, 12.0 * k, Leading, true)?,
            icon: g.text_style_with(icons, Regular, 16.0, Center, false)?,
            icon_small: g.text_style_with(icons, Regular, 12.0, Center, false)?,
            icon_tiny: g.text_style_with(icons, Regular, 10.0, Center, false)?,
            k,
        })
    }
}
