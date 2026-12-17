//! Página Geral: atualizações, idioma, tema e início com o Windows.

use crate::i18n::Lang;
use crate::settings::modules::combo::combo_setting;
use crate::settings::modules::heading::{page_header, section};
use crate::settings::modules::toggle::toggle_setting;
use crate::settings::modules::updates::update_cards;
use crate::settings::ui::{Ui, icon};
use crate::settings::{Model, PageCtx};

pub(crate) fn page_general(ui: &mut Ui, p: &mut PageCtx, model: &mut Model) {
    let s = model.strings;
    page_header(ui, p, s.get("general.title"), "", None);

    // Atualizações primeiro.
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

    section(ui, p, s.get("section.general_options"));

    let mut options = vec![s.get("language.system").to_string()];
    options.extend(Lang::ALL.iter().map(|l| l.native_name().to_string()));
    let selected = model
        .config
        .language
        .as_deref()
        .and_then(Lang::from_code)
        .and_then(|l| Lang::ALL.iter().position(|&x| x == l))
        .map_or(0, |i| i + 1);
    if let Some(i) = combo_setting(
        ui,
        p,
        "language",
        icon::GLOBE,
        s.get("language.title"),
        s.get("language.desc"),
        &options,
        selected,
    ) {
        model.config.language = if i == 0 {
            None
        } else {
            Some(Lang::ALL[i - 1].code().to_string())
        };
        p.changed();
        p.outcome.language = true;
    }

    let themes = sonivitra_storage::APP_THEMES;
    let options: Vec<String> = themes
        .iter()
        .map(|t| s.get(&format!("app_theme.{t}")).to_string())
        .collect();
    let sel = themes
        .iter()
        .position(|t| *t == model.config.theme)
        .unwrap_or(0);
    if let Some(i) = combo_setting(
        ui,
        p,
        "app_theme",
        icon::THEME,
        s.get("app_theme.title"),
        s.get("app_theme.desc"),
        &options,
        sel,
    ) {
        model.config.theme = themes[i].into();
        p.changed();
    }

    let modes = ["monitor", "all", "off"];
    let options: Vec<String> = ["fullscreen.monitor", "fullscreen.all", "fullscreen.off"]
        .iter()
        .map(|k| s.get(k).to_string())
        .collect();
    let sel = modes
        .iter()
        .position(|m| *m == model.config.fullscreen_pause)
        .unwrap_or(0);
    if let Some(i) = combo_setting(
        ui,
        p,
        "fullscreen",
        icon::FULL_SCREEN,
        s.get("fullscreen.title"),
        s.get("fullscreen.desc"),
        &options,
        sel,
    ) {
        model.config.fullscreen_pause = modes[i].into();
        p.changed();
    }
    if let Some(v) = toggle_setting(
        ui,
        p,
        "snap",
        icon::ALIGN,
        s.get("snap.title"),
        s.get("snap.desc"),
        model.config.snap,
    ) {
        model.config.snap = v;
        p.changed();
    }
    if let Some(v) = toggle_setting(
        ui,
        p,
        "wheel_volume",
        icon::AUDIO,
        s.get("wheel_volume.title"),
        s.get("wheel_volume.desc"),
        model.config.wheel_volume,
    ) {
        model.config.wheel_volume = v;
        p.changed();
    }
    if model.config.wheel_volume {
        let step = model.config.volume_step;
        if let Some(v) = crate::settings::modules::number::number_setting(
            ui,
            p,
            "volume_step",
            icon::AUDIO,
            s.get("volume_step.title"),
            &format!("{step:.0}%"),
            step,
            sonivitra_storage::VOLUME_STEP,
            1.0,
        ) {
            model.config.volume_step = v.round();
            p.changed();
        }
    }
    let speed = model.config.marquee_speed;
    if let Some(v) = crate::settings::modules::number::number_setting(
        ui,
        p,
        "marquee_speed",
        icon::SYNC,
        s.get("marquee_speed.title"),
        &s.fmt("marquee_speed.value", &[("n", &format!("{speed:.0}"))]),
        speed,
        sonivitra_storage::MARQUEE_SPEED,
        5.0,
    ) {
        model.config.marquee_speed = v.round();
        p.changed();
    }
    let pause = model.config.marquee_pause;
    if let Some(v) = crate::settings::modules::number::number_setting(
        ui,
        p,
        "marquee_pause",
        icon::STOPWATCH,
        s.get("marquee_pause.title"),
        &format!("{pause:.1} s"),
        pause,
        sonivitra_storage::MARQUEE_PAUSE,
        0.5,
    ) {
        model.config.marquee_pause = (v * 2.0).round() / 2.0;
        p.changed();
    }

    backup_section(ui, p, model);

    let startup = sonivitra_platform::autostart::command().is_some();
    if let Some(v) = toggle_setting(
        ui,
        p,
        "startup",
        icon::POWER,
        s.get("startup.title"),
        s.get("startup.desc"),
        startup,
    ) {
        let cmd = v.then(|| crate::startup_command(model.config_path));
        if let Err(e) = sonivitra_platform::autostart::set(cmd.as_deref()) {
            eprintln!("não foi possível mudar a inicialização com o Windows: {e}");
        }
    }
}

