//! Geometria da ilha: a janela em pixels e onde cada parte fica.

use crate::instance::{island::ISLAND_MARGIN, island::IslandState, island::ROMAN_GROW};

/// Lugar da ilha: a janela em pixels e as partes em DIP da janela.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct IslandGeom {
    pub(crate) window: windows::Win32::Foundation::RECT,
    /// Pixels por DIP.
    pub(crate) scale: f32,
    /// Widget aberto, recolhido e a área que abre com o mouse.
    pub(crate) card: sonivitra_render::Rect,
    pub(crate) collapsed: sonivitra_render::Rect,
    pub(crate) hot: sonivitra_render::Rect,
    /// Faixa entre a linha e a borda da tela que também abre a ilha (o
    /// mouse jogado na borda acha a linha), só com a linha quase encostada
    /// nela; vazia nos outros casos. A linha em si é conferida pela forma.
    pub(crate) pointer: sonivitra_render::Rect,
    /// Borda onde o notch fica preso (a de cima do monitor ou, com
    /// `bottom`, a de baixo da área útil).
    pub(crate) top: f32,
    pub(crate) bottom: bool,
}

/// Distância da borda (DIP) até a qual o vão entre ela e a linha também
/// abre a ilha.
const EDGE_REACH: f32 = 6.0;

impl IslandGeom {
    /// A bolha, em pixels a partir do canto da janela (o ímã encosta ela).
    pub(crate) fn snap_body(&self) -> Option<windows::Win32::Foundation::RECT> {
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
    /// Onde cada parte fica, para o widget aberto de `size` DIP.
    pub(crate) fn geometry(&self, size: (f32, f32), text_scale: f32) -> IslandGeom {
        use sonivitra_render::Rect;
        let m = sonivitra_platform::monitor::by_device_or_primary(self.monitor.as_deref());
        // A escala da ilha aumenta ou diminui tudo junto (linha, widget
        // aberto, distâncias).
        let s = m.scale() * text_scale * self.cfg.scale;
        let (cw, ch) = size;
        let c = &self.cfg;
        let margin = ISLAND_MARGIN;
        // Tudo em DIP a partir de `base` (canto da área útil ou do monitor).
        let (base, card, collapsed, hot, pointer, edge) = if c.bubble_free() {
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
                Rect::new(bx, by, 0.0, 0.0),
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
            // Largura escolhida (a bolha é redonda: não estica).
            let (lw, lh) = c.collapsed_size();
            let lw = if c.bubble() {
                lw
            } else {
                lw.min(mw - 2.0 * ISLAND_MARGIN)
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
            let gap = if notch { 0.0 } else { c.gap };
            let card_gap = if notch { 0.0 } else { c.gap + 3.0 };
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
            // Longe da borda, o vão entre ela e a linha não abre a ilha.
            let pointer = if !notch && c.gap > EDGE_REACH {
                Rect::new(line.x, line.y, 0.0, 0.0)
            } else if top {
                Rect::new(line.x, 0.0, line.w, line.y)
            } else if bottom {
                Rect::new(line.x, line.bottom(), line.w, wb - line.bottom())
            } else if left {
                Rect::new(wl, line.y, line.x - wl, line.h)
            } else if right {
                Rect::new(line.right(), line.y, wr - line.right(), line.h)
            } else {
                Rect::new(line.x, line.y, 0.0, 0.0)
            };
            let edge = if bottom { wb } else { 0.0 };
            (
                (b.left, b.top),
                Rect::new(cx, cy, cw, ch),
                line,
                hot,
                pointer,
                edge,
            )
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
            pointer: local(pointer),
            top: edge - oy,
            bottom: c.notch() && c.at_bottom(),
        }
    }
}
