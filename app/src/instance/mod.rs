//! Um widget em execução: janela, superfície, aparência e estado de animação.
//!
//! Aqui fica o que é comum a todo widget; o resto está nos arquivos ao lado:
//! quadro de animação, botões, cores, mouse, área de trabalho, barra e ilha.

use std::time::{Duration, Instant};

use sonivitra_media::Control;
use sonivitra_platform::appearance::Appearance;
use sonivitra_platform::monitor::Anchor;
use sonivitra_render::{Graphics, Surface};
use sonivitra_storage::design::BarStyle;
use sonivitra_storage::{Design, WidgetConfig};
use sonivitra_widgets::palette::Palette;
use sonivitra_widgets::widget::{
    BarOrder, Button, ControlsView, MediaWidget, Romanization, WordSync,
};

use crate::host::{Changes, Host, Placement};
use crate::instance::{
    controls::controls_for, island::ISLAND_MARGIN, island::IslandState, taskbar::taskbar_request,
};
use crate::select::Mode;

pub(crate) mod controls;
pub(crate) mod desktop;
pub(crate) mod flyout;
pub(crate) mod frame;
pub(crate) mod island;
pub(crate) mod mouse;
pub(crate) mod palette;
pub(crate) mod taskbar;

/// Margem em volta do widget quando os efeitos podem passar das bordas.
pub(crate) const OVERFLOW: f32 = 56.0;

/// Duração do aparecer/sumir (ver estados visuais).
pub(crate) const FADE: Duration = Duration::from_millis(400);
pub(crate) const CARD_FADE: Duration = Duration::from_millis(140);

/// Constante de tempo das transições dos botões (aparecer, destaque, toque,
/// tocar↔pausar): ~95% do caminho em 3×.
pub(crate) const CONTROLS_TAU: f32 = 0.06;

pub(crate) const MORPH_TAU: f32 = 0.09;

/// Depois de rolar a letra sincronizada à mão, quanto tempo até ela voltar
/// a acompanhar a música.
pub(crate) const LYRICS_RETURN: Duration = Duration::from_secs(8);

/// Troca de cores entre faixas.
pub(crate) const PALETTE_TAU: f32 = 0.25;

/// Resultado de um evento de mouse.
pub enum MouseOutcome {
    None,
    /// Comando para o player.
    Command(Control),
    /// O widget foi arrastado para uma nova posição (a salvar).
    Moved(Placement),
    /// Roda do mouse: muda o volume do player (dentes, positivo = mais alto).
    Volume(f32),
    /// A bolha da ilha foi arrastada: novo lugar na área útil, em DIP.
    IslandMoved([f32; 2]),
    /// Clique na capa ou no nome: traz o player para a frente.
    OpenPlayer,
}

