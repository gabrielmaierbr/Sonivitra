//! Central de configurações: widgets, opções gerais e informações do programa.
//!
//! Abre pela bandeja e é destruída ao fechar (não ocupa memória enquanto não
//! está aberta). As mudanças valem na hora: a central altera a configuração e
//! o laço principal salva e aplica aos widgets.

mod editor;
mod files;
mod modules;
mod pages;
mod preview;
mod style;
mod ui;
mod window;

use std::path::Path;
use std::time::Instant;

use sonivitra_platform::appearance::Appearance;
use sonivitra_render::{Color, Graphics, Image, Rect, Surface};
use sonivitra_storage::Config;

use crate::i18n::{Lang, Strings};
use pages::{
    about::page_about, general::page_general, hotkeys::page_hotkeys, island::page_island,
    lyrics::page_lyrics, widget::page_widget, widgets::page_widgets,
};
use ui::{Backdrop, Input, Key, Styles, Theme, Ui, UiState, icon, id, radius, space};
use window::{Event, Window};

/// O que a configuração e o mundo de fora oferecem à central.
pub struct Model<'a> {
    pub config: &'a mut Config,
    pub strings: &'a Strings,
    /// Aplicativos com sessão de mídia agora (identificadores originais).
    pub apps: Vec<String>,
    pub config_path: &'a Path,
    /// Estado das atualizações (procura, oferta, download).
    pub update: &'a crate::updater::Status,
    /// Atalhos que o Windows recusou (outro programa usa a combinação).
    pub hotkeys_failed: &'a [&'static str],
    /// Dados de romanização de cada língua (japonês, chinês, coreano,
    /// cirílico).
    pub packs: &'a [crate::packs::State; 4],
}

/// Pedido da central sobre um dicionário de romanização (índice em
/// `Model::packs`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PackAction {
    Download(usize),
    Remove(usize),
}

/// Pedido da central sobre atualizações.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UpdateAction {
    /// Procurar agora.
    Check,
    /// Baixar e instalar a versão oferecida.
    Install,
}

/// O que mudou depois de um quadro.
#[derive(Debug, Default, Clone, Copy)]
pub struct Outcome {
    /// A configuração mudou: salvar e aplicar.
    pub changed: bool,
    /// O idioma mudou: recarregar os textos.
    pub language: bool,
    /// A janela foi fechada.
    pub closed: bool,
    pub update: Option<UpdateAction>,
    pub pack: Option<PackAction>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Page {
    Widgets,
    Widget(u32),
    /// Editor avançado do desenho de um widget.
    Editor(u32),
    /// Ilha dinâmica: opções próprias; o desenho abre na página do widget.
    Island,
    Lyrics,
    Hotkeys,
    General,
    About,
}

/// Largura da navegação aberta e recolhida, em DIP.
const NAV_OPEN: f32 = 280.0;
const NAV_CLOSED: f32 = 48.0;
/// Abaixo desta largura a navegação começa recolhida.
const NAV_AUTO: f32 = 860.0;
/// Coluna de conteúdo: largura máxima e margens.
const CONTENT_MAX: f32 = 1000.0;
const PAD: f32 = 40.0;

pub struct Settings {
    window: Window,
    surface: Surface,
    styles: Styles,
    theme: Theme,
    /// Preferências do Windows; o tema escolhido em Geral muda só o claro
    /// ou escuro.
    system: Appearance,
    /// Tema do aplicativo aplicado agora (ver `Config::theme`).
    theme_choice: String,
    state: UiState,
    input: Input,
    page: Page,
    /// Escolha do usuário para a navegação (sem escolha: pela largura).
    nav_open: Option<bool>,
    scroll: f32,
    scroll_target: f32,
    content_height: f32,
    logo: Option<Image>,
    /// Primeiro clique em "Remover" de um widget; o segundo confirma.
    confirm_remove: Option<u32>,
    /// Primeiro clique numa ação que pede confirmação (trocar um desenho editado).
    confirm: Option<String>,
    /// Aviso da última importação/exportação.
    notice: Option<String>,
    previews: preview::Previews,
    editor: editor::EditorState,
    needs_frame: bool,
    last: Instant,
}

impl Settings {
    pub fn open(
        graphics: &Graphics,
        strings: &Strings,
        appearance: &Appearance,
    ) -> windows::core::Result<Self> {
        let theme = Theme::new(appearance);
        let window = Window::create(strings.get("window.title"), theme.dark)?;
        window.set_caption(theme.caption());
        let (w, h) = window.client_size();
        let surface = graphics.surface(window.hwnd, w, h, window.dpi())?;
        let mut settings = Self {
            window,
            surface,
            styles: Styles::new(graphics, appearance.text_scale)?,
            theme,
            system: *appearance,
            theme_choice: "system".into(),
            state: UiState::default(),
            input: Input::default(),
            page: Page::Widgets,
            nav_open: None,
            scroll: 0.0,
            scroll_target: 0.0,
            content_height: 0.0,
            logo: None,
            confirm_remove: None,
            confirm: None,
            notice: None,
            previews: preview::Previews::new(graphics)?,
            editor: editor::EditorState::default(),
            needs_frame: true,
            last: Instant::now(),
        };
        settings.state.still = appearance.reduce_motion;
        settings.load_logo(graphics);
        settings.window.show();
        Ok(settings)
    }

