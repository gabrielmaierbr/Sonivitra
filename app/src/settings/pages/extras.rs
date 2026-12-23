//! Página Extras: cafeína (a tela não apaga) e o lembrete para beber água,
//! que tem a página dele.

use sonivitra_render::Rect;
use sonivitra_storage::WATER_MINUTES;

use crate::settings::modules::card::{block_card, nav_card, setting_card};
use crate::settings::modules::combo::combo_setting;
use crate::settings::modules::heading::{crumbs, page_header};
use crate::settings::modules::number::number_setting;
use crate::settings::modules::toggle::toggle_setting;
use crate::settings::ui::{Ui, icon, id};
use crate::settings::{Model, Page, PageCtx};

/// Altura da prévia da imagem.
const PICTURE_H: f32 = 168.0;
/// Maior que isto (bytes), ou noutro formato, a imagem é refeita menor: o
/// Windows não mostra imagens grandes em notificações.
const PICTURE_BYTES: u64 = 1024 * 1024;
const PICTURE_SIDE: u32 = 728;

pub(crate) fn page_extras(ui: &mut Ui, p: &mut PageCtx, model: &mut Model) {
    let s = model.strings;
    page_header(ui, p, s.get("extras.title"), "", None);
    if let Some(v) = toggle_setting(
        ui,
        p,
        "caffeine",
        icon::CUP,
        s.get("caffeine.title"),
        s.get("caffeine.desc"),
        model.config.extras.caffeine,
    ) {
        model.config.extras.caffeine = v;
        p.changed();
    }

    if nav_card(ui, p, "water", icon::DROP, s.get("water.title"), "") {
        *p.target = Some(Page::Water);
    }
}

/// Lembrete para beber água: ligar, de quanto em quanto tempo e como é a
/// notificação.
pub(crate) fn page_water(ui: &mut Ui, p: &mut PageCtx, model: &mut Model) {
    let s = model.strings;
    if crumbs(ui, p, &[s.get("extras.title")], s.get("water.title")).is_some() {
        *p.target = Some(Page::Extras);
    }
    if let Some(v) = toggle_setting(
        ui,
        p,
        "water",
        icon::DROP,
        s.get("water.on"),
        s.get("water.desc"),
        model.config.extras.water.enabled,
    ) {
        model.config.extras.water.enabled = v;
        p.changed();
    }
    if model.config.extras.water.enabled {
        interval(ui, p, model);
        place(ui, p, model);
        texts(ui, p, model);
        picture(ui, p, model);
        let label = s.get("water.test_button");
        let w = ui.st.body.measure(label, 400.0).0 + 32.0;
        let (_, c) = setting_card(
            ui,
            p,
            icon::VIEW,
            s.get("water.test"),
            s.get("water.test_desc"),
            w,
        );
        let r = Rect::new(c.x, c.y + (c.h - 32.0) / 2.0, w, 32.0);
        if ui.button(id("water.test"), r, label, false) {
            p.outcome.remind = true;
        }
    }
}

/// De quantos em quantos minutos.
fn interval(ui: &mut Ui, p: &mut PageCtx, model: &mut Model) {
    let s = model.strings;
    let now = model.config.extras.water.minutes;
    let (lo, hi) = WATER_MINUTES;
    let desc = s.fmt(
        "water.every_desc",
        &[("min", &lo.to_string()), ("max", &hi.to_string())],
    );
    let unit = s.get("water.unit");
    let unit_w = ui.st.body.measure(unit, 200.0).0;
    let (_, c) = setting_card(
        ui,
        p,
        icon::STOPWATCH,
        s.get("water.every"),
        &desc,
        96.0 + 8.0 + unit_w,
    );
    let cy = c.y + c.h / 2.0;
    let field = Rect::new(c.x, cy - 16.0, 96.0, 32.0);
    if let Some(t) = ui.text_box(id("water.minutes"), field, &now.to_string(), 3) {
        let n = t.trim().parse::<u32>().map_or(now, |n| n.clamp(lo, hi));
        if n != now {
            model.config.extras.water.minutes = n;
            p.changed();
        }
    }
    ui.text(
        unit,
        &ui.st.body,
        Rect::new(field.right() + 8.0, cy - 12.0, unit_w + 2.0, 24.0),
        ui.theme.text2,
    );
}

/// Onde ele aparece: na notificação do Windows ou num widget (ou ilha), e por
/// quanto tempo.
fn place(ui: &mut Ui, p: &mut PageCtx, model: &mut Model) {
    use sonivitra_storage::{WATER_SECONDS, WaterConfig};
    let s = model.strings;
    // A janela do OBS é da transmissão: fica de fora.
    let widgets: Vec<(u32, String)> = model
        .config
        .widgets
        .iter()
        .filter(|w| !w.placement.on_obs())
        .map(|w| (w.id, w.name.clone()))
        .collect();
    let mut options = vec![s.get("water.place.windows").to_string()];
    options.extend(widgets.iter().map(|(_, n)| n.clone()));
    let chosen = model.config.extras.water.widget;
    let sel = widgets
        .iter()
        .position(|(id, _)| *id == chosen)
        .map_or(0, |i| i + 1);
    let desc = if sel == 0 {
        ""
    } else {
        s.get("water.place.desc")
    };
    if let Some(i) = combo_setting(
        ui,
        p,
        "water.place",
        icon::TILES,
        s.get("water.place"),
        desc,
        &options,
        sel,
    ) {
        model.config.extras.water.widget = if i == 0 { 0 } else { widgets[i - 1].0 };
        p.changed();
    }
    if sel == 0 {
        return;
    }
    let seconds = model.config.extras.water.seconds;
    if let Some(v) = number_setting(
        ui,
        p,
        "water.seconds",
        icon::STOPWATCH,
        s.get("water.seconds"),
        &s.fmt("hotkeys.seconds", &[("n", &seconds.to_string())]),
        seconds as f32,
        (WATER_SECONDS.0 as f32, WATER_SECONDS.1 as f32),
        1.0,
        WaterConfig::default().seconds as f32,
    ) {
        model.config.extras.water.seconds = v.round() as u32;
        p.changed();
    }
}

