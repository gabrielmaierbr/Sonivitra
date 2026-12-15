//! Editor avançado: o widget ampliado numa tela onde cada elemento é
//! selecionado, arrastado e redimensionado, com encaixe nas bordas, no centro
//! e nos outros elementos; lista de elementos (mostrar, travar), posição
//! numérica, propriedades do texto e desfazer/refazer.

use sonivitra_render::{Color, Rect};
use sonivitra_storage::design::{Design, MAX_SIZE, MIN_PART, MIN_SIZE, PartId};

use super::modules::combo::combo_setting;
use super::modules::common::{buttons_settings, controls_combo};
use super::modules::heading::{crumb, section};
use super::modules::toggle::toggle_setting;
use super::ui::{Key, Ui, icon, id, inset};
use super::{Model, Page, PageCtx};

/// Distância (em pixels da tela) em que uma borda gruda numa guia.
const SNAP_PX: f32 = 6.0;
/// Margem interna usada como guia (a mesma dos presets).
const MARGIN: f32 = 12.0;
const HANDLE: f32 = 8.0;
const HISTORY: usize = 100;

#[derive(Default)]
pub struct EditorState {
    /// Widget em edição (o histórico é deste widget).
    widget: Option<u32>,
    selected: Option<PartId>,
    drag: Option<Drag>,
    undo: Vec<Design>,
    redo: Vec<Design>,
    /// Encaixe ligado.
    pub no_snap: bool,
    /// Nome digitado para salvar o estilo atual.
    pub style_name: Option<String>,
    /// Página de onde o editor foi aberto (para onde voltar).
    pub back: Option<Page>,
}

impl EditorState {
    /// Para onde voltar ao sair do editor do widget `wid`.
    pub fn back_to(&self, wid: u32) -> Page {
        self.back.unwrap_or(Page::Widget(wid))
    }
}

#[derive(Clone, Copy, PartialEq)]
enum Target {
    Part(PartId),
    /// O próprio widget (muda o tamanho).
    Widget,
}

#[derive(Clone, Copy, PartialEq)]
enum Mode {
    Move,
    /// Canto arrastado: 0 = superior esquerdo, 1 = superior direito,
    /// 2 = inferior direito, 3 = inferior esquerdo.
    Corner(usize),
}

struct Drag {
    target: Target,
    mode: Mode,
    /// Mouse no início (pixels da tela) e a escala da tela naquele momento:
    /// a tela muda de escala enquanto o widget muda de tamanho, e o arraste
    /// segue a do início.
    start_mouse: (f32, f32),
    scale: f32,
    start: Design,
    /// Desenho durante o arraste (vai para a configuração ao soltar).
    working: Design,
    /// Guias onde algo encaixou, em coordenadas do widget.
    guides: (Option<f32>, Option<f32>),
}

impl EditorState {
    /// Desenho a mostrar: o do arraste em andamento ou o salvo.
    fn shown<'a>(&'a self, saved: &'a Design) -> &'a Design {
        self.drag.as_ref().map_or(saved, |d| &d.working)
    }

    fn remember(&mut self, before: Design) {
        self.undo.push(before);
        if self.undo.len() > HISTORY {
            self.undo.remove(0);
        }
        self.redo.clear();
    }
}

fn rect([x, y, w, h]: [f32; 4]) -> Rect {
    Rect::new(x, y, w, h)
}

fn part_name(part: PartId) -> &'static str {
    match part {
        PartId::Cover => "part.cover",
        PartId::Title => "part.title",
        PartId::Artist => "part.artist",
        PartId::Spectrum => "part.spectrum",
        PartId::Previous => "part.previous",
        PartId::Play => "part.play",
        PartId::Next => "part.next",
        PartId::Lyrics => "part.lyrics",
        PartId::Progress => "part.progress",
        PartId::Picture => "part.picture",
        PartId::Extras => "part.extras",
    }
}

/// Os botões só se editam quando ficam no lugar do próprio elemento.
fn controls_shown(model: &Model, index: usize, d: &Design) -> bool {
    match model.config.widgets[index].appearance.controls.as_str() {
        "inline" | "hover" => true,
        "cover" => !d.cover.visible,
        _ => false,
    }
}

