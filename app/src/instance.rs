//! Um widget em execução: janela, superfície, aparência e estado de animação.

use std::time::{Duration, Instant};

use sonivitra_media::PlaybackState;
use sonivitra_platform::monitor::Anchor;
use sonivitra_render::{Color, Graphics, Surface};
use sonivitra_storage::WidgetConfig;
use sonivitra_widgets::media::{self, BarOrder, MediaWidget, NowPlaying};

use crate::host::{Changes, Host, Placement};
use crate::source::Source;

/// Duração do aparecer/sumir (ver estados visuais).
const FADE: Duration = Duration::from_millis(400);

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

        if self.opacity <= 0.0 {
            // Sem fonte: nada na tela, nada desenhado.
            self.host.set_visible(false);
            self.drawn_settled = false;
            return Ok(None);
        }
        let settled =
            self.opacity == target && source.idle && source.state != PlaybackState::Playing;
        if settled && self.drawn_settled {
            return Ok(None);
        }
        if now < self.next_frame {
            return Ok(Some(self.next_frame));
        }

        let frame = self.surface.begin(graphics, Color::TRANSPARENT);
        self.view.paint(
            &frame,
            &self.now,
            &source.levels,
            &source.peaks,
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