    fn load_logo(&mut self, graphics: &Graphics) {
        let bytes: &[u8] = if self.theme.dark {
            include_bytes!("../../../assets/logo-fundo-escuro.png")
        } else {
            include_bytes!("../../../assets/logo-fundo-claro.png")
        };
        self.logo = graphics.image(bytes).ok();
    }

    /// Preferências do Windows mudaram: cores, tamanho do texto, animações.
    pub fn set_appearance(
        &mut self,
        graphics: &Graphics,
        appearance: &Appearance,
    ) -> windows::core::Result<()> {
        self.system = *appearance;
        self.apply_theme(graphics);
        if appearance.text_scale != self.styles.k {
            self.styles = Styles::new(graphics, appearance.text_scale)?;
        }
        self.state.still = appearance.reduce_motion;
        self.invalidate();
        Ok(())
    }

    /// Refaz as cores pelo Windows e pelo tema escolhido em Geral.
    fn apply_theme(&mut self, graphics: &Graphics) {
        let mut a = self.system;
        if a.high_contrast.is_none() {
            match self.theme_choice.as_str() {
                "light" => a.dark = false,
                "dark" => a.dark = true,
                _ => {}
            }
        }
        self.theme = Theme::new(&a);
        self.window.set_dark(self.theme.dark);
        self.window.set_caption(self.theme.caption());
        self.load_logo(graphics);
        self.invalidate();
    }

    /// Traz a janela para a frente.
    pub fn show(&self) {
        self.window.show();
    }

    /// Vai para a aba Geral (onde fica a atualização).
    pub fn show_general(&mut self) {
        self.go(Page::General);
        self.needs_frame = true;
        self.window.show();
    }

    /// Um campo de atalho espera teclas: os atalhos globais ficam suspensos
    /// para as teclas chegarem até ele.
    pub fn listening(&self) -> bool {
        self.state.listening()
    }

    /// Quer desenhar outro quadro (entrada nova ou animação em andamento).
    pub fn wants_frame(&self) -> bool {
        self.needs_frame
    }

    /// Algo mudou por fora (sessões, idioma): redesenhar.
    pub fn invalidate(&mut self) {
        self.needs_frame = true;
    }

    fn go(&mut self, page: Page) {
        if self.page != page {
            self.page = page;
            self.scroll = 0.0;
            self.scroll_target = 0.0;
            self.confirm_remove = None;
            self.confirm = None;
            self.notice = None;
            self.state.close_popup();
        }
        self.needs_frame = true;
    }

