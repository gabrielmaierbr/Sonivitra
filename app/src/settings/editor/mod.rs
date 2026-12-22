//! Editor avançado: o widget ampliado numa tela onde cada elemento (e o
//! fundo) é selecionado, arrastado, redimensionado e girado, com encaixe nas
//! bordas, no centro e nos outros elementos; vários de uma vez com Ctrl;
//! camadas; lista de elementos (mostrar, travar), posição numérica,
//! propriedades e desfazer/refazer.

mod canvas;
mod panels;

use sonivitra_render::Rect;
use sonivitra_storage::design::{Design, PartId};

use super::modules::heading::crumb;
use super::ui::{Key, Ui, icon, id};
use super::{Model, Page, PageCtx};

const HISTORY: usize = 100;

#[derive(Default)]
pub struct EditorState {
    /// Widget em edição (o histórico é deste widget).
    widget: Option<u32>,
    /// Elemento principal da seleção: as alças e as propriedades são dele.
    selected: Option<PartId>,
    /// Os outros selecionados com Ctrl.
    group: Vec<PartId>,
    /// O fundo selecionado (no lugar dos elementos).
    background: bool,
    drag: Option<canvas::Drag>,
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

    /// Os elementos selecionados, o principal primeiro.
    fn selection(&self) -> Vec<PartId> {
        self.selected
            .into_iter()
            .chain(self.group.iter().copied())
            .collect()
    }

    fn is_selected(&self, part: PartId) -> bool {
        self.selected == Some(part) || self.group.contains(&part)
    }

    /// Só este elemento (ou nada).
    fn select(&mut self, part: Option<PartId>) {
        self.selected = part;
        self.group.clear();
        self.background = false;
    }

    fn select_background(&mut self) {
        self.select(None);
        self.background = true;
    }

    /// Ctrl+clique: o elemento entra ou sai da seleção.
    fn toggle(&mut self, part: PartId) {
        self.background = false;
        if self.selected == Some(part) {
            self.selected = (!self.group.is_empty()).then(|| self.group.remove(0));
        } else if let Some(i) = self.group.iter().position(|&p| p == part) {
            self.group.remove(i);
        } else if self.selected.is_none() {
            self.selected = Some(part);
        } else {
            self.group.push(part);
        }
    }
}

fn rect([x, y, w, h]: [f32; 4]) -> Rect {
    Rect::new(x, y, w, h)
}

/// O cartão do fundo (o widget menos o recuo), em coordenadas do widget.
fn bg_rect(d: &Design) -> [f32; 4] {
    let [il, it, ir, ib] = d.background.inset;
    let [w, h] = d.size;
    [il, it, (w - il - ir).max(1.0), (h - it - ib).max(1.0)]
}

/// O recuo do fundo deslocado sem mudar o tamanho do cartão (cada lado vai
/// de 0 a um terço do widget, como no resto do desenho).
fn shift_inset(d: &Design, dx: f32, dy: f32) -> [f32; 4] {
    let [il, it, ir, ib] = d.background.inset;
    let (lx, ly) = (d.size[0] / 3.0, d.size[1] / 3.0);
    let ox = dx.max((-il).max(ir - lx)).min(ir.min(lx - il));
    let oy = dy.max((-it).max(ib - ly)).min(ib.min(ly - it));
    [il + ox, it + oy, ir - ox, ib - oy]
}

/// Retângulo que envolve os elementos (sem contar o giro).
fn bbox(d: &Design, parts: &[PartId]) -> Option<[f32; 4]> {
    let mut rects = parts.iter().map(|&p| d.rect(p));
    let [x, y, w, h] = rects.next()?;
    let (mut l, mut t, mut r, mut b) = (x, y, x + w, y + h);
    for [x, y, w, h] in rects {
        l = l.min(x);
        t = t.min(y);
        r = r.max(x + w);
        b = b.max(y + h);
    }
    Some([l, t, r - l, b - t])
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
        PartId::Picture2 => "part.picture2",
        PartId::Picture3 => "part.picture3",
        PartId::Picture4 => "part.picture4",
        PartId::Picture5 => "part.picture5",
        PartId::Picture6 => "part.picture6",
        PartId::Shuffle => "part.shuffle",
        PartId::Repeat => "part.repeat",
        PartId::AppIcon => "part.app_icon",
    }
}

/// Os botões só se editam quando ficam no lugar do próprio elemento.
fn controls_shown(model: &Model, index: usize, d: &Design) -> bool {
    if model.config.widgets[index].placement.on_obs() {
        return false;
    }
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
        Page::Island | Page::IslandOne(_) => s.get("island.title").to_string(),
        Page::Obs | Page::ObsOne(_) => s.get("nav.obs").to_string(),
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

    canvas::canvas(ui, p, model, index);

    p.y += 8.0;

    panels::keyboard(ui, p, model, index);
    panels::elements(ui, p, model, index);
    panels::position(ui, p, model, index);
    panels::arrange(ui, p, model, index);
    panels::properties(ui, p, model, index);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ctrl_junta_e_tira_da_selecao() {
        let mut e = EditorState::default();
        e.toggle(PartId::Cover);
        e.toggle(PartId::Title);
        e.toggle(PartId::Artist);
        assert_eq!(
            e.selection(),
            [PartId::Cover, PartId::Title, PartId::Artist]
        );
        // Tirar o principal: o próximo assume.
        e.toggle(PartId::Cover);
        assert_eq!(e.selection(), [PartId::Title, PartId::Artist]);
        e.select_background();
        assert!(e.selection().is_empty() && e.background);
        e.toggle(PartId::Cover);
        assert!(!e.background);
    }

    #[test]
    fn recuo_do_fundo_anda_sem_mudar_o_cartao() {
        let mut d = Design::fluent();
        d.background.inset = [10.0, 0.0, 10.0, 0.0];
        let i = shift_inset(&d, 1000.0, -5.0);
        // Vai até a borda direita e não sobe além do topo.
        assert_eq!(i, [20.0, 0.0, 0.0, 0.0]);
        let [w, h] = d.size;
        assert_eq!(bbox(&d, &[]), None);
        d.background.inset = i;
        assert_eq!(bg_rect(&d), [20.0, 0.0, w - 20.0, h]);
    }
}