/// Título e mensagem da notificação; vazios, valem os do programa, que
/// aparecem apagados no campo.
fn texts(ui: &mut Ui, p: &mut PageCtx, model: &mut Model) {
    use sonivitra_storage::{WATER_MESSAGE_MAX, WATER_TITLE_MAX};
    let s = model.strings;
    let w = (p.w * 0.6).max(200.0);
    for (key, label, standard, max) in [
        ("title", "water.text_title", "water.notify", WATER_TITLE_MAX),
        (
            "message",
            "water.text_message",
            "water.notify_text",
            WATER_MESSAGE_MAX,
        ),
    ] {
        let (_, c) = setting_card(ui, p, icon::RENAME, s.get(label), "", w);
        let field = Rect::new(c.x, c.y + (c.h - 32.0) / 2.0, w, 32.0);
        let water = &mut model.config.extras.water;
        let slot = if key == "title" {
            &mut water.title
        } else {
            &mut water.message
        };
        let field_id = id(&format!("water.{key}"));
        if let Some(t) = ui.text_box_or(field_id, field, slot, s.get(standard), max) {
            *slot = t;
            p.changed();
        }
    }
}

/// A imagem da notificação: escolher, voltar à padrão e a prévia.
fn picture(ui: &mut Ui, p: &mut PageCtx, model: &mut Model) {
    let s = model.strings;
    let own = !model.config.extras.water.picture.is_empty();
    let (choose, reset) = (s.get("picture.choose"), s.get("water.picture_default"));
    let cw = ui.st.body.measure(choose, 400.0).0 + 32.0;
    let rw = ui.st.body.measure(reset, 400.0).0 + 32.0;
    let control = cw + if own { rw + 8.0 } else { 0.0 };
    let notice = p.notice.clone().unwrap_or_default();
    let (_, c) = setting_card(
        ui,
        p,
        icon::PICTURE,
        s.get("water.picture"),
        &notice,
        control,
    );
    let y = c.y + (c.h - 32.0) / 2.0;
    if own
        && ui.button(
            id("water.picture_default"),
            Rect::new(c.x, y, rw, 32.0),
            reset,
            false,
        )
    {
        model.config.extras.water.picture.clear();
        *p.notice = None;
        p.changed();
    }
    if ui.button(
        id("water.picture"),
        Rect::new(c.right() - cw, y, cw, 32.0),
        choose,
        false,
    ) && let Some(path) =
        crate::settings::files::open_image(p.hwnd, choose, s.get("picture.kind"))
    {
        match import(p.graphics, &path) {
            Ok(name) => {
                model.config.extras.water.picture = name;
                *p.notice = None;
                p.changed();
            }
            Err(e) => {
                eprintln!("imagem do lembrete não aceita: {e}");
                *p.notice = Some(s.get("picture.error").to_string());
            }
        }
    }

    let card = block_card(ui, p, PICTURE_H + 32.0);
    if let Some(image) = p
        .previews
        .reminder_image(p.graphics, &model.config.extras.water.picture)
    {
        let (iw, ih) = (image.width.max(1) as f32, image.height.max(1) as f32);
        let k = (PICTURE_H / ih).min((card.w - 32.0) / iw);
        let (w, h) = (iw * k, ih * k);
        let r = Rect::new(
            card.x + (card.w - w) / 2.0,
            card.y + (card.h - h) / 2.0,
            w,
            h,
        );
        ui.frame.image(image, r, 6.0, 1.0);
    }
}

/// Guarda a imagem escolhida de um jeito que a notificação aceita; devolve o
/// nome dela.
fn import(graphics: &sonivitra_render::Graphics, path: &std::path::Path) -> Result<String, String> {
    let bytes = std::fs::read(path).map_err(|e| e.to_string())?;
    // Ilegível aqui, ilegível na notificação.
    graphics.image(&bytes).map_err(|e| e.to_string())?;
    let ext = path
        .extension()
        .and_then(|e| e.to_str())
        .unwrap_or_default()
        .to_lowercase();
    let fine = ["png", "jpg", "jpeg", "gif"].contains(&ext.as_str());
    if fine && bytes.len() as u64 <= PICTURE_BYTES {
        return sonivitra_storage::save_picture(&bytes, &ext).map_err(|e| e.to_string());
    }
    let temp = std::env::temp_dir().join(format!("sonivitra-{}.png", std::process::id()));
    let png = graphics
        .save_png(&bytes, PICTURE_SIDE, &temp)
        .map_err(|e| e.to_string())
        .and_then(|()| std::fs::read(&temp).map_err(|e| e.to_string()));
    let _ = std::fs::remove_file(&temp);
    sonivitra_storage::save_picture(&png?, "png").map_err(|e| e.to_string())
}