pub struct Instance {
    /// Identificador na configuração.
    pub id: u32,
    pub name: String,
    /// Como a fonte é escolhida.
    pub mode: Mode,
    /// Fonte seguida agora (identificador do aplicativo em minúsculas);
    /// `None` = nenhuma sessão permitida.
    pub source_key: Option<String>,
    pub(crate) hidden: bool,
    /// Some depois deste tempo sem música tocando.
    pub(crate) hide_idle: Option<Duration>,
    /// Desde quando nada toca.
    pub(crate) idle_since: Option<Instant>,
    /// Pausado por tela cheia: não desenha nem pede análise.
    pub(crate) paused: bool,
    /// Posição travada: sem arraste.
    pub(crate) locked: bool,
    pub(crate) host: Host,
    pub(crate) surface: Surface,
    pub(crate) view: MediaWidget,
    pub(crate) opacity: f32,
    pub(crate) interval: Option<Duration>,
    pub(crate) next_frame: Instant,
    /// Já desenhou o estado parado; não precisa redesenhar até algo mudar.
    pub(crate) drawn_settled: bool,
    pub frames: u32,
    /// Mouse sobre o widget, botão sob ele e botão pressionado.
    pub(crate) mouse_inside: bool,
    pub(crate) hover: Option<Button>,
    pub(crate) pressed: Option<Button>,
    /// Link do crédito da letra apertado (abre ao soltar em cima dele).
    pub(crate) pressed_link: Option<String>,
    /// Clique começou no botão que volta a letra para a linha cantada.
    pub(crate) pressed_return: bool,
    pub(crate) return_hover: bool,
    pub(crate) link_hover: bool,
    /// Estado dos botões como está na tela, aproximando-se do alvo a cada quadro.
    pub(crate) shown: ControlsView,
    /// Cores da capa (`true`) ou da marca.
    /// Paleta: `cover`, `brand`, `accent` ou `wallpaper`.
    pub(crate) colors: String,
    pub(crate) custom_colors: sonivitra_storage::ElementColors,
    /// Claro ou escuro (`auto`, `dark`, `light`).
    pub(crate) theme: String,
    /// Fundo desfocado aplicado à janela agora.
    pub(crate) blur: bool,
    /// Cores na tela, aproximando-se das da faixa atual.
    pub(crate) palette: Palette,
    /// Passagem de cliques escolhida (widgets da área de trabalho) e se os
    /// cliques atravessam agora (não atravessam sobre os botões).
    pub(crate) click_through: bool,
    pub(crate) through_pass: bool,
    /// Com a passagem de cliques, os botões também deixam passar.
    pub(crate) click_through_all: bool,
    /// Recebe o mouse também por cima de um jogo ou tela cheia.
    pub(crate) fullscreen_mouse: bool,
    /// Há uma tela cheia no monitor dele, e se por isso (ou pelo cursor
    /// escondido) o mouse não vale para ele agora.
    pub(crate) under_fullscreen: bool,
    pub(crate) mouse_away: bool,
    /// Ilha: cores da linha recolhida (a cor da ilha e as cores próprias
    /// dela); o widget aberto usa [`Self::palette`].
    pub(crate) line_palette: Palette,
    /// Preferências do Windows (contraste, transparência, texto, animações).
    pub(crate) appearance: Appearance,
    /// Na barra de tarefas: largura pedida e mínima (DIP), e o lugar.
    pub(crate) taskbar: Option<(f32, f32)>,
    pub(crate) bar_spot: taskbar::BarSpot,
    /// Na barra: itens em ordem e a letra no lugar do artista.
    pub(crate) bar_items: Vec<String>,
    pub(crate) bar_lyrics: bool,
    pub(crate) bar_style: BarStyle,
    /// Efeito da letra na barra, com as cores dele.
    pub(crate) bar_fx: Option<sonivitra_storage::effects::Effect>,
    /// Largura do tamanho do texto, o que ele pede e a música medida.
    pub(crate) bar_adaptive: bool,
    pub(crate) bar_fit: Option<taskbar::BarFit>,
    pub(crate) bar_key: Option<taskbar::BarKey>,
    /// Clicar na capa ou no nome abre o player.
    pub(crate) open_player: bool,
    pub(crate) pressed_track: bool,
    /// Cartão flutuante deste widget da barra; `card`: este é o cartão.
    pub(crate) flyout: flyout::Flyout,
    pub(crate) card: bool,
    /// Como mostrar a romanização das letras (opção geral).
    pub romanization: Romanization,
    /// Este widget aplica a romanização (escolha do widget).
    pub romanize: bool,
    pub word_sync: WordSync,
    /// Ilha: destaque por sílaba da linha recolhida.
    pub line_word_sync: WordSync,
    pub gaps: sonivitra_widgets::widget::Gaps,
    pub blur_lyrics: f32,
    /// Rolagem da letra com a roda do mouse (DIP), quando rolou por último
    /// e de qual letra (outra letra zera a rolagem).
    pub(crate) lyrics_scroll: f32,
    pub(crate) lyrics_scrolled_at: Instant,
    pub(crate) lyrics_seen: usize,
    /// Sempre por cima (escolha do usuário).
    pub(crate) on_top: bool,
    /// Velocidade das animações dele.
    pub(crate) anim_speed: f32,
    /// Aplicativos em que ele some (ilha, ou widget sempre por cima) e se
    /// um deles está em uso agora.
    pub(crate) hide_in: Vec<String>,
    pub(crate) app_hidden: bool,
    /// Aplicativos em que ele fica sempre à vista e se um deles está em uso.
    pub(crate) show_in: Vec<String>,
    pub(crate) app_shown: bool,
    /// Atalho "mostrar": por cima de tudo até esta hora; depois some
    /// suavemente e volta ao lugar de sempre.
    pub(crate) peek_until: Option<Instant>,
    /// Escondido pelo atalho "mostrar e esconder".
    pub global_hidden: bool,
    /// Arrastando a barra de progresso: fração da faixa sob o mouse.
    pub(crate) seeking: Option<f32>,
    /// Último ponto do mouse (DIP do desenho), para a roda saber onde está.
    pub(crate) pointer_at: Option<(f32, f32)>,
    /// Roda do mouse muda o volume (opção geral).
    pub wheel_volume: bool,
    /// Atraso manual da letra, em ms.
    pub lyrics_offset: i64,
    /// Aparece com o atalho "mostrar".
    pub(crate) accept_peek: bool,
    /// Por quanto tempo, em segundos.
    pub peek_seconds: f32,
    /// É a ilha (recolhida até o mouse passar).
    pub(crate) island: Option<IslandState>,
    /// Janela para o OBS: o tamanho dela (pixels por DIP do desenho).
    pub(crate) obs: Option<f32>,
    /// A janela para o OBS está aberta e vazia (nada tocando).
    pub(crate) obs_blank: bool,
}