fn editable(model: &Model, index: usize, d: &Design, part: PartId) -> bool {
    match part {
        PartId::Previous | PartId::Play | PartId::Next => {
            controls_shown(model, index, d) && d.visible(part)
        }
        _ => d.visible(part),
    }
}

/// Aplica uma mudança com histórico e marca o desenho como personalizado.
fn change(p: &mut PageCtx, model: &mut Model, index: usize, f: impl FnOnce(&mut Design)) {
    let before = model.config.widgets[index].design.clone();
    let mut after = before.clone();
    f(&mut after);
    after.sanitize();
    if after != before {
        after.preset = "custom".into();
        p.editor.remember(before);
        model.config.widgets[index].design = after;
        p.changed();
    }
}

pub(super) fn page_editor(ui: &mut Ui, p: &mut PageCtx, model: &mut Model, wid: u32) {
    let s = model.strings;
    let Some(index) = model.config.widgets.iter().position(|w| w.id == wid) else {
        *p.target = Some(Page::Widgets);
        return;
    };
    if p.editor.widget != Some(wid) {
        *p.editor = EditorState {
            widget: Some(wid),
            no_snap: p.editor.no_snap,
            back: p.editor.back,
            ..Default::default()
        };
    }

    // Trilha: "de onde veio > Editor avançado"; o primeiro item volta para
    // lá (a aba da ilha ou a página do widget).
    let back = p.editor.back_to(wid);
    let parent = match back {
        Page::Island => s.get("island.title").to_string(),
        _ => model.config.widgets[index].name.clone(),
    };
    if crumb(ui, p, &parent, s.get("editor.title")) {
        *p.target = Some(back);
    }

    // Barra: desfazer e refazer à esquerda; encaixe e concluir à direita.
    let y = p.y;
    let undo = Rect::new(p.x, y, 40.0, 32.0);
    let redo = Rect::new(p.x + 44.0, y, 40.0, 32.0);
    let typing = ui.editing();
    let (can_undo, can_redo) = (!p.editor.undo.is_empty(), !p.editor.redo.is_empty());
    if (ui.tool_button(id("editor.undo"), undo, icon::UNDO, can_undo)
        || (!typing && ui.key(Key::Undo)))
        && let Some(prev) = p.editor.undo.pop()
    {
        let now = std::mem::replace(&mut model.config.widgets[index].design, prev);
        p.editor.redo.push(now);
        p.changed();
    }
    if (ui.tool_button(id("editor.redo"), redo, icon::REDO, can_redo)
        || (!typing && ui.key(Key::Redo)))
        && let Some(next) = p.editor.redo.pop()
    {
        let now = std::mem::replace(&mut model.config.widgets[index].design, next);
        p.editor.undo.push(now);
        p.changed();
    }
    let done = s.get("editor.done");
    let done_w = ui.st.body.measure(done, 400.0).0 + 40.0;
    let done_rect = Rect::new(p.x + p.w - done_w, y, done_w, 32.0);
    if ui.button(id("editor.done"), done_rect, done, true) {
        *p.target = Some(back);
    }
    let snap_label = s.get("editor.snap");
    let label_w = ui.st.body.measure(snap_label, 400.0).0;
    let snap_box = Rect::new(
        done_rect.x - 24.0 - 40.0 - label_w - 8.0,
        y,
        40.0 + label_w + 8.0,
        32.0,
    );
    if let Some(v) = ui.toggle(
        id("editor.snap"),
        snap_box.right(),
        snap_box.y + 16.0,
        !p.editor.no_snap,
        snap_label,
    ) {
        p.editor.no_snap = !v;
    }
    p.y += 32.0 + 12.0;

    canvas(ui, p, model, index);

    ui.text(
        s.get("editor.hint"),
        &ui.st.caption_wrap,
        Rect::new(p.x, p.y, p.w, 36.0 * ui.st.k),
        ui.theme.text2,
    );
    p.y += 36.0 * ui.st.k + 8.0;

    keyboard(ui, p, model, index);
    elements(ui, p, model, index);
    position(ui, p, model, index);
    properties(ui, p, model, index);
}

