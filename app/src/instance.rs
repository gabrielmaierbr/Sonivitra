//! Um widget em execução: janela, superfície, aparência e estado de animação.

use std::time::{Duration, Instant};

use sonivitra_media::{Control, PlaybackState};
use sonivitra_platform::appearance::Appearance;
use sonivitra_platform::monitor::Anchor;
use sonivitra_platform::taskbar::{Align, OverlayPlacement, OverlayRequest, Snapshot};
use sonivitra_render::{Color, Graphics, Surface};
use sonivitra_storage::design::BarStyle;
use sonivitra_storage::{Design, WidgetConfig};
use sonivitra_widgets::media::{
    BarOrder, Button, ControlsPlacement, ControlsView, LyricsFrame, MediaWidget, Romanization,
    WordSync,
};
use sonivitra_widgets::palette::Palette;

use crate::host::{Changes, Cursor, Host, Mouse, Placement};
use crate::select::Mode;
use crate::source::Source;

/// Margem em volta do widget quando os efeitos podem passar das bordas.
const OVERFLOW: f32 = 56.0;
/// Duração do aparecer/sumir (ver estados visuais).
const FADE: Duration = Duration::from_millis(400);
/// Constante de tempo das transições dos botões (aparecer, destaque, toque,
/// tocar↔pausar): ~95% do caminho em 3×.
const CONTROLS_TAU: f32 = 0.06;
const MORPH_TAU: f32 = 0.09;
/// Depois de rolar a letra sincronizada à mão, quanto tempo até ela voltar
/// a acompanhar a música.
const LYRICS_RETURN: Duration = Duration::from_secs(8);
/// Troca de cores entre faixas.
const PALETTE_TAU: f32 = 0.25;

/// Resultado de um evento de mouse.
pub enum MouseOutcome {
    None,
    /// Comando para o player.
    Command(Control),
    /// O widget foi arrastado para uma nova posição (a salvar).
    Moved(Placement),
    /// Roda do mouse: muda o volume do player (dentes, positivo = mais alto).
    Volume(f32),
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
    hidden: bool,
    /// Some depois deste tempo sem música tocando.
    hide_idle: Option<Duration>,
    /// Desde quando nada toca.
    idle_since: Option<Instant>,
    /// Pausado por tela cheia: não desenha nem pede análise.
    paused: bool,
    /// Posição travada: sem arraste.
    locked: bool,
    host: Host,
    surface: Surface,
    view: MediaWidget,
    opacity: f32,
    interval: Option<Duration>,
    next_frame: Instant,
    /// Já desenhou o estado parado; não precisa redesenhar até algo mudar.
    drawn_settled: bool,
    pub frames: u32,
    /// Mouse sobre o widget, botão sob ele e botão pressionado.
    mouse_inside: bool,
    hover: Option<Button>,
    pressed: Option<Button>,
    /// Link do crédito da letra apertado (abre ao soltar em cima dele).
    pressed_link: Option<String>,
    /// Clique começou no botão que volta a letra para a linha cantada.
    pressed_return: bool,
    return_hover: bool,
    link_hover: bool,
    /// Estado dos botões como está na tela, aproximando-se do alvo a cada quadro.
    shown: ControlsView,
    /// Cores da capa (`true`) ou da marca.
    /// Paleta: `cover`, `brand`, `accent` ou `wallpaper`.
    colors: String,
    custom_colors: sonivitra_storage::ElementColors,
    /// Fundo desfocado aplicado à janela agora.
    blur: bool,
    /// Cores na tela, aproximando-se das da faixa atual.
    palette: Palette,
    /// Preferências do Windows (contraste, transparência, texto, animações).
    appearance: Appearance,
    /// Na barra de tarefas: largura pedida e mínima (DIP) e alinhamento.
    taskbar: Option<(f32, f32, Align)>,
    /// Na barra: itens em ordem e a letra no lugar do artista.
    bar_items: Vec<String>,
    bar_lyrics: bool,
    bar_style: BarStyle,
    /// Como mostrar a romanização das letras (opção geral).
    pub romanization: Romanization,
    /// Este widget aplica a romanização (escolha do widget).
    pub romanize: bool,
    pub word_sync: WordSync,
    pub gaps: sonivitra_widgets::media::Gaps,
    pub blur_lyrics: f32,
    /// Rolagem da letra com a roda do mouse (DIP), quando rolou por último
    /// e de qual letra (outra letra zera a rolagem).
    lyrics_scroll: f32,
    lyrics_scrolled_at: Instant,
    lyrics_seen: usize,
    /// Sempre por cima (escolha do usuário).
    on_top: bool,
    /// Atalho "mostrar": por cima de tudo até esta hora; depois some
    /// suavemente e volta ao lugar de sempre.
    peek_until: Option<Instant>,
    /// Escondido pelo atalho "mostrar e esconder".
    pub global_hidden: bool,
    /// Arrastando a barra de progresso: fração da faixa sob o mouse.
    seeking: Option<f32>,
    /// Último ponto do mouse (DIP do desenho), para a roda saber onde está.
    pointer_at: Option<(f32, f32)>,
    /// Roda do mouse muda o volume (opção geral).
    pub wheel_volume: bool,
}

