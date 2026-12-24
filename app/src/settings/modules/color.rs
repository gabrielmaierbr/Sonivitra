//! Escolha de cor: compartimento recolhido com o resumo e, aberto, as
//! amostras rápidas, o código `#RRGGBB`, "Automática" e o seletor (ao
//! clicar na amostra) de cada cor.

use sonivitra_render::Rect;

use crate::i18n::Strings;
use crate::settings::modules::card::{block_card, setting_card};
use crate::settings::ui::{Ui, icon, id};
use crate::settings::{Model, PageCtx, ui};

/// Cores rápidas oferecidas em cada elemento.
pub(crate) const SWATCHES: [&str; 8] = [
    "#FFFFFF", "#1C1C22", "#7B61FF", "#FF5C8A", "#FFB547", "#4CD07D", "#3FA9F5", "#B0B0B8",
];

/// O efeito de letra dos componentes com cor própria, se está à mostra: letra
/// ligada, por sílaba e com um efeito que tem cor.
fn lyrics_fx(model: &Model, index: usize) -> Option<sonivitra_storage::effects::Effect> {
    let w = &model.config.widgets[index];
    let wp = &w.placement;
    let shown = model.config.lyrics.enabled
        && w.shows_lyrics()
        && (!wp.on_taskbar() || wp.taskbar_lyrics_words)
        && model.config.lyrics_of(w).word_sync != "off";
    let fx = w.design.effects.lyrics.as_ref().filter(|_| shown)?;
    (sonivitra_storage::effects::colors_used(&fx.style) > 0).then(|| fx.clone())
}

/// Cor própria de cada elemento, num compartimento recolhido: amostras
/// rápidas, campo `#RRGGBB` e voltar à automática. As do efeito de letra vêm
/// logo depois do destaque da letra.
pub(crate) fn element_colors(ui: &mut Ui, p: &mut PageCtx, model: &mut Model, index: usize) {
    use sonivitra_storage::ElementColors;
    let s = model.strings;
    let keys: Vec<&str> = ElementColors::KEYS
        .into_iter()
        .filter(|k| has_part(&model.config.widgets[index], k))
        // Escondendo ou apagando a letra, não há símbolo para pintar.
        .filter(|k| {
            let gaps = model.config.lyrics_of(&model.config.widgets[index]).gaps;
            *k != "gap" || draws_gap(&gaps)
        })
        // Com o destaque desligado, toda letra é assim: vale a cor dela.
        .filter(|k| {
            let l = model.config.lyrics_of(&model.config.widgets[index]);
            *k != "plain" || l.word_sync != "off"
        })
        .collect();
    let mut values: Vec<String> = keys
        .iter()
        .map(|key| {
            model.config.widgets[index]
                .appearance
                .custom
                .get(key)
                .to_string()
        })
        .collect();
    let table = &sonivitra_storage::effects::LYRICS;
    let fx = lyrics_fx(model, index);
    if let Some(e) = &fx
        && let Some((_, a, b)) = table.iter().find(|(k, _, _)| *k == e.style)
    {
        // No resumo, só as que não são as do efeito.
        let used = sonivitra_storage::effects::colors_used(&e.style);
        let own = [(&e.a, a), (&e.b, b)].into_iter().take(used);
        values.extend(
            own.filter(|(v, d)| !v.eq_ignore_ascii_case(d))
                .map(|(v, _)| v.clone()),
        );
    }
    if !color_group(
        ui,
        p,
        s,
        "colors.elements",
        s.get("colors.custom_title"),
        &values,
        true,
    ) {
        return;
    }
    let after = keys.iter().position(|k| *k == "highlight");
    let after = after.unwrap_or(keys.len().saturating_sub(1));
    for (i, (key, value)) in keys.iter().zip(&values).enumerate() {
        // Com a cor do efeito embaixo, esta só pinta o que já passou.
        let name = match *key {
            "highlight" if fx.is_some() => "color.highlight_done".to_string(),
            key => format!("color.{key}"),
        };
        if let Some(v) = color_setting(ui, p, s, key, s.get(&name), value) {
            model.config.widgets[index].appearance.custom.set(key, v);
            p.changed();
        }
        if i == after
            && let Some(e) = fx_colors(ui, p, s, "fx.lyrics", fx.as_ref(), table)
        {
            model.config.widgets[index].design.effects.lyrics = Some(e);
            p.changed();
        }
    }
}

