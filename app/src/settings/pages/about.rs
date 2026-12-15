//! Página Sobre: versão, links e atualizações.

use sonivitra_render::{Image, Rect};

use crate::settings::modules::card::setting_card;
use crate::settings::modules::heading::page_header;
use crate::settings::ui::{Ui, icon};
use crate::settings::{Model, PageCtx};

pub(crate) fn page_about(ui: &mut Ui, p: &mut PageCtx, model: &mut Model, logo: Option<&Image>) {
    let s = model.strings;
    page_header(ui, p, s.get("about.title"), s.get("subtitle.about"), None);
    let h = 200.0;
    let card = Rect::new(p.x, p.y, p.w, h);
    ui.card(card);
    if let Some(logo) = logo {
        // Logotipo 1683 × 400: altura 56 mantendo a proporção.
        let lh = 56.0;
        ui.frame.image(
            logo,
            Rect::new(p.x + 24.0, p.y + 24.0, lh * 1683.0 / 400.0, lh),
            0.0,
            1.0,
        );
    }
    let version = s.fmt("about.version", &[("version", env!("CARGO_PKG_VERSION"))]);
    let tx = p.x + 24.0;
    let tw = p.w - 48.0;
    ui.text(
        &version,
        &ui.st.body_strong,
        Rect::new(tx, p.y + 100.0, tw, 20.0),
        ui.theme.text,
    );
    ui.text(
        s.get("about.tagline"),
        &ui.st.body,
        Rect::new(tx, p.y + 124.0, tw, 20.0),
        ui.theme.text2,
    );
    ui.text(
        s.get("about.license"),
        &ui.st.body,
        Rect::new(tx, p.y + 148.0, tw, 20.0),
        ui.theme.text2,
    );
    p.y += h + 4.0;
    setting_card(
        ui,
        p,
        icon::LYRICS,
        s.get("about.data"),
        s.get("about.data_desc"),
        0.0,
    );
}
