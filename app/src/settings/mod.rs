//! Central de configurações: widgets, opções gerais e informações do programa.
//!
//! Abre pela bandeja e é destruída ao fechar (não ocupa memória enquanto não
//! está aberta). As mudanças valem na hora: a central altera a configuração e
//! o laço principal salva e aplica aos widgets.

mod editor;
mod files;
mod preview;
mod style;
mod ui;
mod window;

use std::path::Path;
use std::time::Instant;

use sonivitra_platform::appearance::Appearance;
use sonivitra_platform::monitor::Anchor;
use sonivitra_render::{Color, Graphics, Image, Rect, Surface};
use sonivitra_storage::{Config, Source as SourceConfig, WidgetConfig};

use crate::i18n::{Lang, Strings};
use ui::{Input, Key, Response, Styles, Theme, Ui, UiState, icon, id};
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

/// Nome curto de um aplicativo: `Spotify.exe` → `Spotify`;
/// `AppleInc.AppleMusicWin_xxx!App` → `AppleMusicWin`.
pub fn app_label(app_id: &str) -> String {
    let base = app_id.split('!').next().unwrap_or(app_id);
    let base = if app_id.contains('!') {
        let family = base.split('_').next().unwrap_or(base);
        family.rsplit('.').next().unwrap_or(family)
    } else {
        base
    };
    let base = base
        .strip_suffix(".exe")
        .or_else(|| base.strip_suffix(".EXE"))
        .unwrap_or(base);
    base.to_string()
}

impl Settings {
    pub fn open(
        graphics: &Graphics,
        strings: &Strings,
        appearance: &Appearance,
    ) -> windows::core::Result<Self> {
        let theme = Theme::new(appearance);
        let window = Window::create(strings.get("window.title"), theme.dark)?;
        let (w, h) = window.client_size();
        let surface = graphics.surface(window.hwnd, w, h, window.dpi())?;
        let mut settings = Self {
            window,
            surface,
            styles: Styles::new(graphics, appearance.text_scale)?,
            theme,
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
        self.theme = Theme::new(appearance);
        self.window.set_dark(self.theme.dark);
        self.load_logo(graphics);
        if appearance.text_scale != self.styles.k {
            self.styles = Styles::new(graphics, appearance.text_scale)?;
        }
        self.state.still = appearance.reduce_motion;
        self.invalidate();
        Ok(())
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

        // Área de conteúdo: camada com o canto superior esquerdo arredondado.
        let layer = Rect::new(nav_w, 0.0, w - nav_w + 16.0, h + 16.0);
        let (fill, stroke) = (self.theme.layer, self.theme.layer_stroke);
        ui.frame.fill_round_rect(layer, 8.0, fill);
        ui.frame
            .stroke_round_rect(ui::inset(layer, 0.5), 8.0, 1.0, stroke);

        let view = Rect::new(nav_w + 1.0, 1.0, w - nav_w - 1.0, h - 1.0);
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
}

impl PageCtx<'_> {
    fn changed(&mut self) {
        self.outcome.changed = true;
    }
}

fn page_title(ui: &mut Ui, p: &mut PageCtx, title: &str) {
    ui.text(
        title,
        &ui.st.title,
        Rect::new(p.x, p.y, p.w, 40.0 * ui.st.k),
        ui.theme.text,
    );
    p.y += 24.0 + 40.0 * ui.st.k;
}

fn section(ui: &mut Ui, p: &mut PageCtx, title: &str) {
    p.y += 8.0;
    ui.text(
        title,
        &ui.st.body_strong,
        Rect::new(p.x, p.y, p.w, 20.0 * ui.st.k),
        ui.theme.text,
    );
    p.y += 10.0 + 20.0 * ui.st.k;
}

/// Altura de um cartão de opção e largura do texto, conforme a descrição.
fn card_height(ui: &Ui, w: f32, desc: &str, control_w: f32) -> (f32, f32) {
    let text_w = (w - 56.0 - control_w - 32.0).max(120.0);
    let desc_h = if desc.is_empty() {
        0.0
    } else {
        ui.st.caption_wrap.measure(desc, text_w).1
    };
    ((20.0 * ui.st.k + desc_h + 26.0).max(68.0), text_w)
}

/// Ícone, título e descrição de um cartão, centralizados na altura de `rect`.
fn card_text(ui: &Ui, rect: Rect, glyph: &str, title: &str, desc: &str, text_w: f32) {
    let desc_h = if desc.is_empty() {
        0.0
    } else {
        ui.st.caption_wrap.measure(desc, text_w).1
    };
    let text_x = rect.x + 56.0;
    ui.text(
        glyph,
        &ui.st.icon,
        Rect::new(rect.x + 16.0, rect.y, 24.0, rect.h),
        ui.theme.text,
    );
    let line = 20.0 * ui.st.k;
    let top = rect.y + (rect.h - line - desc_h) / 2.0;
    ui.text(
        title,
        &ui.st.body,
        Rect::new(text_x, top, text_w, line),
        ui.theme.text,
    );
    if !desc.is_empty() {
        ui.text(
            desc,
            &ui.st.caption_wrap,
            Rect::new(text_x, top + line, text_w, desc_h + 2.0),
            ui.theme.text2,
        );
    }
}

/// Cartão de uma opção: ícone, título e descrição à esquerda; devolve o
/// retângulo do cartão e a área do controle à direita (largura `control_w`).
fn setting_card(
    ui: &mut Ui,
    p: &mut PageCtx,
    glyph: &str,
    title: &str,
    desc: &str,
    control_w: f32,
) -> (Rect, Rect) {
    let (h, text_w) = card_height(ui, p.w, desc, control_w);
    let card = Rect::new(p.x, p.y, p.w, h);
    ui.card(card);
    card_text(ui, card, glyph, title, desc, text_w);
    p.y += h + 4.0;
    let control = Rect::new(card.right() - 16.0 - control_w, card.y, control_w, h);
    (card, control)
}

/// Velocidade das animações (a mesma em Geral e na aba da ilha).
fn animation_speed_setting(ui: &mut Ui, p: &mut PageCtx, model: &mut Model) {
    let s = model.strings;
    let v = model.config.animation_speed();
    if let Some(v) = number_setting(
        ui,
        p,
        "animation_speed",
        icon::SYNC,
        s.get("animation_speed"),
        &format!("{v:.2}×"),
        v,
        sonivitra_storage::ANIMATION_SPEED,
        0.25,
    ) {
        model.config.animation_speed = v;
        p.changed();
    }
}

/// Lugar da ilha na tela: um monitor desenhado com os lugares possíveis nas
/// bordas e nos cantos, para clicar no que quiser; devolve o escolhido.
fn position_picker(
    ui: &mut Ui,
    p: &mut PageCtx,
    s: &Strings,
    current: &str,
) -> Option<&'static str> {
    let (mw, mh) = (264.0, 156.0);
    let head = 60.0;
    let card = Rect::new(p.x, p.y, p.w, head + mh + 52.0);
    ui.card(card);
    card_text(
        ui,
        Rect::new(card.x, card.y, card.w, head),
        icon::LOCATION,
        s.get("island.position.title"),
        "",
        card.w - 72.0,
    );
    p.y += card.h + 4.0;
    let t = ui.theme;
    let screen = Rect::new(card.x + (card.w - mw) / 2.0, card.y + head, mw, mh);
    ui.frame.fill_round_rect(screen, 8.0, t.control);
    ui.frame
        .stroke_round_rect(ui::inset(screen, 0.5), 8.0, 2.0, t.control_stroke);
    // Pé do monitor.
    let stand = Rect::new(screen.x + mw / 2.0 - 24.0, screen.bottom() + 4.0, 48.0, 5.0);
    ui.frame.fill_round_rect(stand, 2.5, t.control_stroke);
    // Cada lugar: o desenho (marca na borda) e a área de clique, maior.
    let (e, long, corner) = (7.0, 52.0, 20.0);
    let (l, r, top, bot) = (
        screen.x + e,
        screen.right() - e,
        screen.y + e,
        screen.bottom() - e,
    );
    let (cx, cy) = (screen.x + mw / 2.0, screen.y + mh / 2.0);
    let spot = |name: &str| -> Rect {
        match name {
            "top" => Rect::new(cx - long / 2.0, top, long, 8.0),
            "bottom" => Rect::new(cx - long / 2.0, bot - 8.0, long, 8.0),
            "left" => Rect::new(l, cy - long / 2.0, 8.0, long),
            "right" => Rect::new(r - 8.0, cy - long / 2.0, 8.0, long),
            "top_left" => Rect::new(l, top, corner, 8.0),
            "top_right" => Rect::new(r - corner, top, corner, 8.0),
            "bottom_left" => Rect::new(l, bot - 8.0, corner, 8.0),
            _ => Rect::new(r - corner, bot - 8.0, corner, 8.0),
        }
    };
    let mut picked = None;
    let mut hovered_name = None;
    for name in sonivitra_storage::ISLAND_POSITIONS {
        let mark = spot(name);
        let hit = Rect::new(mark.x - 10.0, mark.y - 10.0, mark.w + 20.0, mark.h + 20.0);
        let resp = ui.interact(id(&format!("island.position.{name}")), hit, true);
        let on = name == current;
        let color = if on {
            t.accent
        } else if resp.hovered {
            t.text2
        } else {
            t.text2.with_alpha(t.text2.a * 0.35)
        };
        ui.frame.fill_round_rect(mark, 4.0, color);
        ui.focus_ring(resp, mark, 4.0);
        if resp.hovered || resp.focused {
            hovered_name = Some(name);
        }
        if resp.clicked && !on {
            picked = Some(name);
        }
    }
    // O nome do lugar (o sob o mouse, ou o escolhido).
    let key = format!("island.position.{}", hovered_name.unwrap_or(current));
    let label = s.get(&key);
    ui.text(
        label,
        &ui.st.caption_center,
        Rect::new(card.x, stand.bottom() + 8.0, card.w, 24.0),
        if hovered_name.is_some_and(|n| n != current) {
            t.text2
        } else {
            t.text
        },
    );
    picked
}

/// Opção com caixa de combinação; devolve a nova escolha.
#[allow(clippy::too_many_arguments)]
fn combo_setting(
    ui: &mut Ui,
    p: &mut PageCtx,
    key: &str,
    glyph: &str,
    title: &str,
    desc: &str,
    options: &[String],
    selected: usize,
) -> Option<usize> {
    let widest = options
        .iter()
        .map(|o| ui.st.body.measure(o, 2000.0).0)
        .fold(0.0, f32::max);
    let control_w = (widest + 56.0).clamp(160.0, (p.w - 56.0 - 32.0 - 200.0).max(160.0));
    let (_, c) = setting_card(ui, p, glyph, title, desc, control_w);
    let rect = Rect::new(c.x, c.y + (c.h - 32.0) / 2.0, c.w, 32.0);
    ui.combo(id(key), rect, options, selected)
}

/// Cartão com um controle deslizante (valor de 0 a 1) e o valor escrito ao
/// lado; devolve o valor novo quando muda.
#[allow(clippy::too_many_arguments)]
fn slider_setting(
    ui: &mut Ui,
    p: &mut PageCtx,
    key: &str,
    glyph: &str,
    title: &str,
    label: &str,
    value: f32,
    step: f32,
) -> Option<f32> {
    let label_w = ui
        .st
        .body
        .measure("300%", 500.0)
        .0
        .max(ui.st.body.measure(label, 500.0).0)
        + 8.0;
    let (_, c) = setting_card(ui, p, glyph, title, "", 220.0 + label_w);
    let cy = c.y + c.h / 2.0;
    ui.text(
        label,
        &ui.st.body,
        Rect::new(c.x, cy - 16.0, label_w, 32.0),
        ui.theme.text2,
    );
    ui.slider(
        id(key),
        Rect::new(c.x + label_w + 4.0, cy - 16.0, 216.0, 32.0),
        value,
        step,
    )
}

/// Opção com interruptor; devolve o novo valor.
#[allow(clippy::too_many_arguments)]
fn toggle_setting(
    ui: &mut Ui,
    p: &mut PageCtx,
    key: &str,
    glyph: &str,
    title: &str,
    desc: &str,
    value: bool,
    s: &Strings,
) -> Option<bool> {
    let label_w = ui
        .st
        .body
        .measure(s.get("common.on"), 500.0)
        .0
        .max(ui.st.body.measure(s.get("common.off"), 500.0).0);
    let (_, c) = setting_card(ui, p, glyph, title, desc, label_w + 52.0);
    ui.toggle(
        id(key),
        c.right(),
        c.y + c.h / 2.0,
        value,
        s.get("common.on"),
        s.get("common.off"),
    )
}

