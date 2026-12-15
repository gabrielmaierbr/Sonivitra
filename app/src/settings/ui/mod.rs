//! Controles no estilo Fluent desenhados com Direct2D, em modo imediato.
//!
//! A cada quadro a página descreve os controles; cada um desenha a si mesmo e
//! devolve o que o usuário fez. O que precisa durar entre quadros (foco,
//! animações, lista aberta) fica em [`UiState`].

use std::collections::HashMap;

use sonivitra_platform::appearance::Appearance;
use sonivitra_render::{Align, Color, FontWeight, Frame, Graphics, Rect, TextStyle};

mod buttons;
mod checkbox;
mod combo;
mod hotkey_box;
mod nav;
mod popup;
mod slider;
mod text_box;
mod toggle;

pub type Id = u64;

/// Identificador estável a partir de um nome.
pub fn id(name: &str) -> Id {
    name.bytes().fold(0xcbf29ce484222325u64, |h, b| {
        (h ^ b as u64).wrapping_mul(0x100000001b3)
    })
}

/// Ícones da fonte Segoe Fluent Icons (Segoe MDL2 Assets no Windows 10).
pub mod icon {
    pub const MENU: &str = "\u{E700}";
    pub const SETTINGS: &str = "\u{E713}";
    pub const INFO: &str = "\u{E946}";
    pub const CHEVRON_DOWN: &str = "\u{E70D}";
    pub const CHEVRON_UP: &str = "\u{E70E}";
    pub const CHEVRON_RIGHT: &str = "\u{E76C}";
    pub const DELETE: &str = "\u{E74D}";
    pub const CHECK: &str = "\u{E73E}";
    pub const LOCK: &str = "\u{E72E}";
    pub const VIEW: &str = "\u{E890}";
    pub const GLOBE: &str = "\u{E774}";
    pub const DOWNLOAD: &str = "\u{E896}";
    pub const FULL_SCREEN: &str = "\u{E740}";
    pub const PLAY: &str = "\u{E768}";
    pub const MUSIC: &str = "\u{EC4F}";
    pub const PROGRESS: &str = "\u{E916}";
    pub const PICTURE: &str = "\u{EB9F}";
    pub const AUDIO: &str = "\u{E8D6}";
    pub const STOPWATCH: &str = "\u{E916}";
    pub const MOUSE: &str = "\u{E962}";
    pub const TILES: &str = "\u{ECA5}";
    pub const APPS: &str = "\u{E71D}";
    pub const RENAME: &str = "\u{E8AC}";
    pub const COLOR: &str = "\u{E790}";
    /// Brilho (claro ou escuro).
    pub const THEME: &str = "\u{E706}";
    /// Lupa com mais (tamanho).
    pub const ZOOM: &str = "\u{E8A3}";
    /// Forma (arredondamento).
    pub const SHAPE: &str = "\u{E7C3}";
    pub const PHOTO: &str = "\u{EB9F}";
    pub const BARS: &str = "\u{E9D2}";
    pub const PEAK: &str = "\u{E9D9}";
    pub const BACKGROUND: &str = "\u{E91B}";
    pub const RESIZE: &str = "\u{E740}";
    pub const EDIT: &str = "\u{E70F}";
    pub const SHARE: &str = "\u{E72D}";
    pub const HIDE: &str = "\u{ED1A}";
    pub const UNLOCK: &str = "\u{E785}";
    pub const UPDATE: &str = "\u{E895}";
    pub const POWER: &str = "\u{E7E8}";
    pub const SYNC: &str = "\u{E895}";
    pub const SAVE: &str = "\u{E74E}";
    pub const UNDO: &str = "\u{E7A7}";
    pub const REDO: &str = "\u{E7A6}";
    pub const FONT: &str = "\u{E8D2}";
    pub const ALIGN: &str = "\u{E8E4}";
    pub const BOLD: &str = "\u{E8DD}";
    pub const LOCATION: &str = "\u{E707}";
    pub const LYRICS: &str = "\u{E8FD}";
    pub const KEYBOARD: &str = "\u{E765}";
    pub const PIN: &str = "\u{E718}";
    pub const NEXT: &str = "\u{E893}";
    pub const PREVIOUS: &str = "\u{E892}";
    pub const ISLAND: &str = "\u{E7F4}";
}

