//! Moldura da central: fundo, navegação lateral (logo, páginas e Sobre)
//! e os botões da janela.

use sonivitra_render::{Color, Image, Rect};

use super::ui::{Backdrop, Ui, icon, id, radius};
use super::window::{CAPTION_H, CaptionButton, CaptionState};
use super::{Model, Page};

/// Fundo da janela: base com um brilho violeta em cima à esquerda e outro,
/// mais fraco, embaixo à esquerda.
pub(super) fn paint_backdrop(ui: &Ui, b: Backdrop, r: Rect) {
    ui.frame.fill_rect(r, b.base);
    let clear = |c: Color| c.with_alpha(0.0);
    ui.frame.fill_radial(
        r,
        (0.0, 0.0),
        (r.w * 0.55, r.h * 0.8),
        &[(0.0, b.glow), (1.0, clear(b.glow))],
    );
    ui.frame.fill_radial(
        r,
        (0.0, r.h),
        (r.w * 0.35, r.h * 0.55),
        &[(0.0, b.low_glow), (1.0, clear(b.low_glow))],
    );
}

/// O que a navegação pede.
pub(super) struct NavResult {
    pub target: Option<Page>,
    /// Clicou no logo: abre ou recolhe a navegação.
    pub toggle: bool,
}

/// Altura de cada item da navegação e o passo entre eles.
const ITEM_H: f32 = 44.0;
const ITEM_STEP: f32 = 48.0;
/// Margem lateral da navegação.
const EDGE: f32 = 12.0;
/// Parte do logo que é o símbolo (o resto é o nome), em relação à altura.
const MARK: f32 = 0.86;