fn source_summary(source: &SourceConfig, s: &Strings) -> String {
    match source {
        SourceConfig::Fixed { app } => s.fmt("source.summary.fixed", &[("app", &app_label(app))]),
        SourceConfig::Filtered { apps } if apps.is_empty() => {
            s.get("source.summary.filtered_empty").to_string()
        }
        SourceConfig::Filtered { apps } => {
            let list: Vec<String> = apps.iter().map(|a| app_label(a)).collect();
            s.fmt("source.summary.filtered", &[("apps", &list.join(", "))])
        }
        SourceConfig::General => s.get("source.summary.general").to_string(),
    }
}

fn page_widgets(ui: &mut Ui, p: &mut PageCtx, model: &mut Model) {
    let s = model.strings;
    page_title(ui, p, s.get("widgets.title"));
    // Atualizações: a pergunta da primeira vez e a versão nova oferecida.
    update_cards(ui, p, model, false);

    let used = model.config.slots_used();
    let slots = if used == 1 {
        s.get("widgets.count_one").to_string()
    } else {
        s.fmt("widgets.count", &[("n", &used.to_string())])
    };
    let add_label = s.get("widgets.add");
    let add_w = ui.st.body.measure(add_label, 500.0).0 + 40.0;
    ui.text(
        &slots,
        &ui.st.body,
        Rect::new(p.x, p.y, p.w - add_w - 16.0, 32.0),
        ui.theme.text2,
    );
    {
        let r = Rect::new(p.x + p.w - add_w, p.y, add_w, 32.0);
        if ui.button(id("widgets.add"), r, add_label, true) {
            let n = model.config.widgets.iter().map(|w| w.id).max().unwrap_or(0) + 1;
            let app = model
                .apps
                .first()
                .cloned()
                .unwrap_or_else(|| "Spotify.exe".into());
            let mut widget = WidgetConfig::new(
                0,
                &s.fmt("widget.default_name", &[("n", &n.to_string())]),
                &app,
            );
            // Um canto ainda livre, para não nascer em cima de outro widget.
            let used: Vec<&str> = model
                .config
                .widgets
                .iter()
                .map(|w| w.placement.anchor.as_str())
                .collect();
            if let Some(a) = [
                Anchor::Right,
                Anchor::TopRight,
                Anchor::BottomRight,
                Anchor::Left,
                Anchor::TopLeft,
                Anchor::BottomLeft,
            ]
            .into_iter()
            .find(|a| !used.contains(&a.name()))
            {
                widget.placement.anchor = a.name().to_string();
                widget.placement.offset = [
                    48.0,
                    if a.name() == "right" || a.name() == "left" {
                        0.0
                    } else {
                        48.0
                    },
                ];
            }
            if let Ok(new_id) = model.config.add(widget) {
                p.changed();
                *p.target = Some(Page::Widget(new_id));
            }
        }
        p.y += 48.0;
    }

    // Ações da linha, feitas depois do laço (ele só lê os widgets).
    let mut toggle_hidden = None;
    let mut remove = None;
    let confirm = *p.confirm_remove;
    for wc in model
        .config
        .widgets
        .iter()
        .filter(|w| !w.placement.on_island())
    {
        let card = Rect::new(p.x, p.y, p.w, 68.0);
        // Mostrar/esconder e remover, à direita, antes da seta.
        let confirming = confirm == Some(wc.id);
        let confirm_label = s.get("remove.confirm");
        let del_w = if confirming {
            ui.st.body.measure(confirm_label, 400.0).0 + 28.0
        } else {
            36.0
        };
        let actions_w = 36.0 + 4.0 + del_w + 8.0;
        let open_area = Rect::new(card.x, card.y, card.w - 40.0 - actions_w, card.h);
        let r: Response = ui.interact(id(&format!("widget.card.{}", wc.id)), open_area, true);
        ui.card(card);
        if r.hovered {
            let fill = if r.held {
                ui.theme.subtle_pressed
            } else {
                ui.theme.subtle_hover
            };
            ui.frame.fill_round_rect(card, 6.0, fill);
        }
        ui.text(
            icon::TILES,
            &ui.st.icon,
            Rect::new(p.x + 16.0, p.y, 24.0, 68.0),
            ui.theme.text,
        );
        let badge = if wc.hidden {
            s.get("widgets.hidden")
        } else {
            ""
        };
        let badge_w = if badge.is_empty() {
            0.0
        } else {
            ui.st.caption.measure(badge, 500.0).0 + 24.0
        };
        let text_w = p.w - 56.0 - 48.0 - badge_w - actions_w;
        ui.text(
            &wc.name,
            &ui.st.body,
            Rect::new(p.x + 56.0, p.y + 14.0, text_w, 20.0),
            ui.theme.text,
        );
        ui.text(
            &source_summary(&wc.source, s),
            &ui.st.caption,
            Rect::new(p.x + 56.0, p.y + 34.0, text_w, 18.0),
            ui.theme.text2,
        );
        if !badge.is_empty() {
            ui.text(
                badge,
                &ui.st.caption,
                Rect::new(
                    card.right() - 48.0 - actions_w - badge_w,
                    p.y,
                    badge_w,
                    68.0,
                ),
                ui.theme.text2,
            );
        }
        ui.text(
            icon::CHEVRON_RIGHT,
            &ui.st.icon_small,
            Rect::new(card.right() - 40.0, p.y, 24.0, 68.0),
            ui.theme.text2,
        );
        let bx = card.right() - 40.0 - actions_w;
        let eye = Rect::new(bx, p.y + 16.0, 36.0, 36.0);
        let glyph = if wc.hidden { icon::HIDE } else { icon::VIEW };
        if ui.icon_button(id(&format!("widget.hide.{}", wc.id)), eye, glyph) {
            toggle_hidden = Some(wc.id);
        }
        let del = Rect::new(eye.right() + 4.0, p.y + 18.0, del_w, 32.0);
        if confirming {
            if ui.button(
                id(&format!("widget.remove.{}", wc.id)),
                del,
                confirm_label,
                true,
            ) {
                remove = Some(wc.id);
            }
        } else if ui.icon_button(
            id(&format!("widget.remove.{}", wc.id)),
            Rect::new(del.x, p.y + 16.0, 36.0, 36.0),
            icon::DELETE,
        ) {
            *p.confirm_remove = Some(wc.id);
        }
        ui.focus_ring(r, open_area, 6.0);
        if r.clicked {
            *p.target = Some(Page::Widget(wc.id));
        }
        p.y += 72.0;
    }
    if let Some(wid) = toggle_hidden
        && let Some(w) = model.config.widgets.iter_mut().find(|w| w.id == wid)
    {
        w.hidden = !w.hidden;
        p.changed();
    }
    if let Some(wid) = remove {
        model.config.widgets.retain(|w| w.id != wid);
        *p.confirm_remove = None;
        p.changed();
    }
}

/// Título em trilha "pai > atual"; devolve `true` ao clicar no pai.
fn crumb(ui: &mut Ui, p: &mut PageCtx, parent: &str, current: &str) -> bool {
    let title_h = 40.0 * ui.st.k;
    let pw = ui.st.title.measure(parent, 2000.0).0.min(p.w * 0.6);
    let pr = Rect::new(p.x, p.y, pw, title_h);
    let r = ui.interact(id(&format!("crumb.{parent}")), pr, true);
    let color = if r.hovered {
        ui.theme.text
    } else {
        ui.theme.text2
    };
    ui.text(parent, &ui.st.title, pr, color);
    ui.focus_ring(r, pr, 4.0);
    ui.text(
        icon::CHEVRON_RIGHT,
        &ui.st.icon,
        Rect::new(p.x + pw + 8.0, p.y, 24.0, title_h),
        ui.theme.text2,
    );
    ui.text(
        current,
        &ui.st.title,
        Rect::new(p.x + pw + 40.0, p.y, p.w - pw - 40.0, title_h),
        ui.theme.text,
    );
    p.y += 24.0 + title_h;
    r.clicked
}

/// Onde o widget fica: área de trabalho ou barra de tarefas (sobreposto a um
/// espaço livre, sem reservar espaço). Devolve `true` se fica na barra.
fn section_place(ui: &mut Ui, p: &mut PageCtx, model: &mut Model, index: usize) -> bool {
    let s = model.strings;
    section(ui, p, s.get("section.place"));
    let surfaces = ["desktop", "taskbar"];
    let options: Vec<String> = ["place.desktop", "place.taskbar"]
        .iter()
        .map(|k| s.get(k).to_string())
        .collect();
    let wp = &model.config.widgets[index].placement;
    let sel = surfaces.iter().position(|c| *c == wp.surface).unwrap_or(0);
    if let Some(i) = combo_setting(
        ui,
        p,
        "surface",
        icon::LOCATION,
        s.get("place.title"),
        s.get(if sel == 1 {
            "place.taskbar_desc"
        } else {
            "place.desktop_desc"
        }),
        &options,
        sel,
    ) {
        model.config.widgets[index].placement.surface = surfaces[i].into();
        p.changed();
    }
    let wp = &model.config.widgets[index].placement;
    if !wp.on_taskbar() {
        return false;
    }
    // Qualquer largura de 120 a 800, de 10 em 10.
    let (lo, hi) = (120.0f32, 800.0f32);
    let width = wp.taskbar_width.clamp(lo, hi);
    let label = s.fmt("width.value", &[("n", &format!("{width:.0}"))]);
    if let Some(v) = slider_setting(
        ui,
        p,
        "bar_width",
        icon::RESIZE,
        s.get("width.title"),
        &label,
        (width - lo) / (hi - lo),
        10.0 / (hi - lo),
    ) {
        let w = ((lo + v * (hi - lo)) / 10.0).round() * 10.0;
        let wp = &mut model.config.widgets[index].placement;
        wp.taskbar_width = w;
        // Abaixo da metade fica apertado demais: melhor sumir.
        wp.taskbar_min = (w * 0.5).max(120.0).min(w);
        p.changed();
    }
    let wp = &model.config.widgets[index].placement;
    let aligns = ["start", "center", "end"];
    let options: Vec<String> = ["bar_align.start", "bar_align.center", "bar_align.end"]
        .iter()
        .map(|k| s.get(k).to_string())
        .collect();
    let sel = aligns
        .iter()
        .position(|a| *a == wp.taskbar_align)
        .unwrap_or(2);
    if let Some(i) = combo_setting(
        ui,
        p,
        "bar_align",
        icon::ALIGN,
        s.get("bar_align.title"),
        s.get("bar_align.desc"),
        &options,
        sel,
    ) {
        model.config.widgets[index].placement.taskbar_align = aligns[i].into();
        p.changed();
    }
    bar_items(ui, p, model, index);
    let wp = &model.config.widgets[index].placement;
    if wp.taskbar_items.iter().any(|k| k == "cover")
        && let Some(v) = toggle_setting(
            ui,
            p,
            "bar_round_cover",
            icon::MUSIC,
            s.get("bar_round_cover.title"),
            "",
            wp.taskbar_round_cover,
            s,
        )
    {
        model.config.widgets[index].placement.taskbar_round_cover = v;
        p.changed();
    }
    let wp = &model.config.widgets[index].placement;
    if wp.taskbar_items.iter().any(|k| k == "cover")
        && let Some(v) = toggle_setting(
            ui,
            p,
            "bar_spin_cover",
            icon::SYNC,
            s.get("bar_spin_cover.title"),
            "",
            wp.taskbar_spin_cover,
            s,
        )
    {
        model.config.widgets[index].placement.taskbar_spin_cover = v;
        p.changed();
    }
    let wp = &model.config.widgets[index].placement;
    if wp.taskbar_items.iter().any(|k| k == "cover")
        && wp.taskbar_round_cover
        && let Some(v) = toggle_setting(
            ui,
            p,
            "bar_cover_ring",
            icon::BARS,
            s.get("bar_cover_ring.title"),
            "",
            wp.taskbar_cover_ring,
            s,
        )
    {
        model.config.widgets[index].placement.taskbar_cover_ring = v;
        p.changed();
    }
    // Tamanho da capa: começo do slider = automático; depois, de 40% a 100%.
    let wp = &model.config.widgets[index].placement;
    if wp.taskbar_items.iter().any(|k| k == "cover") {
        let (lo, hi) = sonivitra_storage::BAR_COVER;
        const STEP: f32 = 5.0;
        let span = (hi - lo) / STEP + 1.0;
        let size = wp.taskbar_cover_size;
        let label = if size > 0.0 {
            format!("{size:.0}%")
        } else {
            s.get("bar_font.auto").to_string()
        };
        let pos = if size > 0.0 {
            ((size - lo) / STEP + 1.0) / span
        } else {
            0.0
        };
        if let Some(v) = slider_setting(
            ui,
            p,
            "bar_cover_size",
            icon::PICTURE,
            s.get("bar_cover_size.title"),
            &label,
            pos,
            1.0 / span,
        ) {
            let n = (v * span).round();
            model.config.widgets[index].placement.taskbar_cover_size =
                if n < 1.0 { 0.0 } else { lo + (n - 1.0) * STEP };
            p.changed();
        }
    }
    let wp = &model.config.widgets[index].placement;
    if let Some(v) = toggle_setting(
        ui,
        p,
        "bar_marquee",
        icon::FONT,
        s.get("bar_marquee.title"),
        s.get("bar_marquee.desc"),
        wp.taskbar_marquee,
        s,
    ) {
        model.config.widgets[index].placement.taskbar_marquee = v;
        p.changed();
    }
    let wp = &model.config.widgets[index].placement;
    if let Some(v) = toggle_setting(
        ui,
        p,
        "bar_lyrics",
        icon::LYRICS,
        s.get("bar_lyrics.title"),
        s.get("bar_lyrics.desc"),
        wp.taskbar_lyrics,
        s,
    ) {
        model.config.widgets[index].placement.taskbar_lyrics = v;
        p.changed();
    }
    // Onde a letra fica: escolha fixa, não muda com a largura.
    let wp = &model.config.widgets[index].placement;
    if wp.taskbar_lyrics
        && let Some(v) = toggle_setting(
            ui,
            p,
            "bar_lyrics_words",
            icon::LYRICS,
            s.get("bar_lyrics.words"),
            s.get("bar_lyrics.words_desc"),
            wp.taskbar_lyrics_words,
            s,
        )
    {
        model.config.widgets[index].placement.taskbar_lyrics_words = v;
        p.changed();
    }
    let wp = &model.config.widgets[index].placement;
    if wp.taskbar_lyrics {
        let places = ["beside", "below"];
        let options: Vec<String> = ["bar_lyrics.beside", "bar_lyrics.below"]
            .iter()
            .map(|k| s.get(k).to_string())
            .collect();
        let sel = places
            .iter()
            .position(|k| *k == wp.taskbar_lyrics_place)
            .unwrap_or(0);
        let below = sel == 1;
        if let Some(i) = combo_setting(
            ui,
            p,
            "bar_lyrics_place",
            icon::LYRICS,
            s.get("bar_lyrics.place"),
            s.get(if below { "bar_lyrics.below_desc" } else { "" }),
            &options,
            sel,
        ) {
            model.config.widgets[index].placement.taskbar_lyrics_place = places[i].into();
            p.changed();
        }
        let wp = &model.config.widgets[index].placement;
        if wp.taskbar_lyrics_place != "below" {
            let aligns = ["center", "left"];
            let options: Vec<String> = ["bar_lyrics.center", "bar_lyrics.left"]
                .iter()
                .map(|k| s.get(k).to_string())
                .collect();
            let sel = aligns
                .iter()
                .position(|k| *k == wp.taskbar_lyrics_align)
                .unwrap_or(0);
            if let Some(i) = combo_setting(
                ui,
                p,
                "bar_lyrics_align",
                icon::ALIGN,
                s.get("bar_lyrics.align"),
                "",
                &options,
                sel,
            ) {
                model.config.widgets[index].placement.taskbar_lyrics_align = aligns[i].into();
                p.changed();
            }
            // Largura do título e do artista: começo do slider = automática.
            let (lo, hi) = sonivitra_storage::BAR_INFO;
            const STEP: f32 = 10.0;
            let span = (hi - lo) / STEP + 1.0;
            let width = model.config.widgets[index].placement.taskbar_info_width;
            let label = if width > 0.0 {
                format!("{width:.0} px")
            } else {
                s.get("bar_font.auto").to_string()
            };
            let pos = if width > 0.0 {
                ((width - lo) / STEP + 1.0) / span
            } else {
                0.0
            };
            if let Some(v) = slider_setting(
                ui,
                p,
                "bar_info_width",
                icon::RESIZE,
                s.get("bar_info_width.title"),
                &label,
                pos,
                1.0 / span,
            ) {
                let n = (v * span).round();
                model.config.widgets[index].placement.taskbar_info_width =
                    if n < 1.0 { 0.0 } else { lo + (n - 1.0) * STEP };
                p.changed();
            }
        }
    }
    // Fontes: o começo do slider é "automático"; depois, de 8 a 22.
    let (lo, hi) = sonivitra_storage::BAR_FONT;
    for (i, key) in ["bar_font.title", "bar_font.artist", "bar_font.lyrics"]
        .into_iter()
        .enumerate()
    {
        let size = model.config.widgets[index].placement.taskbar_fonts[i];
        let label = if size > 0.0 {
            format!("{size:.0} px")
        } else {
            s.get("bar_font.auto").to_string()
        };
        let span = hi - lo + 1.0;
        let pos = if size > 0.0 {
            (size - lo + 1.0) / span
        } else {
            0.0
        };
        if let Some(v) = slider_setting(ui, p, key, icon::FONT, s.get(key), &label, pos, 1.0 / span)
        {
            let n = (v * span).round();
            model.config.widgets[index].placement.taskbar_fonts[i] =
                if n < 1.0 { 0.0 } else { lo + n - 1.0 };
            p.changed();
        }
    }
    true
}