impl Instance {
    pub fn new(
        graphics: &Graphics,
        config: &WidgetConfig,
        appearance: &Appearance,
    ) -> windows::core::Result<Self> {
        let placement = Placement {
            monitor: config.placement.monitor.clone(),
            anchor: Anchor::parse(&config.placement.anchor).unwrap_or_default(),
            offset_dip: (config.placement.offset[0], config.placement.offset[1]),
        };
        let taskbar = taskbar_request(config);
        let controls = controls_for(config);
        let (mut view, mut host) = match taskbar {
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
        host.set_click_through(config.placement.click_through);
        if taskbar.is_none() {
            host.set_on_top(config.placement.on_top);
        }
        let r = host.target_rect();
        let text_scale = if taskbar.is_some() {
            1.0
        } else {
            appearance.text_scale
        };
        let surface = graphics.surface(
            host.hwnd,
            (r.right - r.left) as u32,
            (r.bottom - r.top) as u32,
            host.monitor().dpi as f32 * text_scale,
        )?;
        view.bar_order = BarOrder::parse(&config.appearance.bar_order).unwrap_or_default();
        view.bar_words = config.placement.taskbar_lyrics_words;
        view.bar_marquee = config.placement.taskbar_marquee;
        view.controls = controls;
        let blur = config.design.background.blur
            && !config.design.background.shaped()
            && taskbar.is_none();
        if blur {
            host.set_blur(true);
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
            locked: config.placement.locked || taskbar.is_some(),
            host,
            surface,
            view,
            opacity: 0.0,
            interval: (config.fps > 0).then(|| Duration::from_secs_f64(1.0 / config.fps as f64)),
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
            blur,
            palette: Palette::brand(),
            appearance: *appearance,
            taskbar,
            bar_items: config.placement.taskbar_items.clone(),
            bar_lyrics: config.placement.taskbar_lyrics,
            bar_style: config.placement.bar_style(),
            romanization: Romanization::Off,
            romanize: config.romanize,
            word_sync: WordSync::default(),
            gaps: Default::default(),
            blur_lyrics: 0.0,
            lyrics_scroll: 0.0,
            lyrics_scrolled_at: Instant::now(),
            lyrics_seen: 0,
            on_top: config.placement.on_top && taskbar.is_none(),
            peek_until: None,
            global_hidden: false,
            seeking: None,
            pointer_at: None,
            wheel_volume: true,
        })
    }

    /// Fica na barra de tarefas?
    pub fn on_taskbar(&self) -> bool {
        self.taskbar.is_some()
    }

    /// Pedido de espaço na barra, em pixels (`scale` = pixels por DIP).
    pub fn taskbar_request(&self, scale: f32) -> Option<OverlayRequest> {
        let (width, min, align) = self.taskbar?;
        Some(OverlayRequest {
            width: (width * scale).round() as i32,
            min_width: (min * scale).round() as i32,
            align,
        })
    }

