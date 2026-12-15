//! Página Geral: idioma, tema, início com o Windows, animações e
//! atualizações.

use crate::i18n::Lang;
use crate::settings::modules::combo::combo_setting;
use crate::settings::modules::common::animation_speed_setting;
use crate::settings::modules::heading::{page_header, section};
use crate::settings::modules::toggle::toggle_setting;
use crate::settings::modules::updates::update_cards;
use crate::settings::ui::{Ui, icon};
use crate::settings::{Model, PageCtx};

pub(crate) fn page_general(ui: &mut Ui, p: &mut PageCtx, model: &mut Model) {
    let s = model.strings;
    page_header(
        ui,
        p,
        s.get("general.title"),
        s.get("subtitle.general"),
        None,
    );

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
    animation_speed_setting(ui, p, model);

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

    // Letras: desligadas até o usuário ler o que é enviado e ligar.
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
