//! A tela do editor: o widget ampliado, os contornos e as alças, e o que o
//! mouse faz nela (selecionar, mover, redimensionar, girar), com encaixe.

use sonivitra_render::{Color, Rect};
use sonivitra_storage::design::{Design, MAX_SIZE, MIN_PART, MIN_SIZE, PartId};

use super::{EditorState, bbox, bg_rect, editable, rect, shift_inset};
use crate::settings::ui::{Ui, id};
use crate::settings::{Model, PageCtx};

/// Distância (em pixels da tela) em que uma borda gruda numa guia.
const SNAP_PX: f32 = 6.0;
/// Margem interna usada como guia (a mesma dos presets).
const MARGIN: f32 = 12.0;
const HANDLE: f32 = 8.0;
/// Distância da alça de girar à borda de cima (pixels da tela).
const STEM: f32 = 22.0;
/// Cor do elemento centralizado no widget (destaca-se do tom de destaque).
const CENTER_COLOR: Color = Color::rgba(255, 64, 200, 1.0);

#[derive(Clone, Copy, PartialEq, Debug)]
pub(super) enum Target {
    Part(PartId),
    /// Os selecionados com Ctrl, juntos.
    Group,
    /// O cartão do fundo (muda o recuo).
    Background,
    /// O próprio widget (muda o tamanho).
    Widget,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub(super) enum Mode {
    Move,
    /// Canto arrastado: 0 = superior esquerdo, 1 = superior direito,
    /// 2 = inferior direito, 3 = inferior esquerdo.
    Corner(usize),
    /// Meio de borda arrastado (só largura ou só altura): 0 = cima,
    /// 1 = direita, 2 = baixo, 3 = esquerda.
    Edge(usize),
    Rotate,
    /// Travado: só seleciona.
    Select,
}

pub(super) struct Drag {
    target: Target,
    mode: Mode,
    /// Os elementos de [`Target::Group`].
    parts: Vec<PartId>,
    /// Mouse no início (pixels da tela) e a escala da tela naquele momento:
    /// a tela muda de escala enquanto o widget muda de tamanho, e o arraste
    /// segue a do início.
    start_mouse: (f32, f32),
    scale: f32,
    /// Centro do elemento na tela (o giro é em volta dele).
    pivot: (f32, f32),
    start: Design,
    /// Desenho durante o arraste (vai para a configuração ao soltar).
    pub(super) working: Design,
    /// Guias onde algo encaixou, em coordenadas do widget.
    guides: (Option<f32>, Option<f32>),
}

/// Quatro pontos na tela.
type Points = [(f32, f32); 4];

/// Gira o ponto em volta de `c` (graus, sentido horário na tela).
fn turn((x, y): (f32, f32), (cx, cy): (f32, f32), deg: f32) -> (f32, f32) {
    let (s, c) = deg.to_radians().sin_cos();
    let (dx, dy) = (x - cx, y - cy);
    (cx + dx * c - dy * s, cy + dx * s + dy * c)
}

fn mid(r: Rect) -> (f32, f32) {
    (r.x + r.w / 2.0, r.y + r.h / 2.0)
}

/// Cantos (superior esquerdo, superior direito, inferior direito, inferior
/// esquerdo) e meios das bordas (cima, direita, baixo, esquerda) do
/// retângulo girado em volta do próprio meio.
fn outline(r: Rect, deg: f32) -> (Points, Points) {
    let c = mid(r);
    let corners = [
        (r.x, r.y),
        (r.right(), r.y),
        (r.right(), r.bottom()),
        (r.x, r.bottom()),
    ]
    .map(|p| turn(p, c, deg));
    let edges =
        [(c.0, r.y), (r.right(), c.1), (c.0, r.bottom()), (r.x, c.1)].map(|p| turn(p, c, deg));
    (corners, edges)
}

/// Alça de girar: acima do meio da borda de cima.
fn rotate_handle(r: Rect, deg: f32) -> (f32, f32) {
    turn((r.x + r.w / 2.0, r.y - STEM), mid(r), deg)
}

fn inside(m: (f32, f32), r: Rect, deg: f32) -> bool {
    let (x, y) = turn(m, mid(r), -deg);
    x >= r.x && x <= r.right() && y >= r.y && y <= r.bottom()
}

/// A tela com o widget ampliado e a edição pelo mouse.
pub(super) fn canvas(ui: &mut Ui, p: &mut PageCtx, model: &mut Model, index: usize) {
    let s = model.strings;
    let saved = model.config.widgets[index].design.clone();
    let d = p.editor.shown(&saved).clone();
    let [dw, dh] = d.size;
    let inner_w = p.w - 32.0;
    let inner_h = (inner_w * dh / dw).clamp(160.0, 420.0);
    let card = Rect::new(p.x, p.y, p.w, inner_h + 32.0);
    ui.card(card);
    let area = Rect::new(card.x + 16.0, card.y + 16.0, inner_w, inner_h);
    // Xadrez atrás do widget: mostra o que é transparente.
    ui.frame.push_clip(area);
    let (a, b) = if ui.theme.dark {
        (Color::rgba(40, 40, 46, 1.0), Color::rgba(52, 52, 60, 1.0))
    } else {
        (
            Color::rgba(222, 222, 228, 1.0),
            Color::rgba(236, 236, 240, 1.0),
        )
    };
    ui.frame.fill_rect(area, a);
    let cell = 16.0;
    let (cols, rows) = ((area.w / cell).ceil() as i32, (area.h / cell).ceil() as i32);
    for r in 0..rows {
        for c in (r % 2..cols).step_by(2) {
            ui.frame.fill_rect(
                Rect::new(
                    area.x + c as f32 * cell,
                    area.y + r as f32 * cell,
                    cell,
                    cell,
                ),
                b,
            );
        }
    }
    ui.frame.pop_clip();

    // Prévia com o mesmo desenho do widget.
    let mut config = model.config.widgets[index].clone();
    config.design = d.clone();
    p.previews
        .set_lyrics_sample(model.strings.get("preview.lyrics"));
    let (scale, ox, oy) = p
        .previews
        .draw_current(
            p.graphics,
            ui.frame,
            &config,
            Rect::new(area.x + 24.0, area.y + 24.0, area.w - 48.0, area.h - 48.0),
            s.get("preview.title"),
            s.get("preview.artist"),
            3.0,
        )
        .unwrap_or((1.0, area.x, area.y));
    let to_screen =
        |r: Rect| Rect::new(ox + r.x * scale, oy + r.y * scale, r.w * scale, r.h * scale);
    let widget_rect = to_screen(Rect::new(0.0, 0.0, dw, dh));

    // O que está selecionado e se, junto, está no centro do widget.
    let sel: Vec<PartId> = p
        .editor
        .selection()
        .into_iter()
        .filter(|&part| editable(model, index, &d, part))
        .collect();
    // O fundo sem recuo é o widget todo: sempre no centro, sem linhas.
    let sel_box = if p.editor.background {
        (d.background.inset != [0.0; 4]).then(|| bg_rect(&d))
    } else {
        bbox(&d, &sel)
    };
    let centered = |axis: usize| {
        sel_box.is_some_and(|r| (r[axis] + r[axis + 2] / 2.0 - d.size[axis] / 2.0).abs() < 0.5)
    };
    let t = ui.theme;
    let edge = if centered(0) || centered(1) {
        CENTER_COLOR
    } else {
        t.accent
    };
    let handle = |ui: &mut Ui, (hx, hy): (f32, f32), size: f32| {
        let h = Rect::new(hx - size / 2.0, hy - size / 2.0, size, size);
        ui.frame.fill_rect(h, t.accent);
        ui.frame.stroke_round_rect(h, 1.0, 1.0, t.on_accent);
    };

    // Contornos dos elementos (girados com eles).
    for part in d.layers() {
        if !editable(model, index, &d, part) {
            continue;
        }
        let r = to_screen(rect(d.rect(part)));
        let (pts, _) = outline(r, d.rotation(part));
        if sel.contains(&part) {
            ui.frame.stroke_polygon(&pts, 2.0, edge);
        } else {
            ui.frame.stroke_polygon(&pts, 1.0, t.text2.with_alpha(0.45));
        }
    }
    // Alças: do elemento sozinho (cantos, bordas e girar) ou do fundo.
    let single = match sel.as_slice() {
        &[part] if !p.editor.background && !d.locked(part) => Some(part),
        _ => None,
    };
    if let Some(part) = single {
        let r = to_screen(rect(d.rect(part)));
        let deg = d.rotation(part);
        let (corners, edges) = outline(r, deg);
        let knob = rotate_handle(r, deg);
        ui.frame.line(edges[0], knob, 1.5, t.accent);
        ui.frame.fill_circle(knob.0, knob.1, 5.5, t.accent);
        ui.frame.fill_circle(knob.0, knob.1, 2.5, t.on_accent);
        for c in corners {
            handle(ui, c, HANDLE);
        }
        for e in edges {
            handle(ui, e, HANDLE - 2.0);
        }
    }
    if p.editor.background {
        let r = to_screen(rect(bg_rect(&d)));
        let (corners, edges) = outline(r, 0.0);
        ui.frame.stroke_polygon(&corners, 2.0, edge);
        for c in corners.into_iter().chain(edges) {
            handle(ui, c, HANDLE - 2.0);
        }
    }
    // Canto do widget inteiro: muda o tamanho.
    let (wx, wy) = (widget_rect.right(), widget_rect.bottom());
    let wh = Rect::new(wx - 6.0, wy - 6.0, 12.0, 12.0);
    // Sempre branco (a ajuda fala do "ponto branco"), com contorno escuro
    // para aparecer também no tema claro.
    ui.frame
        .fill_round_rect(wh, 6.0, Color::rgba(255, 255, 255, 1.0));
    ui.frame
        .stroke_round_rect(wh, 6.0, 1.5, Color::rgba(0x16, 0x14, 0x31, 0.85));

    // Centro do widget: linha forte, numa cor que chama atenção, quando a
    // seleção (ou o arrastado) está centralizada nesse eixo.
    let (cx, cy) = (ox + dw / 2.0 * scale, oy + dh / 2.0 * scale);
    if centered(0) {
        ui.frame
            .line((cx, area.y), (cx, area.bottom()), 2.0, CENTER_COLOR);
    }
    if centered(1) {
        ui.frame
            .line((area.x, cy), (area.right(), cy), 2.0, CENTER_COLOR);
    }
    // Guias de encaixe (as do centro já estão desenhadas acima).
    if let Some(drag) = &p.editor.drag {
        if let Some(gx) = drag.guides.0
            && !centered(0)
        {
            let x = ox + gx * scale;
            ui.frame
                .line((x, area.y), (x, area.bottom()), 1.0, t.accent);
        }
        if let Some(gy) = drag.guides.1
            && !centered(1)
        {
            let y = oy + gy * scale;
            ui.frame.line((area.x, y), (area.right(), y), 1.0, t.accent);
        }
    }

    // Mouse.
    let r = ui.interact(id("editor.canvas"), area, false);
    let input = ui.input();
    let (mouse, pressed, down) = (input.mouse, input.pressed, input.down);
    let (ctrl, shift) = (ui.ctrl(), ui.shift());
    if let Some(m) = mouse
        && pressed
        && r.hovered
    {
        let found = hit(model, index, &d, p.editor, m, &to_screen, (wx, wy));
        press(
            p.editor, model, index, &d, found, m, &to_screen, scale, ctrl,
        );
    }
    let snap = !p.editor.no_snap;
    if let Some(drag) = &mut p.editor.drag {
        if down {
            if let Some(m) = mouse {
                let k = drag.scale;
                let delta = (
                    (m.0 - drag.start_mouse.0) / k,
                    (m.1 - drag.start_mouse.1) / k,
                );
                let th = if snap { SNAP_PX / k } else { 0.0 };
                apply_drag(drag, delta, th, m, shift);
            }
        } else {
            // Soltou: grava se mudou.
            let drag = p.editor.drag.take().unwrap();
            let mut after = drag.working;
            after.sanitize();
            if after != drag.start {
                after.preset = "custom".into();
                p.editor.remember(drag.start);
                model.config.widgets[index].design = after;
                p.changed();
            }
        }
        ui.request_frame();
    }
    p.y += card.h + 8.0;
}

/// Botão apertado na tela: muda a seleção e começa (ou não) um arraste.
#[allow(clippy::too_many_arguments)]
fn press(
    ed: &mut EditorState,
    model: &Model,
    index: usize,
    d: &Design,
    found: Option<(Target, Mode)>,
    m: (f32, f32),
    to_screen: &dyn Fn(Rect) -> Rect,
    scale: f32,
    ctrl: bool,
) {
    let mut parts = Vec::new();
    let target = match found {
        Some((Target::Part(part), Mode::Move | Mode::Select)) if ctrl => {
            ed.toggle(part);
            None
        }
        Some((Target::Part(part), Mode::Move))
            if ed.selection().len() > 1 && ed.is_selected(part) =>
        {
            parts = ed
                .selection()
                .into_iter()
                .filter(|&q| editable(model, index, d, q) && !d.locked(q))
                .collect();
            Some((Target::Group, Mode::Move))
        }
        Some((Target::Part(part), mode @ (Mode::Move | Mode::Select))) => {
            ed.select(Some(part));
            Some((Target::Part(part), mode))
        }
        Some((Target::Background, Mode::Move)) if ctrl => None,
        Some((Target::Background, mode)) => {
            ed.select_background();
            Some((Target::Background, mode))
        }
        None => {
            if !ctrl {
                ed.select(None);
            }
            None
        }
        other => other,
    };
    ed.drag = target.map(|(target, mode)| {
        let pivot = match target {
            Target::Part(part) => mid(to_screen(rect(d.rect(part)))),
            _ => m,
        };
        Drag {
            target,
            mode,
            parts,
            start_mouse: m,
            scale,
            pivot,
            start: d.clone(),
            working: d.clone(),
            guides: (None, None),
        }
    });
}

/// O que está sob o mouse: as alças do que está selecionado, o canto do
/// widget, os elementos de cima para baixo (pelas camadas) e, por fim, o
/// fundo.
fn hit(
    model: &Model,
    index: usize,
    d: &Design,
    ed: &EditorState,
    m: (f32, f32),
    to_screen: &dyn Fn(Rect) -> Rect,
    widget_corner: (f32, f32),
) -> Option<(Target, Mode)> {
    let near = |(x, y): (f32, f32)| (m.0 - x).abs() <= HANDLE && (m.1 - y).abs() <= HANDLE;
    let handles = |r: Rect, deg: f32| {
        let (corners, edges) = outline(r, deg);
        corners
            .into_iter()
            .position(near)
            .map(Mode::Corner)
            .or_else(|| edges.into_iter().position(near).map(Mode::Edge))
    };
    let sel = ed.selection();
    if ed.background {
        // O canto do widget primeiro: sem recuo, os dois coincidem.
        if near(widget_corner) {
            return Some((Target::Widget, Mode::Corner(2)));
        }
        if let Some(mode) = handles(to_screen(rect(bg_rect(d))), 0.0) {
            return Some((Target::Background, mode));
        }
    } else if let &[part] = sel.as_slice()
        && editable(model, index, d, part)
        && !d.locked(part)
    {
        let r = to_screen(rect(d.rect(part)));
        let deg = d.rotation(part);
        if near(rotate_handle(r, deg)) {
            return Some((Target::Part(part), Mode::Rotate));
        }
        if let Some(mode) = handles(r, deg) {
            return Some((Target::Part(part), mode));
        }
    }
    if near(widget_corner) {
        return Some((Target::Widget, Mode::Corner(2)));
    }
    let under: Vec<PartId> = d
        .layers()
        .into_iter()
        .rev()
        .filter(|&part| {
            editable(model, index, d, part)
                && inside(m, to_screen(rect(d.rect(part))), d.rotation(part))
        })
        .collect();
    // Um destravado embaixo do mouse ganha de um travado por cima; o
    // travado só seleciona (sem mover).
    if let Some(&part) = under.iter().find(|&&q| !d.locked(q)) {
        return Some((Target::Part(part), Mode::Move));
    }
    if let Some(&part) = under.first() {
        return Some((Target::Part(part), Mode::Select));
    }
    inside(m, to_screen(rect(bg_rect(d))), 0.0).then_some((Target::Background, Mode::Move))
}

/// Guias de um eixo: bordas e centro do widget, a margem interna e as bordas e
/// centros dos outros elementos visíveis.
fn guides(d: &Design, skip: &[PartId], axis: usize) -> Vec<f32> {
    let len = d.size[axis];
    let mut g = vec![0.0, MARGIN, len / 2.0, len - MARGIN, len];
    for part in PartId::ALL {
        if skip.contains(&part) || !d.visible(part) {
            continue;
        }
        let r = d.rect(part);
        let (start, size) = (r[axis], r[axis + 2]);
        g.extend([start, start + size / 2.0, start + size]);
    }
    g
}

/// Encaixa um segmento (`start`, `len`) pela borda inicial, pelo centro ou pela
/// final, a mais próxima de uma guia dentro de `th`. Sem encaixe, arredonda.
fn snap_span(start: f32, len: f32, targets: &[f32], th: f32) -> (f32, Option<f32>) {
    let mut best: Option<(f32, f32)> = None;
    for off in [0.0, len / 2.0, len] {
        for &t in targets {
            let d = t - (start + off);
            if d.abs() <= th && best.is_none_or(|(bd, _)| d.abs() < bd.abs()) {
                best = Some((d, t));
            }
        }
    }
    match best {
        Some((d, g)) => (start + d, Some(g)),
        None => (start.round(), None),
    }
}

/// Encaixa um valor isolado (uma borda sendo arrastada).
fn snap_value(v: f32, targets: &[f32], th: f32) -> (f32, Option<f32>) {
    targets
        .iter()
        .map(|&t| (t - v, t))
        .filter(|(d, _)| d.abs() <= th)
        .min_by(|a, b| a.0.abs().total_cmp(&b.0.abs()))
        .map_or((v.round(), None), |(_, t)| (t, Some(t)))
}

/// Que bordas a alça move: esquerda, cima, direita, baixo.
fn sides(mode: Mode) -> [bool; 4] {
    match mode {
        Mode::Corner(0) => [true, true, false, false],
        Mode::Corner(1) => [false, true, true, false],
        Mode::Corner(2) => [false, false, true, true],
        Mode::Corner(3) => [true, false, false, true],
        Mode::Edge(0) => [false, true, false, false],
        Mode::Edge(1) => [false, false, true, false],
        Mode::Edge(2) => [false, false, false, true],
        Mode::Edge(3) => [true, false, false, false],
        _ => [false; 4],
    }
}

/// Redimensiona `r` movendo as bordas marcadas, dentro de `bounds`
/// (esquerda, cima, direita, baixo), com encaixe nas guias.
fn resize(
    r: [f32; 4],
    [ml, mt, mr, mb]: [bool; 4],
    (dx, dy): (f32, f32),
    [x0, y0, x1, y1]: [f32; 4],
    (gx, gy): (&[f32], &[f32]),
    th: f32,
) -> ([f32; 4], (Option<f32>, Option<f32>)) {
    let [x, y, w, h] = r;
    let (mut l, mut t, mut rr, mut b) = (x, y, x + w, y + h);
    let mut g = (None, None);
    if ml {
        (l, g.0) = snap_value((l + dx).max(x0).min(rr - MIN_PART), gx, th);
    }
    if mr {
        (rr, g.0) = snap_value((rr + dx).max(l + MIN_PART).min(x1), gx, th);
    }
    if mt {
        (t, g.1) = snap_value((t + dy).max(y0).min(b - MIN_PART), gy, th);
    }
    if mb {
        (b, g.1) = snap_value((b + dy).max(t + MIN_PART).min(y1), gy, th);
    }
    ([l, t, (rr - l).max(MIN_PART), (b - t).max(MIN_PART)], g)
}

/// Aplica o arraste: `delta` em coordenadas do widget, `mouse` na tela (para
/// girar) e `fine` (Shift) para girar de 15 em 15 graus.
fn apply_drag(drag: &mut Drag, (dx, dy): (f32, f32), th: f32, mouse: (f32, f32), fine: bool) {
    let start = &drag.start;
    let mut d = start.clone();
    drag.guides = (None, None);
    let [sw, sh] = start.size;
    let within = [0.0, 0.0, sw, sh];
    match (drag.target, drag.mode) {
        (Target::Widget, _) => {
            let w = (sw + dx).round().clamp(MIN_SIZE, MAX_SIZE);
            let h = (sh + dy).round().clamp(MIN_SIZE, MAX_SIZE);
            d.size = [w, h];
        }
        (_, Mode::Select) => {}
        (Target::Part(part), Mode::Rotate) => {
            let (px, py) = drag.pivot;
            let a0 = (drag.start_mouse.1 - py).atan2(drag.start_mouse.0 - px);
            let a1 = (mouse.1 - py).atan2(mouse.0 - px);
            let mut deg = start.rotation(part) + (a1 - a0).to_degrees();
            if fine {
                deg = (deg / 15.0).round() * 15.0;
            } else {
                deg = deg.round();
                // Com encaixe, gruda no reto (0, 90, 180).
                let square = (deg / 90.0).round() * 90.0;
                if th > 0.0 && (deg - square).abs() <= 4.0 {
                    deg = square;
                }
            }
            d.set_rotation(part, deg);
        }
        (Target::Part(part), Mode::Move) => {
            let [x, y, w, h] = start.rect(part);
            let nx = (x + dx).clamp(0.0, sw - w);
            let ny = (y + dy).clamp(0.0, sh - h);
            let (nx, gx) = snap_span(nx, w, &guides(start, &[part], 0), th);
            let (ny, gy) = snap_span(ny, h, &guides(start, &[part], 1), th);
            drag.guides = (gx, gy);
            *d.rect_mut(part) = [nx.clamp(0.0, sw - w), ny.clamp(0.0, sh - h), w, h];
        }
        (Target::Part(part), mode) => {
            let r0 = start.rect(part);
            let deg = start.rotation(part);
            if deg == 0.0 {
                let (gx, gy) = (guides(start, &[part], 0), guides(start, &[part], 1));
                let (r, g) = resize(r0, sides(mode), (dx, dy), within, (&gx, &gy), th);
                drag.guides = g;
                *d.rect_mut(part) = r;
            } else {
                // Girado: o arraste vale no sentido do elemento, sem encaixe,
                // e a borda oposta fica onde está na tela.
                let local = turn((dx, dy), (0.0, 0.0), -deg);
                let (mut r, _) = resize(r0, sides(mode), local, within, (&[], &[]), 0.0);
                let v = (
                    r0[0] + r0[2] / 2.0 - (r[0] + r[2] / 2.0),
                    r0[1] + r0[3] / 2.0 - (r[1] + r[3] / 2.0),
                );
                let rv = turn(v, (0.0, 0.0), deg);
                r[0] = (r[0] + v.0 - rv.0).clamp(0.0, sw - r[2]);
                r[1] = (r[1] + v.1 - rv.1).clamp(0.0, sh - r[3]);
                *d.rect_mut(part) = r;
            }
        }
        (Target::Group, _) => {
            let parts = &drag.parts;
            if let Some([bx, by, bw, bh]) = bbox(start, parts) {
                let (mx, my) = ((sw - bw).max(0.0), (sh - bh).max(0.0));
                let nx = (bx + dx).clamp(0.0, mx);
                let ny = (by + dy).clamp(0.0, my);
                let (nx, gx) = snap_span(nx, bw, &guides(start, parts, 0), th);
                let (ny, gy) = snap_span(ny, bh, &guides(start, parts, 1), th);
                drag.guides = (gx, gy);
                let (ox, oy) = (nx.clamp(0.0, mx) - bx, ny.clamp(0.0, my) - by);
                for &part in parts {
                    let r = d.rect_mut(part);
                    r[0] += ox;
                    r[1] += oy;
                }
            }
        }
        (Target::Background, Mode::Move) => {
            d.background.inset = shift_inset(start, dx.round(), dy.round());
        }
        (Target::Background, mode) => {
            let (gx, gy) = (guides(start, &[], 0), guides(start, &[], 1));
            // Sem o limite do widget: a borda puxada para fora dele aumenta
            // o widget (antes só dava para encolher pelas bordas).
            let far = [-MAX_SIZE, -MAX_SIZE, 2.0 * MAX_SIZE, 2.0 * MAX_SIZE];
            let (r, g) = resize(bg_rect(start), sides(mode), (dx, dy), far, (&gx, &gy), th);
            drag.guides = g;
            let [x, y, w, h] = r;
            let grow_r = (x + w - sw).max(0.0).round();
            let grow_b = (y + h - sh).max(0.0).round();
            let grow_l = (-x).max(0.0).round().min(MAX_SIZE - sw - grow_r).max(0.0);
            let grow_t = (-y).max(0.0).round().min(MAX_SIZE - sh - grow_b).max(0.0);
            let nw = (sw + grow_l + grow_r).clamp(MIN_SIZE, MAX_SIZE);
            let nh = (sh + grow_t + grow_b).clamp(MIN_SIZE, MAX_SIZE);
            // Crescendo pela esquerda ou por cima, os elementos andam junto
            // e ficam onde estavam em relação ao fundo.
            if grow_l > 0.0 || grow_t > 0.0 {
                for part in PartId::ALL {
                    let pr = d.rect_mut(part);
                    pr[0] += grow_l;
                    pr[1] += grow_t;
                }
            }
            d.size = [nw, nh];
            let (x, y) = (x + grow_l, y + grow_t);
            let (lx, ly) = (nw / 3.0, nh / 3.0);
            d.background.inset = [
                x.clamp(0.0, lx),
                y.clamp(0.0, ly),
                (nw - x - w).clamp(0.0, lx),
                (nh - y - h).clamp(0.0, ly),
            ];
        }
    }
    drag.working = d;
}

#[cfg(test)]
mod tests {
    use super::*;

