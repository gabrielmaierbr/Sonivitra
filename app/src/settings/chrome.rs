//! Moldura da central: fundo, navegação lateral (logo, páginas, música
//! tocando e Sobre) e os botões da janela.

use sonivitra_render::{Color, Image, Rect};

use super::ui::{Backdrop, Ui, icon, id, radius};
use super::window::{CAPTION_H, CaptionButton, CaptionState};
use super::{Model, NowTrack, Page};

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
            .fill_round_rect(head, radius::CONTROL + 2.0, ui.theme.subtle_hover);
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
    let island_id = model.config.island().map(|w| w.id);
    let on_island = match page {
        Page::Island => true,
        Page::Widget(w) | Page::Editor(w) => Some(w) == island_id,
        _ => false,
    };
    let on_widgets = !on_island && matches!(page, Page::Widgets | Page::Widget(_));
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

    // Rodapé: Sobre embaixo; a música tocando logo acima, se couber.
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
    let line_y = about.y - 8.0;
    let card = Rect::new(EDGE, line_y - 8.0 - 60.0, w - 2.0 * EDGE, 60.0);
    let items_end = top + items.len() as f32 * ITEM_STEP;
    if let Some(now) = &model.now
        && card.y > items_end + 8.0
    {
        ui.frame.fill_rect(
            Rect::new(EDGE + 4.0, line_y, w - 2.0 * EDGE - 8.0, 1.0),
            ui.theme.divider,
        );
        paint_now(ui, now, card, open);
    }
    result
}

/// A música tocando: capa, título, artista e barrinhas de som.
fn paint_now(ui: &Ui, now: &NowTrack, r: Rect, open: bool) {
    let t = ui.theme;
    let side = 44.0;
    let art = Rect::new(
        r.x + if open { 6.0 } else { (r.w - side) / 2.0 },
        r.y + 8.0,
        side,
        side,
    );
    match &now.cover {
        Some(cover) => ui.frame.image(cover, art, 6.0, 1.0),
        None => {
            ui.frame.fill_round_rect(art, 6.0, t.control);
            ui.text(icon::MUSIC, &ui.st.icon, art, t.text2);
        }
    }
    if !open {
        return;
    }
    let bars_w = 22.0;
    let text_x = art.right() + 12.0;
    let text_w = (r.right() - bars_w - 12.0 - text_x).max(0.0);
    let line = 20.0 * ui.st.k;
    let title_y = art.y + (side - line - 16.0 * ui.st.k) / 2.0;
    ui.text(
        &now.title,
        &ui.st.body_strong,
        Rect::new(text_x, title_y, text_w, line),
        t.text,
    );
    ui.text(
        &now.artist,
        &ui.st.caption,
        Rect::new(text_x, title_y + line, text_w, 16.0 * ui.st.k),
        t.text2,
    );
    // Barrinhas fixas: acesas tocando, apagadas em pausa.
    let color = if now.playing { t.accent } else { t.text2 };
    let cy = art.y + side / 2.0;
    let heights = [6.0, 12.0, 16.0, 10.0, 14.0];
    for (i, bh) in heights.iter().enumerate() {
        let x = r.right() - bars_w - 6.0 + i as f32 * 4.5;
        ui.frame
            .fill_round_rect(Rect::new(x, cy - bh / 2.0, 2.0, *bh), 1.0, color);
    }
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