/// Itens do widget na barra: mostrar, esconder e mudar a ordem.
fn bar_items(ui: &mut Ui, p: &mut PageCtx, model: &mut Model, index: usize) {
    use sonivitra_storage::BAR_ITEMS;
    let s = model.strings;
    let shown = model.config.widgets[index].placement.taskbar_items.clone();
    // Os visíveis na ordem escolhida; depois os escondidos.
    let mut rows: Vec<(String, bool)> = shown.iter().map(|k| (k.clone(), true)).collect();
    for k in BAR_ITEMS {
        if !shown.iter().any(|x| x == k) {
            rows.push((k.to_string(), false));
        }
    }
    let row_h = 40.0;
    let (head_h, text_w) = card_height(ui, p.w, s.get("bar_items.desc"), 0.0);
    let card = Rect::new(p.x, p.y, p.w, head_h + rows.len() as f32 * row_h + 8.0);
    ui.card(card);
    card_text(
        ui,
        Rect::new(card.x, card.y, card.w, head_h),
        icon::TILES,
        s.get("bar_items.title"),
        s.get("bar_items.desc"),
        text_w,
    );
    let mut action = None;
    for (i, (key, visible)) in rows.iter().enumerate() {
        let y = card.y + head_h + i as f32 * row_h;
        ui.frame.fill_rect(
            Rect::new(card.x + 56.0, y, card.w - 72.0, 1.0),
            ui.theme.divider,
        );
        let color = if *visible {
            ui.theme.text
        } else {
            ui.theme.text2
        };
        ui.text(
            s.get(&format!("bar_items.{key}")),
            &ui.st.body,
            Rect::new(card.x + 56.0, y, card.w - 220.0, row_h),
            color,
        );
        let right = card.right() - 16.0;
        let b = |n: f32| Rect::new(right - n * 36.0, y + 4.0, 32.0, 32.0);
        let eye = if *visible { icon::VIEW } else { icon::HIDE };
        if ui.icon_button(id(&format!("bar_items.eye.{key}")), b(1.0), eye) {
            action = Some((key.clone(), 0));
        }
        let last_shown = shown.len().saturating_sub(1);
        if *visible
            && i < last_shown
            && ui.icon_button(
                id(&format!("bar_items.down.{key}")),
                b(2.0),
                icon::CHEVRON_DOWN,
            )
        {
            action = Some((key.clone(), 1));
        }
        if *visible
            && i > 0
            && ui.icon_button(id(&format!("bar_items.up.{key}")), b(3.0), icon::CHEVRON_UP)
        {
            action = Some((key.clone(), -1));
        }
    }
    p.y += card.h + 4.0;
    if let Some((key, step)) = action {
        let items = &mut model.config.widgets[index].placement.taskbar_items;
        match items.iter().position(|k| *k == key) {
            Some(at) if step == 0 => {
                // Pelo menos um item fica na barra.
                if items.len() > 1 {
                    items.remove(at);
                }
            }
            Some(at) => {
                let to = (at as isize + step).clamp(0, items.len() as isize - 1) as usize;
                items.swap(at, to);
            }
            None => items.push(key),
        }
        p.changed();
    }
}