/// Margem para os efeitos passarem das bordas (DIP do desenho).
/// Clicar na capa ou no nome abre o player: na barra e no cartão dela.
fn opens_player(config: &WidgetConfig) -> bool {
    let p = &config.placement;
    p.taskbar_open_player && (p.on_taskbar() || p.on_flyout())
}

pub(crate) fn overflow_of(design: &Design) -> f32 {
    // A sombra também precisa da margem para aparecer.
    if design.overflow || design.background.shadow > 0.0 {
        OVERFLOW
    } else {
        0.0
    }
}

pub(crate) fn idle_after(config: &WidgetConfig) -> Option<Duration> {
    // A ilha tem o próprio "sem música" (encolher ou sumir).
    (config.hide_idle > 0.0 && !config.placement.on_island())
        .then(|| Duration::from_secs_f32(config.hide_idle))
}

/// Intervalo entre quadros; `None` = a frequência do monitor. Na janela para
/// o OBS ela não serve de medida: sem escolha, 60 por segundo.
fn frame_interval(config: &WidgetConfig) -> Option<Duration> {
    let fps = match config.fps {
        0 if config.placement.on_obs() => 60,
        n => n,
    };
    (fps > 0).then(|| Duration::from_secs_f64(1.0 / fps as f64))
}

/// Tamanho da janela para o OBS em pixels, com a margem dos efeitos. O
/// tamanho do texto do Windows e a escala da tela não entram: na transmissão
/// ela é sempre igual.
fn obs_size(view: &MediaWidget, scale: f32) -> (i32, i32) {
    obs_pixels(view.design(), scale)
}

/// Como [`obs_size`], a partir do desenho.
pub(crate) fn obs_pixels(design: &Design, scale: f32) -> (i32, i32) {
    let margin = 2.0 * overflow_of(design);
    let px = |v: f32| ((v + margin) * scale).round().max(1.0) as i32;
    (px(design.size[0]), px(design.size[1]))
}