/// Cores do tema claro ou escuro (valores de referência do Fluent 2).
pub struct Theme {
    pub dark: bool,
    pub text: Color,
    pub text2: Color,
    pub card: Color,
    pub card_stroke: Color,
    pub control: Color,
    pub control_hover: Color,
    pub control_pressed: Color,
    pub control_stroke: Color,
    pub subtle_hover: Color,
    pub subtle_pressed: Color,
    /// Azul-violeta da marca: só na seleção ativa e nas ações principais.
    pub accent: Color,
    pub accent_hover: Color,
    pub on_accent: Color,
    pub popup: Color,
    pub popup_stroke: Color,
    pub divider: Color,
    /// Camada da área de conteúdo, sobre o Mica.
    pub layer: Color,
    pub layer_stroke: Color,
    /// Fundo sólido da janela (alto contraste); `None` deixa o Mica aparecer.
    pub background: Option<Color>,
    /// Item selecionado (navegação, opção sob o mouse na lista) e o texto
    /// sobre ele; em alto contraste, as cores de realce do tema.
    pub selection: Color,
    pub on_selection: Color,
}

impl Theme {
    pub fn new(appearance: &Appearance) -> Self {
        let dark = appearance.dark;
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
                layer: window,
                layer_stroke: text,
                background: Some(window),
                selection: c(hc.highlight),
                on_selection: c(hc.highlight_text),
            };
        }
        if dark {
            Self {
                dark,
                text: w(1.0),
                text2: w(0.786),
                card: w(0.0512),
                card_stroke: b(0.1),
                control: w(0.0605),
                control_hover: w(0.0837),
                control_pressed: w(0.0326),
                control_stroke: w(0.0698),
                subtle_hover: w(0.0605),
                subtle_pressed: w(0.0419),
                accent: Color::rgba(0xA4, 0x9F, 0xFF, 1.0),
                accent_hover: Color::rgba(0x96, 0x90, 0xF2, 1.0),
                on_accent: b(1.0),
                popup: Color::rgba(0x2C, 0x2C, 0x2C, 1.0),
                popup_stroke: b(0.2),
                divider: w(0.0837),
                layer: Color::rgba(58, 58, 58, 0.3),
                layer_stroke: b(0.1),
                background: None,
                selection: w(0.0605),
                on_selection: w(1.0),
            }
        } else {
            Self {
                dark,
                text: b(0.896),
                text2: b(0.606),
                card: w(0.7),
                card_stroke: b(0.0578),
                control: w(0.7),
                control_hover: Color::rgba(249, 249, 249, 0.5),
                control_pressed: Color::rgba(249, 249, 249, 0.3),
                control_stroke: b(0.0578),
                subtle_hover: b(0.0373),
                subtle_pressed: b(0.0241),
                accent: Color::rgba(0x3D, 0x2F, 0xD6, 1.0),
                accent_hover: Color::rgba(0x4B, 0x3E, 0xDD, 1.0),
                on_accent: w(1.0),
                popup: Color::rgba(0xF9, 0xF9, 0xF9, 1.0),
                popup_stroke: b(0.0578),
                divider: b(0.0803),
                layer: w(0.5),
                layer_stroke: b(0.0578),
                background: None,
                selection: b(0.0373),
                on_selection: b(0.896),
            }
        }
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
            k,
        })
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Key {
    Tab,
    BackTab,
    Enter,
    Space,
    Escape,
    Up,
    Down,
    Home,
    End,
    Back,
    Left,
    Right,
    Delete,
    SelectAll,
    Undo,
    Redo,
}

