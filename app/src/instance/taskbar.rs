//! Widget na barra de tarefas: pedido de espaço, lugar e tela cheia.

use std::time::Instant;

use sonivitra_platform::taskbar::{Align, OverlayPlacement, OverlayRequest, Snapshot};
use sonivitra_render::Graphics;
use sonivitra_storage::{Design, WidgetConfig};

use crate::instance::Instance;

pub(crate) fn taskbar_request(config: &WidgetConfig) -> Option<(f32, f32, Align)> {
    let p = &config.placement;
    p.on_taskbar().then(|| {
        (
            p.taskbar_width,
            p.taskbar_min,
            Align::parse(&p.taskbar_align).unwrap_or(Align::End),
        )
    })
}

impl Instance {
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

    /// Acompanha a barra (ocultar automaticamente) e fica acima dela.
    pub fn track_taskbar(&mut self) {
        self.host.track_taskbar(false);
    }
}