/// Tamanho do widget com o tamanho do texto do Windows aplicado.
pub(crate) fn scaled((w, h): (f32, f32), appearance: &Appearance) -> (f32, f32) {
    (w * appearance.text_scale, h * appearance.text_scale)
}

/// Onde o widget da área de trabalho fica.
fn placement_of(config: &WidgetConfig) -> Placement {
    let p = &config.placement;
    Placement {
        monitor: p.monitor.clone(),
        anchor: Anchor::parse(&p.anchor).unwrap_or_default(),
        offset_dip: (p.offset[0], p.offset[1]),
    }
}

/// Com a passagem de cliques, os botões também passam; e o mouse vale por
/// cima de um jogo. Na ilha, as opções são as dela.
fn mouse_options(config: &WidgetConfig) -> (bool, bool) {
    let (p, i) = (&config.placement, &config.island);
    if p.on_island() {
        (i.click_through_all, i.fullscreen_mouse)
    } else {
        (p.click_through_all, p.fullscreen_mouse)
    }
}

impl Instance {
    pub fn new(
        graphics: &Graphics,
        config: &WidgetConfig,
        appearance: &Appearance,
    ) -> windows::core::Result<Self> {
        let placement = placement_of(config);
        let taskbar = taskbar_request(config);
        let controls = controls_for(config);
        let island = config
            .placement
            .on_island()
            .then(|| IslandState::new(config));
        let obs = config.placement.on_obs().then_some(config.obs.scale);
        let (mut view, mut host) = match taskbar {
            _ if obs.is_some() => {
                let design = config.drawn_design();
                let mut view = MediaWidget::new(graphics, &design)?;
                view.overflow = overflow_of(&design);
                view.linear_blend = true;
                (view, Host::create_for_obs(&config.name)?)
            }
            _ if island.is_some() => {
                let view = MediaWidget::new(graphics, &config.drawn_design())?;
                let mut host = Host::create_fixed()?;
                host.set_margin_dip(ISLAND_MARGIN);
                (view, host)
            }
            _ if config.placement.on_flyout() => (
                MediaWidget::new(graphics, &config.design)?,
                Host::create_fixed()?,
            ),
            Some((width, ..)) => (
                MediaWidget::new(
                    graphics,
                    &Design::taskbar(
                        width,
                        48.0,
                        &config.placement.taskbar_items,
                        config.placement.taskbar_lyrics,
                        config.placement.bar_style(),
                    ),
                )?,
                Host::create_on_taskbar()?,
            ),
            None => {
                let mut view = MediaWidget::new(graphics, &config.design)?;
                let mut host = Host::create(scaled(view.size(), appearance), placement)?;
                view.overflow = overflow_of(&config.design);
                host.set_margin_dip(view.overflow * appearance.text_scale);
                (view, host)
            }
        };
        let mut island = island;
        if let Some(st) = &mut island {
            st.load_pictures(graphics);
            st.geom = st.geometry(view.size(), appearance.text_scale);
            host.set_fixed(st.geom.window);
            host.set_snap_body(st.geom.snap_body());
            host.set_click_through(true);
        } else if let Some(scale) = obs {
            host.set_offscreen(obs_size(&view, scale));
        } else {
            host.set_click_through(config.placement.click_through);
        }
        if taskbar.is_none() && island.is_none() && obs.is_none() {
            host.set_on_top(config.placement.on_top);
        }
        let r = host.target_rect();
        let text_scale = if taskbar.is_some() {
            1.0
        } else {
            appearance.text_scale
        };
        let dpi = match &island {
            Some(st) => st.geom.scale * 96.0,
            None if obs.is_some() => obs.unwrap_or(1.0) * 96.0,
            None => host.monitor().dpi as f32 * text_scale,
        };
        let surface = graphics.surface(
            host.hwnd,
            (r.right - r.left) as u32,
            (r.bottom - r.top) as u32,
            dpi,
        )?;
        view.bar_order = BarOrder::parse(&config.appearance.bar_order).unwrap_or_default();
        view.bar_words = config.placement.taskbar_lyrics_words;
        view.bar_marquee = config.placement.taskbar_marquee || config.placement.on_flyout();
        view.marquee_speed.set(config.marquee());
        view.no_lyrics
            .set(sonivitra_widgets::island::NoLyrics::parse(
                &config.island.no_lyrics,
            ));
        view.controls = controls;
        let blur = config.design.background.blur
            && !config.design.background.shaped()
            && config.placement.is_widget()
            && taskbar.is_none();
        if blur {
            host.set_blur(true);
            view.window_fade = true;
            if appearance.high_contrast.is_none() {
                host.set_fade(config.design.opacity);
            }
        }
        Ok(Self {
            id: config.id,
            name: config.name.clone(),
            mode: Mode::from_config(&config.source),
            source_key: None,
            hidden: config.hidden,
            hide_idle: idle_after(config),
            idle_since: None,
            paused: false,
            locked: config.placement.locked
                || taskbar.is_some()
                || (island.is_some() && !config.island.bubble_free()),
            host,
            surface,
            view,
            opacity: 0.0,
            interval: frame_interval(config),
            next_frame: Instant::now(),
            drawn_settled: false,
            frames: 0,
            mouse_inside: false,
            hover: None,
            pressed: None,
            pressed_link: None,
            pressed_return: false,
            return_hover: false,
            link_hover: false,
            shown: ControlsView::default(),
            colors: config.appearance.colors.clone(),
            custom_colors: config.appearance.custom.clone(),
            theme: config.appearance.theme.clone(),
            blur,
            palette: Palette::brand(),
            line_palette: Palette::brand(),
            click_through: config.placement.click_through && !config.placement.on_island(),
            through_pass: config.placement.click_through && !config.placement.on_island(),
            click_through_all: mouse_options(config).0,
            fullscreen_mouse: mouse_options(config).1,
            under_fullscreen: false,
            mouse_away: false,
            appearance: *appearance,
            taskbar,
            bar_spot: taskbar::BarSpot::of(config),
            bar_items: config.placement.taskbar_items.clone(),
            bar_lyrics: config.placement.taskbar_lyrics,
            bar_style: config.placement.bar_style(),
            bar_fx: config.design.effects.lyrics.clone(),
            bar_adaptive: config.placement.taskbar_adaptive,
            bar_fit: None,
            bar_key: None,
            open_player: opens_player(config),
            pressed_track: false,
            flyout: flyout::Flyout::new(config),
            card: config.placement.on_flyout(),
            romanization: Romanization::Off,
            romanize: config.romanize,
            word_sync: WordSync::default(),
            line_word_sync: WordSync::default(),
            gaps: Default::default(),
            blur_lyrics: 0.0,
            lyrics_scroll: 0.0,
            lyrics_scrolled_at: Instant::now(),
            lyrics_seen: 0,
            on_top: config.placement.on_top && taskbar.is_none(),
            hide_in: config.placement.hide_in.clone(),
            anim_speed: config.animation_speed(),
            app_hidden: false,
            show_in: config.placement.show_in.clone(),
            app_shown: false,
            accept_peek: config.placement.peek,
            peek_seconds: config.peek_seconds,
            peek_until: None,
            global_hidden: false,
            seeking: None,
            pointer_at: None,
            wheel_volume: true,
            lyrics_offset: 0,
            island,
            obs,
            obs_blank: false,
        })
    }