/// Cópia de segurança: salvar tudo num arquivo e restaurar (substitui
/// tudo, com confirmação).
fn backup_section(ui: &mut Ui, p: &mut PageCtx, model: &mut Model) {
    use sonivitra_render::Rect;
    let s = model.strings;
    section(ui, p, s.get("backup.title"));
    let confirming = p.confirm.as_deref() == Some("backup.restore");
    let save_label = s.get("backup.save");
    let restore_label = if confirming {
        s.get("backup.restore_confirm")
    } else {
        s.get("backup.restore")
    };
    let sw = ui.st.body.measure(save_label, 400.0).0 + 28.0;
    let rw = ui.st.body.measure(restore_label, 400.0).0 + 28.0;
    // O aviso da última cópia (limpo ao sair da página) ou a explicação.
    let notice = p.notice.clone();
    let desc = if confirming {
        s.get("backup.restore_desc")
    } else {
        notice.as_deref().unwrap_or(s.get("backup.desc"))
    };
    let (_, c) = crate::settings::modules::card::setting_card(
        ui,
        p,
        icon::SAVE,
        s.get("backup.card"),
        desc,
        sw + rw + 8.0,
    );
    let y = c.y + (c.h - 32.0) / 2.0;
    if ui.button(
        crate::settings::ui::id("backup.save"),
        Rect::new(c.x, y, sw, 32.0),
        save_label,
        false,
    ) {
        *p.confirm = None;
        if let Some(path) = crate::settings::files::save_backup(
            p.hwnd,
            save_label,
            s.get("backup.kind"),
            "Sonivitra.sonivitra-backup",
        ) {
            let result = model
                .config
                .backup_text()
                .map_err(|e| e.to_string())
                .and_then(|t| std::fs::write(&path, t).map_err(|e| e.to_string()));
            *p.notice = Some(match result {
                Ok(()) => s.fmt("backup.saved", &[("file", &path.display().to_string())]),
                Err(e) => s.fmt("share.error", &[("error", &e)]),
            });
        }
    }
    if ui.button(
        crate::settings::ui::id("backup.restore"),
        Rect::new(c.x + sw + 8.0, y, rw, 32.0),
        restore_label,
        confirming,
    ) {
        if !confirming {
            *p.confirm = Some("backup.restore".into());
        } else {
            *p.confirm = None;
            if let Some(path) =
                crate::settings::files::open_backup(p.hwnd, restore_label, s.get("backup.kind"))
            {
                let read = std::fs::read_to_string(&path)
                    .map_err(|e| e.to_string())
                    .and_then(|t| sonivitra_storage::Config::parse(&t).map_err(|e| e.to_string()));
                match read {
                    Ok(config) => {
                        *model.config = config;
                        p.changed();
                        *p.notice = Some(s.get("backup.restored").to_string());
                    }
                    Err(e) => *p.notice = Some(s.fmt("share.error", &[("error", &e)])),
                }
            }
        }
    }
}