/// A tela com o widget ampliado e a edição pelo mouse.
fn canvas(ui: &mut Ui, p: &mut PageCtx, model: &mut Model, index: usize) {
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

    // Contornos dos elementos.
    let t = ui.theme;
    for part in PartId::ALL {
        if !editable(model, index, &d, part) {
            continue;
        }
        let r = to_screen(rect(d.rect(part)));
        if p.editor.selected == Some(part) {
            let raw = d.rect(part);
            let mid =
                |axis: usize| (raw[axis] + raw[axis + 2] / 2.0 - d.size[axis] / 2.0).abs() < 0.5;
            let edge = if mid(0) || mid(1) {
                CENTER_COLOR
            } else {
                t.accent
            };
            ui.frame.stroke_round_rect(inset(r, -1.0), 2.0, 2.0, edge);
            for (hx, hy) in corners(r) {
                let h = Rect::new(hx - HANDLE / 2.0, hy - HANDLE / 2.0, HANDLE, HANDLE);
                ui.frame.fill_rect(h, t.accent);
                ui.frame.stroke_round_rect(h, 1.0, 1.0, t.on_accent);
            }
        } else {
            ui.frame
                .stroke_round_rect(r, 2.0, 1.0, t.text2.with_alpha(0.45));
        }
    }
    // Canto do widget inteiro: muda o tamanho.
    let (wx, wy) = (widget_rect.right(), widget_rect.bottom());
    let wh = Rect::new(wx - 6.0, wy - 6.0, 12.0, 12.0);
    // Sempre branco (a ajuda fala do "ponto branco"), com contorno escuro
    // para aparecer também no tema claro.
    ui.frame
        .fill_round_rect(wh, 6.0, sonivitra_render::Color::rgba(255, 255, 255, 1.0));
    ui.frame.stroke_round_rect(
        wh,
        6.0,
        1.5,
        sonivitra_render::Color::rgba(0x16, 0x14, 0x31, 0.85),
    );

    // Centro do widget: linha forte, numa cor que chama atenção, quando o
    // elemento selecionado (ou o arrastado) está centralizado nesse eixo.
    let centered = |axis: usize| {
        p.editor.selected.is_some_and(|part| {
            let r = d.rect(part);
            (r[axis] + r[axis + 2] / 2.0 - d.size[axis] / 2.0).abs() < 0.5
        })
    };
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
    if let Some(m) = mouse
        && pressed
        && r.hovered
    {
        let target = hit(model, index, &d, p.editor.selected, m, &to_screen, (wx, wy));
        p.editor.selected = match target {
            Some((Target::Part(part), _)) => Some(part),
            Some((Target::Widget, _)) => p.editor.selected,
            None => None,
        };
        p.editor.drag = target.map(|(target, mode)| Drag {
            target,
            mode,
            start_mouse: m,
            scale,
            start: saved.clone(),
            working: saved.clone(),
            guides: (None, None),
        });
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
                apply_drag(drag, delta, th);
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

fn corners(r: Rect) -> [(f32, f32); 4] {
    [
        (r.x, r.y),
        (r.right(), r.y),
        (r.right(), r.bottom()),
        (r.x, r.bottom()),
    ]
}

/// O que está sob o mouse: cantos do selecionado, canto do widget, depois os
/// elementos de cima para baixo (botões, textos, espectro, capa).
fn hit(
    model: &Model,
    index: usize,
    d: &Design,
    selected: Option<PartId>,
    (mx, my): (f32, f32),
    to_screen: &dyn Fn(Rect) -> Rect,
    widget_corner: (f32, f32),
) -> Option<(Target, Mode)> {
    let near = |(x, y): (f32, f32)| (mx - x).abs() <= HANDLE && (my - y).abs() <= HANDLE;
    if let Some(part) = selected
        && editable(model, index, d, part)
        && !d.locked(part)
    {
        let r = to_screen(rect(d.rect(part)));
        if let Some(i) = corners(r).into_iter().position(near) {
            return Some((Target::Part(part), Mode::Corner(i)));
        }
    }
    if near(widget_corner) {
        return Some((Target::Widget, Mode::Corner(2)));
    }
    const TOP_FIRST: [PartId; 11] = [
        PartId::Previous,
        PartId::Play,
        PartId::Next,
        PartId::Extras,
        PartId::Picture,
        PartId::Progress,
        PartId::Lyrics,
        PartId::Title,
        PartId::Artist,
        PartId::Spectrum,
        PartId::Cover,
    ];
    TOP_FIRST
        .into_iter()
        .filter(|&part| editable(model, index, d, part))
        .find(|&part| {
            let r = to_screen(rect(d.rect(part)));
            mx >= r.x && mx <= r.right() && my >= r.y && my <= r.bottom()
        })
        .map(|part| (Target::Part(part), Mode::Move))
        .filter(|(t, _)| match t {
            Target::Part(part) => !d.locked(*part),
            Target::Widget => true,
        })
        .or_else(|| {
            // Elemento travado: só seleciona (sem mover).
            TOP_FIRST
                .into_iter()
                .filter(|&part| editable(model, index, d, part))
                .find(|&part| {
                    let r = to_screen(rect(d.rect(part)));
                    mx >= r.x && mx <= r.right() && my >= r.y && my <= r.bottom()
                })
                .map(|part| (Target::Part(part), Mode::Corner(usize::MAX)))
        })
}

/// Guias de um eixo: bordas e centro do widget, a margem interna e as bordas e
/// centros dos outros elementos visíveis.
/// Cor do elemento centralizado no widget (destaca-se do tom de destaque).
const CENTER_COLOR: Color = Color::rgba(255, 64, 200, 1.0);

fn guides(d: &Design, skip: Option<PartId>, axis: usize) -> Vec<f32> {
    let len = d.size[axis];
    let mut g = vec![0.0, MARGIN, len / 2.0, len - MARGIN, len];
    for part in PartId::ALL {
        if Some(part) == skip || !d.visible(part) {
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

fn apply_drag(drag: &mut Drag, (dx, dy): (f32, f32), th: f32) {
    let start = &drag.start;
    let mut d = start.clone();
    drag.guides = (None, None);
    match (drag.target, drag.mode) {
        (Target::Widget, _) => {
            let w = (start.size[0] + dx).round().clamp(MIN_SIZE, MAX_SIZE);
            let h = (start.size[1] + dy).round().clamp(MIN_SIZE, MAX_SIZE);
            d.size = [w, h];
        }
        (Target::Part(_), Mode::Corner(usize::MAX)) => {}
        (Target::Part(part), Mode::Move) => {
            let [x, y, w, h] = start.rect(part);
            let [sw, sh] = start.size;
            let nx = (x + dx).clamp(0.0, sw - w);
            let ny = (y + dy).clamp(0.0, sh - h);
            let (nx, gx) = snap_span(nx, w, &guides(start, Some(part), 0), th);
            let (ny, gy) = snap_span(ny, h, &guides(start, Some(part), 1), th);
            drag.guides = (gx, gy);
            *d.rect_mut(part) = [nx.clamp(0.0, sw - w), ny.clamp(0.0, sh - h), w, h];
        }
        (Target::Part(part), Mode::Corner(c)) => {
            let [x, y, w, h] = start.rect(part);
            let [sw, sh] = start.size;
            let (mut l, mut t, mut r, mut b) = (x, y, x + w, y + h);
            let gx = guides(start, Some(part), 0);
            let gy = guides(start, Some(part), 1);
            // Cada canto move duas bordas.
            let (move_left, move_top) = (c == 0 || c == 3, c == 0 || c == 1);
            let (sx, snap_x) = if move_left {
                snap_value((l + dx).clamp(0.0, r - MIN_PART), &gx, th)
            } else {
                snap_value((r + dx).clamp(l + MIN_PART, sw), &gx, th)
            };
            let (sy, snap_y) = if move_top {
                snap_value((t + dy).clamp(0.0, b - MIN_PART), &gy, th)
            } else {
                snap_value((b + dy).clamp(t + MIN_PART, sh), &gy, th)
            };
            if move_left {
                l = sx
            } else {
                r = sx
            }
            if move_top {
                t = sy
            } else {
                b = sy
            }
            drag.guides = (snap_x, snap_y);
            *d.rect_mut(part) = [l, t, (r - l).max(MIN_PART), (b - t).max(MIN_PART)];
        }
    }
    drag.working = d;
}

/// Setas movem o elemento selecionado (Shift: 8 px); Delete o esconde.
fn keyboard(ui: &mut Ui, p: &mut PageCtx, model: &mut Model, index: usize) {
    if ui.editing() {
        return;
    }
    let Some(part) = p.editor.selected else {
        return;
    };
    let d = &model.config.widgets[index].design;
    if d.locked(part) {
        return;
    }
    let step = if ui.shift() { 8.0 } else { 1.0 };
    let (mut dx, mut dy) = (0.0, 0.0);
    if ui.key(Key::Left) {
        dx -= step;
    }
    if ui.key(Key::Right) {
        dx += step;
    }
    if ui.key(Key::Up) {
        dy -= step;
    }
    if ui.key(Key::Down) {
        dy += step;
    }
    if dx != 0.0 || dy != 0.0 {
        change(p, model, index, |d| {
            let r = d.rect_mut(part);
            r[0] += dx;
            r[1] += dy;
        });
    }
    if ui.key(Key::Delete) {
        change(p, model, index, |d| d.set_visible(part, false));
        p.editor.selected = None;
    }
}

/// Lista de elementos: selecionar, mostrar/esconder, travar.
fn elements(ui: &mut Ui, p: &mut PageCtx, model: &mut Model, index: usize) {
    let s = model.strings;
    section(ui, p, s.get("editor.elements"));
    let d = model.config.widgets[index].design.clone();
    let parts: Vec<PartId> = PartId::ALL.into_iter().collect();
    let controls_on = model.config.widgets[index].appearance.controls != "none";
    let row_h = (36.0 * ui.st.k).max(40.0);
    let card = Rect::new(p.x, p.y, p.w, parts.len() as f32 * row_h + 8.0);
    ui.card(card);
    for (i, part) in parts.into_iter().enumerate() {
        let row = Rect::new(
            card.x + 4.0,
            card.y + 4.0 + i as f32 * row_h,
            card.w - 8.0,
            row_h,
        );
        let key = part_name(part);
        let visible = if is_button(part) {
            controls_on && d.visible(part)
        } else {
            d.visible(part)
        };
        let locked = d.locked(part);
        // Botões à direita: mostrar e travar.
        let lock_r = Rect::new(row.right() - 40.0, row.y + (row_h - 32.0) / 2.0, 36.0, 32.0);
        let eye_r = Rect::new(lock_r.x - 40.0, lock_r.y, 36.0, 32.0);
        let label_r = Rect::new(row.x, row.y, eye_r.x - row.x - 8.0, row.h);
        let selected = p.editor.selected == Some(part);
        if ui.nav_item(
            id(&format!("el.{key}")),
            label_r,
            glyph(part),
            s.get(key),
            selected,
        ) {
            p.editor.selected = Some(part);
        }
        let g = if visible { icon::VIEW } else { icon::HIDE };
        if ui.icon_button(id(&format!("eye.{key}")), eye_r, g) {
            if is_button(part) && !controls_on {
                // Ao mostrar de novo, ficam no próprio lugar, com o mouse.
                model.config.widgets[index].appearance.controls = "hover".into();
                change(p, model, index, |d| d.set_visible(part, true));
                p.changed();
            } else {
                change(p, model, index, |d| d.set_visible(part, !visible));
            }
        }
        let g = if locked { icon::LOCK } else { icon::UNLOCK };
        if ui.icon_button(id(&format!("lock.{key}")), lock_r, g) {
            change(p, model, index, |d| d.set_locked(part, !locked));
        }
    }
    p.y += card.h + 8.0;
}

/// Um dos botões de reprodução?
fn is_button(part: PartId) -> bool {
    matches!(part, PartId::Previous | PartId::Play | PartId::Next)
}

fn glyph(part: PartId) -> &'static str {
    match part {
        PartId::Cover => icon::PHOTO,
        PartId::Title | PartId::Artist => icon::FONT,
        PartId::Spectrum => icon::BARS,
        PartId::Previous => icon::PREVIOUS,
        PartId::Play => icon::PLAY,
        PartId::Next => icon::NEXT,
        PartId::Lyrics => icon::LYRICS,
        PartId::Progress => icon::PROGRESS,
        PartId::Picture => icon::PICTURE,
        PartId::Extras => icon::SYNC,
    }
}

/// Posição e tamanho em números (do elemento selecionado ou do widget).
fn position(ui: &mut Ui, p: &mut PageCtx, model: &mut Model, index: usize) {
    let s = model.strings;
    let d = model.config.widgets[index].design.clone();
    let part = p
        .editor
        .selected
        .filter(|&part| editable(model, index, &d, part));
    let (title, values): (String, Vec<f32>) = match part {
        Some(part) => (
            s.fmt("editor.position_of", &[("part", s.get(part_name(part)))]),
            d.rect(part).to_vec(),
        ),
        None => (s.get("editor.widget_size").to_string(), d.size.to_vec()),
    };
    section(ui, p, &title);
    let labels: &[&str] = if part.is_some() {
        &["editor.x", "editor.y", "editor.w", "editor.h"]
    } else {
        &["editor.w", "editor.h"]
    };
    let card = Rect::new(p.x, p.y, p.w, 76.0 * ui.st.k.max(1.0));
    ui.card(card);
    let n = labels.len() as f32;
    let field_w = ((card.w - 32.0 - 12.0 * (n - 1.0)) / n).min(160.0);
    let tag = part.map_or("widget", part_name);
    for (i, key) in labels.iter().enumerate() {
        let x = card.x + 16.0 + i as f32 * (field_w + 12.0);
        ui.text(
            s.get(key),
            &ui.st.caption,
            Rect::new(x, card.y + 8.0, field_w, 18.0 * ui.st.k),
            ui.theme.text2,
        );
        let r = Rect::new(x, card.y + 8.0 + 20.0 * ui.st.k, field_w, 32.0);
        let text = format!("{:.0}", values[i]);
        if let Some(new) = ui.text_box(id(&format!("num.{tag}.{key}")), r, &text, 6)
            && let Ok(v) = new.trim().replace(',', ".").parse::<f32>()
        {
            change(p, model, index, |d| match part {
                Some(part) => d.rect_mut(part)[i] = v,
                None => d.size[i] = v.clamp(MIN_SIZE, MAX_SIZE),
            });
        }
    }
    p.y += card.h + 8.0;
}

/// Propriedades do elemento selecionado (por enquanto, os textos).
fn properties(ui: &mut Ui, p: &mut PageCtx, model: &mut Model, index: usize) {
    let s = model.strings;
    if p.editor.selected.is_some_and(is_button) {
        section(ui, p, s.get("part.controls"));
        if let Some(c) = controls_combo(ui, p, model, index) {
            model.config.widgets[index].appearance.controls = c.into();
            p.changed();
        }
        if let Some((b, fx)) = buttons_settings(ui, p, model, index) {
            change(p, model, index, |d| {
                d.buttons = b;
                d.effects.buttons = fx;
            });
        }
        return;
    }
    if p.editor.selected == Some(PartId::Progress) {
        section(ui, p, s.get("part.progress"));
        let pr = model.config.widgets[index].design.progress.clone();
        // Os desenhos de sempre e, depois, os efeitos dos componentes (estes
        // ficam em `effects`, com as cores deles).
        let styles = sonivitra_storage::design::PROGRESS_STYLES;
        let effects = sonivitra_storage::effects::PROGRESS;
        let options: Vec<String> = styles
            .iter()
            .map(|v| s.get(&format!("progress_style.{v}")).to_string())
            .chain(
                effects
                    .iter()
                    .map(|(k, _, _)| s.get(&format!("fx_progress.{k}")).to_string()),
            )
            .collect();
        let current = if pr.style.is_empty() {
            "line"
        } else {
            pr.style.as_str()
        };
        let fx = model.config.widgets[index].design.effects.progress.as_ref();
        let sel = fx
            .and_then(|e| effects.iter().position(|(k, _, _)| *k == e.style))
            .map(|i| styles.len() + i)
            .unwrap_or_else(|| styles.iter().position(|v| *v == current).unwrap_or(0));
        if let Some(i) = combo_setting(
            ui,
            p,
            "progress_style",
            icon::PROGRESS,
            s.get("progress_style.title"),
            "",
            &options,
            sel,
        ) {
            match styles.get(i) {
                Some(v) => {
                    let v = if i == 0 { String::new() } else { v.to_string() };
                    change(p, model, index, move |d| {
                        d.progress.style = v;
                        d.effects.progress = None;
                    });
                }
                None => {
                    let e =
                        sonivitra_storage::effects::Effect::progress(effects[i - styles.len()].0);
                    change(p, model, index, move |d| d.effects.progress = e);
                }
            }
        }
        if let Some(v) = toggle_setting(
            ui,
            p,
            "progress_knob",
            icon::PROGRESS,
            s.get("progress_knob.title"),
            "",
            pr.knob,
        ) {
            change(p, model, index, |d| d.progress.knob = v);
        }
        if let Some(v) = toggle_setting(
            ui,
            p,
            "progress_times",
            icon::STOPWATCH,
            s.get("progress_times.title"),
            s.get("progress_times.desc"),
            pr.times,
        ) {
            change(p, model, index, |d| d.progress.times = v);
        }
        return;
    }
    let Some(part @ (PartId::Title | PartId::Artist | PartId::Lyrics)) = p.editor.selected else {
        return;
    };
    let text = |d: &Design| match part {
        PartId::Title => d.title.clone(),
        PartId::Lyrics => d.lyrics.clone(),
        _ => d.artist.clone(),
    };
    let t = text(&model.config.widgets[index].design);
    section(ui, p, s.get("editor.text"));
    const ALIGN: [&str; 3] = ["left", "center", "right"];
    let options: Vec<String> = ["align.left", "align.center", "align.right"]
        .iter()
        .map(|k| s.get(k).to_string())
        .collect();
    let sel = ALIGN.iter().position(|a| *a == t.align).unwrap_or(0);
    fn pick(d: &mut Design, part: PartId) -> &mut sonivitra_storage::design::Text {
        match part {
            PartId::Title => &mut d.title,
            PartId::Lyrics => &mut d.lyrics,
            _ => &mut d.artist,
        }
    }
    if let Some(i) = combo_setting(
        ui,
        p,
        "align",
        icon::ALIGN,
        s.get("align.title"),
        "",
        &options,
        sel,
    ) {
        change(p, model, index, |d| pick(d, part).align = ALIGN[i].into());
    }
    const SIZES: [f32; 9] = [10.0, 12.0, 13.0, 14.0, 16.0, 18.0, 22.0, 28.0, 36.0];
    let options: Vec<String> = SIZES.iter().map(|v| format!("{v:.0}")).collect();
    let sel = SIZES
        .iter()
        .position(|&v| v >= t.size - 0.5)
        .unwrap_or(SIZES.len() - 1);
    if let Some(i) = combo_setting(
        ui,
        p,
        "font_size",
        icon::FONT,
        s.get("text.size"),
        "",
        &options,
        sel,
    ) {
        change(p, model, index, |d| pick(d, part).size = SIZES[i]);
    }
    if let Some(v) = toggle_setting(ui, p, "bold", icon::BOLD, s.get("text.bold"), "", t.bold) {
        change(p, model, index, |d| pick(d, part).bold = v);
    }
    if part == PartId::Lyrics
        && let Some(v) = toggle_setting(
            ui,
            p,
            "lyrics_single",
            icon::LYRICS,
            s.get("lyrics_single.title"),
            s.get("lyrics_single.desc"),
            t.single,
        )
    {
        change(p, model, index, |d| d.lyrics.single = v);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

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
        let mut drag = Drag {
            target: Target::Part(PartId::Cover),
            mode: Mode::Move,
            start_mouse: (0.0, 0.0),
            scale: 1.0,
            start: d.clone(),
            working: d.clone(),
            guides: (None, None),
        };
        // Muito para a direita e para baixo: para na borda.
        apply_drag(&mut drag, (1000.0, 1000.0), 0.0);
        let r = drag.working.cover.rect;
        assert_eq!(r[0] + r[2], d.size[0]);
        assert_eq!(r[1] + r[3], d.size[1]);
        // Redimensionar pelo canto inferior direito não passa do mínimo.
        drag.mode = Mode::Corner(2);
        apply_drag(&mut drag, (-1000.0, -1000.0), 0.0);
        let r = drag.working.cover.rect;
        assert_eq!((r[2], r[3]), (MIN_PART, MIN_PART));
        // O widget também tem limites.
        drag.target = Target::Widget;
        apply_drag(&mut drag, (5000.0, -5000.0), 0.0);
        assert_eq!(drag.working.size, [MAX_SIZE, MIN_SIZE]);
    }
}