    /// Fica na barra de tarefas?
    pub fn on_taskbar(&self) -> bool {
        self.taskbar.is_some()
    }

    /// É a ilha?
    pub fn is_island(&self) -> bool {
        self.island.is_some()
    }

    /// É uma janela para o OBS?
    pub fn is_obs(&self) -> bool {
        self.obs.is_some()
    }

    /// Widget comum, na área de trabalho ou na barra?
    pub fn is_widget(&self) -> bool {
        !self.is_island() && !self.is_obs()
    }

    /// Onde o widget aberto começa na janela, em DIP.
    pub(crate) fn origin(&self) -> (f32, f32) {
        match &self.island {
            Some(st) => (st.geom.card.x, st.geom.card.y),
            None => (self.view.overflow, self.view.overflow),
        }
    }

    /// Preferências do Windows mudaram.
    pub fn set_appearance(&mut self, appearance: &Appearance) -> windows::core::Result<()> {
        // Na barra, a altura é a da barra: o texto do Windows não muda o tamanho.
        let rescale = appearance.text_scale != self.appearance.text_scale && self.taskbar.is_none();
        self.appearance = *appearance;
        self.flyout.restart();
        self.fade_window();
        self.drawn_settled = false;
        self.next_frame = Instant::now();
        if self.island.is_some() {
            return self.layout_island();
        }
        if rescale {
            // O widget inteiro cresce com o texto, mantendo as proporções.
            self.host.set_size_dip(scaled(self.view.size(), appearance));
            self.host
                .set_margin_dip(self.view.overflow * appearance.text_scale);
            self.apply_changes(Changes::default())?;
        }
        Ok(())
    }