    /// Lê a entrada da janela. Devolve `true` se o usuário fechou a janela.
    fn read_events(&mut self) -> windows::core::Result<bool> {
        let scale = 96.0 / self.window.dpi();
        let mut closed = false;
        // Modificadores segurados agora: o campo do atalho mostra enquanto espera.
        self.input.held = if self.state.listening() {
            use windows::Win32::UI::Input::KeyboardAndMouse::{
                GetKeyState, MOD_ALT, MOD_CONTROL, MOD_SHIFT, MOD_WIN, VK_CONTROL, VK_LWIN,
                VK_MENU, VK_RWIN, VK_SHIFT,
            };
            let down = |vk: u16| unsafe { GetKeyState(vk as i32) } < 0;
            [
                (down(VK_CONTROL.0), MOD_CONTROL.0),
                (down(VK_MENU.0), MOD_ALT.0),
                (down(VK_SHIFT.0), MOD_SHIFT.0),
                (down(VK_LWIN.0) || down(VK_RWIN.0), MOD_WIN.0),
            ]
            .iter()
            .filter(|(on, _)| *on)
            .fold(0, |a, (_, m)| a | m)
        } else {
            0
        };
        for event in window::take_events() {
            self.needs_frame = true;
            let at = |x: i32, y: i32| (x as f32 * scale, y as f32 * scale);
            match event {
                Event::Move(x, y) => self.input.mouse = Some(at(x, y)),
                Event::Leave => {
                    if !self.input.down {
                        self.input.mouse = None;
                    }
                }
                Event::Down(x, y) => {
                    self.input.mouse = Some(at(x, y));
                    self.input.pressed = true;
                    self.input.down = true;
                }
                Event::Up(x, y) => {
                    self.input.mouse = Some(at(x, y));
                    self.input.released = true;
                    self.input.down = false;
                }
                Event::Wheel(clicks) => self.input.wheel += clicks,
                Event::Char(c) => self.input.chars.push(c),
                Event::Key {
                    vk,
                    shift,
                    ctrl,
                    alt,
                    win,
                } => {
                    self.input.shift = shift;
                    if !crate::hotkeys::is_modifier(vk) {
                        use windows::Win32::UI::Input::KeyboardAndMouse::{
                            MOD_ALT, MOD_CONTROL, MOD_SHIFT, MOD_WIN,
                        };
                        let mods = [
                            (ctrl, MOD_CONTROL.0),
                            (alt, MOD_ALT.0),
                            (shift, MOD_SHIFT.0),
                            (win, MOD_WIN.0),
                        ]
                        .iter()
                        .filter(|(on, _)| *on)
                        .fold(0, |a, (_, m)| a | m);
                        self.input.combo = Some((mods, vk));
                    }
                    let key = match vk {
                        0x41 if ctrl => Some(Key::SelectAll),
                        0x5A if ctrl && shift => Some(Key::Redo),
                        0x5A if ctrl => Some(Key::Undo),
                        0x59 if ctrl => Some(Key::Redo),
                        0x56 if ctrl => {
                            if let Some(text) = window::clipboard_text(self.window.hwnd) {
                                self.input
                                    .chars
                                    .extend(text.chars().filter(|c| !c.is_control()));
                            }
                            None
                        }
                        0x25 => Some(Key::Left),
                        0x27 => Some(Key::Right),
                        0x2E => Some(Key::Delete),
                        0x09 if shift => Some(Key::BackTab),
                        0x09 => Some(Key::Tab),
                        0x0D => Some(Key::Enter),
                        0x20 => Some(Key::Space),
                        0x1B => Some(Key::Escape),
                        0x26 => Some(Key::Up),
                        0x28 => Some(Key::Down),
                        0x24 => Some(Key::Home),
                        0x23 => Some(Key::End),
                        0x08 => Some(Key::Back),
                        _ => None,
                    };
                    self.input.keys.extend(key);
                }
                Event::Resized => {
                    let (w, h) = self.window.client_size();
                    self.surface.resize(w, h, self.window.dpi())?;
                }
                // Quem relê as preferências é o laço principal (vale também
                // para os widgets): ver `set_appearance`.
                Event::Theme => {}
                Event::Close => closed = true,
                Event::Paint => {}
            }
        }
        Ok(closed)
    }