    /// Lugar calculado na barra: muda o tamanho e o desenho se preciso.
    pub fn place_on_taskbar(
        &mut self,
        graphics: &Graphics,
        placed: OverlayPlacement,
        snapshot: Option<&Snapshot>,
    ) -> windows::core::Result<()> {
        let spot = match placed {
            OverlayPlacement::Full(r) | OverlayPlacement::Compact(r) => Some(r),
            OverlayPlacement::Hidden => None,
        };
        if let (Some(r), Some(snap)) = (spot, snapshot) {
            let size = (
                (r.right - r.left) as f32 / snap.scale,
                (r.bottom - r.top) as f32 / snap.scale,
            );
            let fresh = Design::taskbar(
                size.0,
                size.1,
                &self.bar_items,
                self.bar_lyrics,
                self.bar_style,
            );
            if fresh != *self.view.design() {
                self.view.set_design(graphics, &fresh)?;
            }
            self.host.set_spot(spot, Some(snap.bar));
            self.drawn_settled = false;
            self.next_frame = Instant::now();
            return self.surface.resize(
                (r.right - r.left) as u32,
                (r.bottom - r.top) as u32,
                snap.scale * 96.0,
            );
        }
        self.host.set_spot(None, snapshot.map(|s| s.bar));
        Ok(())
    }

    /// Tela cheia no monitor da barra: o widget da barra some.
    pub fn set_covered(&mut self, covered: bool) {
        self.host.set_covered(covered);
    }

    /// Efeitos além das bordas: a margem deixa os cliques passarem.
    pub fn overflows(&self) -> bool {
        self.view.overflow > 0.0 && self.taskbar.is_none()
    }

    pub fn track_margin(&mut self) {
        self.host.track_margin();
    }

    /// Acompanha a barra (ocultar automaticamente) e fica acima dela.
    pub fn track_taskbar(&mut self) {
        self.host.track_taskbar(false);
    }

    /// Preferências do Windows mudaram.
    pub fn set_appearance(&mut self, appearance: &Appearance) -> windows::core::Result<()> {
        // Na barra, a altura é a da barra: o texto do Windows não muda o tamanho.
        let rescale = appearance.text_scale != self.appearance.text_scale && self.taskbar.is_none();
        self.appearance = *appearance;
        self.drawn_settled = false;
        self.next_frame = Instant::now();
        if rescale {
            // O widget inteiro cresce com o texto, mantendo as proporções.
            self.host.set_size_dip(scaled(self.view.size(), appearance));
            self.host
                .set_margin_dip(self.view.overflow * appearance.text_scale);
            self.apply_changes(Changes::default())?;
        }
        Ok(())
    }

    /// Cores que o widget deve ter agora.
    fn target_palette(&self, source: &Source) -> Palette {
        if let Some(hc) = self.appearance.high_contrast {
            return Palette::high_contrast(hc.window, hc.text, hc.highlight);
        }
        match self.colors.as_str() {
            "brand" => None,
            "accent" => Palette::from_color(self.appearance.accent),
            "wallpaper" => self.appearance.wallpaper.and_then(Palette::from_color),
            _ => source.now.palette,
        }
        .unwrap_or_else(Palette::brand)
        // A transparência do fundo é escolha do widget ("Fundo"): vale mesmo
        // com os efeitos de transparência do Windows desligados.
        .with_custom(&self.custom_colors)
    }

