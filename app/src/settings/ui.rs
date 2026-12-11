//! Controles no estilo Fluent desenhados com Direct2D, em modo imediato.
//!
//! A cada quadro a página descreve os controles; cada um desenha a si mesmo e
//! devolve o que o usuário fez. O que precisa durar entre quadros (foco,
//! animações, lista aberta) fica em [`UiState`].

use std::collections::HashMap;

use sonivitra_platform::appearance::Appearance;
use sonivitra_render::{Align, Color, FontWeight, Frame, Graphics, Rect, TextStyle};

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

    /// Campo que grava um atalho: clique e aperte a combinação. Esc cancela;
    /// Backspace ou Delete sozinhos apagam.
    pub fn hotkey_box(
        &mut self,
        id: Id,
        rect: Rect,
        value: &str,
        empty: &str,
        waiting: &str,
        need_mod: &str,
    ) -> Option<HotkeyEdit> {
        let was = self.state.listening == Some(id);
        let mut out = None;
        let mut listening = was;
        if was && let Some((mods, vk)) = self.input.combo {
            // Tecla que não vale sozinha: avisa e continua esperando.
            let lone =
                mods == 0 && !matches!(vk, 0x1B | 0x08 | 0x2E) && !crate::hotkeys::works_alone(vk);
            self.state.hotkey_hint = lone.then_some(id);
            match (mods, vk) {
                (0, 0x1B) => listening = false,
                (0, 0x08 | 0x2E) => {
                    listening = false;
                    out = Some(HotkeyEdit::Clear);
                }
                (m, k) if m != 0 || crate::hotkeys::works_alone(k) => {
                    listening = false;
                    out = Some(HotkeyEdit::Set(m, k));
                }
                _ => {}
            }
        }
        let r = self.interact(id, rect, true);
        // Só o clique do mouse começa a gravar (Espaço e Enter podem ser a
        // combinação).
        if r.clicked && self.input.released {
            listening = !was;
        } else if r.clicked && !was && out.is_none() {
            listening = true;
        }
        if was && self.input.pressed && !r.hovered {
            listening = false;
        }
        if !r.focused && self.state.focus.is_some() && self.state.focus != Some(id) {
            listening = false;
        }
        self.state.listening = match (listening, self.state.listening) {
            (true, _) => Some(id),
            (false, Some(l)) if l == id => None,
            (false, l) => l,
        };
        let t = self.theme;
        self.frame.fill_round_rect(rect, 4.0, self.control_fill(r));
        if listening {
            self.frame
                .stroke_round_rect(inset(rect, 1.0), 4.0, 2.0, t.accent);
            self.animating = true;
        } else {
            self.frame
                .stroke_round_rect(inset(rect, 0.5), 4.0, 1.0, t.control_stroke);
        }
        if !listening && self.state.hotkey_hint == Some(id) {
            self.state.hotkey_hint = None;
        }
        let held = crate::hotkeys::mods_text(self.input.held);
        let (text, color) = if listening && !held.is_empty() {
            (format!("{held}…"), t.text)
        } else if listening && self.state.hotkey_hint == Some(id) {
            (need_mod.to_string(), t.accent)
        } else if listening {
            (waiting.to_string(), t.text)
        } else if value.is_empty() {
            (empty.to_string(), t.text2)
        } else {
            (value.to_string(), t.text)
        };
        self.text(&text, &self.st.body_center, rect, color);
        self.focus_ring(r, rect, 4.0);
        out
    }

    /// Campo de texto de uma linha. Devolve o novo valor ao confirmar (Enter
    /// ou ao sair do campo); Esc desfaz.
    pub fn text_box(
        &mut self,
        id: Id,
        rect: Rect,
        value: &str,
        max_chars: usize,
    ) -> Option<String> {
        let r = self.interact(id, rect, true);
        let mut result = None;
        let mine = self.state.edit.as_ref().is_some_and(|e| e.id == id);
        if r.focused && !mine {
            let n = value.chars().count();
            self.state.edit = Some(Edit {
                id,
                text: value.to_string(),
                caret: n,
                all: true,
                entered_by_press: self.input.down,
            });
        } else if !r.focused && mine {
            // Saiu do campo: confirma.
            let e = self.state.edit.take().unwrap();
            let t = e.text.trim();
            if !t.is_empty() && t != value {
                result = Some(t.to_string());
            }
        }
        let t = self.theme;
        let mut shown = value.to_string();
        let mut caret = None;
        let mut all = false;
        if let Some(e) = self.state.edit.as_mut().filter(|e| e.id == id) {
            // Clique num campo já em edição: cursor no fim (o clique que entra
            // no campo mantém tudo selecionado).
            let entered_by_press = e.entered_by_press;
            if self.input.released {
                e.entered_by_press = false;
            }
            if mine && r.clicked && !entered_by_press {
                e.all = false;
                e.caret = e.text.chars().count();
            }
            let byte =
                |text: &str, i: usize| text.char_indices().nth(i).map_or(text.len(), |(b, _)| b);
            for &c in &self.input.chars {
                if c.is_control() || e.text.chars().count() >= max_chars && !e.all {
                    continue;
                }
                if e.all {
                    e.text.clear();
                    e.caret = 0;
                    e.all = false;
                }
                let at = byte(&e.text, e.caret);
                e.text.insert(at, c);
                e.caret += 1;
            }
            for k in &self.input.keys {
                let len = e.text.chars().count();
                match k {
                    Key::Back if e.all => {
                        e.text.clear();
                        e.caret = 0;
                        e.all = false;
                    }
                    Key::Back if e.caret > 0 => {
                        let at = byte(&e.text, e.caret - 1);
                        e.text.remove(at);
                        e.caret -= 1;
                    }
                    Key::Delete if e.all => {
                        e.text.clear();
                        e.caret = 0;
                        e.all = false;
                    }
                    Key::Delete if e.caret < len => {
                        let at = byte(&e.text, e.caret);
                        e.text.remove(at);
                    }
                    Key::Left => {
                        e.caret = if e.all { 0 } else { e.caret.saturating_sub(1) };
                        e.all = false;
                    }
                    Key::Right => {
                        e.caret = if e.all { len } else { (e.caret + 1).min(len) };
                        e.all = false;
                    }
                    Key::Home => {
                        e.caret = 0;
                        e.all = false;
                    }
                    Key::End => {
                        e.caret = len;
                        e.all = false;
                    }
                    Key::SelectAll => e.all = true,
                    Key::Enter => {
                        let v = e.text.trim();
                        if !v.is_empty() && v != value {
                            result = Some(v.to_string());
                        }
                        e.all = true;
                    }
                    Key::Escape => {
                        e.text = value.to_string();
                        e.caret = e.text.chars().count();
                        e.all = true;
                    }
                    _ => {}
                }
            }
            shown = e.text.clone();
            all = e.all;
            caret = Some(e.text.chars().take(e.caret).collect::<String>());
        }

        let editing = caret.is_some();
        let fill = if editing {
            if t.dark {
                Color::rgba(30, 30, 30, 0.7)
            } else {
                Color::WHITE
            }
        } else {
            self.control_fill(r)
        };
        self.frame.fill_round_rect(rect, 4.0, fill);
        self.frame
            .stroke_round_rect(inset(rect, 0.5), 4.0, 1.0, t.control_stroke);
        let (line_w, line_c) = if editing {
            (2.0, t.accent)
        } else {
            (1.0, t.text2.with_alpha(0.45))
        };
        self.frame.push_clip(rect);
        self.frame.fill_rect(
            Rect::new(rect.x, rect.bottom() - line_w, rect.w, line_w),
            line_c,
        );
        let text_rect = Rect::new(rect.x + 11.0, rect.y, rect.w - 22.0, rect.h);
        if all && !shown.is_empty() {
            let w = self.st.body.measure(&shown, 4000.0).0;
            self.frame.fill_rect(
                Rect::new(text_rect.x, rect.y + 7.0, w.min(text_rect.w), rect.h - 14.0),
                t.accent.with_alpha(0.45),
            );
        }
        self.text(&shown, &self.st.body, text_rect, t.text);
        if let Some(prefix) = caret.filter(|_| !all) {
            let x = text_rect.x + self.st.body.measure(&prefix, 4000.0).0;
            self.frame
                .fill_rect(Rect::new(x, rect.y + 8.0, 1.0, rect.h - 16.0), t.text);
        }
        self.frame.pop_clip();
        self.focus_ring(r, rect, 4.0);
        result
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

    pub fn button(&mut self, id: Id, rect: Rect, label: &str, accent: bool) -> bool {
        let r = self.interact(id, rect, true);
        let t = self.theme;
        if accent {
            let fill = if r.hovered { t.accent_hover } else { t.accent };
            let fill = if r.held { fill.with_alpha(0.8) } else { fill };
            self.frame.fill_round_rect(rect, 4.0, fill);
            self.text(label, &self.st.body_center, rect, t.on_accent);
        } else {
            self.frame.fill_round_rect(rect, 4.0, self.control_fill(r));
            self.frame
                .stroke_round_rect(inset(rect, 0.5), 4.0, 1.0, t.control_stroke);
            let color = if r.held { t.text2 } else { t.text };
            self.text(label, &self.st.body_center, rect, color);
        }
        self.focus_ring(r, rect, 4.0);
        r.clicked
    }

    /// Botão sem fundo (só aparece ao passar o mouse), com ícone.
    pub fn icon_button(&mut self, id: Id, rect: Rect, glyph: &str) -> bool {
        let r = self.interact(id, rect, true);
        let fill = if r.held {
            self.theme.subtle_pressed
        } else if r.hovered {
            self.theme.subtle_hover
        } else {
            Color::TRANSPARENT
        };
        self.frame.fill_round_rect(rect, 4.0, fill);
        self.text(glyph, &self.st.icon, rect, self.theme.text);
        self.focus_ring(r, rect, 4.0);
        r.clicked
    }

    /// Botão de ícone com borda (barra de ferramentas); apagado e sem
    /// clique quando `enabled` é falso.
    pub fn tool_button(&mut self, id: Id, rect: Rect, glyph: &str, enabled: bool) -> bool {
        let r = self.interact(id, rect, enabled);
        let t = self.theme;
        let fill = if !enabled {
            t.control
        } else {
            self.control_fill(r)
        };
        self.frame.fill_round_rect(rect, 4.0, fill);
        self.frame
            .stroke_round_rect(inset(rect, 0.5), 4.0, 1.0, t.card_stroke);
        let ink = if enabled {
            t.text
        } else {
            t.text2.with_alpha(0.5)
        };
        self.text(glyph, &self.st.icon, rect, ink);
        self.focus_ring(r, rect, 4.0);
        enabled && r.clicked
    }

    /// Item da navegação lateral. Recolhida, só o ícone.
    pub fn nav_item(
        &mut self,
        id: Id,
        rect: Rect,
        glyph: &str,
        label: &str,
        selected: bool,
    ) -> bool {
        let r = self.interact(id, rect, true);
        let t = self.theme;
        let fill = if selected {
            t.selection
        } else if r.held {
            t.subtle_pressed
        } else if r.hovered {
            t.subtle_hover
        } else {
            Color::TRANSPARENT
        };
        self.frame.fill_round_rect(rect, 4.0, fill);
        let pill = self.anim(id ^ 1, if selected { 1.0 } else { 0.0 }, 0.08);
        if pill > 0.0 {
            let h = 16.0 * pill;
            self.frame.fill_round_rect(
                Rect::new(rect.x, rect.y + (rect.h - h) / 2.0, 3.0, h),
                1.5,
                t.accent,
            );
        }
        let ink = if selected { t.on_selection } else { t.text };
        self.text(
            glyph,
            &self.st.icon,
            Rect::new(rect.x + 4.0, rect.y, 40.0, rect.h),
            ink,
        );
        if rect.w > 60.0 {
            let lr = Rect::new(rect.x + 48.0, rect.y, rect.w - 56.0, rect.h);
            self.text(label, &self.st.body, lr, ink);
        }
        self.focus_ring(r, rect, 4.0);
        r.clicked
    }

    /// Interruptor com o texto do estado à esquerda; `right` é a borda direita.
    /// Devolve o novo valor quando muda.
    pub fn toggle(
        &mut self,
        id: Id,
        right: f32,
        cy: f32,
        value: bool,
        on: &str,
        off: &str,
    ) -> Option<bool> {
        let t = self.theme;
        let label = if value { on } else { off };
        let label_w = self
            .st
            .body
            .measure(on, 500.0)
            .0
            .max(self.st.body.measure(off, 500.0).0);
        let track = Rect::new(right - 40.0, cy - 10.0, 40.0, 20.0);
        let hit = Rect::new(track.x - label_w - 12.0, cy - 16.0, label_w + 52.0, 32.0);
        let r = self.interact(id, hit, true);
        let pos = self.anim(id, if value { 1.0 } else { 0.0 }, 0.07);
        let knob = if r.held || r.hovered { 14.0 } else { 12.0 };
        if pos > 0.5 {
            let fill = if r.hovered { t.accent_hover } else { t.accent };
            self.frame.fill_round_rect(track, 10.0, fill);
        } else {
            let fill = if r.hovered {
                t.control_hover
            } else {
                t.control
            };
            self.frame.fill_round_rect(track, 10.0, fill);
            self.frame
                .stroke_round_rect(inset(track, 0.5), 9.5, 1.0, t.text2);
        }
        let x = track.x + 10.0 + pos * 20.0;
        let color = if pos > 0.5 { t.on_accent } else { t.text2 };
        self.frame.fill_circle(x, cy, knob / 2.0, color);
        self.text(
            label,
            &self.st.body,
            Rect::new(hit.x, hit.y, label_w + 4.0, hit.h),
            t.text,
        );
        self.focus_ring(r, track, 10.0);
        r.clicked.then_some(!value)
    }

    /// Controle deslizante em `rect` (trilho na horizontal), valor de 0 a 1
    /// em passos de `step`. Arrastar, clicar no trilho ou usar as setas;
    /// devolve o valor novo quando muda.
    pub fn slider(&mut self, id: Id, rect: Rect, value: f32, step: f32) -> Option<f32> {
        let t = self.theme;
        let r = self.interact(id, rect, true);
        let snap = |v: f32| ((v.clamp(0.0, 1.0) / step).round() * step).clamp(0.0, 1.0);
        let track = Rect::new(
            rect.x + 10.0,
            rect.y + rect.h / 2.0 - 2.0,
            rect.w - 20.0,
            4.0,
        );
        let mut new = value;
        if self.state.active == Some(id)
            && self.input.down
            && let Some((mx, _)) = self.input.mouse
        {
            new = snap((mx - track.x) / track.w);
        }
        if r.focused {
            if self.key(Key::Left) || self.key(Key::Down) {
                new = snap(value - step);
            }
            if self.key(Key::Right) || self.key(Key::Up) {
                new = snap(value + step);
            }
            if self.key(Key::Home) {
                new = 0.0;
            }
            if self.key(Key::End) {
                new = 1.0;
            }
        }
        let x = track.x + track.w * new.clamp(0.0, 1.0);
        self.frame
            .fill_round_rect(track, 2.0, t.text2.with_alpha(0.5));
        self.frame.fill_round_rect(
            Rect::new(track.x, track.y, x - track.x, track.h),
            2.0,
            t.accent,
        );
        // Botão: anel claro com o centro na cor de destaque, como no Windows.
        let cy = track.y + 2.0;
        self.frame.fill_circle(x, cy, 10.0, t.control_pressed);
        self.frame.fill_circle(x, cy, 9.0, t.card);
        let inner = if r.held {
            5.0
        } else if r.hovered {
            7.0
        } else {
            6.0
        };
        self.frame.fill_circle(x, cy, inner, t.accent);
        self.focus_ring(r, rect, 4.0);
        ((new - value).abs() > step / 2.0).then_some(new)
    }

    /// Caixa de seleção com texto à direita.
    pub fn checkbox(&mut self, id: Id, rect: Rect, label: &str, value: bool) -> Option<bool> {
        let t = self.theme;
        let r = self.interact(id, rect, true);
        let bx = Rect::new(rect.x, rect.y + (rect.h - 20.0) / 2.0, 20.0, 20.0);
        if value {
            let fill = if r.hovered { t.accent_hover } else { t.accent };
            self.frame.fill_round_rect(bx, 4.0, fill);
            self.text(icon::CHECK, &self.st.icon_small, bx, t.on_accent);
        } else {
            self.frame.fill_round_rect(bx, 4.0, self.control_fill(r));
            self.frame
                .stroke_round_rect(inset(bx, 0.5), 3.5, 1.0, t.text2);
        }
        let lr = Rect::new(rect.x + 30.0, rect.y, rect.w - 30.0, rect.h);
        self.text(label, &self.st.body, lr, t.text);
        self.focus_ring(r, bx, 4.0);
        r.clicked.then_some(!value)
    }

    /// Caixa de combinação: mostra a opção atual e abre a lista ao clicar.
    /// Devolve o índice escolhido quando muda.
    pub fn combo(
        &mut self,
        id: Id,
        rect: Rect,
        options: &[String],
        selected: usize,
    ) -> Option<usize> {
        let mut result = None;
        if let Some((rid, i)) = self.state.popup_result
            && rid == id
        {
            self.state.popup_result = None;
            if i != selected {
                result = Some(i);
            }
        }
        let r = self.interact(id, rect, true);
        let t = self.theme;
        let open = self.state.popup.as_ref().is_some_and(|p| p.id == id);
        let fill = if open {
            t.control_pressed
        } else {
            self.control_fill(r)
        };
        self.frame.fill_round_rect(rect, 4.0, fill);
        self.frame
            .stroke_round_rect(inset(rect, 0.5), 4.0, 1.0, t.control_stroke);
        let current = options.get(selected).map_or("", String::as_str);
        self.text(
            current,
            &self.st.body,
            Rect::new(rect.x + 11.0, rect.y, rect.w - 44.0, rect.h),
            t.text,
        );
        self.text(
            icon::CHEVRON_DOWN,
            &self.st.icon_small,
            Rect::new(rect.right() - 32.0, rect.y, 20.0, rect.h),
            t.text2,
        );
        self.focus_ring(r, rect, 4.0);
        if r.clicked && !open {
            self.state.popup = Some(Popup {
                id,
                anchor: rect,
                options: options.to_vec(),
                selected: selected.min(options.len().saturating_sub(1)),
                hover: selected.min(options.len().saturating_sub(1)),
                rect,
                fresh: true,
                first: None,
            });
            self.state.anims.insert(id ^ 0x9e37, 0.0);
        }
        result
    }

    /// Desenha a lista aberta (por cima de tudo) e trata o teclado do foco.
    /// `bounds` é a área da janela.
    /// Devolve `true` se ainda há animação (é preciso outro quadro).
    pub fn finish(mut self, bounds: Rect) -> bool {
        self.finish_popup(bounds);
        if self.input.released {
            self.state.active = None;
        }
        if !self.blocked && self.state.popup.is_none() && !self.order.is_empty() {
            let step = if self.input.keys.contains(&Key::Tab) {
                1
            } else if self.input.keys.contains(&Key::BackTab) {
                -1
            } else {
                0
            };
            if step != 0 {
                let n = self.order.len() as i32;
                let current = self
                    .state
                    .focus
                    .and_then(|f| self.order.iter().position(|&o| o == f));
                let next = match current {
                    Some(i) => (i as i32 + step).rem_euclid(n),
                    None if step > 0 => 0,
                    None => n - 1,
                };
                self.state.focus = Some(self.order[next as usize]);
                self.state.focus_visible = true;
                self.state.scroll_to_focus = true;
                // A posição do novo foco só se sabe no próximo quadro.
                self.state.focus_rect = None;
                self.animating = true;
            }
        }
        // Foco num controle que sumiu (troca de página).
        if let Some(f) = self.state.focus
            && !self.order.contains(&f)
            && self.state.popup.is_none()
        {
            self.state.focus = None;
        }
        self.animating
    }

    fn finish_popup(&mut self, bounds: Rect) {
        let Some(mut p) = self.state.popup.take() else {
            return;
        };
        let t = self.theme;
        const ROW: f32 = 36.0;
        let widest = p
            .options
            .iter()
            .map(|o| self.st.body.measure(o, 2000.0).0)
            .fold(0.0, f32::max);
        let w = (widest + 48.0).max(p.anchor.w).min(bounds.w - 16.0);
        let n = p.options.len();
        // Só as opções que cabem na janela; o resto rola (roda ou teclado).
        let rows = (((bounds.h - 24.0) / ROW).floor() as usize).clamp(1, n.max(1));
        let max_first = n.saturating_sub(rows);
        let mut first = p
            .first
            .unwrap_or_else(|| p.selected.saturating_sub(rows / 2))
            .min(max_first);
        if self.input.wheel != 0.0 {
            let delta = (self.input.wheel * 3.0).round() as isize;
            first = (first as isize - delta).clamp(0, max_first as isize) as usize;
        }
        let h = rows as f32 * ROW + 8.0;
        // A opção atual fica sobre o controle, como no Windows; sem espaço, encosta.
        let mut y = p.anchor.y + (p.anchor.h - ROW) / 2.0
            - 4.0
            - p.selected.saturating_sub(first).min(rows - 1) as f32 * ROW;
        y = y.clamp(
            bounds.y + 8.0,
            (bounds.bottom() - h - 8.0).max(bounds.y + 8.0),
        );
        let x = p.anchor.x.min(bounds.right() - w - 8.0).max(bounds.x + 8.0);
        p.rect = Rect::new(x, y, w, h);

        let mut close = false;
        let mut chosen = None;
        let mouse = self.input.mouse;
        if let Some(m) = mouse
            && contains(p.rect, m)
        {
            let i = ((m.1 - p.rect.y - 4.0) / ROW).floor();
            if i >= 0.0 && (i as usize) < rows && first + (i as usize) < n {
                p.hover = first + i as usize;
            }
        }
        if !p.fresh {
            if self.input.pressed && !mouse.is_some_and(|m| contains(p.rect, m)) {
                close = true;
            }
            if self.input.released && mouse.is_some_and(|m| contains(p.rect, m)) {
                chosen = Some(p.hover);
            }
        }
        for k in &self.input.keys {
            match k {
                Key::Up => p.hover = p.hover.saturating_sub(1),
                Key::Down => p.hover = (p.hover + 1).min(p.options.len().saturating_sub(1)),
                Key::Home => p.hover = 0,
                Key::End => p.hover = p.options.len().saturating_sub(1),
                Key::Enter | Key::Space if !p.fresh => chosen = Some(p.hover),
                Key::Escape | Key::Tab | Key::BackTab => close = true,
                _ => {}
            }
        }
        // O teclado leva a vista junto.
        if !self.input.keys.is_empty() {
            if p.hover < first {
                first = p.hover;
            } else if p.hover >= first + rows {
                first = p.hover + 1 - rows;
            }
        }
        p.first = Some(first);
        p.fresh = false;

        let reveal = self.anim(p.id ^ 0x9e37, 1.0, 0.05);
        let shadow = Rect::new(p.rect.x, p.rect.y + 2.0, p.rect.w, p.rect.h + 2.0);
        self.frame
            .fill_round_rect(shadow, 8.0, Color::rgba(0, 0, 0, 0.18 * reveal));
        self.frame
            .fill_round_rect(p.rect, 8.0, t.popup.with_alpha(reveal));
        self.frame
            .stroke_round_rect(inset(p.rect, 0.5), 8.0, 1.0, t.popup_stroke);
        if rows < n {
            // Barra de rolagem fina à direita.
            let track = p.rect.h - 16.0;
            let thumb = (track * rows as f32 / n as f32).max(16.0);
            let ty = p.rect.y + 8.0 + (track - thumb) * first as f32 / max_first.max(1) as f32;
            self.frame.fill_round_rect(
                Rect::new(p.rect.right() - 6.0, ty, 3.0, thumb),
                1.5,
                t.text2.with_alpha(0.5 * reveal),
            );
        }
        for (i, option) in p.options.iter().enumerate().skip(first).take(rows) {
            let row = Rect::new(
                p.rect.x + 4.0,
                p.rect.y + 4.0 + (i - first) as f32 * ROW,
                p.rect.w - 8.0,
                ROW,
            );
            let ink = if i == p.hover { t.on_selection } else { t.text };
            if i == p.hover {
                self.frame.fill_round_rect(row, 4.0, t.selection);
                self.frame.fill_round_rect(
                    Rect::new(row.x, row.y + 10.0, 3.0, ROW - 20.0),
                    1.5,
                    t.accent,
                );
            }
            self.text(
                option,
                &self.st.body,
                Rect::new(row.x + 12.0, row.y, row.w - 20.0, row.h),
                ink.with_alpha(ink.a * reveal),
            );
        }
        if let Some(i) = chosen {
            self.state.popup_result = Some((p.id, i));
            self.animating = true;
        } else if !close {
            self.state.popup = Some(p);
        } else {
            self.animating = true;
        }
    }
}

/// Retângulo encolhido `d` de cada lado.
pub fn inset(r: Rect, d: f32) -> Rect {
    Rect::new(r.x + d, r.y + d, r.w - 2.0 * d, r.h - 2.0 * d)
}