    /// Lê a entrada e, se preciso, desenha um quadro.
    pub fn step(
        &mut self,
        graphics: &Graphics,
        model: &mut Model,
    ) -> windows::core::Result<Outcome> {
        let mut outcome = Outcome {
            closed: self.read_events()?,
            ..Default::default()
        };
        if outcome.closed || !self.needs_frame {
            self.last = Instant::now();
            return Ok(outcome);
        }
        if model.config.theme != self.theme_choice {
            self.theme_choice = model.config.theme.clone();
            self.apply_theme(graphics);
        }
        let now = Instant::now();
        let dt = (now - self.last).as_secs_f32().min(0.1);
        self.last = now;

        let (pw, ph) = self.surface.size();
        let scale = 96.0 / self.surface.dpi();
        let (w, h) = (pw as f32 * scale, ph as f32 * scale);
        let bounds = Rect::new(0.0, 0.0, w, h);

        let nav_open = self.nav_open.unwrap_or(w >= NAV_AUTO);
        let frame = self.surface.begin(
            graphics,
            self.theme.background.unwrap_or(Color::TRANSPARENT),
        );
        let mut ui = Ui::new(
            &frame,
            &self.theme,
            &self.styles,
            &self.input,
            &mut self.state,
            dt,
        );

        if let Some(b) = self.theme.backdrop {
            paint_backdrop(&ui, b, bounds);
        }

        // Navegação lateral.
        let nav_w = ui.anim(
            id("nav.width"),
            if nav_open { NAV_OPEN } else { NAV_CLOSED },
            0.08,
        );
        let s = model.strings;
        if ui.icon_button(
            id("nav.toggle"),
            Rect::new(4.0, 4.0, 40.0, 36.0),
            icon::MENU,
        ) {
            self.nav_open = Some(!nav_open);
        }
        let item = |i: f32| Rect::new(4.0, 48.0 + i * 40.0, nav_w - 8.0, 36.0);
        let mut target = None;
        let island_id = model.config.island().map(|w| w.id);
        let on_island = match self.page {
            Page::Island => true,
            Page::Widget(w) | Page::Editor(w) => Some(w) == island_id,
            _ => false,
        };
        let on_widgets = !on_island && matches!(self.page, Page::Widgets | Page::Widget(_));
        if ui.nav_item(
            id("nav.widgets"),
            item(0.0),
            icon::TILES,
            s.get("nav.widgets"),
            on_widgets,
        ) {
            target = Some(Page::Widgets);
        }
        if ui.nav_item(
            id("nav.island"),
            item(1.0),
            icon::ISLAND,
            s.get("nav.island"),
            on_island,
        ) {
            target = Some(Page::Island);
        }
        if ui.nav_item(
            id("nav.lyrics"),
            item(2.0),
            icon::LYRICS,
            s.get("section.lyrics"),
            self.page == Page::Lyrics,
        ) {
            target = Some(Page::Lyrics);
        }
        if ui.nav_item(
            id("nav.hotkeys"),
            item(3.0),
            icon::KEYBOARD,
            s.get("nav.hotkeys"),
            self.page == Page::Hotkeys,
        ) {
            target = Some(Page::Hotkeys);
        }
        if ui.nav_item(
            id("nav.general"),
            item(4.0),
            icon::SETTINGS,
            s.get("nav.general"),
            self.page == Page::General,
        ) {
            target = Some(Page::General);
        }
        let about = Rect::new(4.0, h - 44.0, nav_w - 8.0, 36.0);
        if ui.nav_item(
            id("nav.about"),
            about,
            icon::INFO,
            s.get("nav.about"),
            self.page == Page::About,
        ) {
            target = Some(Page::About);
        }

        // Área de conteúdo: painel arredondado sobre o fundo.
        let panel = Rect::new(
            nav_w,
            space::PANEL_TOP,
            w - nav_w - space::PANEL_EDGE,
            h - space::PANEL_TOP - space::PANEL_EDGE,
        );
        ui.frame
            .fill_round_rect(panel, radius::PANEL, self.theme.panel);
        ui.frame.stroke_round_rect(
            ui::inset(panel, 0.5),
            radius::PANEL,
            1.0,
            self.theme.panel_stroke,
        );

        let view = ui::inset(panel, 1.0);
        let col_w = (view.w - 2.0 * PAD).clamp(200.0, CONTENT_MAX);
        let col_x = view.x + PAD;

        // Rolagem: roda do mouse e foco do teclado fora da vista.
        let max_scroll = (self.content_height - view.h).max(0.0);
        if self.input.wheel != 0.0 && !ui.popup_open() {
            self.scroll_target -= self.input.wheel * 100.0;
        }
        self.scroll_target = self.scroll_target.clamp(0.0, max_scroll);
        self.scroll = ui.anim(id("scroll"), self.scroll_target, 0.06);
        // Deslocamento em pixels inteiros da tela: o DirectWrite encaixa o
        // texto no pixel e os cartões não; com deslocamento fracionário o
        // texto parecia pular dentro dos cartões durante a rolagem.
        let px = self.window.dpi() / 96.0;
        let scroll = (self.scroll * px).round() / px;

        ui.frame.push_clip(view);
        ui.set_clip(Some(view));
        self.previews.system_light = !ui.theme.dark;
        let mut page = PageCtx {
            x: col_x,
            w: col_w,
            y: view.y + 24.0 - scroll,
            outcome: &mut outcome,
            confirm_remove: &mut self.confirm_remove,
            target: &mut target,
            confirm: &mut self.confirm,
            notice: &mut self.notice,
            previews: &mut self.previews,
            editor: &mut self.editor,
            graphics,
            hwnd: self.window.hwnd,
            group_end: None,
        };
        match self.page {
            Page::Widgets => page_widgets(&mut ui, &mut page, model),
            Page::Widget(wid) => page_widget(&mut ui, &mut page, model, wid),
            Page::Editor(wid) => editor::page_editor(&mut ui, &mut page, model, wid),
            Page::Island => page_island(&mut ui, &mut page, model),
            Page::Lyrics => page_lyrics(&mut ui, &mut page, model),
            Page::Hotkeys => page_hotkeys(&mut ui, &mut page, model),
            Page::General => page_general(&mut ui, &mut page, model),
            Page::About => page_about(&mut ui, &mut page, model, self.logo.as_ref()),
        }
        let bottom = page.y + scroll;
        ui.set_clip(None);
        ui.frame.pop_clip();
        self.content_height = bottom - view.y + 32.0;

        // Voltar à lista (fora de um campo de texto, onde essas teclas editam).
        if !ui.editing() && (ui.key(Key::Back) || ui.key(Key::Escape)) {
            match self.page {
                Page::Widget(wid) => target = Some(parent_page(model.config, wid)),
                Page::Editor(wid) => target = Some(Page::Widget(wid)),
                _ => {}
            }
        }
        let animating = ui.finish(bounds);
        frame.present()?;

        // Controle focado pelo teclado fora da vista: rolar até ele.
        if let Some(r) = self.state.focus_rect.filter(|_| self.state.scroll_to_focus) {
            self.state.scroll_to_focus = false;
            if r.y < view.y {
                self.scroll_target -= view.y - r.y + 16.0;
            } else if r.bottom() > view.bottom() {
                self.scroll_target += r.bottom() - view.bottom() + 16.0;
            }
        }
        self.input.next_frame();
        self.needs_frame = animating || (self.scroll - self.scroll_target).abs() > 0.5;
        if let Some(p) = target {
            self.go(p);
        }
        if outcome.language {
            self.window.set_title(
                Strings::new(Lang::resolve(model.config.language.as_deref())).get("window.title"),
            );
        }
        Ok(outcome)
    }
}

/// Estado da página sendo descrita: posição vertical e o que ela mudou.
struct PageCtx<'a> {
    x: f32,
    w: f32,
    y: f32,
    outcome: &'a mut Outcome,
    confirm_remove: &'a mut Option<u32>,
    target: &'a mut Option<Page>,
    confirm: &'a mut Option<String>,
    notice: &'a mut Option<String>,
    previews: &'a mut preview::Previews,
    editor: &'a mut editor::EditorState,
    graphics: &'a Graphics,
    /// Janela da central (dona das caixas de diálogo).
    hwnd: windows::Win32::Foundation::HWND,
    /// Onde terminou o último cartão de opção: o próximo, se começar ali,
    /// entra no mesmo bloco.
    group_end: Option<f32>,
}

impl PageCtx<'_> {
    fn changed(&mut self) {
        self.outcome.changed = true;
    }
}

/// Página de onde se chega a um widget: a lista ou a aba da ilha.
fn parent_page(config: &sonivitra_storage::Config, wid: u32) -> Page {
    if config
        .widgets
        .iter()
        .any(|w| w.id == wid && w.placement.on_island())
    {
        Page::Island
    } else {
        Page::Widgets
    }
}

/// Fundo da janela: base com um brilho violeta em cima à esquerda e outro,
/// mais fraco, embaixo à esquerda.
fn paint_backdrop(ui: &Ui, b: Backdrop, r: Rect) {
    ui.frame.fill_rect(r, b.base);
    let clear = |c: Color| c.with_alpha(0.0);
    ui.frame.fill_radial(
        r,
        (0.0, 0.0),
        (r.w * 0.55, r.h * 0.8),
        &[(0.0, b.glow), (1.0, clear(b.glow))],
    );
    ui.frame.fill_radial(
        r,
        (0.0, r.h),
        (r.w * 0.35, r.h * 0.55),
        &[(0.0, b.low_glow), (1.0, clear(b.low_glow))],
    );
}