fn page_widget(ui: &mut Ui, p: &mut PageCtx, model: &mut Model, wid: u32) {
    let s = model.strings;
    let Some(index) = model.config.widgets.iter().position(|w| w.id == wid) else {
        *p.target = Some(Page::Widgets);
        return;
    };

    // Trilha: "Widgets > nome" (ou "Ilha dinâmica > nome"); o primeiro
    // item volta à lista.
    let name = model.config.widgets[index].name.clone();
    let island = model.config.widgets[index].placement.on_island();
    let parent = if island {
        s.get("island.title")
    } else {
        s.get("widgets.title")
    };
    if crumb(ui, p, parent, &name) {
        *p.target = Some(parent_page(model.config, wid));
    }

    // Nome.
    let (_, c) = setting_card(
        ui,
        p,
        icon::RENAME,
        s.get("name.title"),
        s.get("name.desc"),
        260.0,
    );
    let r = Rect::new(c.x, c.y + (c.h - 32.0) / 2.0, c.w, 32.0);
    if let Some(new_name) = ui.text_box(id("name"), r, &name, 40) {
        model.config.widgets[index].name = new_name;
        p.changed();
    }

    // Fonte.
    section(ui, p, s.get("section.source"));
    let modes = [
        s.get("source.mode.fixed").to_string(),
        s.get("source.mode.filtered").to_string(),
        s.get("source.mode.general").to_string(),
    ];
    let source = model.config.widgets[index].source.clone();
    let mode = match source {
        SourceConfig::Fixed { .. } => 0,
        SourceConfig::Filtered { .. } => 1,
        SourceConfig::General => 2,
    };
    if let Some(m) = combo_setting(
        ui,
        p,
        "source.mode",
        icon::MUSIC,
        s.get("source.mode"),
        s.get("source.mode.desc"),
        &modes,
        mode,
    ) {
        // Ao trocar de modo, aproveita o que já estava escolhido.
        let current: Vec<String> = match &source {
            SourceConfig::Fixed { app } => vec![app.clone()],
            SourceConfig::Filtered { apps } => apps.clone(),
            SourceConfig::General => Vec::new(),
        };
        model.config.widgets[index].source = match m {
            0 => SourceConfig::Fixed {
                app: current
                    .first()
                    .or(model.apps.first())
                    .cloned()
                    .unwrap_or_else(|| "Spotify.exe".into()),
            },
            1 => SourceConfig::Filtered { apps: current },
            _ => SourceConfig::General,
        };
        p.changed();
    }

    // Aplicativos conhecidos: os abertos agora mais os já escolhidos.
    let mut known: Vec<(String, bool)> = model.apps.iter().map(|a| (a.clone(), true)).collect();
    let chosen: Vec<String> = match &model.config.widgets[index].source {
        SourceConfig::Fixed { app } => vec![app.clone()],
        SourceConfig::Filtered { apps } => apps.clone(),
        SourceConfig::General => Vec::new(),
    };
    for c in &chosen {
        if !known.iter().any(|(k, _)| k.eq_ignore_ascii_case(c)) {
            known.push((c.clone(), false));
        }
    }
    let label = |(app, open): &(String, bool)| {
        if *open {
            app_label(app)
        } else {
            s.fmt("source.not_open", &[("app", &app_label(app))])
        }
    };
    match model.config.widgets[index].source.clone() {
        SourceConfig::Fixed { app } => {
            let options: Vec<String> = known.iter().map(label).collect();
            let selected = known
                .iter()
                .position(|(k, _)| k.eq_ignore_ascii_case(&app))
                .unwrap_or(0);
            if let Some(i) = combo_setting(
                ui,
                p,
                "source.app",
                icon::APPS,
                s.get("source.app"),
                s.get("source.app.desc"),
                &options,
                selected,
            ) {
                model.config.widgets[index].source = SourceConfig::Fixed {
                    app: known[i].0.clone(),
                };
                p.changed();
            }
        }
        SourceConfig::Filtered { apps } => {
            let rows = known.len().max(1) as f32;
            let (head_h, text_w) = card_height(ui, p.w, s.get("source.apps.desc"), 0.0);
            // A lista entra no mesmo cartão, abaixo do texto.
            let full = Rect::new(p.x, p.y, p.w, head_h + rows * 36.0 + 12.0);
            ui.card(full);
            let card = Rect::new(p.x, p.y, p.w, head_h);
            card_text(
                ui,
                card,
                icon::APPS,
                s.get("source.apps"),
                s.get("source.apps.desc"),
                text_w,
            );
            let mut y = card.bottom();
            ui.frame.line(
                (card.x + 1.0, y),
                (card.right() - 1.0, y),
                1.0,
                ui.theme.divider,
            );
            y += 6.0;
            if known.is_empty() {
                ui.text(
                    s.get("source.none_open"),
                    &ui.st.body,
                    Rect::new(card.x + 56.0, y, card.w - 72.0, 36.0),
                    ui.theme.text2,
                );
            }
            for app in &known {
                let on = apps.iter().any(|a| a.eq_ignore_ascii_case(&app.0));
                let r = Rect::new(card.x + 56.0, y, card.w - 72.0, 36.0);
                if let Some(v) =
                    ui.checkbox(id(&format!("source.apps.{}", app.0)), r, &label(app), on)
                {
                    let mut list = apps.clone();
                    if v {
                        list.push(app.0.clone());
                    } else {
                        list.retain(|a| !a.eq_ignore_ascii_case(&app.0));
                    }
                    model.config.widgets[index].source = SourceConfig::Filtered { apps: list };
                    p.changed();
                }
                y += 36.0;
            }
            p.y = full.bottom() + 4.0;
        }
        SourceConfig::General => {}
    }

    // Na barra o desenho segue a altura da barra: sem galeria nem editor.
    if island || !section_place(ui, p, model, index) {
        style::section_style(ui, p, model, index);
    }

    // Cores.
    section(ui, p, s.get("section.colors"));
    let wc = &model.config.widgets[index];
    let schemes = ["cover", "accent", "wallpaper", "brand"];
    let options: Vec<String> = [
        "colors.cover",
        "colors.accent",
        "colors.wallpaper",
        "colors.brand",
    ]
    .iter()
    .map(|k| s.get(k).to_string())
    .collect();
    let sel = schemes
        .iter()
        .position(|c| *c == wc.appearance.colors)
        .unwrap_or(0);
    if let Some(i) = combo_setting(
        ui,
        p,
        "colors",
        icon::COLOR,
        s.get("colors.title"),
        s.get("colors.desc"),
        &options,
        sel,
    ) {
        model.config.widgets[index].appearance.colors = schemes[i].into();
        p.changed();
    }
    // Claro ou escuro (a ilha é sempre escura).
    if !island {
        let themes = sonivitra_storage::THEMES;
        let options: Vec<String> = themes
            .iter()
            .map(|t| s.get(&format!("theme.{t}")).to_string())
            .collect();
        let current = &model.config.widgets[index].appearance.theme;
        let sel = themes.iter().position(|t| t == current).unwrap_or(0);
        if let Some(i) = combo_setting(
            ui,
            p,
            "theme",
            icon::THEME,
            s.get("theme.title"),
            "",
            &options,
            sel,
        ) {
            model.config.widgets[index].appearance.theme = themes[i].into();
            p.changed();
        }
    }
    element_colors(ui, p, model, index);

    // Botões de reprodução (na barra, são um item da lista "Itens na barra").
    let on_bar = model.config.widgets[index].placement.on_taskbar();
    if !on_bar {
        section(ui, p, s.get("section.controls"));
    }
    if !on_bar && let Some(c) = controls_combo(ui, p, model, index) {
        model.config.widgets[index].appearance.controls = c.into();
        p.changed();
    }
    if !on_bar
        && model.config.widgets[index].appearance.controls != "none"
        && let Some(b) = buttons_settings(ui, p, model, index)
    {
        model.config.widgets[index].design.buttons = b;
        p.changed();
    }
    // Na tela, mouse e música.
    let wc = &model.config.widgets[index];
    let (hidden, locked, through) = (wc.hidden, wc.placement.locked, wc.placement.click_through);
    // A ilha se mostra e se esconde na aba dela.
    if !island {
        section(ui, p, s.get("section.screen"));
    }
    if !island
        && let Some(v) = toggle_setting(
            ui,
            p,
            "visible",
            icon::VIEW,
            s.get("visible.title"),
            s.get("visible.desc"),
            !hidden,
            s,
        )
    {
        model.config.widgets[index].hidden = !v;
        p.changed();
    }
    let on_bar = model.config.widgets[index].placement.on_taskbar();
    let island_line = island && !model.config.widgets[index].island.bubble();
    // A ilha cuida dos cliques e fica sempre por cima.
    let on_bar = on_bar || island;
    let on_top = model.config.widgets[index].placement.on_top;
    if !on_bar
        && let Some(v) = toggle_setting(
            ui,
            p,
            "on_top",
            icon::PIN,
            s.get("on_top.title"),
            "",
            on_top,
            s,
        )
    {
        model.config.widgets[index].placement.on_top = v;
        p.changed();
    }
    let accept = model.config.widgets[index].placement.peek;
    if !on_bar
        && let Some(v) = toggle_setting(
            ui,
            p,
            "accept_peek",
            icon::VIEW,
            s.get("accept_peek.title"),
            "",
            accept,
            s,
        )
    {
        model.config.widgets[index].placement.peek = v;
        p.changed();
    }
    if !on_bar && model.config.widgets[index].placement.peek {
        peek_seconds_setting(ui, p, model, index);
    }
    // A ilha tem a sua na aba dela.
    if !island {
        fps_setting(ui, p, model, index);
    }

    // Mouse: a ilha em linha cuida sozinha dos cliques (sem nada aqui).
    let on_desktop = !model.config.widgets[index].placement.on_taskbar() && !island;
    if on_desktop || (island && !island_line) {
        section(ui, p, s.get("section.mouse"));
    }
    let on_bar = model.config.widgets[index].placement.on_taskbar();
    if !on_bar
        && !island_line
        && let Some(v) = toggle_setting(
            ui,
            p,
            "locked",
            icon::LOCK,
            s.get("locked.title"),
            s.get("locked.desc"),
            locked,
            s,
        )
    {
        model.config.widgets[index].placement.locked = v;
        p.changed();
    }
    let on_bar = on_bar || island;
    if !on_bar
        && let Some(v) = toggle_setting(
            ui,
            p,
            "clickthrough",
            icon::MOUSE,
            s.get("clickthrough.title"),
            s.get("clickthrough.desc"),
            through,
            s,
        )
    {
        model.config.widgets[index].placement.click_through = v;
        p.changed();
    }

    section(ui, p, s.get("section.music"));
    // Sem música: a ilha encolhe ou some pela aba dela.
    if !island {
        hide_idle_setting(ui, p, model, index);
    }
    // Romanização escolhida em Letras: este widget usa ou não.
    if model.config.lyrics.enabled
        && model.config.lyrics.romanization != "off"
        && let Some(v) = toggle_setting(
            ui,
            p,
            "widget_romanize",
            icon::GLOBE,
            s.get("widget_roman.title"),
            s.get("widget_roman.desc"),
            model.config.widgets[index].romanize,
            s,
        )
    {
        model.config.widgets[index].romanize = v;
        p.changed();
    }

    // Remover fica à parte, longe das opções. O widget da ilha é parte
    // dela: some junto com a ilha, não daqui.
    if island {
        return;
    }
    p.y += 16.0;
    let confirming = *p.confirm_remove == Some(wid);
    let label = if confirming {
        s.get("remove.confirm")
    } else {
        s.get("remove.button")
    };
    let bw = ui.st.body.measure(label, 600.0).0 + 40.0;
    let (_, c) = setting_card(
        ui,
        p,
        icon::DELETE,
        s.get("remove.title"),
        s.get("remove.desc"),
        bw,
    );
    let r = Rect::new(c.x, c.y + (c.h - 32.0) / 2.0, c.w, 32.0);
    if ui.button(id("remove"), r, label, confirming) {
        if confirming {
            let back = parent_page(model.config, wid);
            model.config.widgets.retain(|w| w.id != wid);
            p.changed();
            *p.target = Some(back);
        } else {
            *p.confirm_remove = Some(wid);
        }
    }
}

