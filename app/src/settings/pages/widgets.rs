//! Página Widgets: a lista dos widgets, criar, duplicar e remover.

use sonivitra_platform::monitor::Anchor;
use sonivitra_render::Rect;
use sonivitra_storage::WidgetConfig;

use crate::settings::modules::heading::page_header;
use crate::settings::modules::source::source_summary;
use crate::settings::modules::updates::update_cards;
use crate::settings::ui::{Response, Ui, icon, id};
use crate::settings::{Model, Page, PageCtx};

pub(crate) fn page_widgets(ui: &mut Ui, p: &mut PageCtx, model: &mut Model) {
    let s = model.strings;
    let add = page_header(
        ui,
        p,
        s.get("widgets.title"),
        "",
        Some(s.get("widgets.add")),
    );
    // Atualizações: a pergunta da primeira vez e a versão nova oferecida.
    update_cards(ui, p, model, false);

    // "Adicionar widget": primeiro escolher onde ele fica.
    if add {
        *p.confirm = Some("widgets.add".into());
    }
    let mut create = None;
    if p.confirm.as_deref() == Some("widgets.add") {
        let labels = [
            s.get("widgets.add_desktop"),
            s.get("widgets.add_taskbar"),
            s.get("share.import"),
            s.get("hotkeys.cancel"),
        ];
        let ws: Vec<f32> = labels
            .iter()
            .map(|l| ui.st.body.measure(l, 400.0).0 + 32.0)
            .collect();
        use crate::settings::modules::card::{block_card, card_text};
        let title = s.get("widgets.add_where");
        let buttons = ws.iter().sum::<f32>() + 8.0 * (ws.len() - 1) as f32;
        let title_w = ui.st.body.measure(title, 400.0).0;
        // Sem lugar para o título e os botões lado a lado, eles descem.
        let beside = 56.0 + title_w + 16.0 + buttons + 16.0 <= p.w;
        let (row, below) = (56.0, if beside { 0.0 } else { 44.0 });
        let card = block_card(ui, p, row + below);
        let top = Rect::new(card.x, card.y, card.w, row);
        card_text(ui, top, icon::TILES, title, "", title_w + 8.0);
        let c = if beside {
            Rect::new(card.right() - 16.0 - buttons, card.y, buttons, row)
        } else {
            Rect::new(card.x + 16.0, card.y + below, buttons, row)
        };
        let mut x = c.x;
        for (i, (l, w)) in labels.iter().zip(&ws).enumerate() {
            if ui.button(
                id(&format!("widgets.add.{i}")),
                Rect::new(x, c.y + (c.h - 32.0) / 2.0, *w, 32.0),
                l,
                i < 2,
            ) {
                *p.confirm = None;
                create = [Some("desktop"), Some("taskbar"), None, None][i];
                if i == 2 {
                    import_widget(p, model);
                }
            }
            x += w + 8.0;
        }
    }
    {
        if let Some(surface) = create {
            // "Widget N": o primeiro número livre entre os widgets (as ilhas
            // também estão na lista, mas não contam).
            let names: Vec<&str> = model
                .config
                .widgets
                .iter()
                .map(|w| w.name.as_str())
                .collect();
            let n = (1..)
                .find(|n| {
                    let name = s.fmt("widget.default_name", &[("n", &n.to_string())]);
                    !names.contains(&name.as_str())
                })
                .unwrap_or(1);
            let app = model
                .apps
                .first()
                .cloned()
                .unwrap_or_else(|| "Spotify.exe".into());
            let mut widget = WidgetConfig::new(
                0,
                &s.fmt("widget.default_name", &[("n", &n.to_string())]),
                &app,
            );
            // Nasce com o estilo genérico (cores da capa).
            {
                use sonivitra_storage::portable::catalog;
                if let Some(e) = catalog::widgets()
                    .iter()
                    .find(|e| e.key == catalog::NEW_WIDGET)
                {
                    crate::settings::style::apply_catalog(&mut widget, e);
                }
            }
            // Um canto ainda livre, para não nascer em cima de outro widget.
            let used: Vec<&str> = model
                .config
                .widgets
                .iter()
                .map(|w| w.placement.anchor.as_str())
                .collect();
            if let Some(a) = [
                Anchor::Right,
                Anchor::TopRight,
                Anchor::BottomRight,
                Anchor::Left,
                Anchor::TopLeft,
                Anchor::BottomLeft,
            ]
            .into_iter()
            .find(|a| !used.contains(&a.name()))
            {
                widget.placement.anchor = a.name().to_string();
                widget.placement.offset = [
                    48.0,
                    if a.name() == "right" || a.name() == "left" {
                        0.0
                    } else {
                        48.0
                    },
                ];
            }
            widget.placement.surface = surface.into();
            if let Ok(new_id) = model.config.add(widget) {
                p.changed();
                *p.target = Some(Page::Widget(new_id));
            }
        }
    }

    // Ações da linha, feitas depois do laço (ele só lê os widgets).
    let mut toggle_hidden = None;
    let mut remove = None;
    let mut duplicate = None;
    let confirm = *p.confirm_remove;
    for wc in model
        .config
        .widgets
        .iter()
        .filter(|w| w.placement.is_widget())
    {
        let card = Rect::new(p.x, p.y, p.w, 68.0);
        // Mostrar/esconder e remover, à direita, antes da seta.
        let confirming = confirm == Some(wc.id);
        let confirm_label = s.get("remove.confirm");
        let del_w = if confirming {
            ui.st.body.measure(confirm_label, 400.0).0 + 28.0
        } else {
            36.0
        };
        let actions_w = 36.0 + 4.0 + 36.0 + 4.0 + del_w + 8.0;
        let open_area = Rect::new(card.x, card.y, card.w - 40.0 - actions_w, card.h);
        let r: Response = ui.interact(id(&format!("widget.card.{}", wc.id)), open_area, true);
        ui.card(card);
        if r.hovered {
            let fill = if r.held {
                ui.theme.subtle_pressed
            } else {
                ui.theme.subtle_hover
            };
            ui.frame.fill_round_rect(card, 6.0, fill);
        }
        ui.text(
            icon::TILES,
            &ui.st.icon,
            Rect::new(p.x + 16.0, p.y, 24.0, 68.0),
            ui.theme.text,
        );
        let badge = if wc.hidden {
            s.get("widgets.hidden")
        } else {
            ""
        };
        let badge_w = if badge.is_empty() {
            0.0
        } else {
            ui.st.caption.measure(badge, 500.0).0 + 24.0
        };
        let text_w = p.w - 56.0 - 48.0 - badge_w - actions_w;
        ui.text(
            &wc.name,
            &ui.st.body,
            Rect::new(p.x + 56.0, p.y + 14.0, text_w, 20.0),
            ui.theme.text,
        );
        // Fonte, lugar e estilo, para reconhecer cada widget.
        let index = model
            .config
            .widgets
            .iter()
            .position(|w| w.id == wc.id)
            .unwrap_or(0);
        let place = if wc.placement.on_taskbar() {
            s.get("place.taskbar")
        } else {
            s.get("place.desktop")
        };
        let style = crate::settings::pages::styles::current_label(model, index, false);
        let mut caption = format!("{} · {place}", source_summary(&wc.source, s));
        if !style.is_empty() {
            caption.push_str(" · ");
            caption.push_str(&style);
        }
        ui.text(
            &caption,
            &ui.st.caption,
            Rect::new(p.x + 56.0, p.y + 34.0, text_w, 18.0),
            ui.theme.text2,
        );
        if !badge.is_empty() {
            ui.text(
                badge,
                &ui.st.caption,
                Rect::new(
                    card.right() - 48.0 - actions_w - badge_w,
                    p.y,
                    badge_w,
                    68.0,
                ),
                ui.theme.text2,
            );
        }
        ui.text(
            icon::CHEVRON_RIGHT,
            &ui.st.icon_small,
            Rect::new(card.right() - 40.0, p.y, 24.0, 68.0),
            ui.theme.text2,
        );
        let bx = card.right() - 40.0 - actions_w;
        let eye = Rect::new(bx, p.y + 16.0, 36.0, 36.0);
        let glyph = if wc.hidden { icon::HIDE } else { icon::VIEW };
        if ui.icon_button(id(&format!("widget.hide.{}", wc.id)), eye, glyph) {
            toggle_hidden = Some(wc.id);
        }
        let copy = Rect::new(eye.right() + 4.0, p.y + 16.0, 36.0, 36.0);
        if ui.icon_button(id(&format!("widget.copy.{}", wc.id)), copy, icon::COPY) {
            duplicate = Some(wc.id);
        }
        let del = Rect::new(copy.right() + 4.0, p.y + 18.0, del_w, 32.0);
        if confirming {
            if ui.button(
                id(&format!("widget.remove.{}", wc.id)),
                del,
                confirm_label,
                true,
            ) {
                remove = Some(wc.id);
            }
        } else if ui.icon_button(
            id(&format!("widget.remove.{}", wc.id)),
            Rect::new(del.x, p.y + 16.0, 36.0, 36.0),
            icon::DELETE,
        ) {
            *p.confirm_remove = Some(wc.id);
        }
        ui.focus_ring(r, open_area, 6.0);
        if r.clicked {
            *p.target = Some(Page::Widget(wc.id));
        }
        p.y += 72.0;
    }
    if let Some(wid) = toggle_hidden
        && let Some(w) = model.config.widgets.iter_mut().find(|w| w.id == wid)
    {
        w.hidden = !w.hidden;
        p.changed();
    }
    if let Some(wid) = duplicate
        && let Some(w) = model.config.widgets.iter().find(|w| w.id == wid)
    {
        // A cópia nasce um pouco deslocada, para não cobrir o original.
        let mut copy = w.clone();
        copy.id = 0;
        copy.name = s.fmt("widgets.copy_name", &[("name", &w.name)]);
        copy.placement.offset[0] += 32.0;
        copy.placement.offset[1] += 32.0;
        if let Ok(new_id) = model.config.add(copy) {
            p.changed();
            *p.target = Some(Page::Widget(new_id));
        }
    }
    if let Some(wid) = remove {
        model.config.widgets.retain(|w| w.id != wid);
        *p.confirm_remove = None;
        p.changed();
    }
}

/// Um widget exportado (o arquivo `.sonivitra-widget`) vira um widget novo.
pub(crate) fn import_widget(p: &mut PageCtx, model: &mut Model) {
    let s = model.strings;
    let Some(path) = crate::settings::files::open_widget(
        p.hwnd,
        s.get("share.import"),
        s.get("widget_share.kind"),
    ) else {
        return;
    };
    let read = std::fs::read_to_string(&path)
        .map_err(|e| e.to_string())
        .and_then(|t| sonivitra_storage::Config::read_widget(&t).map_err(|e| e.to_string()))
        .and_then(|w| model.config.add(w).map_err(|e| e.to_string()));
    match read {
        Ok(new_id) => {
            p.changed();
            *p.target = Some(Page::Widget(new_id));
        }
        Err(e) => *p.notice = Some(s.fmt("share.error", &[("error", &e)])),
    }
}