    fn drag(target: Target, mode: Mode, d: &Design) -> Drag {
        Drag {
            target,
            mode,
            parts: Vec::new(),
            start_mouse: (0.0, 0.0),
            scale: 1.0,
            pivot: (0.0, 0.0),
            start: d.clone(),
            working: d.clone(),
            guides: (None, None),
        }
    }

    #[test]
    fn encaixa_pela_borda_mais_proxima() {
        // Borda esquerda a 3 da guia 12: encaixa.
        assert_eq!(snap_span(15.0, 50.0, &[12.0], 4.0), (12.0, Some(12.0)));
        // Centro (25 + 50) a 2 da guia 77.
        assert_eq!(snap_span(25.0, 100.0, &[77.0], 4.0), (27.0, Some(77.0)));
        // Longe de tudo: só arredonda.
        assert_eq!(snap_span(30.4, 10.0, &[0.0, 100.0], 4.0), (30.0, None));
        assert_eq!(snap_value(98.0, &[100.0, 0.0], 3.0), (100.0, Some(100.0)));
    }

    #[test]
    fn arrastar_respeita_o_widget() {
        let d = Design::fluent();
        let mut drag = drag(Target::Part(PartId::Cover), Mode::Move, &d);
        let m = (0.0, 0.0);
        // Muito para a direita e para baixo: para na borda.
        apply_drag(&mut drag, (1000.0, 1000.0), 0.0, m, false);
        let r = drag.working.cover.rect;
        assert_eq!(r[0] + r[2], d.size[0]);
        assert_eq!(r[1] + r[3], d.size[1]);
        // Redimensionar pelo canto inferior direito não passa do mínimo.
        drag.mode = Mode::Corner(2);
        apply_drag(&mut drag, (-1000.0, -1000.0), 0.0, m, false);
        let r = drag.working.cover.rect;
        assert_eq!((r[2], r[3]), (MIN_PART, MIN_PART));
        // O widget também tem limites.
        drag.target = Target::Widget;
        apply_drag(&mut drag, (5000.0, -5000.0), 0.0, m, false);
        assert_eq!(drag.working.size, [MAX_SIZE, MIN_SIZE]);
    }