fn page_general(ui: &mut Ui, p: &mut PageCtx, model: &mut Model) {
    let s = model.strings;
    page_title(ui, p, s.get("general.title"));

    let mut options = vec![s.get("language.system").to_string()];
    options.extend(Lang::ALL.iter().map(|l| l.native_name().to_string()));
    let selected = model
        .config
        .language
        .as_deref()
        .and_then(Lang::from_code)
        .and_then(|l| Lang::ALL.iter().position(|&x| x == l))
        .map_or(0, |i| i + 1);
    if let Some(i) = combo_setting(
        ui,
        p,
        "language",
        icon::GLOBE,
        s.get("language.title"),
        s.get("language.desc"),
        &options,
        selected,
    ) {
        model.config.language = if i == 0 {
            None
        } else {
            Some(Lang::ALL[i - 1].code().to_string())
        };
        p.changed();
        p.outcome.language = true;
    }

    let modes = ["monitor", "all", "off"];
    let options: Vec<String> = ["fullscreen.monitor", "fullscreen.all", "fullscreen.off"]
        .iter()
        .map(|k| s.get(k).to_string())
        .collect();
    let sel = modes
        .iter()
        .position(|m| *m == model.config.fullscreen_pause)
        .unwrap_or(0);
    if let Some(i) = combo_setting(
        ui,
        p,
        "fullscreen",
        icon::FULL_SCREEN,
        s.get("fullscreen.title"),
        s.get("fullscreen.desc"),
        &options,
        sel,
    ) {
        model.config.fullscreen_pause = modes[i].into();
        p.changed();
    }
    if let Some(v) = toggle_setting(
        ui,
        p,
        "snap",
        icon::ALIGN,
        s.get("snap.title"),
        s.get("snap.desc"),
        model.config.snap,
        s,
    ) {
        model.config.snap = v;
        p.changed();
    }
    if let Some(v) = toggle_setting(
        ui,
        p,
        "wheel_volume",
        icon::AUDIO,
        s.get("wheel_volume.title"),
        s.get("wheel_volume.desc"),
        model.config.wheel_volume,
        s,
    ) {
        model.config.wheel_volume = v;
        p.changed();
    }
    animation_speed_setting(ui, p, model);

    let startup = sonivitra_platform::autostart::command().is_some();
    if let Some(v) = toggle_setting(
        ui,
        p,
        "startup",
        icon::POWER,
        s.get("startup.title"),
        s.get("startup.desc"),
        startup,
        s,
    ) {
        let cmd = v.then(|| crate::startup_command(model.config_path));
        if let Err(e) = sonivitra_platform::autostart::set(cmd.as_deref()) {
            eprintln!("não foi possível mudar a inicialização com o Windows: {e}");
        }
    }

    // Letras: desligadas até o usuário ler o que é enviado e ligar.
    section(ui, p, s.get("section.updates"));
    let on = model.config.updates.check == "on";
    if let Some(v) = toggle_setting(
        ui,
        p,
        "updates",
        icon::UPDATE,
        s.get("update.title"),
        s.get("update.desc"),
        on,
        s,
    ) {
        model.config.updates.check = if v { "on" } else { "off" }.into();
        p.changed();
    }
    update_cards(ui, p, model, true);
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

/// Cartão com um slider em DIP inteiros entre `lo` e `hi` (passo `step`).
#[allow(clippy::too_many_arguments)]
fn number_setting(
    ui: &mut Ui,
    p: &mut PageCtx,
    key: &str,
    glyph: &str,
    title: &str,
    label: &str,
    value: f32,
    (lo, hi): (f32, f32),
    step: f32,
) -> Option<f32> {
    let span = (hi - lo).max(step);
    slider_setting(
        ui,
        p,
        key,
        glyph,
        title,
        label,
        ((value - lo) / span).clamp(0.0, 1.0),
        step / span,
    )
    .map(|v| (((lo + v * span) / step).round() * step).clamp(lo, hi))
}

/// Aba Ilha dinâmica: liga a ilha e escolhe como ela fica e abre.
fn page_island(ui: &mut Ui, p: &mut PageCtx, model: &mut Model) {
    use sonivitra_storage::{BUBBLE_SIZE, ISLAND_DELAY, ISLAND_TRACK};
    let s = model.strings;
    page_title(ui, p, s.get("island.title"));
    let exists = model.config.island().is_some();
    if let Some(v) = toggle_setting(
        ui,
        p,
        "island_on",
        icon::ISLAND,
        s.get("island.on"),
        "",
        exists,
        s,
    ) {
        if v {
            let mut w = WidgetConfig::new(0, s.get("island.title"), "");
            w.source = SourceConfig::General;
            w.placement.surface = "island".into();
            w.design = sonivitra_storage::Design::island();
            w.appearance.controls = "inline".into();
            let _ = model.config.add(w);
        } else {
            model.config.widgets.retain(|w| !w.placement.on_island());
        }
        p.changed();
    }
    let Some(index) = model
        .config
        .widgets
        .iter()
        .position(|w| w.placement.on_island())
    else {
        return;
    };
    let wid = model.config.widgets[index].id;
    if let Some(v) = toggle_setting(
        ui,
        p,
        "island.visible",
        icon::VIEW,
        s.get("island.visible"),
        s.get("island.visible_desc"),
        !model.config.widgets[index].hidden,
        s,
    ) {
        model.config.widgets[index].hidden = !v;
        p.changed();
    }
    island_styles(ui, p, model, index);

    section(ui, p, s.get("island.place"));
    let combo = |ui: &mut Ui,
                 p: &mut PageCtx,
                 key: &str,
                 glyph: &str,
                 values: &[&str],
                 current: &str|
     -> Option<usize> {
        let options: Vec<String> = values
            .iter()
            .map(|v| s.get(&format!("island.{key}.{v}")).to_string())
            .collect();
        let sel = values.iter().position(|v| *v == current).unwrap_or(0);
        combo_setting(
            ui,
            p,
            &format!("island.{key}"),
            glyph,
            s.get(&format!("island.{key}.title")),
            s.get(&format!("island.{key}.desc")),
            &options,
            sel,
        )
    };
    let modes = sonivitra_storage::ISLAND_MODES;
    let mode = model.config.widgets[index].island.mode.clone();
    if let Some(i) = combo(ui, p, "mode", icon::ISLAND, &modes, &mode) {
        let isl = &mut model.config.widgets[index].island;
        isl.mode = modes[i].into();
        isl.style.clear();
        p.changed();
    }
    // Lugar na tela (a bolha solta fica onde o usuário arrastar).
    let isl = model.config.widgets[index].island.clone();
    if !isl.bubble_free()
        && let Some(spot) = position_picker(ui, p, s, &isl.position)
    {
        model.config.widgets[index].island.position = spot.into();
        p.changed();
    }
    let scale = model.config.widgets[index].island.scale;
    if let Some(v) = number_setting(
        ui,
        p,
        "island.scale",
        icon::ZOOM,
        s.get("island.scale"),
        &format!("{:.0}%", scale * 100.0),
        scale,
        sonivitra_storage::ISLAND_SCALE,
        0.05,
    ) {
        model.config.widgets[index].island.scale = v;
        p.changed();
    }
    // Largura: só a linha (ou o notch) recolhida; a bolha é redonda.
    let width = model.config.widgets[index].island.width;
    if !model.config.widgets[index].island.bubble()
        && let Some(v) = number_setting(
            ui,
            p,
            "island.width",
            icon::RESIZE,
            s.get("island.width"),
            &format!("{:.0}%", width * 100.0),
            width,
            sonivitra_storage::ISLAND_WIDTH,
            0.05,
        )
    {
        model.config.widgets[index].island.width = v;
        p.changed();
    }
    let isl = model.config.widgets[index].island.clone();
    let mut next = isl.clone();
    let toggle = |ui: &mut Ui, p: &mut PageCtx, key: &str, glyph: &str, desc: &str, on: bool| {
        toggle_setting(ui, p, key, glyph, s.get(key), desc, on, s)
    };
    if isl.bubble() {
        let docks = sonivitra_storage::BUBBLE_DOCKS;
        if let Some(i) = combo(ui, p, "dock", icon::LOCATION, &docks, &isl.bubble_dock) {
            next.bubble_dock = docks[i].into();
        }
        let label = format!("{:.0} px", isl.bubble_size);
        if let Some(v) = number_setting(
            ui,
            p,
            "island.size",
            icon::RESIZE,
            s.get("island.size"),
            &label,
            isl.bubble_size,
            BUBBLE_SIZE,
            2.0,
        ) {
            next.bubble_size = v;
        }
        if let Some(v) = toggle(ui, p, "island.spin", icon::SYNC, "", isl.spin) {
            next.spin = v;
        }
        if let Some(v) = toggle(ui, p, "island.ring", icon::BARS, "", isl.bubble_ring) {
            next.bubble_ring = v;
        }
        if isl.bubble_free() {
            let opens = sonivitra_storage::BUBBLE_OPENS;
            if let Some(i) = combo(ui, p, "grow", icon::RESIZE, &opens, &isl.bubble_open) {
                next.bubble_open = opens[i].into();
            }
            if let Some(v) = toggle_setting(
                ui,
                p,
                "island.center",
                icon::ALIGN,
                s.get("island.center"),
                "",
                isl.bubble_center,
                s,
            ) {
                next.bubble_center = v;
            }
            // Até onde a bolha pode ir: a área útil do monitor dela.
            let m = sonivitra_platform::monitor::by_device_or_primary(
                model.config.widgets[index].placement.monitor.as_deref(),
            );
            let k = m.scale();
            let room = (
                ((m.work.right - m.work.left) as f32 / k - isl.bubble_size).max(0.0),
                ((m.work.bottom - m.work.top) as f32 / k - isl.bubble_size).max(0.0),
            );
            for (axis, key) in [(0usize, "island.x"), (1, "island.y")] {
                if axis == 0 && isl.bubble_center {
                    continue;
                }
                let v = isl.bubble_pos[axis].min(room.axis_value(axis));
                if let Some(v) = number_setting(
                    ui,
                    p,
                    key,
                    icon::LOCATION,
                    s.get(key),
                    &format!("{v:.0} px"),
                    v,
                    (0.0, room.axis_value(axis)),
                    1.0,
                ) {
                    next.bubble_pos[axis] = v;
                }
            }
        }
    } else {
        if let Some(v) = toggle(ui, p, "island.cover", icon::PICTURE, "", isl.cover) {
            next.cover = v;
        }
        if isl.cover
            && let Some(v) = toggle(ui, p, "island.spin", icon::SYNC, "", isl.spin)
        {
            next.spin = v;
        }
        if let Some(v) = toggle(ui, p, "island.spectrum", icon::BARS, "", isl.spectrum) {
            next.spectrum = v;
        }
        if isl.spectrum {
            let (lo, hi) = sonivitra_storage::ISLAND_SPECTRUM_BARS;
            if let Some(v) = number_setting(
                ui,
                p,
                "island.spectrum_bars",
                icon::BARS,
                s.get("island.spectrum_bars"),
                &isl.spectrum_bars.to_string(),
                isl.spectrum_bars as f32,
                (lo as f32, hi as f32),
                1.0,
            ) {
                next.spectrum_bars = v.round() as u32;
            }
            let styles = sonivitra_storage::ISLAND_SPECTRUM_STYLES;
            if let Some(i) = combo(
                ui,
                p,
                "spectrum_style",
                icon::BARS,
                &styles,
                &isl.spectrum_style,
            ) {
                next.spectrum_style = styles[i].into();
            }
            let colors = sonivitra_storage::ISLAND_SPECTRUM_COLORS;
            if let Some(i) = combo(
                ui,
                p,
                "spectrum_color",
                icon::COLOR,
                &colors,
                &isl.spectrum_color,
            ) {
                next.spectrum_color = colors[i].into();
            }
        }
        if let Some(v) = toggle(ui, p, "island.line_text", icon::LYRICS, "", isl.line_text) {
            next.line_text = v;
        }
        if isl.line_text
            && let Some(v) = toggle(
                ui,
                p,
                "island.line_center",
                icon::ALIGN,
                "",
                isl.line_center,
            )
        {
            next.line_center = v;
        }
        let desc = s.get("island.shift_desc");
        if let Some(v) = toggle(ui, p, "island.shift", icon::SYNC, desc, isl.shift) {
            next.shift = v;
        }
    }
    if next != isl {
        model.config.widgets[index].island = next;
        p.changed();
    }

    // Monitor: o principal ou um escolhido.
    let monitors = sonivitra_platform::monitor::all();
    if monitors.len() > 1 {
        let mut options = vec![s.get("island.monitor.primary").to_string()];
        options.extend(
            (1..=monitors.len()).map(|n| s.fmt("island.monitor.n", &[("n", &n.to_string())])),
        );
        let current = model.config.widgets[index].placement.monitor.clone();
        let sel = current
            .as_deref()
            .and_then(|d| monitors.iter().position(|m| m.device == d))
            .map_or(0, |i| i + 1);
        if let Some(i) = combo_setting(
            ui,
            p,
            "island.monitor",
            icon::FULL_SCREEN,
            s.get("island.monitor.title"),
            "",
            &options,
            sel,
        ) {
            model.config.widgets[index].placement.monitor =
                (i > 0).then(|| monitors[i - 1].device.clone());
            p.changed();
        }
    }

    section(ui, p, s.get("island.look"));
    let colors = sonivitra_storage::ISLAND_COLORS;
    let color = model.config.widgets[index].island.color.clone();
    if let Some(i) = combo(ui, p, "color", icon::COLOR, &colors, &color) {
        model.config.widgets[index].island.color = colors[i].into();
        p.changed();
    }
    let opacity = model.config.widgets[index].island.collapsed_opacity;
    if let Some(v) = number_setting(
        ui,
        p,
        "island.collapsed_opacity",
        icon::BACKGROUND,
        s.get("island.collapsed_opacity"),
        &format!("{:.0}%", opacity * 100.0),
        opacity,
        sonivitra_storage::ISLAND_OPACITY,
        0.05,
    ) {
        model.config.widgets[index].island.collapsed_opacity = v;
        p.changed();
    }
    // Cores da linha recolhida (o widget aberto tem as dele, na página dele).
    let isl = &model.config.widgets[index].island;
    let (text_color, highlight_color) = (isl.text_color.clone(), isl.highlight_color.clone());
    if let Some(v) = color_setting(
        ui,
        p,
        s,
        "island.text_color",
        s.get("island.text_color"),
        &text_color,
    ) {
        model.config.widgets[index].island.text_color = v;
        p.changed();
    }
    if let Some(v) = color_setting(
        ui,
        p,
        s,
        "island.highlight_color",
        s.get("island.highlight_color"),
        &highlight_color,
    ) {
        model.config.widgets[index].island.highlight_color = v;
        p.changed();
    }
    let round = model.config.widgets[index].island.roundness;
    if let Some(v) = number_setting(
        ui,
        p,
        "island.roundness",
        icon::SHAPE,
        s.get("island.roundness"),
        &format!("{:.0}%", round * 100.0),
        round,
        (0.0, 1.0),
        0.05,
    ) {
        model.config.widgets[index].island.roundness = v;
        p.changed();
    }
    let anims = sonivitra_storage::ISLAND_ANIMS;
    let anim = model.config.widgets[index].island.anim.clone();
    if let Some(i) = combo(ui, p, "anim", icon::SYNC, &anims, &anim) {
        let isl = &mut model.config.widgets[index].island;
        isl.anim = anims[i].into();
        isl.style.clear();
        p.changed();
    }

    section(ui, p, s.get("island.open_close"));
    let opens = ["hover", "click", "double_click", "always"];
    let open = model.config.widgets[index].island.open.clone();
    if let Some(i) = combo(ui, p, "open", icon::MOUSE, &opens, &open) {
        model.config.widgets[index].island.open = opens[i].into();
        p.changed();
    }
    let isl = model.config.widgets[index].island.clone();
    let secs = |v: f32| s.fmt("island.seconds", &[("n", &format!("{v:.1}"))]);
    if isl.open == "hover"
        && let Some(v) = number_setting(
            ui,
            p,
            "island.open_delay",
            icon::STOPWATCH,
            s.get("island.open_delay"),
            &secs(isl.open_delay),
            isl.open_delay,
            ISLAND_DELAY,
            0.1,
        )
    {
        model.config.widgets[index].island.open_delay = v;
        p.changed();
    }
    if isl.open != "always"
        && let Some(v) = number_setting(
            ui,
            p,
            "island.close_delay",
            icon::STOPWATCH,
            s.get("island.close_delay"),
            &secs(isl.close_delay),
            isl.close_delay,
            ISLAND_DELAY,
            0.1,
        )
    {
        model.config.widgets[index].island.close_delay = v;
        p.changed();
    }
    let track_label = if isl.track_seconds > 0.0 {
        s.fmt(
            "hotkeys.seconds",
            &[("n", &format!("{:.0}", isl.track_seconds))],
        )
    } else {
        s.get("island.track_off").to_string()
    };
    if isl.open != "always"
        && let Some(v) = number_setting(
            ui,
            p,
            "island.track",
            icon::MUSIC,
            s.get("island.track"),
            &track_label,
            isl.track_seconds,
            ISLAND_TRACK,
            1.0,
        )
    {
        model.config.widgets[index].island.track_seconds = v;
        p.changed();
    }

    peek_seconds_setting(ui, p, model, index);
    fps_setting(ui, p, model, index);
    animation_speed_setting(ui, p, model);
    if let Some(v) = toggle_setting(
        ui,
        p,
        "island.click_through",
        icon::MOUSE,
        s.get("island.click_through"),
        s.get("island.click_through_desc"),
        isl.click_through,
        s,
    ) {
        model.config.widgets[index].island.click_through = v;
        p.changed();
    }

    // Quando ela some ou encolhe.
    section(ui, p, s.get("island.fullscreen_section"));
    let idles = sonivitra_storage::ISLAND_IDLES;
    if let Some(i) = combo(ui, p, "idle", icon::HIDE, &idles, &isl.idle) {
        model.config.widgets[index].island.idle = idles[i].into();
        p.changed();
    }
    if isl.idle != "keep" {
        let label = s.fmt(
            "hotkeys.seconds",
            &[("n", &format!("{:.0}", isl.idle_seconds))],
        );
        if let Some(v) = number_setting(
            ui,
            p,
            "island.idle_seconds",
            icon::STOPWATCH,
            s.get("island.idle_seconds"),
            &label,
            isl.idle_seconds,
            sonivitra_storage::ISLAND_IDLE_SECONDS,
            1.0,
        ) {
            model.config.widgets[index].island.idle_seconds = v;
            p.changed();
        }
    }
    if let Some(v) = toggle_setting(
        ui,
        p,
        "island.fullscreen",
        icon::FULL_SCREEN,
        s.get("island.fullscreen"),
        "",
        isl.hide_fullscreen,
        s,
    ) {
        model.config.widgets[index].island.hide_fullscreen = v;
        p.changed();
    }

    section(ui, p, s.get("island.opened"));
    // Música, cores e o desenho do widget aberto: a página de sempre.
    let open_label = s.get("island.edit_open");
    let bw = ui.st.body.measure(open_label, 500.0).0 + 40.0;
    let (_, c) = setting_card(
        ui,
        p,
        icon::EDIT,
        s.get("island.edit"),
        &source_summary(&model.config.widgets[index].source, s),
        bw,
    );
    if ui.button(
        id("island.edit"),
        Rect::new(c.x, c.y + (c.h - 32.0) / 2.0, c.w, 32.0),
        open_label,
        false,
    ) {
        *p.target = Some(Page::Widget(wid));
    }
    island_share(ui, p, model, index);
}

/// Exportar a ilha para um arquivo e importar uma salva (sugere a pasta
/// `dynamic_island` dos dados).
fn island_share(ui: &mut Ui, p: &mut PageCtx, model: &mut Model, index: usize) {
    let s = model.strings;
    let folder = sonivitra_storage::layout::island_dir(model.config_path);
    let desc = p
        .notice
        .clone()
        .unwrap_or_else(|| s.get("island.share_desc").to_string());
    let (_, c) = setting_card(ui, p, icon::SHARE, s.get("island.share"), &desc, 248.0);
    let y = c.y + (c.h - 32.0) / 2.0;
    if ui.button(
        id("island.export"),
        Rect::new(c.x, y, 120.0, 32.0),
        s.get("share.export"),
        false,
    ) && let Some(path) = files::save_toml(
        p.hwnd,
        s.get("share.export"),
        s.get("island.share_kind"),
        s.get("island.title"),
        &folder,
    ) {
        let w = &model.config.widgets[index];
        *p.notice = Some(match sonivitra_storage::layout::export_island(w, &path) {
            Ok(()) => s.fmt("share.exported", &[("file", &path.display().to_string())]),
            Err(e) => s.fmt("share.error", &[("error", &e.to_string())]),
        });
    }
    if ui.button(
        id("island.import"),
        Rect::new(c.x + 128.0, y, 120.0, 32.0),
        s.get("share.import"),
        false,
    ) && let Some(path) = files::open_toml(
        p.hwnd,
        s.get("share.import"),
        s.get("island.share_kind"),
        &folder,
    ) {
        let big = std::fs::metadata(&path).is_ok_and(|m| m.len() > 256 * 1024);
        let read = if big {
            Err(s.get("share.too_big").to_string())
        } else {
            sonivitra_storage::layout::import_island(&path).map_err(|e| match e {
                sonivitra_storage::Error::NewerVersion(_) => s.get("share.newer").to_string(),
                _ => s.get("island.share_invalid").to_string(),
            })
        };
        *p.notice = Some(match read {
            Ok(mut w) => {
                // Continua sendo a mesma ilha (mesmo id), com o resto do arquivo.
                w.id = model.config.widgets[index].id;
                let name = path
                    .file_stem()
                    .map(|n| n.to_string_lossy().into_owned())
                    .unwrap_or_default();
                model.config.widgets[index] = w;
                p.changed();
                s.fmt("island.imported", &[("name", &name)])
            }
            Err(e) => e,
        });
    }
}

/// Some depois de tantos segundos sem música (widgets; a ilha tem o dela).
fn hide_idle_setting(ui: &mut Ui, p: &mut PageCtx, model: &mut Model, index: usize) {
    let s = model.strings;
    // Segundos com uma casa decimal; 0 = nunca. Fora dos limites, fica no
    // mais próximo. Vírgula ou ponto, como o usuário digitar.
    let idle = model.config.widgets[index].hide_idle;
    let (min, max) = sonivitra_storage::IDLE_LIMITS;
    let sep = s.get("decimal_sep");
    let show = |v: f32| {
        if v.fract() == 0.0 {
            format!("{v:.0}")
        } else {
            format!("{v:.1}").replace('.', sep)
        }
    };
    let desc = s.fmt("idle.desc", &[("min", &show(min)), ("max", &show(max))]);
    let field_w = 96.0;
    let unit = s.get("idle.unit");
    let unit_w = ui.st.body.measure(unit, 200.0).0;
    let (_, c) = setting_card(
        ui,
        p,
        icon::HIDE,
        s.get("idle.title"),
        &desc,
        field_w + 8.0 + unit_w,
    );
    let cy = c.y + c.h / 2.0;
    let field = Rect::new(c.x, cy - 16.0, field_w, 32.0);
    if let Some(t) = ui.text_box(id("hide_idle"), field, &show(idle), 5) {
        let typed: String = t
            .trim()
            .replace(',', ".")
            .chars()
            .filter(|c| c.is_ascii_digit() || *c == '.')
            .collect();
        let n = match typed.parse::<f32>() {
            Ok(v) => sonivitra_storage::idle_seconds(v),
            Err(_) => idle,
        };
        if n != idle {
            model.config.widgets[index].hide_idle = n;
            p.changed();
        }
    }
    ui.text(
        unit,
        &ui.st.body,
        Rect::new(field.right() + 8.0, cy - 12.0, unit_w + 2.0, 24.0),
        ui.theme.text2,
    );
}

/// Quadros por segundo do widget `index` (na ilha: o desenho e a animação
/// de abrir e fechar).
fn fps_setting(ui: &mut Ui, p: &mut PageCtx, model: &mut Model, index: usize) {
    let s = model.strings;
    const FPS: [u32; 8] = [30, 60, 120, 144, 165, 180, 240, 0];
    let wc = &model.config.widgets[index];
    let options: Vec<String> = FPS
        .iter()
        .map(|&f| match f {
            0 => s.get("fps.display").to_string(),
            n => s.fmt("fps.value", &[("n", &n.to_string())]),
        })
        .collect();
    let sel = FPS.iter().position(|&f| f == wc.fps).unwrap_or(1);
    if let Some(i) = combo_setting(
        ui,
        p,
        "fps",
        icon::STOPWATCH,
        s.get("fps.title"),
        s.get("fps.desc"),
        &options,
        sel,
    ) {
        model.config.widgets[index].fps = FPS[i];
        p.changed();
    }
}

/// Tempo à vista com o atalho "mostrar", do widget `index`.
fn peek_seconds_setting(ui: &mut Ui, p: &mut PageCtx, model: &mut Model, index: usize) {
    let s = model.strings;
    let (lo, hi) = sonivitra_storage::PEEK_LIMITS;
    let secs = model.config.widgets[index].peek_seconds.clamp(lo, hi);
    let label = s.fmt("hotkeys.seconds", &[("n", &format!("{secs:.0}"))]);
    if let Some(v) = number_setting(
        ui,
        p,
        "peek_seconds",
        icon::STOPWATCH,
        s.get("peek_seconds"),
        &label,
        secs,
        (lo, hi),
        1.0,
    ) {
        model.config.widgets[index].peek_seconds = v;
        p.changed();
    }
}

/// A ilha recolhida de um estilo, pequena, no meio de `r` (a borda de cima
/// de `r` faz o papel da borda da tela).
fn island_thumb(
    ui: &mut Ui,
    p: &PageCtx,
    isl: &sonivitra_storage::Island,
    palette: &sonivitra_widgets::palette::Palette,
    r: Rect,
) {
    use sonivitra_widgets::island;
    let k = 0.85;
    let (w, h) = if isl.bubble() {
        (28.0, 28.0)
    } else if isl.style == "roman" {
        (220.0 * k, 30.0)
    } else if isl.tall() {
        (210.0 * k, 26.0)
    } else {
        (150.0 * k, 7.0)
    };
    let notch = isl.notch();
    let y = if notch { r.y } else { r.y + 8.0 };
    let rect = Rect::new(r.x + (r.w - w) / 2.0, y, w, h);
    let fill = palette.background;
    if notch && !isl.bubble() {
        island::paint_notch(ui.frame, rect, (h * 0.45).min(14.0), r.y, false, fill);
    } else if !isl.bubble() {
        ui.frame.fill_round_rect(rect, h / 2.0, fill);
    }
    let look = crate::modules::island_line::line_spectrum(isl, palette, ui.theme.accent);
    let c = island::Collapsed {
        rect,
        bubble: isl.bubble(),
        cover: isl.cover,
        spectrum: isl.spectrum,
        look,
        ring: isl.bubble_ring,
        angle: 0.0,
    };
    let now = sonivitra_widgets::widget::NowPlaying::default();
    island::paint_collapsed(ui.frame, palette, &now, &p.previews.levels, &c, fill, 1.0);
    if isl.tall() && isl.line_text {
        let t = island::live_text_rect(rect, isl.cover, isl.spectrum.then_some(&look));
        if isl.style == "roman" {
            ui.text(
                "夜の街に光が灯る",
                &ui.st.caption_center,
                Rect::new(t.x, t.y + 1.0, t.w, 15.0),
                palette.lyrics,
            );
            ui.text(
                "yoru no machi ni hikari",
                &ui.st.caption_center,
                Rect::new(t.x, t.y + 14.0, t.w, 15.0),
                palette.secondary,
            );
        } else {
            // Um traço no lugar da letra.
            let lr = Rect::new(t.x, t.y + t.h / 2.0 - 2.0, t.w * 0.8, 4.0);
            ui.frame
                .fill_round_rect(lr, 2.0, palette.secondary.with_alpha(0.5));
        }
    }
}

/// Estilos prontos da ilha: formato, animação e desenho de uma vez.
fn island_styles(ui: &mut Ui, p: &mut PageCtx, model: &mut Model, index: usize) {
    use sonivitra_storage::ISLAND_STYLES;
    let s = model.strings;
    section(ui, p, s.get("island.styles"));
    let cols = if p.w >= 640.0 { 3 } else { 2 };
    let gap = 8.0;
    let tile_w = (p.w - gap * (cols as f32 - 1.0)) / cols as f32;
    // Em cima, como ela fica recolhida; embaixo, aberta.
    let band = 40.0;
    let preview_h = (tile_w * 0.42).clamp(70.0, 130.0) + band;
    let label_h = 30.0;
    let tile_h = preview_h + label_h;
    let current = model.config.widgets[index].island.style.clone();
    let palette = sonivitra_widgets::palette::Palette::brand().with_island_black(true);
    for (i, name) in ISLAND_STYLES.iter().enumerate() {
        let (col, row) = (i % cols, i / cols);
        let tile = Rect::new(
            p.x + col as f32 * (tile_w + gap),
            p.y + row as f32 * (tile_h + gap),
            tile_w,
            tile_h,
        );
        let key = format!("island.style.{name}");
        let r = ui.interact(id(&key), tile, true);
        ui.card(tile);
        if r.hovered {
            ui.frame.fill_round_rect(tile, 6.0, ui.theme.subtle_hover);
        }
        if current == *name {
            ui.frame
                .stroke_round_rect(ui::inset(tile, 1.0), 6.0, 2.0, ui.theme.accent);
        }
        let area = Rect::new(
            tile.x + 12.0,
            tile.y + 12.0,
            tile.w - 24.0,
            preview_h - 16.0,
        );
        // Recolhida: a linha, o notch ou a bolha, como o estilo deixa.
        let mut isl = sonivitra_storage::Island::default();
        let _ = isl.apply_style(name);
        // A borda de cima do cartão faz o papel da borda da tela; nada sai
        // dele (o notch passa da borda e é cortado nela).
        ui.frame.push_clip(tile);
        island_thumb(
            ui,
            p,
            &isl,
            &palette,
            Rect::new(tile.x, tile.y, tile.w, band),
        );
        ui.frame.pop_clip();
        let area = Rect::new(area.x, area.y + band - 4.0, area.w, area.h - band + 4.0);
        p.previews.set_lyrics_sample(s.get("preview.lyrics"));
        p.previews.draw(
            ui.frame,
            &p.previews.island[i],
            &palette,
            area,
            s.get("preview.title"),
            s.get("preview.artist"),
            1.0,
        );
        ui.text(
            s.get(&key),
            &ui.st.body_center,
            Rect::new(tile.x + 4.0, tile.bottom() - label_h, tile.w - 8.0, 22.0),
            ui.theme.text,
        );
        ui.focus_ring(r, tile, 6.0);
        if r.clicked {
            let w = &mut model.config.widgets[index];
            if let Some(mut design) = w.island.apply_style(name) {
                // Fonte e botões são escolha do usuário, não do estilo.
                design.font = w.design.font.clone();
                design.buttons.style = w.design.buttons.style.clone();
                design.buttons.size = w.design.buttons.size;
                design.sanitize();
                w.design = design;
                w.appearance.controls = sonivitra_storage::Island::style_controls(name).into();
                // Letra com romanização: liga o que ela precisa.
                if *name == "roman" {
                    w.romanize = true;
                    let lyrics = &mut model.config.lyrics;
                    lyrics.enabled = true;
                    if lyrics.romanization == "off" {
                        lyrics.romanization = "both".into();
                    }
                }
                p.changed();
            }
        }
    }
    p.y += ISLAND_STYLES.len().div_ceil(cols) as f32 * (tile_h + gap) + 4.0;
}

/// Lado de um par (largura, altura) pelo índice.
trait AxisValue {
    fn axis_value(&self, axis: usize) -> f32;
}

impl AxisValue for (f32, f32) {
    fn axis_value(&self, axis: usize) -> f32 {
        if axis == 0 { self.0 } else { self.1 }
    }
}

/// Aba Atalhos: teclas globais, todas vazias até o usuário escolher.
fn page_hotkeys(ui: &mut Ui, p: &mut PageCtx, model: &mut Model) {
    let s = model.strings;
    page_title(ui, p, s.get("hotkeys.title"));
    let intro = s.get("hotkeys.intro");
    let h = ui.st.caption_wrap.measure(intro, p.w).1;
    ui.text(
        intro,
        &ui.st.caption_wrap,
        Rect::new(p.x, p.y, p.w, h + 2.0),
        ui.theme.text2,
    );
    p.y += h + 16.0;
    let groups: [(&str, &[(&str, &str)]); 3] = [
        (
            "hotkeys.music",
            &[
                ("play_pause", icon::PLAY),
                ("next", icon::NEXT),
                ("previous", icon::PREVIOUS),
            ],
        ),
        (
            "hotkeys.widgets",
            &[
                ("peek", icon::VIEW),
                ("click_through", icon::MOUSE),
                ("show_hide", icon::HIDE),
            ],
        ),
        (
            "island.title",
            &[("island_peek", icon::VIEW), ("island", icon::ISLAND)],
        ),
    ];
    for (head, actions) in groups {
        section(ui, p, s.get(head));
        for &(action, glyph) in actions {
            let desc_key = format!("hotkey.{action}.desc");
            let taken = model.hotkeys_failed.contains(&action);
            let desc = if taken {
                s.get("hotkeys.taken")
            } else {
                s.get(&desc_key)
            };
            let (_, c) = setting_card(
                ui,
                p,
                glyph,
                s.get(&format!("hotkey.{action}.title")),
                desc,
                200.0,
            );
            let rect = Rect::new(c.x, c.y + (c.h - 32.0) / 2.0, c.w, 32.0);
            let value = model.config.hotkeys.get(action).to_string();
            match ui.hotkey_box(
                id(&format!("hotkey.{action}")),
                rect,
                &value,
                s.get("hotkeys.none"),
                s.get("hotkeys.waiting"),
                s.get("hotkeys.need_mod"),
            ) {
                Some(ui::HotkeyEdit::Set(mods, vk)) => {
                    let text = crate::hotkeys::format(mods, vk);
                    // A mesma combinação não fica em duas ações.
                    for other in sonivitra_storage::Hotkeys::ACTIONS {
                        if model.config.hotkeys.get(other) == text {
                            model.config.hotkeys.set(other, String::new());
                        }
                    }
                    model.config.hotkeys.set(action, text);
                    p.changed();
                }
                Some(ui::HotkeyEdit::Clear) => {
                    model.config.hotkeys.set(action, String::new());
                    p.changed();
                }
                None => {}
            }
        }
    }
}

fn page_lyrics(ui: &mut Ui, p: &mut PageCtx, model: &mut Model) {
    let s = model.strings;
    page_title(ui, p, s.get("section.lyrics"));
    if let Some(v) = toggle_setting(
        ui,
        p,
        "lyrics",
        icon::LYRICS,
        s.get("lyrics.title"),
        s.get("lyrics.desc"),
        model.config.lyrics.enabled,
        s,
    ) {
        model.config.lyrics.enabled = v;
        p.changed();
    }
    if model.config.lyrics.enabled {
        let keys = sonivitra_lyrics::Provider::KEYS;
        let options: Vec<String> = keys
            .iter()
            .map(|k| s.get(&format!("source.{k}")).to_string())
            .collect();
        let sel = keys
            .iter()
            .position(|k| *k == model.config.lyrics.source)
            .unwrap_or(0);
        if let Some(i) = combo_setting(
            ui,
            p,
            "lyrics_source",
            icon::LYRICS,
            s.get("source.title"),
            s.get("source.desc"),
            &options,
            sel,
        ) {
            model.config.lyrics.source = keys[i].into();
            p.changed();
        }
        let keys = sonivitra_widgets::widget::WordSync::KEYS;
        let options: Vec<String> = keys
            .iter()
            .map(|k| s.get(&format!("words.{k}")).to_string())
            .collect();
        let sel = keys
            .iter()
            .position(|k| *k == model.config.lyrics.word_sync)
            .unwrap_or(1);
        if let Some(i) = combo_setting(
            ui,
            p,
            "word_sync",
            icon::LYRICS,
            s.get("words.title"),
            s.get("words.desc"),
            &options,
            sel,
        ) {
            model.config.lyrics.word_sync = keys[i].into();
            p.changed();
        }
        let modes = ["note", "dots", "countdown", "dim", "hide", "off"];
        let options: Vec<String> = [
            "gaps.note",
            "gaps.dots",
            "gaps.countdown",
            "gaps.dim",
            "gaps.hide",
            "gaps.off",
        ]
        .iter()
        .map(|k| s.get(k).to_string())
        .collect();
        let sel = modes
            .iter()
            .position(|m| *m == model.config.lyrics.gaps)
            .unwrap_or(0);
        if let Some(i) = combo_setting(
            ui,
            p,
            "gaps",
            icon::MUSIC,
            s.get("gaps.title"),
            s.get("gaps.desc"),
            &options,
            sel,
        ) {
            model.config.lyrics.gaps = modes[i].into();
            p.changed();
        }
        if let Some(v) = toggle_setting(
            ui,
            p,
            "blur_neighbors",
            icon::LYRICS,
            s.get("lyrics_blur.title"),
            s.get("lyrics_blur.desc"),
            model.config.lyrics.blur_neighbors,
            s,
        ) {
            model.config.lyrics.blur_neighbors = v;
            p.changed();
        }
        if model.config.lyrics.blur_neighbors {
            let amount = model.config.lyrics.blur_amount.clamp(0.05, 1.0);
            let label = format!("{:.0}%", amount * 100.0);
            if let Some(v) = slider_setting(
                ui,
                p,
                "blur_amount",
                icon::LYRICS,
                s.get("lyrics_blur.amount"),
                &label,
                amount,
                0.05,
            ) {
                model.config.lyrics.blur_amount = ((v * 20.0).round() / 20.0).max(0.05);
                p.changed();
            }
        }
        romanization_section(ui, p, model);
    }
    lyrics_credits(ui, p, s);
}

/// Seção "Romanização": como mostrar e as línguas. Japonês e chinês pedem
/// um dicionário, baixado à parte; coreano e cirílico vêm no programa.
fn romanization_section(ui: &mut Ui, p: &mut PageCtx, model: &mut Model) {
    let s = model.strings;
    section(ui, p, s.get("roman.title"));
    let modes = ["off", "both", "only"];
    let options: Vec<String> = ["roman.off", "roman.both", "roman.only"]
        .iter()
        .map(|k| s.get(k).to_string())
        .collect();
    let sel = modes
        .iter()
        .position(|m| *m == model.config.lyrics.romanization)
        .unwrap_or(0);
    if let Some(i) = combo_setting(
        ui,
        p,
        "romanization",
        icon::GLOBE,
        s.get("roman.show"),
        s.get("roman.desc"),
        &options,
        sel,
    ) {
        model.config.lyrics.romanization = modes[i].into();
        p.changed();
    }
    use crate::packs::{CHINESE, CYRILLIC, JAPANESE, KOREAN};
    pack_setting(ui, p, model, JAPANESE, "japanese");
    pack_setting(ui, p, model, CHINESE, "chinese");
    pack_setting(ui, p, model, KOREAN, "korean");
    pack_setting(ui, p, model, CYRILLIC, "cyrillic");
}

/// Língua com os dados baixados à parte: baixar, acompanhar o download e,
/// pronto, ligar e desligar ou remover.
fn pack_setting(ui: &mut Ui, p: &mut PageCtx, model: &mut Model, i: usize, key: &str) {
    use crate::packs::State;
    let s = model.strings;
    let title_key = format!("roman.{key}");
    let title = s.get(&title_key);
    // Tamanho do download: MB, ou KB para as tabelas pequenas.
    let bytes = sonivitra_update::packs::ALL[i].size as f32;
    let size = if bytes >= 1_000_000.0 {
        format!("{:.0} MB", bytes / 1_000_000.0)
    } else {
        format!("{:.0} KB", (bytes / 1000.0).max(1.0))
    };
    let button_w = |ui: &Ui, label: &str| ui.st.body.measure(label, 500.0).0 + 32.0;
    match &model.packs[i] {
        State::Missing | State::Failed(_) => {
            let desc = match &model.packs[i] {
                State::Failed(e) => s.fmt("roman.pack.failed", &[("error", e.as_str())]),
                _ => s.fmt("roman.pack.missing", &[("size", size.as_str())]),
            };
            let label = s.get("roman.pack.download");
            let w = button_w(ui, label);
            let (_, c) = setting_card(ui, p, icon::DOWNLOAD, title, &desc, w);
            let r = Rect::new(c.x, c.y + (c.h - 32.0) / 2.0, w, 32.0);
            if ui.button(id(&format!("pack.download.{key}")), r, label, true) {
                p.outcome.pack = Some(PackAction::Download(i));
            }
        }
        State::Downloading(frac) => {
            let pct = frac.map_or(String::new(), |f| format!(" {:.0}%", f * 100.0));
            let desc = s.fmt("roman.pack.downloading", &[("percent", pct.as_str())]);
            setting_card(ui, p, icon::DOWNLOAD, title, &desc, 0.0);
        }
        State::Installed => {
            let confirm_key = format!("pack.remove.{key}");
            let confirming = p.confirm.as_deref() == Some(confirm_key.as_str());
            let label = if confirming {
                s.get("remove.confirm")
            } else {
                s.get("roman.pack.remove")
            };
            let bw = button_w(ui, label);
            let on = s.get("common.on");
            let off = s.get("common.off");
            let tw = ui
                .st
                .body
                .measure(on, 500.0)
                .0
                .max(ui.st.body.measure(off, 500.0).0)
                + 52.0;
            let desc = s.fmt(&format!("roman.{key}.desc"), &[("size", size.as_str())]);
            let (_, c) = setting_card(ui, p, icon::GLOBE, title, &desc, bw + 16.0 + tw);
            let r = Rect::new(c.x, c.y + (c.h - 32.0) / 2.0, bw, 32.0);
            if ui.button(id(&confirm_key), r, label, confirming) {
                if confirming {
                    *p.confirm = None;
                    p.outcome.pack = Some(PackAction::Remove(i));
                } else {
                    *p.confirm = Some(confirm_key.clone());
                }
            }
            let l = &mut model.config.lyrics;
            let value = match i {
                crate::packs::JAPANESE => &mut l.roman_japanese,
                crate::packs::CHINESE => &mut l.roman_chinese,
                crate::packs::KOREAN => &mut l.roman_korean,
                _ => &mut l.roman_cyrillic,
            };
            if let Some(v) = ui.toggle(
                id(&format!("roman.{key}")),
                c.right(),
                c.y + c.h / 2.0,
                *value,
                on,
                off,
            ) {
                *value = v;
                p.changed();
            }
        }
    }
}

/// Créditos das fontes de letras, com o site de cada uma.
fn lyrics_credits(ui: &mut Ui, p: &mut PageCtx, s: &Strings) {
    const SITES: [(&str, &str); 3] = [
        ("Better Lyrics", "https://better-lyrics.boidu.dev/"),
        ("Unison", "https://docs.betterlyrics.org/unison"),
        ("LRCLIB", "https://lrclib.net/"),
    ];
    let button_w = |ui: &Ui, label: &str| ui.st.body.measure(label, 500.0).0 + 32.0;
    let widths: Vec<f32> = SITES.iter().map(|(n, _)| button_w(ui, n)).collect();
    let control_w = widths.iter().sum::<f32>() + 8.0 * (SITES.len() - 1) as f32;
    let (_, c) = setting_card(
        ui,
        p,
        icon::INFO,
        s.get("credits.title"),
        s.get("credits.desc"),
        control_w,
    );
    let y = c.y + (c.h - 32.0) / 2.0;
    let mut x = c.x;
    for ((name, url), w) in SITES.iter().zip(widths) {
        if ui.button(id(name), Rect::new(x, y, w, 32.0), name, false) {
            crate::modules::links::open_url(url);
        }
        x += w + 8.0;
    }
}

fn page_about(ui: &mut Ui, p: &mut PageCtx, model: &mut Model, logo: Option<&Image>) {
    let s = model.strings;
    page_title(ui, p, s.get("about.title"));
    let h = 200.0;
    let card = Rect::new(p.x, p.y, p.w, h);
    ui.card(card);
    if let Some(logo) = logo {
        // Logotipo 1683 × 400: altura 56 mantendo a proporção.
        let lh = 56.0;
        ui.frame.image(
            logo,
            Rect::new(p.x + 24.0, p.y + 24.0, lh * 1683.0 / 400.0, lh),
            0.0,
            1.0,
        );
    }
    let version = s.fmt("about.version", &[("version", env!("CARGO_PKG_VERSION"))]);
    let tx = p.x + 24.0;
    let tw = p.w - 48.0;
    ui.text(
        &version,
        &ui.st.body_strong,
        Rect::new(tx, p.y + 100.0, tw, 20.0),
        ui.theme.text,
    );
    ui.text(
        s.get("about.tagline"),
        &ui.st.body,
        Rect::new(tx, p.y + 124.0, tw, 20.0),
        ui.theme.text2,
    );
    ui.text(
        s.get("about.license"),
        &ui.st.body,
        Rect::new(tx, p.y + 148.0, tw, 20.0),
        ui.theme.text2,
    );
    p.y += h + 4.0;
    setting_card(
        ui,
        p,
        icon::LYRICS,
        s.get("about.data"),
        s.get("about.data_desc"),
        0.0,
    );
}

/// Cores rápidas oferecidas em cada elemento.
const SWATCHES: [&str; 8] = [
    "#FFFFFF", "#1C1C22", "#7B61FF", "#FF5C8A", "#FFB547", "#4CD07D", "#3FA9F5", "#B0B0B8",
];

/// Cor própria de cada elemento: amostras rápidas, campo `#RRGGBB` e voltar
/// à automática.
fn element_colors(ui: &mut Ui, p: &mut PageCtx, model: &mut Model, index: usize) {
    use sonivitra_storage::ElementColors;
    let s = model.strings;
    for key in ElementColors::KEYS {
        let value = model.config.widgets[index]
            .appearance
            .custom
            .get(key)
            .to_string();
        if let Some(v) = color_setting(ui, p, s, key, s.get(&format!("color.{key}")), &value) {
            model.config.widgets[index].appearance.custom.set(key, v);
            p.changed();
        }
    }
}

/// Uma cor escolhida: amostras, o código (`#RRGGBB`) e "Automática" (vazio).
/// Devolve a nova, se mudou.
fn color_setting(
    ui: &mut Ui,
    p: &mut PageCtx,
    s: &Strings,
    key: &str,
    label: &str,
    value: &str,
) -> Option<String> {
    use sonivitra_storage::parse_hex;
    let auto = value.is_empty();
    let dot = 22.0;
    let field_w = 96.0;
    let reset = s.get("color.auto");
    let reset_w = ui.st.body.measure(reset, 500.0).0 + 32.0;
    let control_w = SWATCHES.len() as f32 * (dot + 6.0) + 8.0 + field_w + 8.0 + reset_w;
    let desc = if auto { s.get("color.auto.desc") } else { "" };
    let (_, c) = setting_card(ui, p, icon::COLOR, label, desc, control_w);
    let cy = c.y + c.h / 2.0;
    let mut x = c.x;
    let mut chosen: Option<String> = None;
    for hex in SWATCHES {
        let r = Rect::new(x, cy - dot / 2.0, dot, dot);
        let (red, green, blue) = parse_hex(hex).unwrap_or_default();
        let color = sonivitra_render::Color::rgba(red, green, blue, 1.0);
        let resp = ui.interact(id(&format!("sw.{key}.{hex}")), r, true);
        let selected = value.eq_ignore_ascii_case(hex);
        ui.frame.fill_circle(r.x + dot / 2.0, cy, dot / 2.0, color);
        if selected || resp.hovered {
            ui.frame
                .stroke_round_rect(ui::inset(r, -3.0), dot / 2.0 + 3.0, 2.0, ui.theme.accent);
        } else {
            ui.frame
                .stroke_round_rect(r, dot / 2.0, 1.0, ui.theme.card_stroke);
        }
        ui.focus_ring(resp, r, dot / 2.0);
        if resp.clicked {
            chosen = Some(hex.to_string());
        }
        x += dot + 6.0;
    }
    x += 8.0;
    let field = Rect::new(x, cy - 16.0, field_w, 32.0);
    if let Some(t) = ui.text_box(id(&format!("hex.{key}")), field, value, 7)
        && let Some((r, g, b)) = parse_hex(&t)
    {
        chosen = Some(format!("#{r:02X}{g:02X}{b:02X}"));
    }
    x += field_w + 8.0;
    if ui.button(
        id(&format!("auto.{key}")),
        Rect::new(x, cy - 16.0, reset_w, 32.0),
        reset,
        false,
    ) && !auto
    {
        chosen = Some(String::new());
    }
    chosen.filter(|v| v != value)
}

/// Onde ficam os botões de reprodução (na página do widget e no editor).
fn controls_combo(
    ui: &mut Ui,
    p: &mut PageCtx,
    model: &Model,
    index: usize,
) -> Option<&'static str> {
    let s = model.strings;
    const CONTROLS: [&str; 4] = ["cover", "hover", "inline", "none"];
    let options: Vec<String> = CONTROLS
        .iter()
        .map(|c| s.get(&format!("controls.{c}")).to_string())
        .collect();
    let sel = CONTROLS
        .iter()
        .position(|c| *c == model.config.widgets[index].appearance.controls)
        .unwrap_or(0);
    combo_setting(
        ui,
        p,
        "controls",
        icon::PLAY,
        s.get("controls.title"),
        s.get("controls.desc"),
        &options,
        sel,
    )
    .map(|i| CONTROLS[i])
}

