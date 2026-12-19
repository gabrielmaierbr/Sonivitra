//! Página Sobre: versão, links e atualizações.

use sonivitra_render::{Image, Rect};

use crate::settings::modules::card::setting_card;
use crate::settings::modules::heading::{page_header, section};
use crate::settings::modules::toggle::toggle_setting;
use crate::settings::modules::updates::update_cards;
use crate::settings::pages::donate::link_button;
use crate::settings::ui::{Ui, icon};
use crate::settings::{Model, PageCtx};

const SITE: &str = "https://sonivitra.gmaier.com.br/";
const GITHUB: &str = "https://github.com/gabrielmaierbr/Sonivitra";

pub(crate) fn page_about(ui: &mut Ui, p: &mut PageCtx, model: &mut Model, logo: Option<&Image>) {
    let s = model.strings;
    page_header(ui, p, s.get("about.title"), "", None);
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
    for (key, glyph, title, address) in [
        ("site", icon::GLOBE, "about.site", SITE),
        ("github", icon::CODE, "about.github", GITHUB),
    ] {
        let shown = address.trim_start_matches("https://").trim_end_matches('/');
        if link_button(
            ui,
            p,
            key,
            glyph,
            s.get(title),
            shown,
            s.get("link.open"),
            false,
        ) {
            crate::modules::links::open_url(address);
        }
    }
    setting_card(
        ui,
        p,
        icon::LYRICS,
        s.get("about.data"),
        s.get("about.data_desc"),
        0.0,
    );

    // Atualizações: procurar sozinho e a versão nova, quando houver.
    section(ui, p, s.get("section.updates"));
    let on = model.config.updates.check == "on";
    if let Some(v) = toggle_setting(
        ui,
        p,
        "updates",
        icon::UPDATE,
        s.get("update.title"),
        s.get("update.desc"),
        on,
    ) {
        model.config.updates.check = if v { "on" } else { "off" }.into();
        p.changed();
    }
    update_cards(ui, p, model, true);
}