/// Os trechos sem canto têm algo desenhado (um dos `LYRICS_GAPS`)?
pub(crate) fn draws_gap(mode: &str) -> bool {
    sonivitra_widgets::widget::Gaps::parse(mode).draws()
}

/// O widget mostra a parte que a cor `key` pinta?
fn has_part(w: &sonivitra_storage::WidgetConfig, key: &str) -> bool {
    let (wp, d) = (&w.placement, &w.design);
    let bar = wp.on_taskbar();
    let item = |k: &str| wp.taskbar_items.iter().any(|i| i == k);
    match key {
        // Na barra, o fundo é o dela.
        "background" => !bar,
        "text" if bar => item("text"),
        "title" | "artist" if bar => item("text"),
        "title" => d.title.visible,
        "artist" => d.artist.visible,
        "lyrics" | "highlight" | "roman" | "gap" if bar => w.shows_lyrics(),
        "plain" if bar => w.shows_lyrics() && wp.taskbar_lyrics_words,
        // Sem letra, a barra mostra o artista, que tem a cor dele.
        "no_lyrics" if bar => false,
        "lyrics" | "highlight" | "plain" | "roman" | "gap" | "no_lyrics" => d.lyrics.visible,
        // Também pinta a barra de progresso e o lugar da capa que falta.
        "spectrum" if bar => item("spectrum") || item("cover") || wp.taskbar_progress,
        "buttons" if bar => item("controls"),
        "buttons" => w.appearance.controls != "none" || d.shuffle.visible || d.repeat.visible,
        _ => true,
    }
}

/// Cabeçalho de um compartimento de cores: o resumo das escolhidas e uma
/// seta. Clicar abre ou recolhe; devolve se está aberto. Com `summary`, diz
/// quantas são próprias.
pub(crate) fn color_group(
    ui: &mut Ui,
    p: &mut PageCtx,
    s: &Strings,
    key: &str,
    title: &str,
    values: &[String],
    summary: bool,
) -> bool {
    let custom: Vec<sonivitra_render::Color> = values
        .iter()
        .filter_map(|v| sonivitra_storage::parse_hex(v))
        .map(|(r, g, b)| sonivitra_render::Color::rgba(r, g, b, 1.0))
        .collect();
    let summary = if !summary {
        String::new()
    } else if custom.is_empty() {
        s.get("colors.all_auto").to_string()
    } else if custom.len() == 1 {
        s.get("colors.custom_one").to_string()
    } else {
        s.fmt("colors.custom", &[("n", &custom.len().to_string())])
    };
    let dot = 14.0;
    let dots_w = custom.len() as f32 * (dot - 4.0) + 4.0;
    let (card, c) = setting_card(ui, p, icon::COLOR, title, &summary, dots_w + 32.0);
    let gid = id(key);
    let r = ui.interact(gid, card, true);
    let open = ui.is_open(gid) != r.clicked;
    if r.clicked {
        ui.set_open(gid, open);
    }
    if r.hovered {
        ui.frame
            .fill_round_rect(card, ui::radius::CARD, ui.theme.subtle_hover);
    }
    // As cores em uso, sobrepostas como fichas.
    let cy = c.y + c.h / 2.0;
    let mut x = c.x;
    for color in &custom {
        ui.frame
            .fill_circle(x + dot / 2.0, cy, dot / 2.0 + 1.5, ui.theme.card);
        ui.frame.fill_circle(x + dot / 2.0, cy, dot / 2.0, *color);
        x += dot - 4.0;
    }
    let arrow = if open {
        icon::CHEVRON_UP
    } else {
        icon::CHEVRON_DOWN
    };
    ui.text(
        arrow,
        &ui.st.icon_small,
        Rect::new(c.right() - 20.0, c.y, 20.0, c.h),
        ui.theme.text2,
    );
    ui.focus_ring(r, card, ui::radius::CARD);
    open
}