/// Entrada de um quadro, em DIP.
#[derive(Debug, Default)]
pub struct Input {
    pub mouse: Option<(f32, f32)>,
    /// Botão apertado / solto neste quadro, e se está apertado agora.
    pub pressed: bool,
    pub released: bool,
    pub down: bool,
    pub wheel: f32,
    pub keys: Vec<Key>,
    /// Texto digitado (ou colado) neste quadro.
    pub chars: Vec<char>,
    /// Shift apertado na última tecla.
    pub shift: bool,
    /// Última tecla (que não é modificador) com os modificadores apertados,
    /// como `RegisterHotKey` espera.
    pub combo: Option<(u32, u16)>,
    /// Modificadores segurados agora (Ctrl, Alt, Shift, Win), como
    /// `RegisterHotKey` espera.
    pub held: u32,
}

impl Input {
    /// Limpa o que só vale para um quadro.
    pub fn next_frame(&mut self) {
        self.pressed = false;
        self.released = false;
        self.wheel = 0.0;
        self.keys.clear();
        self.chars.clear();
        self.combo = None;
    }
}

struct Popup {
    id: Id,
    anchor: Rect,
    options: Vec<String>,
    /// Opção escolhida ao abrir: fica sobre o controle.
    selected: usize,
    hover: usize,
    rect: Rect,
    /// Aberta neste quadro: o clique que a abriu não conta como escolha.
    fresh: bool,
    /// Primeira opção à vista (listas maiores que a janela rolam).
    first: Option<usize>,
}

/// Edição em andamento num campo de texto.
struct Edit {
    id: Id,
    text: String,
    /// Posição do cursor, em caracteres.
    caret: usize,
    /// Todo o texto selecionado (digitar substitui).
    all: bool,
    /// Começou com o botão do mouse ainda apertado: soltá-lo não move o cursor.
    entered_by_press: bool,
}

/// O que dura entre quadros.
#[derive(Default)]
pub struct UiState {
    active: Option<Id>,
    pub focus: Option<Id>,
    /// Foco vindo do teclado: só então o contorno de foco aparece.
    focus_visible: bool,
    anims: HashMap<Id, f32>,
    popup: Option<Popup>,
    popup_result: Option<(Id, usize)>,
    /// Onde está o controle focado (para rolar até ele).
    pub focus_rect: Option<Rect>,
    /// O foco acabou de mudar pelo teclado: rolar até ele uma vez.
    pub scroll_to_focus: bool,
    /// Campo de texto em edição.
    edit: Option<Edit>,
    /// Efeitos de animação desligados no Windows: tudo chega na hora.
    pub still: bool,
    /// Campo de atalho esperando a combinação de teclas.
    listening: Option<Id>,
    /// A última tecla apertada no campo não vale sozinha (falta Ctrl, Alt…).
    hotkey_hint: Option<Id>,
}

impl UiState {
    pub fn close_popup(&mut self) {
        self.popup = None;
        self.listening = None;
    }

    /// Um campo de atalho espera teclas (os atalhos globais ficam suspensos).
    pub fn listening(&self) -> bool {
        self.listening.is_some()
    }
}

/// O que o campo de atalho fez neste quadro.
pub enum HotkeyEdit {
    /// Nova combinação: modificadores e tecla.
    Set(u32, u16),
    Clear,
}

/// Resultado da interação com um controle.
#[derive(Debug, Default, Clone, Copy)]
pub struct Response {
    pub hovered: bool,
    pub held: bool,
    pub clicked: bool,
    pub focused: bool,
}

pub struct Ui<'f, 'a> {
    pub frame: &'f Frame<'a>,
    pub theme: &'f Theme,
    pub st: &'f Styles,
    input: &'f Input,
    state: &'f mut UiState,
    order: Vec<Id>,
    dt: f32,
    /// Alguma animação ainda não chegou ao fim: precisa de outro quadro.
    pub animating: bool,
    /// Lista aberta: o mouse é só dela.
    blocked: bool,
    /// Região visível (fora dela o mouse não alcança os controles).
    clip: Option<Rect>,
}

fn contains(r: Rect, (x, y): (f32, f32)) -> bool {
    x >= r.x && x < r.right() && y >= r.y && y < r.bottom()
}

