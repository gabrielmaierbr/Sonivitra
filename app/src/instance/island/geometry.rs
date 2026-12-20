//! Geometria da ilha: a janela em pixels e onde cada parte fica.

use crate::instance::island::{ISLAND_MARGIN, IslandState, ROMAN_GROW, TALL_LINE};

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

/// A linha recolhida no lugar dela (em DIP, a partir do canto do monitor) e
/// até onde ela pode andar ao longo da borda.
pub(crate) struct LineSpot {
    pub(crate) line: sonivitra_render::Rect,
    /// Menor e maior deslocamento ([`sonivitra_storage::Island::slide`]).
    pub(crate) travel: (f32, f32),
}

/// Onde fica a linha, o notch ou a bolha presa de `c` no monitor `m`, com `s`
/// pixels por DIP.
pub(crate) fn line_spot(
    c: &sonivitra_storage::Island,
    m: &sonivitra_platform::monitor::MonitorInfo,
    s: f32,
) -> LineSpot {
    let (b, w) = (&m.bounds, &m.work);
    let d = |v: i32| v as f32 / s;
    let mw = d(b.right - b.left);
    let (wt, wb) = (d(w.top - b.top), d(w.bottom - b.top));
    let (wl, wr) = (d(w.left - b.left), d(w.right - b.left));
    let notch = c.notch();
    // Largura escolhida (a bolha é redonda: não estica).
    let (lw, lh) = c.collapsed_size();
    let (lw, lh) = if c.vertical() {
        (lh, lw.min(wb - wt - 2.0 * ISLAND_MARGIN - c.gap))
    } else if c.bubble() {
        (lw, lh)
    } else {
        (lw.min(mw - 2.0 * ISLAND_MARGIN), lh)
    };
    let pos = c.position.as_str();
    let (left, right) = (pos == "left", pos == "right");
    let (top, bottom) = (pos == "top", pos == "bottom");
    // O notch encosta na borda; a linha fica um pouco longe dela.
    let gap = if notch { 0.0 } else { c.gap };
    // Distância das pontas da borda (o notch precisa das curvas).
    let end = if notch { 24.0 } else { 12.0 };
    let side = if top || bottom { end } else { gap };
    let x = if left {
        wl + side
    } else if right {
        wr - lw - side
    } else {
        (mw - lw) / 2.0
    };
    let y = if top {
        gap
    } else if bottom {
        wb - lh - gap
    } else {
        (wt + wb - lh) / 2.0
    };
    let travel = if top || bottom {
        (wl + end - x, wr - lw - end - x)
    } else {
        (wt + end - y, wb - lh - end - y)
    };
    let travel = (travel.0.min(0.0).ceil(), travel.1.max(0.0).floor());
    let slide = c.slide.clamp(travel.0, travel.1);
    let (x, y) = if top || bottom {
        (x + slide, y)
    } else {
        (x, y + slide)
    };
    LineSpot {
        line: sonivitra_render::Rect::new(x, y, lw, lh),
        travel,
    }
}

/// Até onde a ilha `id` pode andar ao longo da borda sem sair da tela nem
/// passar por cima de outra ilha do mesmo monitor.
pub(crate) fn free_travel(config: &sonivitra_storage::Config, id: u32) -> (f32, f32) {
    let Some(w) = config.widgets.iter().find(|w| w.id == id) else {
        return (0.0, 0.0);
    };
    let m = sonivitra_platform::monitor::by_device_or_primary(w.placement.monitor.as_deref());
    // Em pixels: cada ilha tem a própria escala.
    let place = |c: &sonivitra_storage::Island| {
        let s = m.scale() * c.scale;
        let spot = line_spot(c, &m, s);
        let r = spot.line;
        let px = |v: f32| v * s;
        ([px(r.x), px(r.y)], [px(r.right()), px(r.bottom())], spot)
    };
    let (a0, a1, spot) = place(&w.island);
    let slide = w.island.slide.clamp(spot.travel.0, spot.travel.1);
    let s = m.scale() * w.island.scale;
    let i = usize::from(sonivitra_storage::Island::on_side(&w.island.position));
    let cross = 1 - i;
    let (mut lo, mut hi) = spot.travel;
    for o in config.islands() {
        if o.id == id || o.island.bubble_free() || o.placement.monitor != w.placement.monitor {
            continue;
        }
        let (b0, b1, _) = place(&o.island);
        if b0[cross] >= a1[cross] || b1[cross] <= a0[cross] {
            continue;
        }
        if b0[i] + b1[i] < a0[i] + a1[i] {
            lo = lo.max((slide + (b1[i] - a0[i]) / s + ISLAND_SPACE).ceil());
        } else {
            hi = hi.min((slide - (a1[i] - b0[i]) / s - ISLAND_SPACE).floor());
        }
    }
    if lo <= hi { (lo, hi) } else { spot.travel }
}

