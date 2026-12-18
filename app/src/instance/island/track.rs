//! Ilha recolhida: acompanha o mouse (os cliques passam por ela) e o clique
//! duplo que abre.

use std::time::Instant;

use crate::instance::Instance;
use crate::instance::island::{ROMAN_GROW, TALL_LINE};

impl Instance {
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
        // Monitor ou escala lidos de novo (logo depois de entrar no Windows,
        // por exemplo): em vez de pular de tamanho, ela some e volta já no
        // tamanho novo.
        let before = self.island.as_ref().map(|st| st.geom.window);
        self.layout_island()?;
        if let (Some(r0), Some(st)) = (before, &self.island) {
            let r1 = st.geom.window;
            let resized = (r0.right - r0.left, r0.bottom - r0.top)
                != (r1.right - r1.left, r1.bottom - r1.top);
            if resized && r0.right > r0.left {
                self.opacity = 0.0;
            }
        }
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
        // Recolhida, só a linha desenhada (crescida pela romanização quando
        // ela aparece) e a faixa até a borda abrem a ilha.
        let pointer = {
            let r = g.pointer;
            let grow = (TALL_LINE + ROMAN_GROW - g.collapsed.h).clamp(0.0, ROMAN_GROW) * st.roman;
            if st.cfg.at_bottom() {
                sonivitra_render::Rect::new(r.x, r.y - grow, r.w, r.h + grow)
            } else {
                sonivitra_render::Rect::new(r.x, r.y, r.w, r.h + grow)
            }
        };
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
            && (dragging || if open { inside(reach) } else { inside(pointer) });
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
                dx >= pointer.x
                    && dx <= pointer.right()
                    && dy >= pointer.y
                    && dy <= pointer.bottom()
            });
        match st.cfg.open.as_str() {
            "hover" if held(st.over_since, st.cfg.open_delay) => st.by_pointer = true,
            "double_click" if double => {
                st.by_pointer = true;
                st.away_since = None;
            }
            // O mouse não abre; aberta (música nova ou atalho), ela fica
            // enquanto ele estiver em cima.
            "manual" if open && over => st.by_pointer = true,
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
                    // No modo manual, os cliques passam pela linha.
                    (st.cfg.open != "manual" && inside(g.collapsed)) || (catches && inside(pointer))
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
}