/// Estilo e tamanho dos botões de reprodução; devolve os botões mudados.
fn buttons_settings(
    ui: &mut Ui,
    p: &mut PageCtx,
    model: &Model,
    index: usize,
) -> Option<sonivitra_storage::design::Buttons> {
    use sonivitra_storage::design::{BUTTON_SIZE, BUTTON_STYLES};
    let s = model.strings;
    let current = &model.config.widgets[index].design.buttons;
    let mut b = current.clone();
    let options: Vec<String> = BUTTON_STYLES
        .iter()
        .map(|k| s.get(&format!("buttons.style.{k}")).to_string())
        .collect();
    let sel = BUTTON_STYLES
        .iter()
        .position(|k| *k == b.style)
        .unwrap_or(0);
    if let Some(i) = combo_setting(
        ui,
        p,
        "buttons.style",
        icon::COLOR,
        s.get("buttons.style.title"),
        s.get("buttons.style.desc"),
        &options,
        sel,
    ) {
        b.style = BUTTON_STYLES[i].into();
    }
    if let Some(v) = number_setting(
        ui,
        p,
        "buttons.size",
        icon::RESIZE,
        s.get("buttons.size"),
        &format!("{:.0}%", b.size),
        b.size,
        BUTTON_SIZE,
        5.0,
    ) {
        b.size = v;
    }
    (b != *current).then_some(b)
}