    /// Usa a cor do papel de parede do monitor em que está.
    pub fn follow_wallpaper(&mut self) {
        let uses = |s: &str| s == "wallpaper";
        let line = self.island.as_ref().is_some_and(|st| uses(&st.cfg.color));
        if !uses(&self.colors) && !line {
            return;
        }
        let color = match &self.island {
            Some(st) => crate::wallpaper::of(st.monitor.as_deref()),
            // Fora da tela, para o OBS: o do principal.
            None if self.obs.is_some() => crate::wallpaper::of(None),
            None => crate::wallpaper::of(Some(&self.host.monitor().device)),
        };
        if color != self.appearance.wallpaper {
            self.appearance.wallpaper = color;
            self.drawn_settled = false;
            self.next_frame = Instant::now();
        }
    }

    pub fn reconfigure(
        &mut self,
        graphics: &Graphics,
        config: &WidgetConfig,
    ) -> windows::core::Result<()> {
        if let Some(st) = &mut self.island {
            st.saved = config.island.clone();
            st.cfg = st.shown();
            st.monitor = config.placement.monitor.clone();
            st.load_pictures(graphics);
            let design = config.drawn_design();
            if design != *self.view.design() {
                self.view.set_design(graphics, &design)?;
            }
        } else if self.taskbar.is_none() && config.drawn_design() != *self.view.design() {
            let design = config.drawn_design();
            let overflow = overflow_of(&design);
            let resize = design.size != self.view.design().size || overflow != self.view.overflow;
            self.view.set_design(graphics, &design)?;
            self.view.overflow = overflow;
            if resize {
                self.host
                    .set_margin_dip(overflow * self.appearance.text_scale);
                self.host
                    .set_size_dip(scaled(self.view.size(), &self.appearance));
                self.apply_changes(Changes::default())?;
            }
        }
        if self.obs.is_some() {
            if self.obs != Some(config.obs.scale) {
                self.obs = Some(config.obs.scale);
                self.apply_changes(Changes::default())?;
            }
            if self.name != config.name {
                self.host.set_title(&config.name);
            }
        }
        self.name = config.name.clone();
        let mode = Mode::from_config(&config.source);
        if mode != self.mode {
            self.mode = mode;
            self.source_key = None;
        }
        self.hidden = config.hidden;
        self.hide_idle = idle_after(config);
        self.romanize = config.romanize;
        self.locked = config.placement.locked
            || self.taskbar.is_some()
            || (self.island.is_some() && !config.island.bubble_free());
        (self.click_through_all, self.fullscreen_mouse) = mouse_options(config);
        if self.is_widget() {
            if self.taskbar.is_none() && !self.card {
                let before = self.host.monitor().device;
                self.host.set_placement(placement_of(config));
                if self.host.monitor().device != before {
                    self.apply_changes(Changes::default())?;
                }
            }
            self.mouse_away = false;
            self.click_through = config.placement.click_through;
            self.through_pass = self.click_through;
            self.host.set_click_through(config.placement.click_through);
        }
        self.on_top = config.placement.on_top && self.taskbar.is_none() && self.island.is_none();
        self.hide_in = config.placement.hide_in.clone();
        self.show_in = config.placement.show_in.clone();
        if !self.watches_apps() {
            // Sem listas ninguém mais olha o aplicativo em uso.
            self.set_foreground_app(None);
        }
        self.anim_speed = config.animation_speed();
        self.accept_peek = config.placement.peek;
        self.peek_seconds = config.peek_seconds;
        if self.taskbar.is_none() && self.is_widget() {
            self.host.set_on_top(self.on_top);
        }
        self.view.bar_order = BarOrder::parse(&config.appearance.bar_order).unwrap_or_default();
        self.view.bar_words = config.placement.taskbar_lyrics_words;
        self.view.bar_marquee = config.placement.taskbar_marquee;
        self.view.marquee_speed.set(config.marquee());
        self.view
            .no_lyrics
            .set(sonivitra_widgets::island::NoLyrics::parse(
                &config.island.no_lyrics,
            ));
        self.view.controls = controls_for(config);
        self.taskbar = taskbar_request(config);
        self.bar_spot = taskbar::BarSpot::of(config);
        let (items, lyrics, style) = (
            &config.placement.taskbar_items,
            config.placement.taskbar_lyrics,
            config.placement.bar_style(),
        );
        let fx = &config.design.effects.lyrics;
        if *items != self.bar_items
            || lyrics != self.bar_lyrics
            || style != self.bar_style
            || *fx != self.bar_fx
        {
            self.bar_fx = fx.clone();
            self.bar_items = items.clone();
            self.bar_lyrics = lyrics;
            self.bar_style = style;
            self.bar_key = None;
            if self.taskbar.is_some() {
                let [w, h] = self.view.design().size;
                let fresh = self.bar_design((w, h));
                self.view.set_design(graphics, &fresh)?;
            }
        }
        self.open_player = opens_player(config);
        // As opções mudaram: o cartão é refeito na próxima vez que abrir.
        self.flyout = flyout::Flyout::new(config);
        self.bar_adaptive = config.placement.taskbar_adaptive;
        self.interval = frame_interval(config);
        // O acrílico do Windows é retangular: só com o formato de sempre.
        let blur = config.design.background.blur
            && !config.design.background.shaped()
            && config.placement.is_widget()
            && self.taskbar.is_none();
        if blur != self.blur {
            self.blur = blur;
            self.host.set_blur(blur);
        }
        self.view.window_fade = blur;
        self.fade_window();
        self.colors = config.appearance.colors.clone();
        self.custom_colors = config.appearance.custom.clone();
        self.theme = config.appearance.theme.clone();
        self.next_frame = Instant::now();
        self.drawn_settled = false;
        self.layout_island()
    }

