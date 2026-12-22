//! Ilha recolhida: acompanha o mouse (os cliques passam por ela) e o clique
//! duplo que abre.

use std::time::Instant;

use crate::instance::Instance;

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
        let away = self.mouse_elsewhere();
        let all_through = self.click_through_all;
        let (ox, oy) = self.origin();
        let Some(st) = &mut self.island else {
            return Ok(());
        };
        let (cursor, p) = crate::host::cursor_pos();
        let cursor = cursor && !away;
        let g = st.geom;
        let (x, y) = (
            (p.x - g.window.left) as f32 / g.scale,
            (p.y - g.window.top) as f32 / g.scale,
        );
        let inside =
            |r: sonivitra_render::Rect| x >= r.x && x <= r.right() && y >= r.y && y <= r.bottom();
        let open = st.t > 0.5;
        // Recolhida, abre só sobre a forma desenhada da linha (cantos
        // arredondados inclusive, crescida pela romanização quando ela
        // aparece) e, com a linha quase na borda, no vão até ela.
        let line = st.line();
        let radius = if st.cfg.bubble() {
            line.w / 2.0
        } else if st.cfg.notch() {
            (line.h * 0.45).min(14.0) * st.cfg.roundness
        } else {
            line.w.min(line.h) / 2.0 * st.cfg.roundness
        };
        // O vão até a borda, só na frente da linha como ela está agora.
        let strip = {
            let r = g.pointer;
            if r.w <= 0.0 || r.h <= 0.0 {
                r
            } else if r.y < line.bottom() && r.bottom() > line.y {
                sonivitra_render::Rect::new(r.x, line.y, r.w, line.h)
            } else {
                sonivitra_render::Rect::new(line.x, r.y, line.w, r.h)
            }
        };
        let on_line = |px: f32, py: f32| {
            let in_strip = strip.w > 0.0
                && strip.h > 0.0
                && px >= strip.x
                && px <= strip.right()
                && py >= strip.y
                && py <= strip.bottom();
            in_strip || in_rounded(line, radius, px, py)
        };
        // Aberta, vale o widget e a linha (o widget nem sempre cobre a
        // linha inteira) e, com a linha quase na borda, a faixa até ela: o
        // mouse parado na borda não fecha e reabre sem parar. O vão entre
        // a borda e uma linha afastada dela não segura a ilha aberta.
        let reach = |px: f32, py: f32| {
            let c = g.card;
            (px >= c.x && px <= c.right() && py >= c.y && py <= c.bottom()) || on_line(px, py)
        };
        let over = cursor
            && self.opacity > 0.0
            && (dragging || if open { reach(x, y) } else { on_line(x, y) });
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
            && !away
            && self.opacity > 0.0
            && doubles.iter().any(|d| {
                let (dx, dy) = (
                    (d.x - g.window.left) as f32 / g.scale,
                    (d.y - g.window.top) as f32 / g.scale,
                );
                on_line(dx, dy)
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
                    reach(x, y)
                } else {
                    // No modo manual, os cliques passam pela linha.
                    (st.cfg.open != "manual" && inside(line)) || (catches && on_line(x, y))
                });
        // Com a passagem de cliques, só os botões de reprodução do widget (se
        // eles também não deixam passar)
        let on_button = open && cursor && !all_through && inside(g.card) && {
            let (lx, ly) = self.view.to_content(x - ox, y - oy);
            self.view.hit_test(lx, ly).is_some()
        };
        // aberto seguram o clique; e a ilha recolhida que abre com um clique,
        // que sem ele não abriria.
        let opens = !open && st.cfg.open == "click";
        let through = st.cfg.click_through && !on_button && !opens && self.pressed.is_none();
        let pass = through || !on_island;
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

/// `true` se (`x`, `y`) está dentro de `r` com cantos de raio `radius`.
fn in_rounded(r: sonivitra_render::Rect, radius: f32, x: f32, y: f32) -> bool {
    if x < r.x || x > r.right() || y < r.y || y > r.bottom() {
        return false;
    }
    let k = radius.clamp(0.0, r.w.min(r.h) / 2.0);
    let cx = x.clamp(r.x + k, r.right() - k);
    let cy = y.clamp(r.y + k, r.bottom() - k);
    (x - cx).powi(2) + (y - cy).powi(2) <= k * k
}

#[cfg(test)]
mod tests {
    use super::in_rounded;
    use sonivitra_render::Rect;

    #[test]
    fn canto_arredondado_fora_da_forma() {
        // Pílula 200 × 40: raio 20.
        let r = Rect::new(0.0, 0.0, 200.0, 40.0);
        assert!(in_rounded(r, 20.0, 100.0, 20.0));
        assert!(in_rounded(r, 20.0, 20.0, 1.0));
        // Canto do retângulo, fora do arco.
        assert!(!in_rounded(r, 20.0, 2.0, 2.0));
        // Fora da caixa.
        assert!(!in_rounded(r, 20.0, 100.0, 41.0));
        assert!(!in_rounded(r, 20.0, -1.0, 20.0));
    }
}