/// Uma cor escolhida, numa linha do compartimento: o nome em cima e, embaixo,
/// as amostras, o código (`#RRGGBB`) e "Automática" (vazio). Devolve a nova,
/// se mudou.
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
    let gap = 6.0;
    let field_w = 96.0;
    let reset = s.get("color.auto");
    let reset_w = ui.st.body.measure(reset, 500.0).0 + 32.0;
    let line = 20.0 * ui.st.k;
    // O seletor abre embaixo, dentro do cartão, ao clicar na amostra.
    let pid = id(&format!("pick.{key}"));
    let picking = ui.is_open(pid);
    let pick_w = (p.w - 72.0).min(340.0);
    let pick_h = if picking {
        crate::settings::ui::picker::picker_height(pick_w) + 14.0
    } else {
        0.0
    };
    let card = block_card(ui, p, 14.0 + line + 8.0 + 32.0 + 14.0 + pick_h);
    let text_x = card.x + 56.0;
    ui.text(
        label,
        &ui.st.body,
        Rect::new(text_x, card.y + 14.0, card.w - 72.0, line),
        ui.theme.text,
    );
    let cy = card.y + 14.0 + line + 8.0 + 16.0;
    let mut x = text_x;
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
    // A cor do campo, para ver o que o código quer dizer. Automática: só a
    // borda, cortada por um traço.
    let sample = Rect::new(x, cy - 16.0, 32.0, 32.0);
    match parse_hex(value) {
        Some((r, g, b)) => {
            let c = sonivitra_render::Color::rgba(r, g, b, 1.0);
            ui.frame.fill_round_rect(sample, 6.0, c);
        }
        None => ui.frame.line(
            (sample.x + 8.0, sample.bottom() - 8.0),
            (sample.right() - 8.0, sample.y + 8.0),
            1.5,
            ui.theme.control_stroke,
        ),
    }
    let sr = ui.interact(pid ^ 0x1, sample, true);
    let stroke = if picking || sr.hovered {
        ui.theme.accent
    } else {
        ui.theme.control_stroke
    };
    ui.frame.stroke_round_rect(sample, 6.0, 1.0, stroke);
    ui.focus_ring(sr, sample, 6.0);
    if sr.clicked {
        ui.set_open(pid, !picking);
        // Abre já, sem esperar outro evento.
        ui.request_frame();
    }
    x += sample.w + 8.0;
    if ui.button(
        id(&format!("auto.{key}")),
        Rect::new(x, cy - 16.0, reset_w, 32.0),
        reset,
        false,
    ) && !auto
    {
        chosen = Some(String::new());
    }
    if picking {
        use crate::settings::ui::picker::{Hsv, picker_height};
        let (r, g, b) = parse_hex(chosen.as_deref().unwrap_or(value)).unwrap_or((255, 255, 255));
        let area = Rect::new(text_x, cy + 16.0 + 14.0, pick_w, picker_height(pick_w));
        if let Some(hsv) = ui.color_picker(pid, area, Hsv::from_rgb(r, g, b)) {
            chosen = Some(hsv.hex());
        }
    }
    chosen.filter(|v| v != value)
}

/// Cores de um efeito dos componentes (uma, duas ou nenhuma). "Automático" volta à cor do
/// estilo (de `table`). Devolve o efeito mudado.
pub(crate) fn fx_colors(
    ui: &mut Ui,
    p: &mut PageCtx,
    s: &Strings,
    key: &str,
    fx: Option<&sonivitra_storage::effects::Effect>,
    table: &[(&str, &str, &str)],
) -> Option<sonivitra_storage::effects::Effect> {
    let e = fx?;
    let (_, da, db) = table.iter().find(|(k, _, _)| *k == e.style)?;
    // Igual à cor do estilo: mostra como automática.
    let shown = |v: &str, d: &str| {
        if v.eq_ignore_ascii_case(d) {
            String::new()
        } else {
            v.to_string()
        }
    };
    let mut out = e.clone();
    // Só as cores que o efeito usa mesmo.
    let used = sonivitra_storage::effects::colors_used(&e.style);
    // No meio das outras cores, as da letra dizem de que são.
    let [one, first, second] = match key {
        "fx.lyrics" => ["fx.lyrics.color", "fx.lyrics.color_a", "fx.lyrics.color_b"],
        _ => ["fx.color", "fx.color_a", "fx.color_b"],
    };
    let first = s.get(if used == 1 { one } else { first });
    if used >= 1
        && let Some(v) = color_setting(ui, p, s, &format!("{key}.a"), first, &shown(&e.a, da))
    {
        out.a = if v.is_empty() { (*da).into() } else { v };
    }
    if used >= 2
        && let Some(v) = color_setting(
            ui,
            p,
            s,
            &format!("{key}.b"),
            s.get(second),
            &shown(&e.b, db),
        )
    {
        out.b = if v.is_empty() { (*db).into() } else { v };
    }
    (out != *e).then_some(out)
}