    /// Com o desfoque do Windows, a opacidade do widget inteiro vai na janela.
    fn fade_window(&mut self) {
        let fade = if self.blur && self.appearance.high_contrast.is_none() {
            self.view.design().opacity
        } else {
            1.0
        };
        self.host.set_fade(fade);
    }

    pub fn apply_changes(&mut self, changes: Changes) -> windows::core::Result<()> {
        if self.island.is_some() {
            return self.layout_island();
        }
        if let Some(scale) = self.obs {
            let (w, h) = obs_size(&self.view, scale);
            self.host.set_offscreen((w, h));
            self.drawn_settled = false;
            self.obs_blank = false;
            return self.surface.resize(w as u32, h as u32, scale * 96.0);
        }
        self.host.apply(changes);
        if self.taskbar.is_some() {
            // Tamanho e escala vêm da leitura da barra ([`Self::place_on_taskbar`]).
            self.drawn_settled = false;
            return Ok(());
        }
        let r = self.host.target_rect();
        let dpi = self.host.monitor().dpi as f32 * self.appearance.text_scale;
        self.drawn_settled = false;
        self.surface
            .resize((r.right - r.left) as u32, (r.bottom - r.top) as u32, dpi)
    }

    pub fn monitor(&self) -> windows::Win32::Graphics::Gdi::HMONITOR {
        if self.taskbar.is_some() {
            // Escondida, a janela pode estar em qualquer lugar: vale a barra.
            return self.host.monitor().handle;
        }
        self.host.monitor_handle()
    }

