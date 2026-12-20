//! Cartão flutuante do widget da barra: com o mouse parado em cima do widget,
//! um cartão maior abre ao lado da barra, com capa, nome, botões e progresso.
//!
//! O cartão é outra [`Instance`], guardada dentro da do widget: desenha e
//! trata o mouse como qualquer uma, mas quem abre, fecha e posiciona é daqui.

use std::time::{Duration, Instant};

use sonivitra_render::Graphics;
use sonivitra_storage::{Design, WidgetConfig};
use windows::Win32::Foundation::{POINT, RECT};

use crate::host::Mouse;
use crate::instance::{Instance, MouseOutcome};
use crate::source::Source;

/// Mouse parado no widget por este tempo: abre. Fora dos dois: fecha.
const OPEN_AFTER: Duration = Duration::from_millis(350);
const CLOSE_AFTER: Duration = Duration::from_millis(300);
/// Distância da barra e das bordas da tela, em DIP.
const GAP: f32 = 8.0;

#[derive(Default)]
pub(crate) struct Flyout {
    /// Como criar o cartão; `None` = desligado.
    config: Option<Box<WidgetConfig>>,
    card: Option<Box<Instance>>,
    open: bool,
    /// Área em que o mouse mantém o cartão aberto: ele e o vão até a barra.
    area: RECT,
    over_since: Option<Instant>,
    away_since: Option<Instant>,
}

impl Flyout {
    pub fn new(config: &WidgetConfig) -> Self {
        let wanted = config.placement.on_taskbar() && config.placement.taskbar_flyout;
        Self {
            config: wanted.then(|| Box::new(card_config(config))),
            ..Self::default()
        }
    }

    /// Fecha e esquece o cartão; o próximo já nasce com as preferências de
    /// agora do Windows.
    pub fn restart(&mut self) {
        *self = Self {
            config: self.config.take(),
            ..Self::default()
        };
    }
}

/// O cartão de `config`: as mesmas cores e velocidade, com desenho próprio.
fn card_config(config: &WidgetConfig) -> WidgetConfig {
    let mut c = config.clone();
    c.placement.surface = sonivitra_storage::FLYOUT.into();
    c.placement.locked = true;
    c.placement.click_through = false;
    c.placement.on_top = false;
    c.placement.hide_in.clear();
    c.placement.show_in.clear();
    c.design = Design::flyout();
    c.appearance.controls = "inline".into();
    c.hidden = false;
    c.hide_idle = 0.0;
    c
}

fn contains(r: &RECT, p: POINT) -> bool {
    p.x >= r.left && p.x < r.right && p.y >= r.top && p.y < r.bottom
}

/// Lugar do cartão de `size` pixels, centrado no widget `bar` e dentro de
/// `work` (a tela sem a barra), e a área que o mantém aberto.
fn place(bar: RECT, work: RECT, size: (i32, i32), gap: i32) -> (RECT, RECT) {
    let (w, h) = size;
    let lo = work.left + gap;
    let hi = (work.right - gap - w).max(lo);
    let left = ((bar.left + bar.right - w) / 2).clamp(lo, hi);
    let above = (bar.top + bar.bottom) / 2 > (work.top + work.bottom) / 2;
    let top = if above {
        bar.top - gap - h
    } else {
        bar.bottom + gap
    };
    let card = RECT {
        left,
        top,
        right: left + w,
        bottom: top + h,
    };
    let area = RECT {
        top: if above { card.top } else { bar.bottom },
        bottom: if above { bar.top } else { card.bottom },
        ..card
    };
    (card, area)
}

impl Instance {
    /// Abre e fecha o cartão conforme o mouse; chamado de tempos em tempos.
    pub fn track_flyout(&mut self, graphics: &Graphics) -> windows::core::Result<()> {
        if self.flyout.config.is_none() {
            return Ok(());
        }
        let (ok, p) = crate::host::cursor_pos();
        let bar = self.host.target_rect();
        let on_bar = ok && self.opacity > 0.0 && self.host.shown() && contains(&bar, p);
        let f = &mut self.flyout;
        let busy = f.card.as_ref().is_some_and(|c| c.seeking.is_some());
        let on_card = f.open && (busy || ok && contains(&f.area, p));
        let now = Instant::now();
        if on_bar || on_card {
            f.away_since = None;
            if !f.open && now - *f.over_since.get_or_insert(now) >= OPEN_AFTER {
                return self.open_flyout(graphics, bar);
            }
        } else {
            f.over_since = None;
            if f.open && now - *f.away_since.get_or_insert(now) >= CLOSE_AFTER {
                self.close_flyout();
            }
        }
        Ok(())
    }

