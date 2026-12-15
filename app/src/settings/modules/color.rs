//! Escolha de cor: amostras rápidas, código `#RRGGBB` e "Automática".

use sonivitra_render::Rect;

use crate::i18n::Strings;
use crate::settings::modules::card::setting_card;
use crate::settings::ui::{Ui, icon, id};
use crate::settings::{Model, PageCtx, ui};

/// Cores rápidas oferecidas em cada elemento.
pub(crate) const SWATCHES: [&str; 8] = [
    "#FFFFFF", "#1C1C22", "#7B61FF", "#FF5C8A", "#FFB547", "#4CD07D", "#3FA9F5", "#B0B0B8",
];

/// Cor própria de cada elemento: amostras rápidas, campo `#RRGGBB` e voltar
/// à automática.
pub(crate) fn element_colors(ui: &mut Ui, p: &mut PageCtx, model: &mut Model, index: usize) {
    use sonivitra_storage::ElementColors;
    let s = model.strings;
    for key in ElementColors::KEYS {
        let value = model.config.widgets[index]
            .appearance
            .custom
            .get(key)
            .to_string();
        if let Some(v) = color_setting(ui, p, s, key, s.get(&format!("color.{key}")), &value) {
            model.config.widgets[index].appearance.custom.set(key, v);
            p.changed();
        }
    }
}

/// Uma cor escolhida: amostras, o código (`#RRGGBB`) e "Automática" (vazio).
/// Devolve a nova, se mudou.
pub(crate) fn color_setting(
    ui: &mut Ui,
    p: &mut PageCtx,
    s: &Strings,
    key: &str,
    label: &str,
    value: &str,
) -> Option<String> {
    use sonivitra_storage::parse_hex;
    let auto = value.is_empty();
    let dot = 22.0;
    let gap = 5.0;
    let field_w = 84.0;
    let reset = s.get("color.auto");
    let reset_w = ui.st.body.measure(reset, 500.0).0 + 32.0;
    let control_w = SWATCHES.len() as f32 * (dot + gap) + 8.0 + field_w + 8.0 + reset_w;
    let desc = if auto { s.get("color.auto.desc") } else { "" };
    let (_, c) = setting_card(ui, p, icon::COLOR, label, desc, control_w);
    let cy = c.y + c.h / 2.0;
    let mut x = c.x;
    let mut chosen: Option<String> = None;
    for hex in SWATCHES {
        let r = Rect::new(x, cy - dot / 2.0, dot, dot);
        let (red, green, blue) = parse_hex(hex).unwrap_or_default();
        let color = sonivitra_render::Color::rgba(red, green, blue, 1.0);
        let resp = ui.interact(id(&format!("sw.{key}.{hex}")), r, true);
        let selected = value.eq_ignore_ascii_case(hex);
        ui.frame.fill_circle(r.x + dot / 2.0, cy, dot / 2.0, color);
        if selected || resp.hovered {
            ui.frame
                .stroke_round_rect(ui::inset(r, -3.0), dot / 2.0 + 3.0, 2.0, ui.theme.accent);
        } else {
            ui.frame
                .stroke_round_rect(r, dot / 2.0, 1.0, ui.theme.control_stroke);
        }
        ui.focus_ring(resp, r, dot / 2.0);
        if resp.clicked {
            chosen = Some(hex.to_string());
        }
        x += dot + gap;
    }
    x += 8.0;
    let field = Rect::new(x, cy - 16.0, field_w, 32.0);
    if let Some(t) = ui.text_box(id(&format!("hex.{key}")), field, value, 7)
        && let Some((r, g, b)) = parse_hex(&t)
    {
        chosen = Some(format!("#{r:02X}{g:02X}{b:02X}"));
    }
    x += field_w + 8.0;
    if ui.button(
        id(&format!("auto.{key}")),
        Rect::new(x, cy - 16.0, reset_w, 32.0),
        reset,
        false,
    ) && !auto
    {
        chosen = Some(String::new());
    }
    chosen.filter(|v| v != value)
}