    #[test]
    fn borda_do_fundo_aumenta_o_widget() {
        let mut d = Design::fluent();
        d.background.inset = [0.0; 4];
        let [w0, h0] = d.size;
        let title = d.rect(PartId::Title);
        // Borda da direita (1) para fora: o widget fica mais largo.
        let mut drag = drag(Target::Background, Mode::Edge(1), &d);
        apply_drag(&mut drag, (40.0, 0.0), 0.0, (0.0, 0.0), false);
        assert_eq!(drag.working.size, [w0 + 40.0, h0]);
        assert_eq!(drag.working.background.inset, [0.0; 4]);
        // Borda de cima (0) para fora: mais alto, e o texto desce junto.
        let mut drag = drag_top(&d);
        apply_drag(&mut drag, (0.0, -30.0), 0.0, (0.0, 0.0), false);
        assert_eq!(drag.working.size, [w0, h0 + 30.0]);
        assert_eq!(drag.working.rect(PartId::Title)[1], title[1] + 30.0);
        // Para dentro continua encolhendo o fundo (recuo).
        let mut drag = drag_top(&d);
        apply_drag(&mut drag, (0.0, 10.0), 0.0, (0.0, 0.0), false);
        assert_eq!(drag.working.size, [w0, h0]);
        assert_eq!(drag.working.background.inset[1], 10.0);
    }