    /// Aplica a configuração alterada na central, sem recriar a janela.
    pub fn reconfigure(
        &mut self,
        graphics: &Graphics,
        config: &WidgetConfig,
    ) -> windows::core::Result<()> {
        if self.taskbar.is_none() && config.design != *self.view.design() {
            let overflow = overflow_of(&config.design);
            let resize =
                config.design.size != self.view.design().size || overflow != self.view.overflow;
            self.view.set_design(graphics, &config.design)?;
            self.view.overflow = overflow;
            if resize {
                self.host
                    .set_margin_dip(overflow * self.appearance.text_scale);
                self.host
                    .set_size_dip(scaled(self.view.size(), &self.appearance));
                self.apply_changes(Changes::default())?;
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
        self.locked = config.placement.locked || self.taskbar.is_some();
        self.host.set_click_through(config.placement.click_through);
        self.on_top = config.placement.on_top && self.taskbar.is_none();
        if self.taskbar.is_none() {
            self.host.set_on_top(self.on_top);
        }
        self.view.bar_order = BarOrder::parse(&config.appearance.bar_order).unwrap_or_default();
        self.view.bar_words = config.placement.taskbar_lyrics_words;
        self.view.bar_marquee = config.placement.taskbar_marquee;
        self.view.controls = controls_for(config);
        self.taskbar = taskbar_request(config);
        let (items, lyrics, style) = (
            &config.placement.taskbar_items,
            config.placement.taskbar_lyrics,
            config.placement.bar_style(),
        );
        if *items != self.bar_items || lyrics != self.bar_lyrics || style != self.bar_style {
            self.bar_items = items.clone();
            self.bar_lyrics = lyrics;
            self.bar_style = style;
            if self.taskbar.is_some() {
                let [w, h] = self.view.design().size;
                let fresh = Design::taskbar(w, h, &self.bar_items, lyrics, style);
                self.view.set_design(graphics, &fresh)?;
            }
        }
        self.interval = (config.fps > 0).then(|| Duration::from_secs_f64(1.0 / config.fps as f64));
        // O acrílico do Windows é retangular: só com o formato de sempre.
        let blur = config.design.background.blur
            && !config.design.background.shaped()
            && self.taskbar.is_none();
        if blur != self.blur {
            self.blur = blur;
            self.host.set_blur(blur);
        }
        self.colors = config.appearance.colors.clone();
        self.custom_colors = config.appearance.custom.clone();
        self.next_frame = Instant::now();
        self.drawn_settled = false;
        Ok(())
    }

    pub fn apply_changes(&mut self, changes: Changes) -> windows::core::Result<()> {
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
        self.host.monitor_handle()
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
        !self.hidden && (!self.paused || self.peek_until.is_some())
    }

    /// Atalho "mostrar": por cima de tudo até `until`, aparecendo suavemente.
    /// Não ativa a janela (o foco fica onde estava).
    pub fn peek(&mut self, until: Instant) {
        if self.taskbar.is_some() || self.hidden {
            return;
        }
        if !self.on_top && self.peek_until.is_none() {
            // Atrás das janelas: some e reaparece já por cima.
            self.opacity = 0.0;
            self.host.set_peek(true);
        }
        self.peek_until = Some(until);
        self.drawn_settled = false;
        self.next_frame = Instant::now();
    }

    pub fn hwnd(&self) -> isize {
        self.host.hwnd.0 as isize
    }

    /// Trata o mouse: botões de reprodução e, com a posição destravada, arraste.
    pub fn on_mouse(&mut self, event: Mouse, source: &Source) -> MouseOutcome {
        let scale = 96.0 / self.surface.dpi();
        let view = &self.view;
        let m = view.overflow;
        let pt = |x: i32, y: i32| view.to_content(x as f32 * scale - m, y as f32 * scale - m);
        let at = |x: i32, y: i32| {
            let (x, y) = pt(x, y);
            view.hit_test(x, y)
        };
        let link = |x: i32, y: i32| {
            let (x, y) = pt(x, y);
            view.link_at(x, y)
        };
        let back = |x: i32, y: i32| {
            let (x, y) = pt(x, y);
            view.lyrics_return_at(x, y)
        };
        // Mudar a posição: só se o player aceita e a duração é conhecida.
        let can_seek = source.present && source.controls.seek && source.duration_ms > 0;
        let bar = |x: i32, y: i32, loose: bool| {
            let (x, y) = pt(x, y);
            view.progress_at(x, y, loose).filter(|_| can_seek)
        };
        let mut outcome = MouseOutcome::None;
        match event {
            Mouse::Move(x, y) => {
                self.mouse_inside = true;
                self.pointer_at = Some(pt(x, y));
                if self.seeking.is_some() {
                    self.seeking = bar(x, y, true);
                    self.next_frame = Instant::now();
                } else if self.host.is_dragging() {
                    self.host.drag_to_cursor();
                } else {
                    self.hover = at(x, y);
                    self.link_hover = link(x, y).is_some();
                    self.return_hover = back(x, y);
                }
            }
            Mouse::Leave => {
                if !self.host.is_dragging() && self.seeking.is_none() {
                    self.pointer_at = None;
                    self.mouse_inside = false;
                    self.hover = None;
                    self.link_hover = false;
                    self.return_hover = false;
                }
            }
            Mouse::Down(x, y) => match at(x, y) {
                Some(b) => self.pressed = Some(b).filter(|&b| enabled(source, b)),
                None if bar(x, y, false).is_some() => {
                    self.seeking = bar(x, y, false);
                    self.next_frame = Instant::now();
                }
                None if back(x, y) => self.pressed_return = true,
                None if link(x, y).is_some() => self.pressed_link = link(x, y),
                None if !self.locked => {
                    self.hover = None;
                    self.host.begin_drag();
                }
                None => {}
            },
            Mouse::Wheel(notches) => {
                // Sobre a letra, rola a letra (~2 linhas por dente); no resto
                // do widget, muda o volume do player.
                let on_lyrics = self
                    .pointer_at
                    .is_some_and(|(x, y)| self.view.over_lyrics(x, y));
                let scroll = self.view.design().lyrics.visible
                    && source.now.lyrics.is_some()
                    && (on_lyrics || !self.wheel_volume);
                if !scroll && self.wheel_volume && source.present {
                    outcome = MouseOutcome::Volume(notches);
                } else if scroll {
                    let step = self.view.design().lyrics.size * 2.6;
                    self.lyrics_scroll -= notches * step;
                    self.lyrics_scrolled_at = Instant::now();
                    self.next_frame = Instant::now();
                }
            }
            Mouse::Up(x, y) => {
                if let Some(frac) = self.seeking.take() {
                    let ms = (frac as f64 * source.duration_ms as f64) as i64;
                    outcome = MouseOutcome::Command(Control::Seek(ms));
                } else if self.host.is_dragging() {
                    if let Some(p) = self.host.end_drag() {
                        outcome = MouseOutcome::Moved(p);
                    }
                    self.hover = at(x, y);
                } else if std::mem::take(&mut self.pressed_return) {
                    if back(x, y) {
                        self.lyrics_scroll = 0.0;
                        self.next_frame = Instant::now();
                    }
                } else if let Some(url) = self.pressed_link.take() {
                    if link(x, y).as_ref() == Some(&url) {
                        open_url(&url);
                    }
                } else if let Some(b) = self.pressed.take()
                    && at(x, y) == Some(b)
                    && enabled(source, b)
                {
                    outcome = MouseOutcome::Command(match b {
                        Button::Previous => Control::Previous,
                        Button::Next => Control::Next,
                        Button::PlayPause if playing(source) => Control::Pause,
                        Button::PlayPause => Control::Play,
                        Button::Shuffle => Control::Shuffle(!source.controls.shuffle_on),
                        // Não → a lista → a faixa → não, como nos players.
                        Button::Repeat => Control::Repeat(match source.controls.repeat_mode {
                            0 => 2,
                            2 => 1,
                            _ => 0,
                        }),
                    });
                }
            }
        }
        let over_bar = self.seeking.is_some()
            || self
                .pointer_at
                .is_some_and(|(x, y)| view_bar(&self.view, x, y) && can_seek);
        let cursor = match self.hover {
            None if self.link_hover || self.return_hover || over_bar => Cursor::Hand,
            Some(b) if enabled(source, b) => Cursor::Hand,
            Some(_) => Cursor::Arrow,
            None if !self.locked => Cursor::Move,
            None => Cursor::Arrow,
        };
        self.host.set_cursor(cursor);
        self.drawn_settled = false;
        outcome
    }

    /// Volume novo do player: a barra aparece por um instante.
    pub fn show_volume(&mut self, level: f32) {
        self.view
            .volume_hint
            .set(Some((level, std::time::Instant::now())));
        self.drawn_settled = false;
        self.next_frame = Instant::now();
    }

    /// Como os botões devem ficar agora (o desenho chega lá aos poucos).
    fn controls_target(&self, source: &Source) -> ControlsView {
        let mut v = ControlsView {
            reveal: match self.view.controls {
                ControlsPlacement::None => 0.0,
                p if p.on_hover() && !self.mouse_inside => 0.0,
                _ => 1.0,
            },
            playing: if playing(source) { 1.0 } else { 0.0 },
            pointer: if self.mouse_inside { 1.0 } else { 0.0 },
            shuffle: if source.controls.shuffle_on { 1.0 } else { 0.0 },
            repeat: source.controls.repeat_mode,
            ..Default::default()
        };
        for b in Button::ALL {
            let i = b.index();
            v.enabled[i] = if enabled(source, b) { 1.0 } else { 0.0 };
            v.hover[i] = if self.hover == Some(b) { 1.0 } else { 0.0 };
            v.press[i] = if self.pressed == Some(b) { 1.0 } else { 0.0 };
        }
        v
    }

    /// Mostra a letra (para saber se vale buscar).
    pub fn shows_lyrics(&self) -> bool {
        self.view.design().lyrics.visible && !self.hidden
    }

    /// Algo novo para mostrar (faixa, capa): redesenha mesmo se estava parado.
    pub fn invalidate(&mut self) {
        self.drawn_settled = false;
    }

    /// Avança a animação e desenha se for a hora deste widget.
    /// Devolve quando quer o próximo quadro (`None` = só quando algo mudar).
    pub fn step(
        &mut self,
        graphics: &Graphics,
        source: &Source,
        dt: f32,
        now: Instant,
    ) -> windows::core::Result<Option<Instant>> {
        if self.paused && self.peek_until.is_none() {
            // Coberto pela tela cheia: o último quadro fica como está.
            return Ok(None);
        }
        // Nada tocando há um tempo: some, se pedido.
        if source.state == PlaybackState::Playing {
            self.idle_since = None;
        } else if self.idle_since.is_none() {
            self.idle_since = Some(now);
        }
        let idle_until = self
            .hide_idle
            .zip(self.idle_since)
            .map(|(after, since)| since + after);
        let idle_out = idle_until.is_some_and(|t| now >= t);
        let peek_on = self.peek_until.is_some_and(|t| now < t);
        // Fim do "mostrar": some por cima de tudo antes de voltar ao fundo.
        let leaving = self.peek_until.is_some() && !peek_on && !self.on_top;
        let target = if leaving {
            0.0
        } else if source.present && !self.hidden && (peek_on || (!idle_out && !self.global_hidden))
        {
            1.0
        } else {
            0.0
        };
        // Sem efeitos de animação: os estados trocam de uma vez.
        let still = self.appearance.reduce_motion;
        let step = if still { 1.0 } else { dt / FADE.as_secs_f32() };
        self.opacity = if self.opacity < target {
            (self.opacity + step).min(target)
        } else {
            (self.opacity - step).max(target)
        };

        let wanted = self.controls_target(source);
        let controls_settled = if still {
            self.shown = wanted;
            true
        } else {
            animate(&mut self.shown, &wanted, dt)
        };
        let colors = self.target_palette(source);
        let k = if still {
            1.0
        } else {
            1.0 - (-dt / PALETTE_TAU).exp()
        };
        self.palette = self.palette.mix(&colors, k);
        let palette_settled = self.palette.distance(&colors) < 0.004;
        if palette_settled {
            self.palette = colors;
        }

        if self.peek_until.is_some() && !peek_on && (self.opacity <= 0.0 || self.on_top) {
            self.peek_until = None;
            self.host.set_peek(false);
        }
        if self.opacity <= 0.0 {
            // Sem fonte: nada na tela, nada desenhado.
            self.host.set_visible(false);
            self.drawn_settled = false;
            return Ok(None);
        }
        // Letra sincronizada rolada à mão: continua desenhando até ela
        // voltar a acompanhar a música, mesmo com o player pausado.
        let lyrics_returning = self.lyrics_scroll != 0.0
            && source
                .now
                .lyrics
                .as_ref()
                .is_some_and(|l| l.sync != sonivitra_lyrics::Sync::None);
        let settled = controls_settled
            && palette_settled
            && self.opacity == target
            && source.idle
            && source.state != PlaybackState::Playing
            && !lyrics_returning
            && !self.view.animating();
        // Capa girando: uma volta a cada 8 s, só com a música tocando.
        let spin = self.view.design().cover.spin;
        let angle = if !spin {
            0.0
        } else if source.state == PlaybackState::Playing && !still {
            (self.view.cover_angle.get() + dt * 45.0) % 360.0
        } else {
            self.view.cover_angle.get()
        };
        self.view.cover_angle.set(angle);
        if settled && self.drawn_settled {
            // Acorda na hora de sumir por falta de música ou de acabar o
            // "mostrar".
            let wake = [idle_until, self.peek_until]
                .into_iter()
                .flatten()
                .filter(|&t| t > now)
                .min();
            return Ok(wake);
        }
        if now < self.next_frame {
            return Ok(Some(self.next_frame));
        }

        // Outra letra: volta à rolagem automática. Com tempos, a rolagem
        // manual também volta sozinha depois de alguns segundos parada.
        let seen = source
            .now
            .lyrics
            .as_ref()
            .map_or(0, |l| std::sync::Arc::as_ptr(l) as usize);
        if seen != self.lyrics_seen {
            self.lyrics_seen = seen;
            self.lyrics_scroll = 0.0;
        }
        let synced = source
            .now
            .lyrics
            .as_ref()
            .is_some_and(|l| l.sync != sonivitra_lyrics::Sync::None);
        if synced && self.lyrics_scroll != 0.0 && self.lyrics_scrolled_at.elapsed() > LYRICS_RETURN
        {
            self.lyrics_scroll = 0.0;
        }
        // Arrastando o progresso: a posição (e a letra) segue o mouse.
        let position_ms = match self.seeking {
            Some(f) => (f as f64 * source.duration_ms as f64) as i64,
            None => source.position_ms(),
        };
        self.view.lyrics_at.set(LyricsFrame {
            position_ms,
            duration_ms: source.duration_ms,
            still,
            romanization: self.romanization,
            words: self.word_sync,
            gaps: self.gaps,
            blur: self.blur_lyrics,
            scroll: self.lyrics_scroll,
        });
        let frame = self.surface.begin(graphics, Color::TRANSPARENT);
        // Com margem para os efeitos, o widget começa dentro dela.
        let m = self.view.overflow;
        frame.set_transform(1.0, m, m);
        self.view.paint(
            &frame,
            &self.palette,
            &source.now,
            &source.levels,
            &source.peaks,
            &self.shown,
            self.opacity,
        );
        frame.reset_transform();
        frame.present()?;
        if self.taskbar.is_some() && self.shown.hover.iter().any(|&h| h > 0.0) {
            crate::host::log_mouse(format_args!(
                "quadro: destaque {:.2} {:.2} {:.2}",
                self.shown.hover[0], self.shown.hover[1], self.shown.hover[2]
            ));
        }
        if self.taskbar.is_none() {
            let b = &self.view.design().background;
            let [w, h] = self.view.design().size;
            // Fundo recuado: o que sai do cartão (a capa) também recebe cliques.
            let shape = if b.inset.iter().any(|&v| v > 0.0) {
                "rounded"
            } else {
                b.shape.as_str()
            };
            self.host
                .set_shape(shape, (w, h), b.radius, self.view.overflow);
        }
        self.host.set_visible(true);
        self.drawn_settled = settled;
        self.frames += 1;
        self.next_frame = match self.interval {
            Some(i) => (self.next_frame + i).max(now),
            None => now,
        };
        Ok(Some(self.next_frame))
    }
}

/// O ponto (DIP do desenho) está sobre a barra de progresso?
fn view_bar(view: &MediaWidget, x: f32, y: f32) -> bool {
    view.progress_at(x, y, false).is_some()
}

/// Margem para os efeitos passarem das bordas (DIP do desenho).
fn overflow_of(design: &Design) -> f32 {
    if design.overflow { OVERFLOW } else { 0.0 }
}

fn idle_after(config: &WidgetConfig) -> Option<Duration> {
    (config.hide_idle > 0.0).then(|| Duration::from_secs_f32(config.hide_idle))
}

fn taskbar_request(config: &WidgetConfig) -> Option<(f32, f32, Align)> {
    let p = &config.placement;
    p.on_taskbar().then(|| {
        (
            p.taskbar_width,
            p.taskbar_min,
            Align::parse(&p.taskbar_align).unwrap_or(Align::End),
        )
    })
}

/// Na barra os botões são um item da lista, sempre à vista.
fn controls_for(config: &WidgetConfig) -> ControlsPlacement {
    if config.placement.on_taskbar() {
        return if config
            .placement
            .taskbar_items
            .iter()
            .any(|i| i == "controls")
        {
            ControlsPlacement::Inline
        } else {
            ControlsPlacement::None
        };
    }
    ControlsPlacement::parse(&config.appearance.controls).unwrap_or_default()
}

/// Tamanho do widget com o tamanho do texto do Windows aplicado.
fn scaled((w, h): (f32, f32), appearance: &Appearance) -> (f32, f32) {
    (w * appearance.text_scale, h * appearance.text_scale)
}

fn playing(source: &Source) -> bool {
    source.state == PlaybackState::Playing
}

/// O player aceita o comando deste botão agora?
fn enabled(source: &Source, b: Button) -> bool {
    let c = source.controls;
    match b {
        Button::Previous => c.previous,
        Button::Next => c.next,
        Button::PlayPause if playing(source) => c.pause,
        Button::PlayPause => c.play,
        Button::Shuffle => c.shuffle,
        Button::Repeat => c.repeat,
    }
}

/// Aproxima cada valor do alvo (decaimento exponencial); devolve `true` quando
/// tudo chegou.
fn animate(shown: &mut ControlsView, target: &ControlsView, dt: f32) -> bool {
    let mut done = true;
    let mut step_with = |v: &mut f32, t: f32, tau: f32| {
        *v += (t - *v) * (1.0 - (-dt / tau).exp());
        if (t - *v).abs() < 0.004 {
            *v = t;
        } else {
            done = false;
        }
    };
    // Tocar↔pausar um pouco mais lento, para a transformação ser percebida.
    step_with(&mut shown.playing, target.playing, MORPH_TAU);
    let mut step = |v: &mut f32, t: f32| step_with(v, t, CONTROLS_TAU);
    step(&mut shown.reveal, target.reveal);
    step(&mut shown.pointer, target.pointer);
    step(&mut shown.shuffle, target.shuffle);
    for i in 0..target.enabled.len() {
        step(&mut shown.enabled[i], target.enabled[i]);
        step(&mut shown.hover[i], target.hover[i]);
        step(&mut shown.press[i], target.press[i]);
    }
    if shown.repeat != target.repeat {
        shown.repeat = target.repeat;
        done = false;
    }
    done
}

/// Abre um link no navegador padrão (só os do crédito das letras, que vêm
/// do provedor e são conferidos aqui).
pub(crate) fn open_url(url: &str) {
    use windows::Win32::UI::Shell::ShellExecuteW;
    use windows::Win32::UI::WindowsAndMessaging::SW_SHOWNORMAL;
    use windows::core::{HSTRING, w};
    if !url.starts_with("https://") {
        return;
    }
    unsafe {
        ShellExecuteW(
            None,
            w!("open"),
            &HSTRING::from(url),
            None,
            None,
            SW_SHOWNORMAL,
        );
    }
}