/// Navegação lateral de largura `w` numa janela de altura `h`.
pub(super) fn paint_nav(
    ui: &mut Ui,
    model: &Model,
    page: Page,
    logo: Option<&Image>,
    w: f32,
    h: f32,
) -> NavResult {
    let s = model.strings;
    let open = w > 120.0;
    let mut result = NavResult {
        target: None,
        toggle: false,
    };

    // Logo: o símbolo e o nome; recolhida, só o símbolo. Clicar recolhe.
    let head = Rect::new(EDGE, CAPTION_H + 4.0, w - 2.0 * EDGE, 44.0);
    let r = ui.interact(id("nav.logo"), head, true);
    if r.hovered {
        ui.frame
            .fill_round_rect(head, radius::CONTROL + 2.0, ui.theme.nav_hover);
    }
    if let Some(logo) = logo {
        let lh = 32.0;
        let full = Rect::new(
            head.x + 6.0,
            head.y + (head.h - lh) / 2.0,
            lh * logo.width as f32 / logo.height as f32,
            lh,
        );
        let shown = if open {
            Rect::new(full.x, full.y, (head.right() - full.x).min(full.w), lh)
        } else {
            Rect::new(full.x, full.y, lh * MARK, lh)
        };
        ui.frame.push_clip(shown);
        ui.frame.image(logo, full, 0.0, 1.0);
        ui.frame.pop_clip();
    }
    ui.focus_ring(r, head, radius::CONTROL + 2.0);
    result.toggle = r.clicked;

    // Páginas.
    let on_island = match page {
        Page::Island | Page::IslandOne(_) => true,
        Page::Widget(w) | Page::Part(w, _) | Page::Editor(w) | Page::Styles(w, _) => {
            model.config.islands().any(|i| i.id == w)
        }
        _ => false,
    };
    let on_obs = match page {
        Page::Obs | Page::ObsOne(_) => true,
        Page::Widget(w) | Page::Part(w, _) | Page::Editor(w) | Page::Styles(w, _) => {
            model.config.obs_windows().any(|i| i.id == w)
        }
        _ => false,
    };
    let on_widgets = !on_island
        && !on_obs
        && matches!(
            page,
            Page::Widgets | Page::Widget(_) | Page::Part(..) | Page::Styles(..) | Page::Editor(_)
        );
    let items = [
        (
            "nav.widgets",
            icon::TILES,
            s.get("nav.widgets"),
            Page::Widgets,
            on_widgets,
        ),
        (
            "nav.island",
            icon::ISLAND,
            s.get("nav.island"),
            Page::Island,
            on_island,
        ),
        ("nav.obs", icon::STREAM, s.get("nav.obs"), Page::Obs, on_obs),
        (
            "nav.lyrics",
            icon::LYRICS,
            s.get("section.lyrics"),
            Page::Lyrics,
            page == Page::Lyrics,
        ),
        (
            "nav.hotkeys",
            icon::KEYBOARD,
            s.get("nav.hotkeys"),
            Page::Hotkeys,
            page == Page::Hotkeys,
        ),
        (
            "nav.extras",
            icon::EXTRAS,
            s.get("extras.title"),
            Page::Extras,
            matches!(page, Page::Extras | Page::Water),
        ),
        (
            "nav.general",
            icon::SETTINGS,
            s.get("nav.general"),
            Page::General,
            page == Page::General,
        ),
    ];
    let top = head.bottom() + 20.0;
    for (i, (key, glyph, label, target, selected)) in items.into_iter().enumerate() {
        let rect = Rect::new(EDGE, top + i as f32 * ITEM_STEP, w - 2.0 * EDGE, ITEM_H);
        if ui.nav_item(id(key), rect, glyph, label, selected) {
            result.target = Some(target);
        }
    }

    // Rodapé: Doações (se houver para onde doar) e Sobre embaixo.
    if crate::settings::pages::donate::available() {
        let y = h - EDGE - ITEM_H - ITEM_STEP;
        let donate = Rect::new(EDGE, y, w - 2.0 * EDGE, ITEM_H);
        if ui.nav_item(
            id("nav.donate"),
            donate,
            icon::HEART,
            s.get("donate.title"),
            page == Page::Donate,
        ) {
            result.target = Some(Page::Donate);
        }
    }
    let about = Rect::new(EDGE, h - EDGE - ITEM_H, w - 2.0 * EDGE, ITEM_H);
    if ui.nav_item(
        id("nav.about"),
        about,
        icon::INFO,
        s.get("nav.about"),
        page == Page::About,
    ) {
        result.target = Some(Page::About);
    }
    result
}

/// Botões da janela (minimizar, maximizar ou restaurar, fechar) no canto de
/// cima à direita de uma janela de largura `w`.
pub(super) fn paint_caption(ui: &Ui, state: CaptionState, maximized: bool, w: f32) {
    let t = ui.theme;
    let close_red = Color::rgba(0xC4, 0x2B, 0x1C, 1.0);
    for b in CaptionButton::ALL {
        let (x, y, bw, bh) = b.rect(w);
        let r = Rect::new(x, y, bw, bh);
        let hover = state.hover == Some(b);
        let pressed = state.pressed == Some(b);
        let (fill, ink) = match (b, hover || pressed) {
            (CaptionButton::Close, true) => (
                if pressed {
                    close_red.with_alpha(0.85)
                } else {
                    close_red
                },
                Color::rgba(255, 255, 255, 1.0),
            ),
            (_, true) => (
                if pressed {
                    t.subtle_pressed
                } else {
                    t.subtle_hover
                },
                t.text,
            ),
            _ => (Color::TRANSPARENT, t.text),
        };
        ui.frame.fill_rect(r, fill);
        let glyph = match b {
            CaptionButton::Minimize => icon::CHROME_MINIMIZE,
            CaptionButton::Maximize if maximized => icon::CHROME_RESTORE,
            CaptionButton::Maximize => icon::CHROME_MAXIMIZE,
            CaptionButton::Close => icon::CHROME_CLOSE,
        };
        ui.text(glyph, &ui.st.icon_tiny, r, ink);
    }
}
