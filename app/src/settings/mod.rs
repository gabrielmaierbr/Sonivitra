//! Central de configurações: widgets, opções gerais e informações do programa.
//!
//! Abre pela bandeja e é destruída ao fechar (não ocupa memória enquanto não
//! está aberta). As mudanças valem na hora: a central altera a configuração e
//! o laço principal salva e aplica aos widgets.

mod chrome;
mod editor;
mod files;
mod import;
mod modules;
mod pages;
mod preview;
mod saved;
mod style;
mod ui;
mod window;

use std::path::Path;
use std::time::Instant;

use sonivitra_platform::appearance::Appearance;
use sonivitra_render::{Color, Graphics, Image, Rect, Surface};
use sonivitra_storage::Config;

use crate::i18n::{Lang, Strings};
use modules::hero;
use pages::{
    about::page_about, donate::page_donate, extras::page_extras, general::page_general,
    hotkeys::page_hotkeys, island::page_island, lyrics::page_lyrics, widget::page_widget,
    widgets::page_widgets,
};
use ui::{Input, Key, Styles, Theme, Ui, UiState, id, radius, space};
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
    /// Mostrar o lembrete de água agora, para ver como fica.
    pub remind: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Page {
    Widgets,
    Widget(u32),
    /// Uma parte das opções de um widget (Música, Lugar, Estilo...).
    Part(u32, Part),
    /// Editor avançado do desenho de um widget.
    Editor(u32),
    /// Estilos prontos de um widget, ou (com `true`) do jeito recolhido de
    /// uma ilha.
    Styles(u32, bool),
    /// Ilha dinâmica: opções próprias; o desenho abre na página do widget.
    Island,
    /// Uma ilha, aberta da lista.
    IslandOne(u32),
    /// Integração OBS: as janelas que o OBS captura.
    Obs,
    /// Uma janela para o OBS, aberta da lista.
    ObsOne(u32),
    Lyrics,
    Hotkeys,
    Extras,
    /// Lembrete para beber água, aberto de Extras.
    Water,
    General,
    Donate,
    About,
}

impl Page {
    /// O widget de que a página trata.
    fn widget(self) -> Option<u32> {
        match self {
            Page::Widget(w) | Page::IslandOne(w) | Page::ObsOne(w) | Page::Editor(w) => Some(w),
            Page::Part(w, _) | Page::Styles(w, _) => Some(w),
            _ => None,
        }
    }

    /// Quão fundo a página fica (as seções da navegação são 0): diz para que
    /// lado a troca de página anda.
    fn depth(self) -> i32 {
        match self {
            Page::Widget(_) | Page::IslandOne(_) | Page::ObsOne(_) | Page::Water => 1,
            Page::Part(_, part) if part.parent().is_some() => 3,
            Page::Part(..) => 2,
            Page::Editor(_) | Page::Styles(..) => 3,
            _ => 0,
        }
    }
}