impl<'f, 'a> Ui<'f, 'a> {
    pub fn new(
        frame: &'f Frame<'a>,
        theme: &'f Theme,
        st: &'f Styles,
        input: &'f Input,
        state: &'f mut UiState,
        dt: f32,
    ) -> Self {
        let blocked = state.popup.is_some();
        state.focus_rect = None;
        Self {
            frame,
            theme,
            st,
            input,
            state,
            order: Vec::new(),
            dt,
            animating: false,
            blocked,
            clip: None,
        }
    }

    pub fn popup_open(&self) -> bool {
        self.state.popup.is_some()
    }

    pub fn input(&self) -> &Input {
        self.input
    }

    pub fn shift(&self) -> bool {
        self.input.shift
    }

    /// Pede outro quadro (algo está sendo arrastado).
    pub fn request_frame(&mut self) {
        self.animating = true;
    }

    /// Algum campo de texto está recebendo o teclado.
    pub fn editing(&self) -> bool {
        self.state.edit.is_some() || self.state.listening.is_some()
    }

    pub fn key(&self, key: Key) -> bool {
        !self.blocked && self.input.keys.contains(&key)
    }

    pub fn set_clip(&mut self, clip: Option<Rect>) {
        self.clip = clip;
    }

    fn mouse_in(&self, rect: Rect) -> bool {
        !self.blocked
            && self
                .input
                .mouse
                .is_some_and(|m| contains(rect, m) && self.clip.is_none_or(|c| contains(c, m)))
    }

    /// Interação básica: passar o mouse, apertar, clicar e (se `focusable`)
    /// foco por teclado com Enter/Espaço.
    pub fn interact(&mut self, id: Id, rect: Rect, focusable: bool) -> Response {
        let hovered = self.mouse_in(rect);
        if hovered && self.input.pressed {
            self.state.active = Some(id);
            if focusable {
                self.state.focus = Some(id);
                self.state.focus_visible = false;
            }
        }
        let active = self.state.active == Some(id);
        let mut clicked = active && hovered && self.input.released;
        if active && self.input.released {
            self.state.active = None;
        }
        let focused = focusable && self.state.focus == Some(id);
        if focusable {
            self.order.push(id);
        }
        if focused {
            self.state.focus_rect = Some(rect);
            if self.key(Key::Enter) || self.key(Key::Space) {
                clicked = true;
            }
        }
        Response {
            hovered,
            held: active && self.input.down && hovered,
            clicked,
            focused,
        }
    }

    /// Valor animado que se aproxima de `target` (decaimento exponencial).
    pub fn anim(&mut self, id: Id, target: f32, tau: f32) -> f32 {
        let still = self.state.still;
        let v = self.state.anims.entry(id).or_insert(target);
        *v += (target - *v)
            * if still {
                1.0
            } else {
                1.0 - (-self.dt / tau).exp()
            };
        if (target - *v).abs() < 0.002 {
            *v = target;
        } else {
            self.animating = true;
        }
        *v
    }

    /// Contorno de foco (só com navegação pelo teclado).
    pub fn focus_ring(&self, r: Response, rect: Rect, radius: f32) {
        if r.focused && self.state.focus_visible {
            let outer = Rect::new(rect.x - 3.0, rect.y - 3.0, rect.w + 6.0, rect.h + 6.0);
            self.frame
                .stroke_round_rect(outer, radius + 3.0, 2.0, self.theme.text);
        }
    }

    pub fn text(&self, text: &str, style: &TextStyle, rect: Rect, color: Color) {
        self.frame.text(text, style, rect, color);
    }

    pub fn card(&self, rect: Rect) {
        self.frame.fill_round_rect(rect, 6.0, self.theme.card);
        self.frame
            .stroke_round_rect(inset(rect, 0.5), 6.0, 1.0, self.theme.card_stroke);
    }

    /// Fundo de um controle comum conforme o estado.
    fn control_fill(&self, r: Response) -> Color {
        if r.held {
            self.theme.control_pressed
        } else if r.hovered {
            self.theme.control_hover
        } else {
            self.theme.control
        }
    }
}

/// Retângulo encolhido `d` de cada lado.
pub fn inset(r: Rect, d: f32) -> Rect {
    Rect::new(r.x + d, r.y + d, r.w - 2.0 * d, r.h - 2.0 * d)
}
