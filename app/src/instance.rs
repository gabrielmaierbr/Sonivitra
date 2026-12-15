//! Um widget em execução: janela, superfície, aparência e estado de animação.

use std::time::{Duration, Instant};

use sonivitra_media::{Control, PlaybackState};
use sonivitra_platform::appearance::Appearance;
use sonivitra_platform::monitor::Anchor;
use sonivitra_platform::taskbar::{Align, OverlayPlacement, OverlayRequest, Snapshot};
use sonivitra_render::{Color, Graphics, Surface};
use sonivitra_storage::design::BarStyle;
use sonivitra_storage::{Design, WidgetConfig};
use sonivitra_widgets::palette::Palette;
use sonivitra_widgets::widget::{
    BarOrder, Button, ControlsPlacement, ControlsView, LyricsFrame, MediaWidget, Romanization,
    WordSync,
};

use crate::host::{Changes, Cursor, Host, Mouse, Placement};
use crate::select::Mode;
use crate::source::Source;

/// Margem em volta do widget quando os efeitos podem passar das bordas.
const OVERFLOW: f32 = 56.0;
/// Duração do aparecer/sumir (ver estados visuais).
const FADE: Duration = Duration::from_millis(400);
/// A ilha aparecendo ou sumindo (com a animação de abrir).
const ISLAND_FADE: Duration = Duration::from_millis(550);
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
    /// A bolha da ilha foi arrastada: novo lugar na área útil, em DIP.
    IslandMoved([f32; 2]),
}

/// Margem em volta da ilha (a mola passa um pouco do tamanho final).
const ISLAND_MARGIN: f32 = 16.0;

/// Ilha: estado de abrir e fechar e onde cada parte fica.
struct IslandState {
    /// Como ela está agora: a configuração, reduzida quando está sem música
    /// (ver [`IslandState::shown`]).
    cfg: sonivitra_storage::Island,
    /// A configuração como o usuário escolheu.
    saved: sonivitra_storage::Island,
    /// Sem música desde quando, e se já passou do tempo da opção.
    quiet_since: Option<Instant>,
    quiet: bool,
    /// Monitor escolhido (ausente = principal).
    monitor: Option<String>,
    /// Abertura (0 = recolhida, 1 = aberta) e velocidade da mola.
    t: f32,
    v: f32,
    /// Mouse sobre a ilha desde quando, ou fora dela desde quando.
    over_since: Option<Instant>,
    away_since: Option<Instant>,
    /// Aberta pelo mouse (modo "passar o mouse") ou por clique.
    by_pointer: bool,
    /// Aberta até esta hora (troca de faixa, atalho "mostrar").
    forced_until: Option<Instant>,
    /// Aberta pelo atalho até ele ser apertado de novo.
    pinned: bool,
    /// Faixa vista por último (para abrir quando ela muda).
    last_title: String,
    /// Cliques atravessando a janela agora.
    pass: bool,
    /// Tela cheia no monitor dela, com a opção de sumir ligada.
    covered: bool,
    /// Quanto a linha recolhida cresceu para a romanização (0 a 1).
    roman: f32,
    geom: IslandGeom,
}

/// Quanto a linha recolhida cresce para mostrar a romanização, em DIP.
const ROMAN_GROW: f32 = 14.0;

/// Lugar da ilha: a janela em pixels e as partes em DIP da janela.
#[derive(Debug, Clone, Copy, PartialEq)]
struct IslandGeom {
    window: windows::Win32::Foundation::RECT,
    /// Pixels por DIP.
    scale: f32,
    /// Widget aberto, recolhido e a área que abre com o mouse.
    card: sonivitra_render::Rect,
    collapsed: sonivitra_render::Rect,
    hot: sonivitra_render::Rect,
    /// Borda onde o notch fica preso (a de cima do monitor ou, com
    /// `bottom`, a de baixo da área útil).
    top: f32,
    bottom: bool,
}

impl IslandGeom {
    /// A bolha, em pixels a partir do canto da janela (o ímã encosta ela).
    fn snap_body(&self) -> Option<windows::Win32::Foundation::RECT> {
        let c = self.collapsed;
        let px = |v: f32| (v * self.scale).round() as i32;
        Some(windows::Win32::Foundation::RECT {
            left: px(c.x),
            top: px(c.y),
            right: px(c.right()),
            bottom: px(c.bottom()),
        })
    }
}

impl IslandState {
    /// A configuração como aparece: sem música há um tempo, com a opção
    /// "reduzir", só a linha fina (ou uma bolha menor).
    fn shown(&self) -> sonivitra_storage::Island {
        let mut c = self.saved.clone();
        if self.quiet && c.idle == "shrink" {
            c.cover = false;
            c.spectrum = false;
            c.line_text = false;
            c.bubble_ring = false;
            c.bubble_size = (c.bubble_size * 0.5).max(sonivitra_storage::BUBBLE_SIZE.0 * 0.75);
        }
        c
    }

    fn new(config: &WidgetConfig) -> Self {
        Self {
            cfg: config.island.clone(),
            saved: config.island.clone(),
            quiet_since: None,
            quiet: false,
            monitor: config.placement.monitor.clone(),
            t: 0.0,
            v: 0.0,
            over_since: None,
            away_since: None,
            by_pointer: false,
            forced_until: None,
            pinned: false,
            last_title: String::new(),
            pass: true,
            covered: false,
            roman: 0.0,
            geom: IslandGeom {
                window: Default::default(),
                scale: 1.0,
                card: sonivitra_render::Rect::new(0.0, 0.0, 1.0, 1.0),
                collapsed: sonivitra_render::Rect::new(0.0, 0.0, 1.0, 1.0),
                hot: sonivitra_render::Rect::new(0.0, 0.0, 1.0, 1.0),
                top: 0.0,
                bottom: false,
            },
        }
    }