/// O deslocamento `v` como é guardado: na ponta da borda (e não só junto de
/// outra ilha), o limite dele, para ela continuar na ponta se a tela ou o
/// tamanho mudar.
pub(crate) fn kept_slide(w: &sonivitra_storage::WidgetConfig, v: f32) -> f32 {
    use sonivitra_storage::ISLAND_SLIDE;
    let m = sonivitra_platform::monitor::by_device_or_primary(w.placement.monitor.as_deref());
    let (lo, hi) = line_spot(&w.island, &m, m.scale() * w.island.scale).travel;
    if v <= lo && lo < 0.0 {
        ISLAND_SLIDE.0
    } else if v >= hi && hi > 0.0 {
        ISLAND_SLIDE.1
    } else {
        v
    }
}

/// Espaço (DIP) entre duas ilhas na mesma borda.
const ISLAND_SPACE: f32 = 8.0;

/// A linha `r` crescida para a romanização (`roman` de 0 a 1), para longe da
/// borda em que está. Com a altura escolhida, só cresce o que falta.
pub(crate) fn grown(
    r: sonivitra_render::Rect,
    c: &sonivitra_storage::Island,
    roman: f32,
) -> sonivitra_render::Rect {
    use sonivitra_render::Rect;
    let thick = if c.vertical() { r.w } else { r.h };
    let grow = (TALL_LINE + ROMAN_GROW - thick).clamp(0.0, ROMAN_GROW) * roman;
    let (left, right) = c.at_sides();
    match c.vertical() {
        true if right => Rect::new(r.x - grow, r.y, r.w + grow, r.h),
        true if left => Rect::new(r.x, r.y, r.w + grow, r.h),
        // Em pé no meio: um pouco para cada lado.
        true => Rect::new(r.x - grow / 2.0, r.y, r.w + grow, r.h),
        _ if c.at_bottom() => Rect::new(r.x, r.y - grow, r.w, r.h + grow),
        _ => Rect::new(r.x, r.y, r.w, r.h + grow),
    }
}