/// Cartões de atualização. Na página Widgets só aparecem a pergunta da
/// primeira vez e uma versão nova não ignorada; em Geral, sempre o estado.
fn update_cards(ui: &mut Ui, p: &mut PageCtx, model: &mut Model, general: bool) {
    use crate::updater::Status;
    let s = model.strings;
    let version = env!("CARGO_PKG_VERSION");
    let button_w = |ui: &Ui, label: &str| ui.st.body.measure(label, 500.0).0 + 32.0;

    // Pergunta da primeira vez (só fora de Geral, onde o botão já responde).
    if !general && model.config.updates.check == "ask" {
        let (allow, deny) = (s.get("update.allow"), s.get("update.deny"));
        let (wa, wd) = (button_w(ui, allow), button_w(ui, deny));
        let (_, c) = setting_card(
            ui,
            p,
            icon::UPDATE,
            s.get("update.ask.title"),
            s.get("update.desc"),
            wa + wd + 8.0,
        );
        let y = c.y + (c.h - 32.0) / 2.0;
        if ui.button(id("update.allow"), Rect::new(c.x, y, wa, 32.0), allow, true) {
            model.config.updates.check = "on".into();
            p.changed();
            p.outcome.update = Some(UpdateAction::Check);
        }
        if ui.button(
            id("update.deny"),
            Rect::new(c.x + wa + 8.0, y, wd, 32.0),
            deny,
            false,
        ) {
            model.config.updates.check = "off".into();
            p.changed();
        }
        p.y += 8.0;
    }

    let skipped = |v: &str| model.config.updates.skip == v;
    let (title, desc, buttons): (String, String, Vec<(&str, &str, bool)>) = match model.update {
        Status::Available(r) if general || !skipped(&r.version) => {
            let mut b = Vec::new();
            if r.installable() {
                b.push(("update.install", s.get("update.install"), true));
            } else {
                b.push(("update.page", s.get("update.page"), true));
            }
            b.push(("update.notes", s.get("update.notes"), false));
            if !skipped(&r.version) {
                b.push(("update.skip", s.get("update.skip"), false));
            }
            // Só o aviso: as notas ficam no botão "Novidades".
            let desc = if r.installable() {
                String::new()
            } else {
                s.get("update.manual").to_string()
            };
            (
                s.fmt("update.available", &[("version", r.version.as_str())]),
                desc,
                b,
            )
        }
        Status::Downloading(r, frac) => {
            let pct = frac.map_or(String::new(), |f| format!(" {:.0}%", f * 100.0));
            (
                s.fmt(
                    "update.downloading",
                    &[("version", r.version.as_str()), ("percent", &pct)],
                ),
                s.get("update.downloading.desc").to_string(),
                Vec::new(),
            )
        }
        Status::Installing(r) | Status::Installed(r) => (
            s.fmt("update.installing", &[("version", r.version.as_str())]),
            s.get("update.installing.desc").to_string(),
            Vec::new(),
        ),
        Status::Failed(e) if general => (
            s.get("update.failed").to_string(),
            e.clone(),
            vec![("update.check", s.get("update.check"), false)],
        ),
        Status::Checking if general => (
            s.get("update.checking").to_string(),
            String::new(),
            Vec::new(),
        ),
        Status::UpToDate if general => (
            s.fmt("update.uptodate", &[("version", version)]),
            String::new(),
            vec![("update.check", s.get("update.check"), false)],
        ),
        Status::Idle if general => (
            s.fmt("update.current", &[("version", version)]),
            String::new(),
            vec![("update.check", s.get("update.check"), false)],
        ),
        _ => return,
    };
    let widths: Vec<f32> = buttons.iter().map(|b| button_w(ui, b.1)).collect();
    let control_w = widths.iter().sum::<f32>() + 8.0 * buttons.len().saturating_sub(1) as f32;
    let (_, c) = setting_card(ui, p, icon::UPDATE, &title, &desc, control_w);
    let y = c.y + (c.h - 32.0) / 2.0;
    let mut x = c.x;
    for ((key, label, accent), w) in buttons.into_iter().zip(widths) {
        if ui.button(id(key), Rect::new(x, y, w, 32.0), label, accent) {
            match (key, model.update) {
                ("update.install", _) => p.outcome.update = Some(UpdateAction::Install),
                ("update.check", _) => p.outcome.update = Some(UpdateAction::Check),
                ("update.page" | "update.notes", Status::Available(r)) => {
                    crate::modules::links::open_url(&r.page)
                }
                ("update.skip", Status::Available(r)) => {
                    model.config.updates.skip = r.version.clone();
                    p.changed();
                }
                _ => {}
            }
        }
        x += w + 8.0;
    }
    if !general {
        p.y += 8.0;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nome_curto_do_aplicativo() {
        assert_eq!(app_label("Spotify.exe"), "Spotify");
        assert_eq!(
            app_label("AppleInc.AppleMusicWin_nzyj5cx40ttqa!App"),
            "AppleMusicWin"
        );
        assert_eq!(app_label("Chrome"), "Chrome");
    }
}
