//! Prévia grande da página: o widget (ou a ilha) como está configurado,
//! sobre a paisagem.
//!
//! A página só reserva o lugar ([`preview_hero`]); a central desenha a
//! prévia depois do conteúdo ([`paint_hero`]), para ela poder ficar presa
//! no alto enquanto as opções rolam por baixo, ou numa coluna ao lado
//! quando a janela é larga.

use sonivitra_render::{Color, Graphics, Rect};
use sonivitra_storage::WidgetConfig;

use crate::settings::modules::scenery::paint_scenery;
use crate::settings::preview::Previews;
use crate::settings::ui::{Ui, icon, id, radius};
use crate::settings::{Model, PageCtx};

/// Altura mínima da prévia presa no alto.
pub(crate) const COMPACT_H: f32 = 120.0;

/// Prévia pedida pela página.
pub(crate) struct Hero {
    pub config: WidgetConfig,
    /// Numa ilha: mostra o widget aberto em vez da ilha recolhida.
    pub open: bool,
    /// Onde ela ficaria na página (já com a rolagem) e a altura cheia.
    pub top: f32,
    pub h: f32,
}

/// Altura cheia da prévia numa coluna de largura `w`.
pub(crate) fn hero_height(w: f32) -> f32 {
    (w * 0.34).clamp(180.0, 260.0)
}

/// Reserva o lugar da prévia de `config`. Com a prévia numa coluna ao lado,
/// a página não reserva nada.
pub(crate) fn preview_hero(p: &mut PageCtx, config: &WidgetConfig) {
    preview_hero_as(p, config, false);
}

/// Como [`preview_hero`]; com `open`, uma ilha aparece aberta (o widget).
pub(crate) fn preview_hero_as(p: &mut PageCtx, config: &WidgetConfig, open: bool) {
    let h = hero_height(p.w);
    // Um estilo importado aparece na prévia antes de ser aplicado.
    let config = crate::settings::import::pending_for(p, config.id)
        .map_or(config, |pending| &pending.config);
    p.hero = Some(Hero {
        config: config.clone(),
        open,
        top: p.y,
        h,
    });
    if !p.hero_side {
        p.y += h + 16.0;
    }
}

/// Cor de destaque do Windows, para as ilhas que a usam.
pub(crate) fn accent_rgb(ui: &Ui) -> sonivitra_widgets::palette::Rgb {
    let c = ui.theme.accent;
    let rgb = |v: f32| (v.clamp(0.0, 1.0) * 255.0).round() as u8;
    (rgb(c.r), rgb(c.g), rgb(c.b))
}

/// Desenha a prévia de `config` em `r`. A ilha recolhida fica no lugar dela
/// (a prévia faz o papel da tela); um widget fica no meio.
pub(crate) fn paint_hero(
    ui: &mut Ui,
    previews: &mut Previews,
    graphics: &Graphics,
    model: &Model,
    config: &WidgetConfig,
    open: bool,
    r: Rect,
) {
    let s = model.strings;
    paint_scenery(ui.frame, r, radius::CARD);
    previews.set_lyrics_sample(s.get("preview.lyrics"));
    // A ilha aparece como fica na tela, recolhida (o widget aberto tem a
    // página dele, onde ela aparece aberta); a prévia faz o papel do
    // monitor.
    if config.placement.on_island() && !open {
        let _ = previews.draw_island(
            graphics,
            ui.frame,
            config,
            r,
            accent_rgb(ui),
            s.get("preview.title"),
            s.get("preview.artist"),
        );
        return;
    }
    // Na barra de tarefas, com o desenho e a largura que ele tem nela.
    if config.placement.on_taskbar() {
        let _ = previews.draw_taskbar(
            graphics,
            ui.frame,
            config,
            r,
            model.config.lyrics.enabled,
            s.get("preview.title"),
            s.get("preview.artist"),
        );
        return;
    }
    let m = (r.h * 0.09).max(8.0);
    let area = Rect::new(r.x + 24.0, r.y + m, r.w - 48.0, r.h - 2.0 * m);
    let _ = previews.draw_current(
        graphics,
        ui.frame,
        config,
        area,
        s.get("preview.title"),
        s.get("preview.artist"),
        0.8,
    );
}

/// Botão do alfinete no canto da prévia: prende ou solta a prévia no alto.
/// Fica sobre a paisagem, então tem fundo escuro próprio nos dois temas.
pub(crate) fn pin_button(ui: &mut Ui, hero: Rect, pinned: bool) -> bool {
    let r = Rect::new(hero.right() - 40.0, hero.y + 8.0, 32.0, 32.0);
    let resp = ui.interact(id("hero.pin"), r, true);
    let alpha = if resp.held {
        0.65
    } else if resp.hovered {
        0.55
    } else {
        0.38
    };
    ui.frame
        .fill_circle(r.x + 16.0, r.y + 16.0, 16.0, Color::rgba(0, 0, 0, alpha));
    let glyph = if pinned { icon::PIN } else { icon::UNPIN };
    ui.text(
        glyph,
        &ui.st.icon_small,
        r,
        Color::rgba(255, 255, 255, 0.95),
    );
    ui.focus_ring(resp, r, 16.0);
    resp.clicked
}
