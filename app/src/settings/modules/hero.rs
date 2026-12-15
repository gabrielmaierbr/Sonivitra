//! Prévia grande do topo da página: o widget (ou a ilha) como está
//! configurado, sobre a paisagem.

use sonivitra_render::Rect;
use sonivitra_storage::WidgetConfig;

use crate::settings::modules::scenery::paint_scenery;
use crate::settings::ui::{Ui, radius};
use crate::settings::{Model, PageCtx};

/// Desenha `config` sobre a paisagem. A ilha pende da borda de cima (que faz
/// o papel da borda da tela); um widget fica no meio.
pub(crate) fn preview_hero(ui: &mut Ui, p: &mut PageCtx, model: &Model, config: &WidgetConfig) {
    let s = model.strings;
    let h = (p.w * 0.34).clamp(180.0, 260.0);
    let r = Rect::new(p.x, p.y, p.w, h);
    paint_scenery(ui, r, radius::CARD);
    let area = if config.placement.on_island() {
        Rect::new(r.x + 24.0, r.y + 10.0, r.w - 48.0, r.h * 0.62)
    } else {
        Rect::new(r.x + 24.0, r.y + 20.0, r.w - 48.0, r.h - 40.0)
    };
    p.previews.set_lyrics_sample(s.get("preview.lyrics"));
    let _ = p.previews.draw_current(
        p.graphics,
        ui.frame,
        config,
        area,
        s.get("preview.title"),
        s.get("preview.artist"),
        0.8,
    );
    p.y += h + 16.0;
}