    fn open_flyout(&mut self, graphics: &Graphics, bar: RECT) -> windows::core::Result<()> {
        let center = ((bar.left + bar.right) / 2, (bar.top + bar.bottom) / 2);
        let Some(m) = sonivitra_platform::monitor::at_point(center.0, center.1) else {
            return Ok(());
        };
        let scale = m.scale() * self.appearance.text_scale;
        let f = &mut self.flyout;
        let card = match (&mut f.card, &f.config) {
            (Some(c), _) => c,
            (slot, Some(config)) => {
                slot.insert(Box::new(Instance::new(graphics, config, &self.appearance)?))
            }
            _ => return Ok(()),
        };
        let (w, h) = card.view.size();
        let size = ((w * scale).round() as i32, (h * scale).round() as i32);
        let (rect, area) = place(bar, m.work, size, (GAP * m.scale()).round() as i32);
        card.host.set_fixed(rect);
        card.surface
            .resize(size.0 as u32, size.1 as u32, scale * 96.0)?;
        card.global_hidden = false;
        card.invalidate();
        f.area = area;
        f.open = true;
        f.away_since = None;
        println!("\"{}\": cartão aberto", self.name);
        Ok(())
    }

    fn close_flyout(&mut self) {
        let f = &mut self.flyout;
        f.open = false;
        f.over_since = None;
        f.away_since = None;
        if let Some(c) = &mut f.card {
            // Some aos poucos, como um widget escondido.
            c.global_hidden = true;
            c.invalidate();
        }
    }

    /// O cartão aberto, se houver.
    pub(crate) fn open_card(&mut self) -> Option<&mut Instance> {
        let f = &mut self.flyout;
        f.card.as_deref_mut().filter(|_| f.open)
    }

    /// A janela é deste widget (ou do cartão dele)?
    pub fn owns(&self, hwnd: isize) -> bool {
        self.hwnd() == hwnd || self.flyout.card.as_ref().is_some_and(|c| c.hwnd() == hwnd)
    }

    /// Mouse numa janela deste widget: a dele ou a do cartão.
    pub fn on_mouse_in(&mut self, hwnd: isize, event: Mouse, source: &Source) -> MouseOutcome {
        let wheel = self.wheel_volume;
        match &mut self.flyout.card {
            Some(c) if c.hwnd() == hwnd => {
                c.wheel_volume = wheel;
                let outcome = c.on_mouse(event, source);
                // O que muda num (a posição, por exemplo) aparece no outro.
                self.invalidate();
                outcome
            }
            _ => self.on_mouse(event, source),
        }
    }

    /// Avança o widget e o cartão; devolve quando o primeiro dos dois quer o
    /// próximo quadro.
    pub fn step(
        &mut self,
        graphics: &Graphics,
        source: &Source,
        dt: f32,
        now: Instant,
    ) -> windows::core::Result<Option<Instant>> {
        let own = self.step_own(graphics, source, dt, now)?;
        let card = match &mut self.flyout.card {
            Some(c) => c.step_own(graphics, source, dt, now)?,
            None => None,
        };
        Ok(match (own, card) {
            (Some(a), Some(b)) => Some(a.min(b)),
            (a, b) => a.or(b),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rect(left: i32, top: i32, right: i32, bottom: i32) -> RECT {
        RECT {
            left,
            top,
            right,
            bottom,
        }
    }

    #[test]
    fn cartao_cabe_na_tela() {
        // Barra embaixo, widget no canto direito: o cartão não sai da tela.
        let work = rect(0, 0, 1920, 1032);
        let (c, a) = place(rect(1700, 1032, 1900, 1080), work, (380, 160), 8);
        assert_eq!((c.right, c.bottom), (1912, 1024));
        // O vão até a barra também segura o cartão aberto.
        assert!(contains(&a, POINT { x: 1800, y: 1030 }));
        // Barra em cima: abre para baixo.
        let work = rect(0, 48, 1920, 1080);
        let (c, a) = place(rect(10, 0, 200, 48), work, (380, 160), 8);
        assert_eq!((c.left, c.top), (8, 56));
        assert!(contains(&a, POINT { x: 100, y: 50 }));
    }
}
