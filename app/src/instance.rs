//! Um widget em execução: janela, superfície, aparência e estado de animação.

use std::time::{Duration, Instant};

use sonivitra_media::{Control, PlaybackState};
use sonivitra_platform::monitor::Anchor;
use sonivitra_render::{Color, Graphics, Surface};
use sonivitra_storage::WidgetConfig;
use sonivitra_widgets::media::{self, BarOrder, Button, ControlsView, MediaWidget, NowPlaying};

use crate::host::{Changes, Host, Mouse, Placement};
use crate::source::Source;

/// Duração do aparecer/sumir (ver estados visuais).
const FADE: Duration = Duration::from_millis(400);
/// Duração do aparecer/sumir dos botões ao passar o mouse.
const CONTROLS_FADE: Duration = Duration::from_millis(150);

pub struct Instance {
    pub name: String,
    /// Chave da fonte (identificador do aplicativo em minúsculas).
    pub source_key: String,
    hidden: bool,
    host: Host,
    surface: Surface,
    view: MediaWidget,
    pub now: NowPlaying,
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
    /// 0..1: botões aparecendo.
    reveal: f32,
}

impl Instance {
    pub fn new(
        graphics: &Graphics,
        config: &WidgetConfig,
        app_id: &str,
    ) -> windows::core::Result<Self> {
        let placement = Placement {
            monitor: config.placement.monitor.clone(),
            anchor: Anchor::parse(&config.placement.anchor).unwrap_or_default(),
            offset_dip: (config.placement.offset[0], config.placement.offset[1]),
        };
        let host = Host::create(media::SIZE, placement)?;
        let r = host.target_rect();
        let surface = graphics.surface(
            host.hwnd,
            (r.right - r.left) as u32,
            (r.bottom - r.top) as u32,
            host.monitor().dpi as f32,
        )?;
        let mut view = MediaWidget::new(graphics)?;
        view.bar_order = BarOrder::parse(&config.appearance.bar_order).unwrap_or_default();
        Ok(Self {
            name: config.name.clone(),
            source_key: app_id.to_lowercase(),
            hidden: config.hidden,
            host,
            surface,
            view,
            now: NowPlaying::default(),
            opacity: 0.0,
            interval: (config.fps > 0).then(|| Duration::from_secs_f64(1.0 / config.fps as f64)),
            next_frame: Instant::now(),
            drawn_settled: false,
            frames: 0,
            mouse_inside: false,
            hover: None,
            pressed: None,
            reveal: 0.0,
        })
    }

    pub fn apply_changes(&mut self, changes: Changes) -> windows::core::Result<()> {
        self.host.apply(changes);
        let r = self.host.target_rect();
        let dpi = self.host.monitor().dpi as f32;
        self.drawn_settled = false;
        self.surface
            .resize((r.right - r.left) as u32, (r.bottom - r.top) as u32, dpi)
    }

    pub fn hwnd(&self) -> isize {
        self.host.hwnd.0 as isize
    }

    /// Trata o mouse; devolve o comando a enviar ao player ao soltar sobre um botão.
    pub fn on_mouse(&mut self, event: Mouse, source: &Source) -> Option<Control> {
        let scale = 96.0 / self.surface.dpi();
        let at = |x: i32, y: i32| media::hit_test(x as f32 * scale, y as f32 * scale);
        let mut action = None;
        match event {
            Mouse::Move(x, y) => {
                self.mouse_inside = true;
                self.hover = at(x, y);
            }
            Mouse::Leave => {
                self.mouse_inside = false;
                self.hover = None;
            }
            Mouse::Down(x, y) => {
                self.pressed = at(x, y).filter(|&b| enabled(source, b));
            }
            Mouse::Up(x, y) => {
                if let Some(b) = self.pressed.take()
                    && at(x, y) == Some(b)
                    && enabled(source, b)
                {
                    action = Some(match b {
                        Button::Previous => Control::Previous,
                        Button::Next => Control::Next,
                        Button::PlayPause if playing(source) => Control::Pause,
                        Button::PlayPause => Control::Play,
                    });
                }
            }
        }
        self.host
            .set_hand_cursor(self.hover.is_some_and(|b| enabled(source, b)));
        self.drawn_settled = false;
        action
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
        let target = if source.present && !self.hidden {
            1.0
        } else {
            0.0
        };
        let step = dt / FADE.as_secs_f32();
        self.opacity = if self.opacity < target {
            (self.opacity + step).min(target)
        } else {
            (self.opacity - step).max(target)
        };

        let reveal_target = if self.mouse_inside { 1.0 } else { 0.0 };
        let reveal_step = dt / CONTROLS_FADE.as_secs_f32();
        self.reveal = if self.reveal < reveal_target {
            (self.reveal + reveal_step).min(reveal_target)
        } else {
            (self.reveal - reveal_step).max(reveal_target)
        };

        if self.opacity <= 0.0 {
            // Sem fonte: nada na tela, nada desenhado.
            self.host.set_visible(false);
            self.drawn_settled = false;
            return Ok(None);
        }
        let settled = self.reveal == reveal_target
            && self.opacity == target
            && source.idle
            && source.state != PlaybackState::Playing;
        if settled && self.drawn_settled {
            return Ok(None);
        }
        if now < self.next_frame {
            return Ok(Some(self.next_frame));
        }

        let frame = self.surface.begin(graphics, Color::TRANSPARENT);
        let controls = ControlsView {
            reveal: self.reveal,
            playing: playing(source),
            previous: enabled(source, Button::Previous),
            play_pause: enabled(source, Button::PlayPause),
            next: enabled(source, Button::Next),
            hover: self.hover,
            pressed: self.pressed,
        };
        self.view.paint(
            &frame,
            &self.now,
            &source.levels,
            &source.peaks,
            &controls,
            self.opacity,
        );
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
    }
}