    /// Aplicativo em uso agora (`chrome.exe`): na lista branca, fica à vista
    /// por cima dele; na negra, some (a ilha sempre; o widget só sempre por
    /// cima, senão já fica atrás).
    pub fn set_foreground_app(&mut self, app: Option<&str>) {
        let listed = |list: &[String]| app.is_some_and(|a| list.iter().any(|h| h == a));
        // Na barra e no OBS ele não fica atrás de janela nenhuma.
        let floats = self.island.is_some() || (self.is_widget() && self.taskbar.is_none());
        let shown = floats && listed(&self.show_in);
        let applies = self.island.is_some() || self.on_top;
        let hidden = applies && !shown && listed(&self.hide_in);
        if (hidden, shown) == (self.app_hidden, self.app_shown) {
            return;
        }
        self.app_hidden = hidden;
        self.app_shown = shown;
        if self.is_widget() {
            self.host.set_app_top(shown);
        }
        self.drawn_settled = false;
        self.next_frame = Instant::now();
    }

    /// Tela cheia no monitor dele (jogo, vídeo), assim que aparece.
    pub fn set_under_fullscreen(&mut self, on: bool) {
        if on && !self.under_fullscreen {
            // O jogo pode ter entrado por cima.
            self.host.lift();
        }
        self.under_fullscreen = on;
    }

    /// O mouse é do programa que está atrás: ele escondeu ou prendeu o
    /// cursor, ou ocupa a tela inteira. A janela não o recebe nem mexe nele.
    pub(crate) fn mouse_elsewhere(&self) -> bool {
        crate::host::cursor_hidden()
            || !self.fullscreen_mouse && (self.under_fullscreen || crate::host::cursor_confined())
    }

    /// Algum aplicativo na lista negra ou na branca.
    pub fn watches_apps(&self) -> bool {
        !self.hide_in.is_empty() || !self.show_in.is_empty()
    }

    /// Pausa ou retoma; devolve `true` se mudou.
    pub fn set_paused(&mut self, paused: bool) -> bool {
        let changed = paused != self.paused;
        self.paused = paused;
        if changed {
            self.drawn_settled = false;
            self.next_frame = Instant::now();
        }
        changed
    }

    /// Precisa do áudio da fonte (visível e não pausado).
    pub fn consumes(&self) -> bool {
        !self.hidden && (!self.paused || self.peek_until.is_some() || self.app_shown)
    }

    pub fn hwnd(&self) -> isize {
        self.host.hwnd.0 as isize
    }

    /// Mostra a letra (para saber se vale buscar).
    pub fn shows_lyrics(&self) -> bool {
        let strip = self
            .island
            .as_ref()
            .is_some_and(|st| st.cfg.tall() && st.cfg.line_text);
        // Na barra, o desenho fica sem a letra quando a música não tem uma:
        // vale a opção, para a próxima música ser procurada.
        let bar = self.taskbar.is_some() && self.bar_lyrics;
        (self.view.design().lyrics.visible || bar || strip) && !self.hidden
    }

    /// Algo novo para mostrar (faixa, capa): redesenha mesmo se estava parado.
    pub fn invalidate(&mut self) {
        self.drawn_settled = false;
    }
}
