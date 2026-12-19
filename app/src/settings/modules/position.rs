//! Seletor do lugar da ilha na tela.

use sonivitra_render::Rect;

use crate::i18n::Strings;
use crate::settings::modules::card::card_text;
use crate::settings::ui::{Ui, icon, id};
use crate::settings::{PageCtx, ui};

/// Lugar da ilha na tela: um monitor desenhado com os lugares possíveis nas
/// bordas e nos cantos, para clicar no que quiser; devolve o escolhido. Os
/// lugares em `taken` (de outras ilhas) e em `blocked` (onde o formato dela
/// não existe) não se escolhem.
pub(crate) fn position_picker(
    ui: &mut Ui,
    p: &mut PageCtx,
    s: &Strings,
    current: &str,
    taken: &[&str],
    blocked: &[&str],
) -> Option<&'static str> {
    let (mw, mh) = (264.0, 156.0);
    let head = 60.0;
    let card = Rect::new(p.x, p.y, p.w, head + mh + 52.0);
    ui.card(card);
    card_text(
        ui,
        Rect::new(card.x, card.y, card.w, head),
        icon::LOCATION,
        s.get("island.position.title"),
        "",
        card.w - 72.0,
    );
    p.y += card.h + 4.0;
    let t = ui.theme;
    let screen = Rect::new(card.x + (card.w - mw) / 2.0, card.y + head, mw, mh);
    ui.frame.fill_round_rect(screen, 8.0, t.control);
    ui.frame
        .stroke_round_rect(ui::inset(screen, 0.5), 8.0, 2.0, t.control_stroke);
    // Pé do monitor.
    let stand = Rect::new(screen.x + mw / 2.0 - 24.0, screen.bottom() + 4.0, 48.0, 5.0);
    ui.frame.fill_round_rect(stand, 2.5, t.control_stroke);
    // Cada lugar: o desenho (marca na borda) e a área de clique, maior.
    let (e, long, corner) = (7.0, 52.0, 20.0);
    let (l, r, top, bot) = (
        screen.x + e,
        screen.right() - e,
        screen.y + e,
        screen.bottom() - e,
    );
    let (cx, cy) = (screen.x + mw / 2.0, screen.y + mh / 2.0);
    let spot = |name: &str| -> Rect {
        match name {
            "top" => Rect::new(cx - long / 2.0, top, long, 8.0),
            "bottom" => Rect::new(cx - long / 2.0, bot - 8.0, long, 8.0),
            "left" => Rect::new(l, cy - long / 2.0, 8.0, long),
            "right" => Rect::new(r - 8.0, cy - long / 2.0, 8.0, long),
            "top_left" => Rect::new(l, top, corner, 8.0),
            "top_right" => Rect::new(r - corner, top, corner, 8.0),
            "bottom_left" => Rect::new(l, bot - 8.0, corner, 8.0),
            _ => Rect::new(r - corner, bot - 8.0, corner, 8.0),
        }
    };
    let mut picked = None;
    let mut hovered_name = None;
    for name in sonivitra_storage::ISLAND_POSITIONS {
        let mark = spot(name);
        let hit = Rect::new(mark.x - 10.0, mark.y - 10.0, mark.w + 20.0, mark.h + 20.0);
        let busy = taken.contains(&name);
        let off = blocked.contains(&name);
        let resp = ui.interact(id(&format!("island.position.{name}")), hit, !busy && !off);
        let on = name == current;
        let color = if on {
            t.accent
        } else if busy {
            // Outra ilha está ali.
            t.accent.with_alpha(0.2)
        } else if off {
            t.text2.with_alpha(t.text2.a * 0.12)
        } else if resp.hovered {
            t.text2
        } else {
            t.text2.with_alpha(t.text2.a * 0.35)
        };
        ui.frame.fill_round_rect(mark, 4.0, color);
        if busy {
            ui.frame
                .stroke_round_rect(ui::inset(mark, 0.75), 4.0, 1.5, t.accent);
        }
        ui.focus_ring(resp, mark, 4.0);
        if resp.hovered || resp.focused {
            hovered_name = Some(name);
        }
        if resp.clicked && !on && !busy && !off {
            picked = Some(name);
        }
    }
    // O nome do lugar (o sob o mouse, ou o escolhido).
    let key = format!("island.position.{}", hovered_name.unwrap_or(current));
    let label = match hovered_name {
        Some(n) if blocked.contains(&n) => {
            s.fmt("island.position.blocked", &[("place", s.get(&key))])
        }
        Some(n) if taken.contains(&n) => s.fmt("island.position.taken", &[("place", s.get(&key))]),
        _ => s.get(&key).to_string(),
    };
    let label = label.as_str();
    ui.text(
        label,
        &ui.st.caption_center,
        Rect::new(card.x, stand.bottom() + 8.0, card.w, 24.0),
        if hovered_name.is_some_and(|n| n != current) {
            t.text2
        } else {
            t.text
        },
    );
    picked
}