/// Largura da navegação aberta e recolhida, em DIP.
const NAV_OPEN: f32 = 256.0;
const NAV_CLOSED: f32 = 68.0;
/// Abaixo desta largura a navegação começa recolhida.
const NAV_AUTO: f32 = 860.0;
/// Coluna de conteúdo: largura máxima e margens.
const CONTENT_MAX: f32 = 1000.0;
const PAD: f32 = 40.0;
/// Coluna da prévia ao lado das opções: largura, espaço até as opções e a
/// largura útil mínima para usá-la.
const SIDE_W: f32 = 380.0;
const SIDE_W_MAX: f32 = 640.0;
const SIDE_GAP: f32 = 24.0;
const SIDE_MIN: f32 = 1160.0;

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
    /// Ilha mostrada na aba Ilha dinâmica (sem escolha: a primeira).
    island: Option<u32>,
    /// Primeiro clique numa ação que pede confirmação (trocar um desenho editado).
    confirm: Option<String>,
    /// Aviso da última importação/exportação.
    notice: Option<String>,
    /// Estilo importado esperando o usuário aplicar (aparece na prévia).
    pending: Option<import::Pending>,
    previews: preview::Previews,
    editor: editor::EditorState,
    needs_frame: bool,
    last: Instant,
    /// Botões da janela: sob o mouse e apertado.
    caption: window::CaptionState,
    /// A prévia da página fica presa no alto ao rolar.
    hero_pinned: bool,
    /// Troca de página em andamento (0 = acabou de trocar, 1 = parada) e
    /// para que lado o conteúdo entra (+1 mais fundo, -1 voltando).
    turn: f32,
    turn_dir: f32,
    /// O botão lateral do mouse pediu para voltar ou para avançar.
    mouse_back: bool,
    mouse_forward: bool,
    /// Páginas de onde se voltou, da mais antiga à última: o avançar
    /// retorna a elas.
    forward: Vec<Page>,
    /// Altura que a prévia presa cobre no alto da vista (do quadro
    /// anterior): as opções embaixo dela não recebem o mouse.
    hero_band: f32,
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
            island: None,
            confirm: None,
            notice: None,
            pending: None,
            previews: preview::Previews::new(graphics)?,
            editor: editor::EditorState::default(),
            needs_frame: true,
            last: Instant::now(),
            caption: window::CaptionState::default(),
            hero_pinned: true,
            turn: 1.0,
            turn_dir: 0.0,
            mouse_back: false,
            mouse_forward: false,
            forward: Vec::new(),
            hero_band: 0.0,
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

    /// Cor nova do papel de parede (as prévias que a usam mudam).
    pub fn set_wallpaper(&mut self, color: Option<sonivitra_widgets::palette::Rgb>) {
        self.system.wallpaper = color;
        self.invalidate();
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

    /// Vai para a aba Sobre (onde fica a atualização).
    pub fn show_updates(&mut self) {
        self.go(Page::About);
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

    /// Vai para a página anterior, guardando esta para o avançar.
    fn go_back(&mut self, page: Page) {
        let mut forward = std::mem::take(&mut self.forward);
        forward.push(self.page);
        self.go(page);
        self.forward = forward;
    }

    /// Retorna à página de antes do último voltar; as de um widget removido
    /// ficam para trás.
    fn go_forward(&mut self, config: &sonivitra_storage::Config) {
        let mut forward = std::mem::take(&mut self.forward);
        while let Some(page) = forward.pop() {
            if page
                .widget()
                .is_none_or(|wid| config.widgets.iter().any(|w| w.id == wid))
            {
                self.go(page);
                break;
            }
        }
        self.forward = forward;
    }

    fn go(&mut self, page: Page) {
        if self.page != page {
            self.forward.clear();
            self.turn = 0.0;
            self.turn_dir = (page.depth() - self.page.depth()).signum() as f32;
            self.page = page;
            self.previews.forget_thumbs();
            self.scroll = 0.0;
            self.scroll_target = 0.0;
            self.confirm_remove = None;
            self.confirm = None;
            self.notice = None;
            self.pending = None;
            self.state.close_popup();
        }
        self.needs_frame = true;
    }

    /// Lê a entrada da janela. Devolve `true` se o usuário fechou a janela.
    fn read_events(&mut self) -> windows::core::Result<bool> {
        let scale = 96.0 / self.window.dpi();
        let mut closed = false;
        self.input.ctrl = unsafe {
            windows::Win32::UI::Input::KeyboardAndMouse::GetKeyState(
                windows::Win32::UI::Input::KeyboardAndMouse::VK_CONTROL.0 as i32,
            )
        } < 0;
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
                Event::Back => {
                    self.mouse_back = true;
                    self.needs_frame = true;
                }
                Event::Forward => {
                    self.mouse_forward = true;
                    self.needs_frame = true;
                }
                Event::Caption(state) => {
                    self.caption = state;
                    // Sobre os botões da janela, o mouse saiu da página.
                    if state.hover.is_some() && !self.input.down {
                        self.input.mouse = None;
                    }
                }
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
        let still = self.state.still;
        let mut ui = Ui::new(
            &frame,
            &self.theme,
            &self.styles,
            &self.input,
            &mut self.state,
            dt,
        );

        if let Some(b) = self.theme.backdrop {
            chrome::paint_backdrop(&ui, b, bounds);
        }

        // Navegação lateral.
        let nav_w = ui.anim(
            id("nav.width"),
            if nav_open { NAV_OPEN } else { NAV_CLOSED },
            0.08,
        );
        let nav = chrome::paint_nav(&mut ui, model, self.page, self.logo.as_ref(), nav_w, h);
        if nav.toggle {
            self.nav_open = Some(!nav_open);
        }
        let mut target = nav.target;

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
        // Páginas com prévia grande: numa janela larga ela vai numa coluna
        // fixa à direita; senão, no alto da página.
        let has_hero = matches!(
            self.page,
            Page::Widget(_) | Page::Part(..) | Page::IslandOne(_) | Page::ObsOne(_)
        );
        let hero_side = has_hero && view.w - 2.0 * PAD >= SIDE_MIN;
        // A coluna da prévia cresce com a janela (as opções param em
        // `CONTENT_MAX`).
        let side_w = (view.w - 2.0 * PAD - SIDE_GAP - CONTENT_MAX).clamp(SIDE_W, SIDE_W_MAX);
        let col_w = if hero_side {
            (view.w - 2.0 * PAD - side_w - SIDE_GAP).min(CONTENT_MAX)
        } else {
            (view.w - 2.0 * PAD).clamp(200.0, CONTENT_MAX)
        };
        // Numa janela larga, o conteúdo (com a prévia ao lado) fica no meio
        // do espaço à direita da navegação, não preso à esquerda.
        let used = col_w + if hero_side { SIDE_GAP + side_w } else { 0.0 };
        let col_x = view.x + PAD + ((view.w - 2.0 * PAD - used) / 2.0).max(0.0).round();
        if !has_hero || hero_side || !self.hero_pinned {
            self.hero_band = 0.0;
        }
        // As opções que passam por baixo da prévia presa não recebem o mouse.
        let page_view = Rect::new(
            view.x,
            view.y + self.hero_band,
            view.w,
            (view.h - self.hero_band).max(0.0),
        );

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

        // Troca de página: o conteúdo novo entra deslizando um pouco (da
        // direita indo mais fundo, da esquerda voltando, de baixo entre as
        // seções) e aparecendo.
        self.turn = if still {
            1.0
        } else {
            (self.turn + dt / 0.24).min(1.0)
        };
        let ease = 1.0 - (1.0 - self.turn).powi(3);
        let slide = ((1.0 - ease) * 32.0 * px).round() / px;
        let (turn_dx, turn_dy) = if self.turn_dir == 0.0 {
            (0.0, slide * 0.4)
        } else {
            (slide * self.turn_dir, 0.0)
        };
        let fading = self.turn < 1.0;
        let col_x = col_x + turn_dx;

        ui.frame.push_clip(page_view);
        ui.set_clip(Some(page_view));
        if fading {
            ui.frame.push_fade(ease);
        }
        self.previews.system_light = !ui.theme.dark;
        // A página de um widget mostra a do monitor em que ele fica.
        let monitor = self
            .page
            .widget()
            .and_then(|wid| model.config.widgets.iter().find(|w| w.id == wid))
            .and_then(|w| w.placement.monitor.as_deref());
        self.previews.wallpaper = match monitor {
            Some(m) => crate::wallpaper::of(Some(m)),
            None => self.system.wallpaper,
        };
        self.previews.bar_light = !self.system.taskbar_dark;
        let mut page = PageCtx {
            x: col_x,
            w: col_w,
            y: view.y + 24.0 - scroll + turn_dy,
            outcome: &mut outcome,
            confirm_remove: &mut self.confirm_remove,
            island: &mut self.island,
            target: &mut target,
            confirm: &mut self.confirm,
            notice: &mut self.notice,
            pending: &mut self.pending,
            previews: &mut self.previews,
            editor: &mut self.editor,
            graphics,
            hwnd: self.window.hwnd,
            group_end: None,
            hero: None,
            hero_side,
        };
        match self.page {
            Page::Widgets => page_widgets(&mut ui, &mut page, model),
            Page::Widget(wid) => page_widget(&mut ui, &mut page, model, wid),
            Page::Part(wid, part) => pages::widget::page_part(&mut ui, &mut page, model, wid, part),
            Page::Editor(wid) => editor::page_editor(&mut ui, &mut page, model, wid),
            Page::Styles(wid, look) => {
                pages::styles::page_styles(&mut ui, &mut page, model, wid, look)
            }
            Page::Island => page_island(&mut ui, &mut page, model),
            Page::IslandOne(wid) => pages::island::page_island_one(&mut ui, &mut page, model, wid),
            Page::Obs => pages::obs::page_obs(&mut ui, &mut page, model),
            Page::ObsOne(wid) => pages::obs::page_obs_one(&mut ui, &mut page, model, wid),
            Page::Lyrics => page_lyrics(&mut ui, &mut page, model),
            Page::Hotkeys => page_hotkeys(&mut ui, &mut page, model),
            Page::Extras => page_extras(&mut ui, &mut page, model),
            Page::Water => pages::extras::page_water(&mut ui, &mut page, model),
            Page::Donate => page_donate(&mut ui, &mut page, model),
            Page::General => page_general(&mut ui, &mut page, model),
            Page::About => page_about(&mut ui, &mut page, model, self.logo.as_ref()),
        }
        let bottom = page.y + scroll - turn_dy;
        let hero = page.hero.take();
        if fading {
            ui.frame.pop_fade();
        }
        ui.set_clip(None);
        ui.frame.pop_clip();
        self.content_height = bottom - view.y + 32.0;

        // Prévia grande: ao lado, no lugar dela na página ou presa no alto.
        if let Some(hero) = hero {
            ui.frame.push_clip(view);
            ui.set_clip(Some(view));
            if fading {
                ui.frame.push_fade(ease);
            }
            let top_gap = 8.0;
            let rect = if hero_side {
                let side_x = col_x + col_w + SIDE_GAP;
                Rect::new(side_x, view.y + 24.0 + turn_dy, side_w, side_w * 0.8)
            } else if self.hero_pinned && hero.top < view.y + top_gap {
                // Presa: encolhe conforme a página sobe, até a faixa mínima;
                // um fundo da cor do painel esconde as opções embaixo.
                let top = view.y + top_gap;
                let h = (hero.top + hero.h - top).max(hero::COMPACT_H);
                let band = top + h + 10.0 - view.y;
                // Cantos de cima arredondados como os do painel.
                let cover = Rect::new(view.x, view.y, view.w, band);
                ui.frame.push_clip(cover);
                ui.frame.fill_round_rect(
                    Rect::new(view.x, view.y, view.w, band + 2.0 * radius::PANEL),
                    radius::PANEL - 1.0,
                    self.theme.panel,
                );
                ui.frame.pop_clip();
                let shade = self.theme.panel_stroke;
                ui.frame.fill_linear(
                    Rect::new(view.x, view.y + band, view.w, 10.0),
                    0.0,
                    (0.0, view.y + band),
                    (0.0, view.y + band + 10.0),
                    &[(0.0, shade.with_alpha(0.9)), (1.0, shade.with_alpha(0.0))],
                );
                self.hero_band = band;
                Rect::new(col_x, top, col_w, h)
            } else {
                self.hero_band = 0.0;
                Rect::new(col_x, hero.top, col_w, hero.h)
            };
            hero::paint_hero(
                &mut ui,
                &mut self.previews,
                graphics,
                model,
                &hero.config,
                hero.open,
                rect,
            );
            if !hero_side && hero::pin_button(&mut ui, rect, self.hero_pinned) {
                self.hero_pinned = !self.hero_pinned;
            }
            if fading {
                ui.frame.pop_fade();
            }
            ui.set_clip(None);
            ui.frame.pop_clip();
        } else {
            self.hero_band = 0.0;
        }

        // Voltar à lista (fora de um campo de texto, onde essas teclas editam).
        let mouse_back = std::mem::take(&mut self.mouse_back);
        let above = match self.page {
            Page::Widget(wid) => Some(parent_page(model.config, wid)),
            Page::Part(wid, part) => Some(part.back(model.config, wid)),
            Page::IslandOne(_) => Some(Page::Island),
            Page::ObsOne(_) => Some(Page::Obs),
            Page::Water => Some(Page::Extras),
            Page::Editor(wid) => Some(self.editor.back_to(wid)),
            Page::Styles(wid, look) => Some(pages::styles::styles_back(model.config, wid, look)),
            _ => None,
        };
        if mouse_back || (!ui.editing() && (ui.key(Key::Back) || ui.key(Key::Escape))) {
            target = above.or(target);
        }
        let mouse_forward = std::mem::take(&mut self.mouse_forward);
        chrome::paint_caption(&ui, self.caption, self.window.maximized(), w);
        let animating = ui.finish(bounds);
        frame.present()?;

        // Controle focado pelo teclado fora da vista: rolar até ele.
        if let Some(r) = self.state.focus_rect.filter(|_| self.state.scroll_to_focus) {
            self.state.scroll_to_focus = false;
            if r.y < page_view.y {
                self.scroll_target -= page_view.y - r.y + 16.0;
            } else if r.bottom() > view.bottom() {
                self.scroll_target += r.bottom() - view.bottom() + 16.0;
            }
        }
        self.input.next_frame();
        self.needs_frame = animating || fading || (self.scroll - self.scroll_target).abs() > 0.5;
        match target {
            // Pelo nome no alto da página também se volta.
            Some(p) if above == Some(p) => self.go_back(p),
            Some(p) => self.go(p),
            None if mouse_forward => self.go_forward(model.config),
            None => {}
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
    /// Ilha mostrada na aba Ilha dinâmica.
    island: &'a mut Option<u32>,
    target: &'a mut Option<Page>,
    confirm: &'a mut Option<String>,
    notice: &'a mut Option<String>,
    pending: &'a mut Option<import::Pending>,
    previews: &'a mut preview::Previews,
    editor: &'a mut editor::EditorState,
    graphics: &'a Graphics,
    /// Janela da central (dona das caixas de diálogo).
    hwnd: windows::Win32::Foundation::HWND,
    /// Onde terminou o último cartão de opção: o próximo, se começar ali,
    /// entra no mesmo bloco.
    group_end: Option<f32>,
    /// Prévia grande pedida pela página (a central desenha depois).
    hero: Option<modules::hero::Hero>,
    /// A prévia vai numa coluna ao lado (janela larga): a página não
    /// reserva lugar para ela.
    hero_side: bool,
}

impl PageCtx<'_> {
    fn changed(&mut self) {
        self.outcome.changed = true;
    }
}

/// Página de onde se chega a um widget: a lista ou a aba da ilha.
/// As partes da página de um widget: as quatro da página dele e os
/// componentes do estilo.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Part {
    Music,
    Place,
    Style,
    Behavior,
    Cover,
    Text,
    Spectrum,
    Picture,
    AppIcon,
    Background,
    Colors,
    Buttons,
    /// A ilha recolhida (linha, notch ou bolha).
    IslandCollapsed,
    /// As partes da recolhida.
    IslandPlace,
    IslandCover,
    IslandSpectrum,
    IslandAppIcon,
    IslandPicture,
    IslandLyrics,
    IslandColors,
    /// Abrir, fechar e quando a ilha some.
    IslandBehavior,
}

impl Part {
    /// Os componentes do estilo, na ordem da página Estilo.
    pub(crate) const COMPONENTS: [Part; 8] = [
        Part::Cover,
        Part::Text,
        Part::Spectrum,
        Part::Picture,
        Part::AppIcon,
        Part::Background,
        Part::Colors,
        Part::Buttons,
    ];

    /// Um componente fica dentro de Estilo.
    pub(crate) fn in_style(self) -> bool {
        Self::COMPONENTS.contains(&self)
    }

    /// Uma parte fica dentro de Recolhida.
    pub(crate) fn in_collapsed(self) -> bool {
        matches!(
            self,
            Part::IslandPlace
                | Part::IslandCover
                | Part::IslandSpectrum
                | Part::IslandAppIcon
                | Part::IslandPicture
                | Part::IslandLyrics
                | Part::IslandColors
        )
    }

    /// A página de parte acima desta, se há.
    pub(crate) fn parent(self) -> Option<Part> {
        if self.in_style() {
            Some(Part::Style)
        } else if self.in_collapsed() {
            Some(Part::IslandCollapsed)
        } else {
            None
        }
    }

    /// Para onde voltar: os componentes para Estilo (ou Aberta), as
    /// partes da recolhida para ela, o resto para a página do widget ou da ilha.
    fn back(self, config: &sonivitra_storage::Config, wid: u32) -> Page {
        if let Some(parent) = self.parent() {
            Page::Part(wid, parent)
        } else {
            match parent_page(config, wid) {
                Page::Widgets => Page::Widget(wid),
                home => home,
            }
        }
    }

    /// Chave do título; numa ilha, Estilo é "Aberta".
    pub(crate) fn title_key_in(self, island: bool) -> &'static str {
        match self {
            Part::Style if island => "island.tab.opened",
            _ => self.title_key(),
        }
    }

    /// Chave do título.
    pub(crate) fn title_key(self) -> &'static str {
        match self {
            Part::IslandCollapsed => "island.tab.collapsed",
            Part::IslandBehavior => "island.tab.behavior",
            Part::IslandPlace => "island.place",
            Part::IslandCover => "section.cover",
            Part::IslandSpectrum => "section.spectrum",
            Part::IslandAppIcon | Part::AppIcon => "part.app_icon",
            Part::IslandLyrics => "section.lyrics",
            Part::IslandColors => "section.colors",
            Part::Music => "section.source",
            Part::Place => "section.place",
            Part::Style => "section.style",
            Part::Behavior => "island.tab.behavior",
            Part::Cover => "section.cover",
            Part::Text => "section.text",
            Part::Spectrum => "section.spectrum",
            Part::Picture | Part::IslandPicture => "section.picture",
            Part::Background => "section.background",
            Part::Colors => "section.colors",
            Part::Buttons => "section.controls",
        }
    }

    pub(crate) fn glyph(self) -> &'static str {
        use ui::icon;
        match self {
            Part::Music => icon::MUSIC,
            Part::Place => icon::LOCATION,
            Part::Style => icon::COLOR,
            Part::Behavior => icon::SETTINGS,
            Part::Cover => icon::ALBUM,
            Part::Text => icon::FONT,
            Part::Spectrum => icon::BARS,
            Part::Picture | Part::IslandPicture => icon::PICTURE,
            Part::Background => icon::PERSONALIZE,
            Part::Colors => icon::THEME,
            Part::Buttons => icon::PLAY,
            Part::IslandCollapsed => icon::ISLAND,
            Part::IslandBehavior => icon::SETTINGS,
            Part::IslandPlace => icon::LOCATION,
            Part::IslandCover => icon::ALBUM,
            Part::IslandSpectrum => icon::BARS,
            Part::IslandAppIcon | Part::AppIcon => icon::APPS,
            Part::IslandLyrics => icon::LYRICS,
            Part::IslandColors => icon::THEME,
        }
    }
}

/// A lista (ou a página da ilha ou da janela do OBS) acima de um widget.
fn parent_page(config: &sonivitra_storage::Config, wid: u32) -> Page {
    match config.widgets.iter().find(|w| w.id == wid) {
        Some(w) if w.placement.on_island() => Page::IslandOne(wid),
        Some(w) if w.placement.on_obs() => Page::ObsOne(wid),
        _ => Page::Widgets,
    }
}