    /// Onde cada parte fica, para o widget aberto de `size` DIP.
    fn geometry(&self, size: (f32, f32), text_scale: f32) -> IslandGeom {
        use sonivitra_render::Rect;
        let m = sonivitra_platform::monitor::by_device_or_primary(self.monitor.as_deref());
        // A escala da ilha aumenta ou diminui tudo junto (linha, widget
        // aberto, distâncias).
        let s = m.scale() * text_scale * self.cfg.scale;
        let (cw, ch) = size;
        let c = &self.cfg;
        let margin = ISLAND_MARGIN;
        // Tudo em DIP a partir de `base` (canto da área útil ou do monitor).
        let (base, card, collapsed, hot, edge) = if c.bubble_free() {
            let w = &m.work;
            let (ww, wh) = ((w.right - w.left) as f32 / s, (w.bottom - w.top) as f32 / s);
            let size = c.bubble_size;
            let bx = if c.bubble_center {
                (ww - size) / 2.0
            } else {
                c.bubble_pos[0].min(ww - size).max(0.0)
            };
            let by = c.bubble_pos[1].min(wh - size).max(0.0);
            // O widget aberto cresce da bolha para o lado escolhido (ou a
            // partir do meio dela) e não sai da área útil.
            let (mx, my) = (bx + size / 2.0 - cw / 2.0, by + size / 2.0 - ch / 2.0);
            let (cx, cy) = match c.bubble_open.as_str() {
                "down" => (mx, by),
                "up" => (mx, by + size - ch),
                "right" => (bx, my),
                "left" => (bx + size - cw, my),
                _ => (mx, my),
            };
            let cx = cx.min(ww - cw).max(0.0);
            let cy = cy.min(wh - ch).max(0.0);
            let bubble = Rect::new(bx, by, size, size);
            (
                (w.left, w.top),
                Rect::new(cx, cy, cw, ch),
                bubble,
                bubble,
                0.0,
            )
        } else {
            // Linha, notch ou bolha presa, no lugar escolhido. Em cima ela
            // fica por cima de tudo (até da barra); nos outros lados, dentro
            // da área útil.
            let b = &m.bounds;
            let w = &m.work;
            let d = |v: i32| v as f32 / s;
            let mw = d(b.right - b.left);
            let (wt, wb) = (d(w.top - b.top), d(w.bottom - b.top));
            let (wl, wr) = (d(w.left - b.left), d(w.right - b.left));
            let notch = c.notch();
            let (lw, lh) = if c.bubble() {
                (c.bubble_size, c.bubble_size)
            } else {
                match (notch, c.tall()) {
                    (true, true) if c.line_text => (250.0, 30.0),
                    (false, true) if c.line_text => (240.0, 30.0),
                    (true, true) => (220.0, 30.0),
                    (true, false) => (170.0, 10.0),
                    (false, true) => (210.0, 30.0),
                    (false, false) => (150.0, 7.0),
                }
            };
            // Largura escolhida (a bolha é redonda: não estica).
            let lw = if c.bubble() {
                lw
            } else {
                (lw * c.width).min(mw - 2.0 * ISLAND_MARGIN)
            };
            // Telas OLED: a linha anda um pouco de tempos em tempos.
            let shift = if c.shift {
                let secs = std::time::SystemTime::now()
                    .duration_since(std::time::UNIX_EPOCH)
                    .map_or(0, |d| d.as_secs());
                ((secs / 120) % 5) as f32 - 2.0
            } else {
                0.0
            };
            let pos = c.position.as_str();
            let left = pos.ends_with("left");
            let right = pos.ends_with("right");
            let top = pos.starts_with("top");
            let bottom = pos.starts_with("bottom");
            // O notch encosta na borda; a linha fica um pouco longe dela.
            let gap = if notch { 0.0 } else { 5.0 };
            let card_gap = if notch { 0.0 } else { 8.0 };
            // Nos cantos, longe do lado (o notch precisa das curvas).
            let side = match (top || bottom, notch) {
                (false, _) => gap,
                (true, true) => 24.0,
                (true, false) => 12.0,
            };
            let lx = if left {
                wl + side
            } else if right {
                wr - lw - side
            } else {
                (mw - lw) / 2.0
            } + shift;
            let ly = if top {
                gap
            } else if bottom {
                wb - lh - gap
            } else {
                (wt + wb - lh) / 2.0
            };
            let line = Rect::new(lx, ly, lw, lh);
            let cx = if left {
                line.x
            } else if right {
                line.right() - cw
            } else {
                (mw - cw) / 2.0
            };
            let cy = if top {
                card_gap
            } else if bottom {
                wb - ch - card_gap
            } else {
                line.y + lh / 2.0 - ch / 2.0
            };
            let cx = cx.min(wr - cw).max(wl);
            let cy = cy.min(wb - ch).max(if top { 0.0 } else { wt });
            // Fácil de achar: a área vai até a borda. Com a letra, a linha
            // pode crescer para a romanização: a área cobre o tamanho maior.
            let grow = if c.tall() && c.line_text {
                ROMAN_GROW
            } else {
                0.0
            };
            let pad = if c.bubble() { 8.0 } else { 16.0 };
            let (hx0, hx1) = (
                if left && !top && !bottom {
                    wl
                } else {
                    line.x - pad
                },
                if right && !top && !bottom {
                    wr
                } else {
                    line.right() + pad
                },
            );
            let (hy0, hy1) = if top {
                (0.0, line.bottom() + grow + 10.0)
            } else if bottom {
                (line.y - grow - 10.0, wb)
            } else {
                (line.y - 10.0, line.bottom() + grow + 10.0)
            };
            let hot = Rect::new(hx0, hy0, hx1 - hx0, hy1 - hy0);
            let edge = if bottom { wb } else { 0.0 };
            ((b.left, b.top), Rect::new(cx, cy, cw, ch), line, hot, edge)
        };
        let ux = card.x.min(collapsed.x).min(hot.x);
        let uy = card.y.min(collapsed.y).min(hot.y);
        let ur = card.right().max(collapsed.right()).max(hot.right());
        let ub = card.bottom().max(collapsed.bottom()).max(hot.bottom());
        let (ox, oy) = (ux - margin, uy - margin);
        let px = |v: f32| (v * s).round() as i32;
        let window = windows::Win32::Foundation::RECT {
            left: base.0 + px(ox),
            top: base.1 + px(oy),
            right: base.0 + px(ur + margin),
            bottom: base.1 + px(ub + margin),
        };
        let local = |r: Rect| Rect::new(r.x - ox, r.y - oy, r.w, r.h);
        IslandGeom {
            window,
            scale: s,
            card: local(card),
            collapsed: local(collapsed),
            hot: local(hot),
            top: edge - oy,
            bottom: c.notch() && c.at_bottom(),
        }
    }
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
    /// Claro ou escuro (`auto`, `dark`, `light`).
    theme: String,
    /// Fundo desfocado aplicado à janela agora.
    blur: bool,
    /// Cores na tela, aproximando-se das da faixa atual.
    palette: Palette,
    /// Passagem de cliques escolhida (widgets da área de trabalho) e se os
    /// cliques atravessam agora (não atravessam sobre os botões).
    click_through: bool,
    through_pass: bool,
    /// Ilha: cores da linha recolhida (a cor da ilha e as cores próprias
    /// dela); o widget aberto usa [`Self::palette`].
    line_palette: Palette,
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
    pub gaps: sonivitra_widgets::widget::Gaps,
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
    /// Aparece com o atalho "mostrar".
    accept_peek: bool,
    /// Por quanto tempo, em segundos.
    pub peek_seconds: f32,
    /// É a ilha (recolhida até o mouse passar).
    island: Option<IslandState>,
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
        let island = config
            .placement
            .on_island()
            .then(|| IslandState::new(config));
        let (mut view, mut host) = match taskbar {
            _ if island.is_some() => {
                let view = MediaWidget::new(graphics, &config.design)?;
                let mut host = Host::create_fixed()?;
                host.set_margin_dip(ISLAND_MARGIN);
                (view, host)
            }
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
            st.geom = st.geometry(view.size(), appearance.text_scale);
            host.set_fixed(st.geom.window);
            host.set_snap_body(st.geom.snap_body());
            host.set_click_through(true);
        } else {
            host.set_click_through(config.placement.click_through);
        }
        if taskbar.is_none() && island.is_none() {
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
        view.bar_marquee = config.placement.taskbar_marquee;
        view.controls = controls;
        let blur = config.design.background.blur
            && !config.design.background.shaped()
            && config.placement.surface != "island"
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
            locked: config.placement.locked
                || taskbar.is_some()
                || (island.is_some() && !config.island.bubble_free()),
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
            theme: config.appearance.theme.clone(),
            blur,
            palette: Palette::brand(),
            line_palette: Palette::brand(),
            click_through: config.placement.click_through && !config.placement.on_island(),
            through_pass: config.placement.click_through && !config.placement.on_island(),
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
            accept_peek: config.placement.peek,
            peek_seconds: config.peek_seconds,
            peek_until: None,
            global_hidden: false,
            seeking: None,
            pointer_at: None,
            wheel_volume: true,
            island,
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

    /// Onde o widget aberto começa na janela, em DIP.
    fn origin(&self) -> (f32, f32) {
        match &self.island {
            Some(st) => (st.geom.card.x, st.geom.card.y),
            None => (self.view.overflow, self.view.overflow),
        }
    }

    /// Atalho da ilha: abre e deixa aberta até o próximo toque.
    pub fn island_toggle(&mut self) {
        if let Some(st) = &mut self.island {
            st.pinned = !(st.pinned || st.t > 0.5);
            if !st.pinned {
                st.forced_until = None;
                st.by_pointer = false;
            }
            self.drawn_settled = false;
            self.next_frame = Instant::now();
        }
    }

    /// Tela cheia no monitor da ilha (ela some, se a opção pede).
    pub fn set_island_covered(&mut self, covered: bool) {
        if let Some(st) = &mut self.island {
            let covered = covered && st.cfg.hide_fullscreen;
            if covered != st.covered {
                st.covered = covered;
                self.drawn_settled = false;
            }
        }
    }

    /// Recalcula o lugar da ilha (monitor, escala, opções, deslocamento da
    /// linha) e ajusta janela e superfície se mudou.
    fn layout_island(&mut self) -> windows::core::Result<()> {
        let size = self.view.size();
        let text_scale = self.appearance.text_scale;
        let Some(st) = &mut self.island else {
            return Ok(());
        };
        let g = st.geometry(size, text_scale);
        if g == st.geom {
            return Ok(());
        }
        let resize = g.window != st.geom.window || g.scale != st.geom.scale;
        st.geom = g;
        self.host.set_snap_body(g.snap_body());
        self.drawn_settled = false;
        if resize {
            self.host.set_fixed(g.window);
            let r = g.window;
            self.surface.resize(
                (r.right - r.left) as u32,
                (r.bottom - r.top) as u32,
                g.scale * 96.0,
            )?;
        }
        Ok(())
    }

    /// Ilha: confere o mouse (ela recolhida deixa os cliques passarem, então
    /// a janela não recebe o mouse) e abre ou fecha. Chamado de tempos em
    /// tempos.
    /// Abre com clique duplo (e precisa saber dos cliques duplos da tela).
    pub fn opens_on_double_click(&self) -> bool {
        self.island
            .as_ref()
            .is_some_and(|st| st.cfg.open == "double_click")
    }

    /// `doubles`: cliques duplos na tela desde a última vez, em pixels.
    pub fn track_island(
        &mut self,
        doubles: &[windows::Win32::Foundation::POINT],
    ) -> windows::core::Result<()> {
        if self.island.is_none() {
            return Ok(());
        }
        self.layout_island()?;
        let dragging = self.host.is_dragging() || self.seeking.is_some();
        let (ox, oy) = self.origin();
        let Some(st) = &mut self.island else {
            return Ok(());
        };
        let (cursor, p) = crate::host::cursor_pos();
        let g = st.geom;
        let (x, y) = (
            (p.x - g.window.left) as f32 / g.scale,
            (p.y - g.window.top) as f32 / g.scale,
        );
        let inside =
            |r: sonivitra_render::Rect| x >= r.x && x <= r.right() && y >= r.y && y <= r.bottom();
        let open = st.t > 0.5;
        // Aberta, vale o widget e tudo até a borda da tela (a área que abre
        // inclusive): o mouse parado na borda não fecha e reabre sem parar.
        let reach = {
            let (x0, y0) = (g.card.x.min(g.hot.x), g.card.y.min(g.hot.y));
            let (x1, y1) = (
                g.card.right().max(g.hot.right()),
                g.card.bottom().max(g.hot.bottom()),
            );
            sonivitra_render::Rect::new(x0, y0, x1 - x0, y1 - y0)
        };
        let over = cursor
            && self.opacity > 0.0
            && (dragging || if open { inside(reach) } else { inside(g.hot) });
        let now = Instant::now();
        if over {
            st.away_since = None;
            st.over_since.get_or_insert(now);
        } else {
            st.over_since = None;
            st.away_since.get_or_insert(now);
        }
        let held = |since: Option<Instant>, secs: f32| {
            since.is_some_and(|t| now.duration_since(t).as_secs_f32() >= secs)
        };
        let before = st.by_pointer;
        // Clique duplo sobre a ilha recolhida (pelo gancho: vale com a
        // passagem de cliques também).
        let double = !open
            && self.opacity > 0.0
            && doubles.iter().any(|d| {
                let (dx, dy) = (
                    (d.x - g.window.left) as f32 / g.scale,
                    (d.y - g.window.top) as f32 / g.scale,
                );
                dx >= g.hot.x && dx <= g.hot.right() && dy >= g.hot.y && dy <= g.hot.bottom()
            });
        match st.cfg.open.as_str() {
            "hover" if held(st.over_since, st.cfg.open_delay) => st.by_pointer = true,
            "double_click" if double => {
                st.by_pointer = true;
                st.away_since = None;
            }
            _ if held(st.away_since, st.cfg.close_delay) => st.by_pointer = false,
            _ => {}
        }
        // Sem a passagem de cliques, a ilha segura os cliques sobre ela:
        // recolhida, sobre a linha (nos modos de clique, a área toda que
        // abre); aberta, o widget até a borda.
        let catches = matches!(st.cfg.open.as_str(), "click" | "double_click");
        let on_island = cursor
            && self.opacity > 0.0
            && (dragging
                || if open {
                    inside(reach)
                } else {
                    inside(g.collapsed) || (catches && inside(g.hot))
                });
        // Com a passagem de cliques, só os botões de reprodução do widget
        // aberto seguram o clique.
        let on_button = open && cursor && inside(g.card) && {
            let (lx, ly) = self.view.to_content(x - ox, y - oy);
            self.view.hit_test(lx, ly).is_some()
        };
        let pass = (st.cfg.click_through && !on_button && self.pressed.is_none()) || !on_island;
        if pass != st.pass {
            st.pass = pass;
            self.host.set_click_through(pass);
        }
        if before != st.by_pointer {
            self.drawn_settled = false;
            self.next_frame = now;
        }
        // O mouse sobre o widget aberto, conferido daqui: com a passagem de
        // cliques (ou a janela deixando de receber o mouse) os avisos de
        // entrar e sair não chegam, e os botões ficariam sempre à mostra.
        let over_card = cursor && open && inside(g.card);
        if over_card {
            let local = self.view.to_content(x - ox, y - oy);
            if !self.mouse_inside || self.pointer_at != Some(local) {
                self.mouse_inside = true;
                self.pointer_at = Some(local);
                if self.seeking.is_none() {
                    self.hover = self.view.hit_test(local.0, local.1);
                }
                self.drawn_settled = false;
                self.next_frame = self.next_frame.min(now);
            }
        } else if self.mouse_inside && !self.host.is_dragging() && self.seeking.is_none() {
            self.mouse_inside = false;
            self.pointer_at = None;
            self.hover = None;
            self.link_hover = false;
            self.return_hover = false;
            self.drawn_settled = false;
            self.next_frame = self.next_frame.min(now);
        }
        Ok(())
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

    /// Widget da área de trabalho com a passagem de cliques ligada.
    pub fn passes_clicks(&self) -> bool {
        self.click_through && self.island.is_none() && self.taskbar.is_none()
    }

    /// Passagem de cliques num widget da área de trabalho: os cliques
    /// atravessam, menos sobre os botões de reprodução. Com a janela sem
    /// receber o mouse, a posição dele é conferida daqui (botões que só
    /// aparecem com o mouse em cima também aparecem).
    pub fn track_through(&mut self) {
        if !self.passes_clicks() {
            return;
        }
        use windows::Win32::Foundation::RECT;
        use windows::Win32::UI::WindowsAndMessaging::GetWindowRect;
        let (cursor, p) = crate::host::cursor_pos();
        let mut r = RECT::default();
        let inside = cursor
            && self.opacity > 0.0
            && unsafe { GetWindowRect(self.host.hwnd, &mut r).is_ok() }
            && p.x >= r.left
            && p.x < r.right
            && p.y >= r.top
            && p.y < r.bottom;
        let now = Instant::now();
        let local = inside.then(|| {
            let scale = 96.0 / self.surface.dpi();
            let (ox, oy) = self.origin();
            self.view.to_content(
                (p.x - r.left) as f32 * scale - ox,
                (p.y - r.top) as f32 * scale - oy,
            )
        });
        let button = local.and_then(|(x, y)| self.view.hit_test(x, y));
        match local {
            Some(l) if !self.mouse_inside || self.pointer_at != Some(l) => {
                self.mouse_inside = true;
                self.pointer_at = Some(l);
                self.hover = button;
                self.drawn_settled = false;
                self.next_frame = self.next_frame.min(now);
            }
            None if self.mouse_inside && self.pressed.is_none() => {
                self.mouse_inside = false;
                self.pointer_at = None;
                self.hover = None;
                self.link_hover = false;
                self.return_hover = false;
                self.drawn_settled = false;
                self.next_frame = self.next_frame.min(now);
            }
            _ => {}
        }
        let pass = button.is_none() && self.pressed.is_none();
        if pass != self.through_pass {
            self.through_pass = pass;
            self.host.set_click_through(pass);
        }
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

    /// Cores que o widget deve ter agora (na ilha: o widget aberto).
    fn target_palette(&self, source: &Source) -> Palette {
        if let Some(hc) = self.appearance.high_contrast {
            return Palette::high_contrast(hc.window, hc.text, hc.highlight);
        }
        let palette = match self.colors.as_str() {
            "brand" => None,
            "accent" => Palette::from_color(self.appearance.accent),
            "wallpaper" => self.appearance.wallpaper.and_then(Palette::from_color),
            _ => source.now.palette,
        }
        .unwrap_or_else(Palette::brand);
        // Modo claro: a ilha fica escura sempre (como um recorte da tela);
        // na barra, segue o tema da barra; nos outros, o dos aplicativos.
        let light = self.island.is_none()
            && match self.theme.as_str() {
                "light" => true,
                "dark" => false,
                _ if self.on_taskbar() => !self.appearance.taskbar_dark,
                _ => !self.appearance.dark,
            };
        let palette = if light { palette.light() } else { palette };
        // A transparência do fundo é escolha do widget ("Fundo"): vale mesmo
        // com os efeitos de transparência do Windows desligados.
        let mut palette = palette.with_custom(&self.custom_colors);
        // Ilha com as cores da capa e sem fundo próprio: o widget aberto tem
        // o fundo da cor da ilha (preto, por padrão), como a linha.
        if self.island.is_some()
            && self.custom_colors.background.is_empty()
            && self.colors == "cover"
        {
            palette.background = self.target_line_palette(source).background;
        }
        palette
    }

    /// Cores da linha recolhida da ilha: a "cor da ilha" e as cores próprias
    /// da linha.
    fn target_line_palette(&self, source: &Source) -> Palette {
        if let Some(hc) = self.appearance.high_contrast {
            return Palette::high_contrast(hc.window, hc.text, hc.highlight);
        }
        let Some(st) = &self.island else {
            return self.palette;
        };
        let cfg = &st.cfg;
        let accent = self.appearance.accent;
        let wallpaper = self.appearance.wallpaper;
        let mut palette = match cfg.color.as_str() {
            "accent" => Palette::from_color(accent),
            "wallpaper" => wallpaper.and_then(Palette::from_color),
            _ => source.now.palette,
        }
        .unwrap_or_else(Palette::brand);
        palette = match (cfg.color.as_str(), wallpaper) {
            ("accent", _) => palette.with_island_fill(accent),
            ("wallpaper", Some(w)) => palette.with_island_fill(w),
            ("black", _) => palette.with_island_black(true),
            _ => palette,
        };
        palette.background = palette.background.with_alpha(1.0);
        let pick =
            |v: &str| sonivitra_storage::parse_hex(v).map(|(r, g, b)| Color::rgba(r, g, b, 1.0));
        if let Some(c) = pick(&cfg.text_color) {
            palette.text = c;
            palette.secondary = c.with_alpha(0.7);
            palette.lyrics = c;
            palette.lyrics_dim = c.with_alpha(0.6);
        }
        if let Some(c) = pick(&cfg.highlight_color) {
            palette.highlight = Some(c);
        }
        palette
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
            if config.design != *self.view.design() {
                self.view.set_design(graphics, &config.design)?;
            }
        } else if self.taskbar.is_none() && config.design != *self.view.design() {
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
        self.locked = config.placement.locked
            || self.taskbar.is_some()
            || (self.island.is_some() && !config.island.bubble_free());
        if self.island.is_none() {
            self.click_through = config.placement.click_through;
            self.through_pass = self.click_through;
            self.host.set_click_through(config.placement.click_through);
        }
        self.on_top = config.placement.on_top && self.taskbar.is_none() && self.island.is_none();
        self.accept_peek = config.placement.peek;
        self.peek_seconds = config.peek_seconds;
        if self.taskbar.is_none() && self.island.is_none() {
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
            && config.placement.surface != "island"
            && self.taskbar.is_none();
        if blur != self.blur {
            self.blur = blur;
            self.host.set_blur(blur);
        }
        self.colors = config.appearance.colors.clone();
        self.custom_colors = config.appearance.custom.clone();
        self.theme = config.appearance.theme.clone();
        self.next_frame = Instant::now();
        self.drawn_settled = false;
        self.layout_island()
    }

    pub fn apply_changes(&mut self, changes: Changes) -> windows::core::Result<()> {
        if self.island.is_some() {
            return self.layout_island();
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
        if let Some(st) = &mut self.island {
            st.forced_until = Some(until);
            self.drawn_settled = false;
            self.next_frame = Instant::now();
            return;
        }
        if self.taskbar.is_some() || self.hidden || !self.accept_peek {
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
        let (ox, oy) = self.origin();
        let view = &self.view;
        let pt = |x: i32, y: i32| view.to_content(x as f32 * scale - ox, y as f32 * scale - oy);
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
        // Ilha recolhida no modo clique: o clique abre. No clique duplo, o
        // gancho de cliques é que abre; o clique só não passa adiante.
        if let (Some(st), Mouse::Down(..)) = (&mut self.island, event)
            && st.t < 0.5
        {
            if st.cfg.open == "double_click" {
                return outcome;
            }
            st.by_pointer = true;
            st.away_since = None;
            self.drawn_settled = false;
            self.next_frame = Instant::now();
            return outcome;
        }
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
                } else if self.host.is_dragging() && self.island.is_some() {
                    if let (Some(r), Some(st)) = (self.host.end_drag_fixed(), &self.island) {
                        // A bolha fica onde o widget aberto começou.
                        let g = st.geom;
                        let m = sonivitra_platform::monitor::by_device_or_primary(
                            st.monitor.as_deref(),
                        );
                        let bx = (r.left - m.work.left) as f32 / g.scale + g.collapsed.x;
                        let by = (r.top - m.work.top) as f32 / g.scale + g.collapsed.y;
                        let pos = [bx.round().max(0.0), by.round().max(0.0)];
                        outcome = MouseOutcome::IslandMoved(pos);
                    }
                    // A ilha passa a procurar o mouse no lugar novo já (o
                    // arquivo salvo só volta numa próxima mudança).
                    if let (MouseOutcome::IslandMoved(pos), Some(st)) = (&outcome, &mut self.island)
                    {
                        st.cfg.bubble_pos = *pos;
                        st.saved.bubble_pos = *pos;
                    }
                    if let Err(e) = self.layout_island() {
                        eprintln!("ilha: {e}");
                    }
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
                // Sobre a capa: só com o mouse em cima dela.
                ControlsPlacement::Cover
                    if self.view.design().cover.visible
                        && !self
                            .pointer_at
                            .is_some_and(|(x, y)| self.view.over_cover(x, y)) =>
                {
                    0.0
                }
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
        let strip = self
            .island
            .as_ref()
            .is_some_and(|st| st.cfg.tall() && st.cfg.line_text);
        (self.view.design().lyrics.visible || strip) && !self.hidden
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
        if self.island.is_some() {
            return self.step_island(graphics, source, dt, now);
        }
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

impl Instance {
    /// Quadro da ilha: abre e fecha com a mola e desenha a passagem.
    fn step_island(
        &mut self,
        graphics: &Graphics,
        source: &Source,
        dt: f32,
        now: Instant,
    ) -> windows::core::Result<Option<Instant>> {
        use sonivitra_widgets::island;
        let still = self.appearance.reduce_motion;
        let Some(st) = &mut self.island else {
            return Ok(None);
        };
        // Faixa nova: abre sozinha por alguns segundos.
        if !source.now.title.is_empty() && source.now.title != st.last_title {
            if !st.last_title.is_empty() && st.cfg.track_seconds > 0.0 {
                st.forced_until = Some(now + Duration::from_secs_f32(st.cfg.track_seconds));
            }
            st.last_title = source.now.title.clone();
        }
        let forced = st.forced_until.is_some_and(|t| now < t);
        if st.forced_until.is_some() && !forced {
            st.forced_until = None;
        }
        // Sem música há um tempo: reduz ou some, se pedido.
        if source.state == PlaybackState::Playing {
            st.quiet_since = None;
        } else {
            st.quiet_since.get_or_insert(now);
        }
        let quiet_at = st
            .quiet_since
            .filter(|_| st.saved.idle != "keep")
            .map(|t| t + Duration::from_secs_f32(st.saved.idle_seconds));
        let quiet = quiet_at.is_some_and(|t| now >= t);
        // Reduzir (e voltar ao normal): a linha some com a animação e volta
        // já no tamanho novo.
        let change = quiet != st.quiet;
        let swapping =
            change && st.saved.idle == "shrink" && st.t < 0.01 && !still && self.opacity > 0.0;
        let relayout = change && !swapping;
        if relayout {
            st.quiet = quiet;
            st.cfg = st.shown();
        }
        let quiet_wake = quiet_at.filter(|&t| t > now);
        let quiet_hidden = quiet && st.saved.idle == "hide" && !forced && !st.pinned;
        let want_open = st.cfg.open == "always" || st.by_pointer || forced || st.pinned;
        let target = if source.present
            && !self.hidden
            && (!self.global_hidden || forced || st.pinned)
            && (!st.covered || forced || st.pinned)
            && !quiet_hidden
            && !swapping
        {
            1.0
        } else {
            0.0
        };
        let step = if still {
            1.0
        } else {
            dt / ISLAND_FADE.as_secs_f32()
        };
        self.opacity = if self.opacity < target {
            (self.opacity + step).min(target)
        } else {
            (self.opacity - step).max(target)
        };
        let open_target = if want_open && self.opacity > 0.0 {
            1.0
        } else {
            0.0
        };
        let spring_settled = if still {
            st.t = open_target;
            st.v = 0.0;
            true
        } else {
            island::spring(&mut st.t, &mut st.v, open_target, dt)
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
        let line_colors = self.target_line_palette(source);
        self.line_palette = self.line_palette.mix(&line_colors, k);
        let palette_settled = self.palette.distance(&colors) < 0.004
            && self.line_palette.distance(&line_colors) < 0.004;
        if palette_settled {
            self.palette = colors;
            self.line_palette = line_colors;
        }
        if relayout {
            self.layout_island()?;
            self.drawn_settled = false;
        }
        let Some(st) = &self.island else {
            return Ok(None);
        };
        let (t, g, cfg) = (st.t, st.geom, st.cfg.clone());
        // A linha cresce (e volta) suavemente quando a linha cantada tem
        // romanização para mostrar.
        let playing_now = source.state == PlaybackState::Playing;
        let roman_target =
            if cfg.tall() && cfg.line_text && playing_now && self.view.strip_has_roman(&source.now)
            {
                1.0
            } else {
                0.0
            };
        let roman = if still {
            roman_target
        } else {
            let step = (dt * 6.0).min(1.0);
            st.roman + (roman_target - st.roman) * step
        };
        let roman = if (roman - roman_target).abs() < 0.01 {
            roman_target
        } else {
            roman
        };
        let roman_moving = roman != roman_target;
        let forced_until = st.forced_until;
        if self.opacity <= 0.0 {
            self.host.set_visible(false);
            self.drawn_settled = false;
            // Sumiu para trocar de tamanho: volta logo.
            return Ok(swapping.then_some(now));
        }
        let playing = source.state == PlaybackState::Playing;
        // Com algo se mexendo (espectro, capa girando, widget aberto), desenha
        // na frequência do widget; parada, só quando algo muda.
        let moving = playing
            && (t > 0.0
                || (cfg.bubble() && (cfg.bubble_ring || cfg.spin))
                || (cfg.tall() && (cfg.spectrum || cfg.line_text || (cfg.cover && cfg.spin))));
        let settled = spring_settled
            && controls_settled
            && palette_settled
            && !roman_moving
            && self.opacity == target
            && !moving
            && !self.view.animating();
        // A capa gira no widget aberto (desenho) ou na ilha recolhida (opção).
        let spin = cfg.spin;
        let angle = if (spin || self.view.design().cover.spin) && playing && !still {
            (self.view.cover_angle.get() + dt * 45.0) % 360.0
        } else {
            self.view.cover_angle.get()
        };
        self.view.cover_angle.set(angle);
        if let Some(st) = self.island.as_mut() {
            st.roman = roman;
        }
        if settled && self.drawn_settled {
            let wake = [forced_until.filter(|&w| w > now), quiet_wake]
                .into_iter()
                .flatten()
                .min();
            return Ok(wake);
        }
        if now < self.next_frame {
            return Ok(Some(self.next_frame));
        }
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
        let d = self.view.design();
        // Recolhida, a ilha tem a opacidade escolhida; abrindo, chega à
        // inteira.
        let faint = cfg.collapsed_opacity + (1.0 - cfg.collapsed_opacity) * t.clamp(0.0, 1.0);
        // Fundo: da linha (cor e opacidade da ilha recolhida) ao do widget
        // aberto (as cores e a opacidade dele), conforme abre.
        let line_bg = self
            .line_palette
            .background
            .with_alpha(cfg.collapsed_opacity);
        let card_bg = self.palette.background.with_alpha(d.background.opacity);
        let base = sonivitra_widgets::palette::mix(line_bg, card_bg, t.clamp(0.0, 1.0));
        let fill = base.with_alpha(base.a * self.opacity);
        let card_radius = d.background.radius.min(d.size[1] / 2.0) * cfg.roundness;
        let from = g.collapsed;
        // Embaixo na tela, a linha cresce para cima.
        let grow = ROMAN_GROW * roman;
        let from = if cfg.at_bottom() {
            sonivitra_render::Rect::new(from.x, from.y - grow, from.w, from.h + grow)
        } else {
            sonivitra_render::Rect::new(from.x, from.y, from.w, from.h + grow)
        };
        let notch = cfg.notch();
        let from_radius = if cfg.bubble() {
            from.w / 2.0
        } else if notch {
            (from.h * 0.45).min(14.0) * cfg.roundness
        } else {
            from.w.min(from.h) / 2.0 * cfg.roundness
        };
        // Aparecendo ou sumindo (sem música, tela cheia, oculta): a linha
        // nasce de um ponto no meio dela com a mesma animação de abrir.
        let appear = {
            let o = self.opacity.clamp(0.0, 1.0);
            o * o * (3.0 - 2.0 * o)
        };
        let (from, from_radius, line_fill, line_content) = if appear < 1.0 && !still {
            let dot = from.w.min(from.h);
            let seed = sonivitra_render::Rect::new(
                from.x + (from.w - dot) / 2.0,
                from.y + (from.h - dot) / 2.0,
                dot,
                dot,
            );
            let f = island::open_frame(&cfg.anim, appear, seed, from, dot / 2.0, from_radius);
            (f.rect, f.radius, f.fill, f.content)
        } else {
            (from, from_radius, 1.0, 1.0)
        };
        let line = base.with_alpha(base.a * line_fill);
        let a = island::open_frame(&cfg.anim, t, from, g.card, from_radius, card_radius);
        let frame = self.surface.begin(graphics, Color::TRANSPARENT);
        frame.reset_transform();
        // O notch fica preso à borda de cima: nada aparece acima dela.
        if notch {
            let keep = if g.bottom {
                sonivitra_render::Rect::new(0.0, -10_000.0, 10_000.0, 10_000.0 + g.top)
            } else {
                sonivitra_render::Rect::new(0.0, g.top, 10_000.0, 10_000.0)
            };
            frame.push_clip(keep);
        }
        let shape = |r: sonivitra_render::Rect, radius: f32, color: Color| {
            if color.a <= 0.0 {
                return;
            }
            if notch {
                island::paint_notch(&frame, r, radius, g.top, g.bottom, color);
            } else {
                frame.fill_round_rect(r, radius, color);
            }
        };
        // A linha (ou o notch) recolhida, quando o widget não cresce dela.
        // A bolha presa à borda também tem o formato do notch.
        if cfg.bubble() && notch {
            island::paint_notch(
                &frame,
                from,
                from.w / 2.0,
                g.top,
                g.bottom,
                line.with_alpha(line.a * a.collapsed),
            );
        }
        if !cfg.bubble() {
            shape(
                from,
                from_radius,
                line.with_alpha(line.a * a.collapsed_fill),
            );
        }
        // Fundo do widget, crescendo ou aparecendo.
        let grow = if cfg.bubble() && a.morph {
            (a.t / 0.25).min(1.0)
        } else {
            1.0
        };
        shape(a.rect, a.radius, fill.with_alpha(fill.a * grow * a.fill));
        let (ar, ag, ab) = self.appearance.accent;
        let look = line_spectrum(&cfg, &self.line_palette, Color::rgba(ar, ag, ab, 1.0));
        let c = island::Collapsed {
            rect: if cfg.bubble() || !a.morph {
                from
            } else {
                a.rect
            },
            bubble: cfg.bubble(),
            cover: cfg.cover,
            spectrum: cfg.spectrum,
            look,
            ring: cfg.bubble_ring,
            angle: if spin { angle } else { 0.0 },
        };
        // O fundo já foi desenhado acima: aqui só o que vai dentro dele.
        island::paint_collapsed(
            &frame,
            &self.line_palette,
            &source.now,
            &source.levels,
            &c,
            // A bolha desenha o próprio fundo; a linha já foi desenhada acima.
            line.with_alpha(if cfg.bubble() && !notch { line.a } else { 0.0 }),
            a.collapsed * line_content * faint,
        );
        if cfg.tall() && cfg.line_text && c.rect.h >= 16.0 {
            self.view.paint_strip_text(
                &frame,
                &self.line_palette,
                &source.now,
                island::live_text_rect(c.rect, cfg.cover, cfg.spectrum.then_some(&look)),
                a.collapsed * line_content * faint,
                sonivitra_widgets::island::StripText {
                    center: cfg.line_center,
                    playing,
                },
            );
        }
        let open_alpha = a.content * self.opacity;
        if open_alpha > 0.0 {
            let outline = if notch {
                island::notch_outline(a.rect, a.radius, g.top, g.bottom)
            } else {
                island::outline_of(a.rect, a.radius)
            };
            let clipped = frame.push_shape_clip(&outline);
            frame.set_transform(a.scale, a.origin.0, a.origin.1);
            self.view.paint(
                &frame,
                &self.palette,
                &source.now,
                &source.levels,
                &source.peaks,
                &self.shown,
                open_alpha,
            );
            frame.reset_transform();
            if clipped {
                frame.pop_shape_clip();
            }
        }
        if notch {
            frame.pop_clip();
        }
        frame.present()?;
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

/// O espectro da linha recolhida como a ilha pede (`accent` = cor de
/// destaque do Windows).
pub fn line_spectrum(
    c: &sonivitra_storage::Island,
    palette: &Palette,
    accent: Color,
) -> sonivitra_widgets::island::LineSpectrum {
    sonivitra_widgets::island::LineSpectrum {
        bars: c.spectrum_bars as usize,
        style: sonivitra_storage::ISLAND_SPECTRUM_STYLES
            .into_iter()
            .find(|s| *s == c.spectrum_style)
            .unwrap_or("pill"),
        color: match c.spectrum_color.as_str() {
            "text" => Some(palette.text),
            "accent" => Some(accent),
            _ => None,
        },
    }
}

fn idle_after(config: &WidgetConfig) -> Option<Duration> {
    // A ilha tem o próprio "sem música" (encolher ou sumir).
    (config.hide_idle > 0.0 && !config.placement.on_island())
        .then(|| Duration::from_secs_f32(config.hide_idle))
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