/// A linha `r` com o comprimento `length` (o do texto, se ela o acompanha),
/// encolhida para o lado em que está presa na tela.
pub(crate) fn fitted(
    r: sonivitra_render::Rect,
    c: &sonivitra_storage::Island,
    length: Option<f32>,
) -> sonivitra_render::Rect {
    use sonivitra_render::Rect;
    let Some(length) = length.filter(|_| c.fits_text()) else {
        return r;
    };
    // Quanto da sobra fica antes dela: nada, metade ou toda.
    let before = |start: bool, end: bool| match (start, end) {
        (true, _) => 0.0,
        (_, true) => 1.0,
        _ => 0.5,
    };
    if c.vertical() {
        let h = length.min(r.h);
        let k = {
            let (top, bottom) = c.at_top_bottom();
            before(top, bottom)
        };
        Rect::new(r.x, r.y + (r.h - h) * k, r.w, h)
    } else {
        let w = length.min(r.w);
        let k = {
            let (left, right) = c.at_sides();
            before(left, right)
        };
        Rect::new(r.x + (r.w - w) * k, r.y, w, r.h)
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
            let (wt, wb) = (d(w.top - b.top), d(w.bottom - b.top));
            let (wl, wr) = (d(w.left - b.left), d(w.right - b.left));
            let notch = c.notch();
            let at = line_spot(c, &m, s).line;
            let (lw, lh) = (at.w, at.h);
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
            let (left, right) = (pos == "left", pos == "right");
            let (top, bottom) = (pos == "top", pos == "bottom");
            // Na ponta da borda, o widget abre alinhado a ela.
            let (from_left, from_right) = c.at_sides();
            let card_gap = if notch { 0.0 } else { c.gap + 3.0 };
            // Ao longo da borda em que ela está.
            let line = if c.vertical() {
                Rect::new(at.x, at.y + shift, lw, lh)
            } else {
                Rect::new(at.x + shift, at.y, lw, lh)
            };
            let cx = if from_left {
                line.x
            } else if from_right {
                line.right() - cw
            } else {
                at.x + (lw - cw) / 2.0
            };
            let cy = if top {
                card_gap
            } else if bottom {
                wb - ch - card_gap
            } else {
                line.y + lh / 2.0 - ch / 2.0
            };
            // A bolha abre para o lado escolhido; a distância da borda fica.
            let (top_end, bottom_end) = (
                if top { card_gap } else { wt },
                wb - ch - if bottom { card_gap } else { 0.0 },
            );
            let (cx, cy) = match c.bubble_way() {
                _ if !c.bubble() => (cx, cy),
                "left" => (line.right() - cw, line.y + lh / 2.0 - ch / 2.0),
                "right" => (line.x, line.y + lh / 2.0 - ch / 2.0),
                "down" => (line.x + lw / 2.0 - cw / 2.0, line.y),
                "up" => (line.x + lw / 2.0 - cw / 2.0, line.bottom() - ch),
                _ => (cx, cy),
            };
            let cy = if c.bubble() {
                // Presa como o notch, ela continua na borda.
                let end = if notch && bottom { bottom_end } else { top_end };
                if notch {
                    end
                } else {
                    cy.min(bottom_end).max(top_end)
                }
            } else {
                cy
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
            // Em pé, ela cresce para o lado.
            let (pad, grow) = if c.vertical() {
                (pad + grow, 0.0)
            } else {
                (pad, grow)
            };
            let (hx0, hx1) = (
                if left { wl } else { line.x - pad },
                if right { wr } else { line.right() + pad },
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

#[cfg(test)]
mod tests {
    use super::*;
    use sonivitra_storage::{Config, Island, WidgetConfig};

    /// Os cantos de antes valem como a ponta da borda.
    fn island(position: &str, f: impl FnOnce(&mut Island)) -> WidgetConfig {
        let mut w = WidgetConfig::new(0, "x", "");
        w.placement.surface = "island".into();
        w.island.position = position.into();
        f(&mut w.island);
        w.island.sanitize();
        w
    }

    #[test]
    fn desloca_sem_sair_da_tela() {
        let m = sonivitra_platform::monitor::by_device_or_primary(None);
        let d = |v: i32| v as f32 / m.scale();
        for position in sonivitra_storage::ISLAND_POSITIONS {
            for turn in sonivitra_storage::ISLAND_TURNS {
                for slide in [-4000.0, 0.0, 4000.0] {
                    let w = island(position, |i| {
                        i.turn = turn.into();
                        i.slide = slide;
                    });
                    let r = line_spot(&w.island, &m, m.scale()).line;
                    assert!(
                        r.x >= 0.0
                            && r.y >= 0.0
                            && r.right() <= d(m.work.right - m.bounds.left)
                            && r.bottom() <= d(m.work.bottom - m.bounds.top),
                        "{position} {turn} {slide}: {r:?}"
                    );
                    assert_eq!(r.h > r.w, w.island.vertical());
                    assert_eq!(w.island.vertical(), turn != "none");
                }
            }
        }
    }

    #[test]
    fn para_antes_da_ilha_vizinha() {
        let mut c = Config::default();
        c.widgets.clear();
        let a = c.add(island("top", |_| {})).unwrap();
        let alone = free_travel(&c, a);
        assert!(alone.0 < 0.0 && alone.1 > 0.0);
        c.add(island("top", |i| i.slide = 4000.0)).unwrap();
        let near = free_travel(&c, a);
        assert_eq!(near.0, alone.0);
        assert!(near.1 < alone.1);
        // Embaixo não atrapalha.
        c.add(island("bottom", |i| i.slide = -4000.0)).unwrap();
        assert_eq!(free_travel(&c, a), near);
    }

    #[test]
    fn cresce_para_longe_da_borda() {
        use sonivitra_render::Rect;
        let grow = |p: &str, turn: &str, r: Rect| {
            let w = island(p, |i| i.turn = turn.into());
            grown(r, &w.island, 1.0)
        };
        let flat = Rect::new(50.0, 50.0, 240.0, 30.0);
        let tall = Rect::new(50.0, 50.0, 30.0, 240.0);
        assert_eq!(
            grow("top", "none", flat),
            Rect::new(50.0, 50.0, 240.0, 44.0)
        );
        let up = Rect::new(50.0, 36.0, 240.0, 44.0);
        assert_eq!(grow("bottom", "none", flat), up);
        assert_eq!(grow("left", "up", tall), Rect::new(50.0, 50.0, 44.0, 240.0));
        let side = Rect::new(36.0, 50.0, 44.0, 240.0);
        assert_eq!(grow("right", "down", tall), side);
        assert_eq!(grow("top_right", "down", tall), side);
        assert_eq!(grow("top", "up", tall), Rect::new(43.0, 50.0, 44.0, 240.0));
    }

    #[test]
    fn encolhe_para_onde_esta_presa() {
        use sonivitra_render::Rect;
        let fit = |p: &str, turn: &str, r: Rect, length| {
            let w = island(p, |i| {
                i.turn = turn.into();
                i.fit_text = true;
            });
            fitted(r, &w.island, length)
        };
        let flat = Rect::new(50.0, 50.0, 240.0, 30.0);
        let tall = Rect::new(50.0, 50.0, 30.0, 240.0);
        let x = |p: &str| fit(p, "none", flat, Some(100.0)).x;
        assert_eq!((x("top_left"), x("top"), x("right")), (50.0, 120.0, 190.0));
        let y = |p: &str| fit(p, "up", tall, Some(100.0)).y;
        assert_eq!((y("top"), y("left"), y("bottom")), (50.0, 120.0, 190.0));
        // Nunca passa da maior largura, e sem a opção fica inteira.
        assert_eq!(fit("top", "none", flat, Some(900.0)), flat);
        assert_eq!(fit("top", "none", flat, None), flat);
    }
}