    fn drag_top(d: &Design) -> Drag {
        drag(Target::Background, Mode::Edge(0), d)
    }

    #[test]
    fn borda_muda_so_largura_ou_altura() {
        let d = Design::fluent();
        let r0 = d.rect(PartId::Title);
        let mut drag = drag(Target::Part(PartId::Title), Mode::Edge(1), &d);
        apply_drag(&mut drag, (-10.0, 30.0), 0.0, (0.0, 0.0), false);
        let r = drag.working.rect(PartId::Title);
        assert_eq!((r[0], r[1], r[3]), (r0[0], r0[1], r0[3]));
        assert_eq!(r[2], r0[2] - 10.0);
        drag.mode = Mode::Edge(0);
        apply_drag(&mut drag, (40.0, -4.0), 0.0, (0.0, 0.0), false);
        let r = drag.working.rect(PartId::Title);
        assert_eq!((r[0], r[2]), (r0[0], r0[2]));
        assert_eq!((r[1], r[3]), (r0[1] - 4.0, r0[3] + 4.0));
    }

    #[test]
    fn girar_pelo_mouse_e_de_15_em_15() {
        let d = Design::fluent();
        let mut drag = drag(Target::Part(PartId::Cover), Mode::Rotate, &d);
        // Mouse acima do centro, depois à direita: um quarto de volta.
        drag.start_mouse = (0.0, -10.0);
        apply_drag(&mut drag, (0.0, 0.0), 0.0, (10.0, 0.0), false);
        assert_eq!(drag.working.rotation(PartId::Cover), 90.0);
        apply_drag(&mut drag, (0.0, 0.0), 0.0, (10.0, -3.0), true);
        assert_eq!(drag.working.rotation(PartId::Cover), 75.0);
    }

    #[test]
    fn grupo_anda_junto_e_para_na_borda() {
        let d = Design::fluent();
        let mut drag = drag(Target::Group, Mode::Move, &d);
        drag.parts = vec![PartId::Title, PartId::Artist];
        let gap = d.rect(PartId::Artist)[1] - d.rect(PartId::Title)[1];
        apply_drag(&mut drag, (5000.0, 0.0), 0.0, (0.0, 0.0), false);
        let (t, a) = (
            drag.working.rect(PartId::Title),
            drag.working.rect(PartId::Artist),
        );
        assert_eq!(a[1] - t[1], gap);
        let right = (t[0] + t[2]).max(a[0] + a[2]);
        assert_eq!(right, d.size[0]);
    }
}
