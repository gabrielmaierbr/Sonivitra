//! Opções que aparecem em mais de uma página: velocidade das animações,
//! sumir sem música, quadros por segundo, tempo do atalho "mostrar" e os
//! botões de reprodução.

use sonivitra_render::Rect;

use crate::settings::modules::card::setting_card;
use crate::settings::modules::combo::combo_setting;
use crate::settings::modules::number::number_setting;
use crate::settings::modules::toggle::{toggle_setting, toggle_unavailable};
use crate::settings::ui::{Ui, icon, id};
use crate::settings::{Model, PageCtx};

/// Um widget com tudo no padrão: para onde os controles deslizantes voltam
/// com um clique duplo.
pub(crate) fn standard() -> &'static sonivitra_storage::WidgetConfig {
    static STANDARD: std::sync::OnceLock<sonivitra_storage::WidgetConfig> =
        std::sync::OnceLock::new();
    STANDARD.get_or_init(Default::default)
}

/// Velocidade das animações (a mesma em Geral e na aba da ilha).
pub(crate) fn animation_speed_setting(
    ui: &mut Ui,
    p: &mut PageCtx,
    model: &mut Model,
    index: usize,
) {
    let s = model.strings;
    let v = model.config.widgets[index].animation_speed();
    if let Some(v) = number_setting(
        ui,
        p,
        "animation_speed",
        icon::SYNC,
        s.get("animation_speed"),
        &format!("{v:.2}×"),
        v,
        sonivitra_storage::ANIMATION_SPEED,
        0.25,
        standard().animation_speed(),
    ) {
        model.config.widgets[index].animation_speed = Some(v);
        p.changed();
    }
}

/// Some depois de tantos segundos sem música (widgets; a ilha tem o dela).
pub(crate) fn hide_idle_setting(ui: &mut Ui, p: &mut PageCtx, model: &mut Model, index: usize) {
    let s = model.strings;
    // Segundos com uma casa decimal; 0 = nunca. Fora dos limites, fica no
    // mais próximo. Vírgula ou ponto, como o usuário digitar.
    let idle = model.config.widgets[index].hide_idle;
    let (min, max) = sonivitra_storage::IDLE_LIMITS;
    let sep = s.get("decimal_sep");
    let show = |v: f32| {
        if v.fract() == 0.0 {
            format!("{v:.0}")
        } else {
            format!("{v:.1}").replace('.', sep)
        }
    };
    let desc = s.fmt("idle.desc", &[("min", &show(min)), ("max", &show(max))]);
    let field_w = 96.0;
    let unit = s.get("idle.unit");
    let unit_w = ui.st.body.measure(unit, 200.0).0;
    let (_, c) = setting_card(
        ui,
        p,
        icon::HIDE,
        s.get("idle.title"),
        &desc,
        field_w + 8.0 + unit_w,
    );
    let cy = c.y + c.h / 2.0;
    let field = Rect::new(c.x, cy - 16.0, field_w, 32.0);
    if let Some(t) = ui.text_box(id("hide_idle"), field, &show(idle), 5) {
        let typed: String = t
            .trim()
            .replace(',', ".")
            .chars()
            .filter(|c| c.is_ascii_digit() || *c == '.')
            .collect();
        let n = match typed.parse::<f32>() {
            Ok(v) => sonivitra_storage::idle_seconds(v),
            Err(_) => idle,
        };
        if n != idle {
            model.config.widgets[index].hide_idle = n;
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

/// Quadros por segundo do widget `index` (na ilha: o desenho e a animação
/// de abrir e fechar).
pub(crate) fn fps_setting(ui: &mut Ui, p: &mut PageCtx, model: &mut Model, index: usize) {
    let s = model.strings;
    const SCREEN: [u32; 8] = [30, 60, 120, 144, 165, 180, 240, 0];
    // A transmissão não segue a tela: só os valores que o OBS usa.
    const STREAM: [u32; 3] = [30, 60, 120];
    let wc = &model.config.widgets[index];
    let values: &[u32] = if wc.placement.on_obs() {
        &STREAM
    } else {
        &SCREEN
    };
    let options: Vec<String> = values
        .iter()
        .map(|&f| match f {
            0 => s.get("fps.display").to_string(),
            n => s.fmt("fps.value", &[("n", &n.to_string())]),
        })
        .collect();
    let sel = values.iter().position(|&f| f == wc.fps).unwrap_or(1);
    if let Some(i) = combo_setting(
        ui,
        p,
        "fps",
        icon::STOPWATCH,
        s.get("fps.title"),
        s.get("fps.desc"),
        &options,
        sel,
    ) {
        model.config.widgets[index].fps = values[i];
        p.changed();
    }
}

/// Tempo à vista com o atalho "mostrar", do widget `index`.
pub(crate) fn peek_seconds_setting(ui: &mut Ui, p: &mut PageCtx, model: &mut Model, index: usize) {
    let s = model.strings;
    let (lo, hi) = sonivitra_storage::PEEK_LIMITS;
    let secs = model.config.widgets[index].peek_seconds.clamp(lo, hi);
    let label = s.fmt("hotkeys.seconds", &[("n", &format!("{secs:.0}"))]);
    if let Some(v) = number_setting(
        ui,
        p,
        "peek_seconds",
        icon::STOPWATCH,
        s.get("peek_seconds"),
        &label,
        secs,
        (lo, hi),
        1.0,
        standard().peek_seconds,
    ) {
        model.config.widgets[index].peek_seconds = v;
        p.changed();
    }
}

/// Onde ficam os botões de reprodução (na página do widget e no editor).
pub(crate) fn controls_combo(
    ui: &mut Ui,
    p: &mut PageCtx,
    model: &Model,
    index: usize,
) -> Option<&'static str> {
    let s = model.strings;
    const CONTROLS: [&str; 4] = ["cover", "hover", "inline", "none"];
    let w = &model.config.widgets[index];
    // Sem a capa não há onde pôr os botões sobre ela: aparecem no lugar
    // deles ao passar o mouse, que é a opção seguinte.
    let covered = w.design.cover.visible;
    let list = if covered {
        &CONTROLS[..]
    } else {
        &CONTROLS[1..]
    };
    let options: Vec<String> = list
        .iter()
        .map(|c| s.get(&format!("controls.{c}")).to_string())
        .collect();
    let sel = list
        .iter()
        .position(|c| *c == w.appearance.controls)
        .unwrap_or(0);
    combo_setting(
        ui,
        p,
        "controls",
        icon::PLAY,
        s.get("controls.title"),
        s.get("controls.desc"),
        &options,
        sel,
    )
    .map(|i| list[i])
}

/// Estilo e tamanho dos botões de reprodução; devolve os botões e o efeito
/// deles quando algo mudou. A lista traz os estilos de sempre e, depois, os
/// efeitos dos componentes (estes ficam em `effects`, com as cores deles).
pub(crate) fn buttons_settings(
    ui: &mut Ui,
    p: &mut PageCtx,
    model: &Model,
    index: usize,
) -> Option<(
    sonivitra_storage::design::Buttons,
    Option<sonivitra_storage::effects::Effect>,
)> {
    use sonivitra_storage::design::{BUTTON_SIZE, BUTTON_STYLES};
    use sonivitra_storage::effects::{BUTTONS, Effect};
    let s = model.strings;
    let design = &model.config.widgets[index].design;
    let current = &design.buttons;
    let mut b = current.clone();
    let mut fx = design.effects.buttons.clone();
    let options: Vec<String> = BUTTON_STYLES
        .iter()
        .map(|k| s.get(&format!("buttons.style.{k}")).to_string())
        .chain(
            BUTTONS
                .iter()
                .map(|(k, _, _)| s.get(&format!("fx_buttons.{k}")).to_string()),
        )
        .collect();
    let sel = fx
        .as_ref()
        .and_then(|e| BUTTONS.iter().position(|(k, _, _)| *k == e.style))
        .map(|i| BUTTON_STYLES.len() + i)
        .unwrap_or_else(|| {
            BUTTON_STYLES
                .iter()
                .position(|k| *k == b.style)
                .unwrap_or(0)
        });
    if let Some(i) = combo_setting(
        ui,
        p,
        "buttons.style",
        icon::COLOR,
        s.get("buttons.style.title"),
        s.get("buttons.style.desc"),
        &options,
        sel,
    ) {
        match BUTTON_STYLES.get(i) {
            Some(k) => {
                b.style = (*k).into();
                fx = None;
            }
            None => fx = Effect::buttons(BUTTONS[i - BUTTON_STYLES.len()].0),
        }
    }
    if let Some(e) =
        crate::settings::modules::color::fx_colors(ui, p, s, "fx.buttons", fx.as_ref(), &BUTTONS)
    {
        fx = Some(e);
    }
    if let Some(v) = number_setting(
        ui,
        p,
        "buttons.size",
        icon::RESIZE,
        s.get("buttons.size"),
        &format!("{:.0}%", b.size),
        b.size,
        BUTTON_SIZE,
        5.0,
        standard().design.buttons.size,
    ) {
        b.size = v;
    }
    (b != *current || fx != design.effects.buttons).then_some((b, fx))
}

/// Texto que não cabe (título, artista, linha da ilha): velocidade e pausa
/// nas pontas, de cada widget e de cada ilha.
pub(crate) fn marquee_settings(
    ui: &mut Ui,
    p: &mut PageCtx,
    model: &mut Model,
    index: usize,
    switch: bool,
) {
    let s = model.strings;
    // A largura que segue a letra já mostra o texto inteiro: rolar só vale
    // para o que passa da maior largura, e aí é sempre.
    let w = &model.config.widgets[index];
    if switch && w.island.fits_text() {
        let desc = s.get(if w.island.vertical() {
            "marquee.fits.length"
        } else {
            "marquee.fits"
        });
        toggle_unavailable(ui, p, icon::FONT, s.get("marquee.title"), desc);
        return;
    }
    let a = &model.config.widgets[index].appearance;
    let (speed, pause) = (a.marquee_speed, a.marquee_pause);
    // Parado (velocidade zero), o texto que não cabe termina em reticências.
    let on = speed > 0.0;
    if switch
        && let Some(v) = toggle_setting(
            ui,
            p,
            "marquee",
            icon::FONT,
            s.get("marquee.title"),
            s.get("marquee.desc"),
            on,
        )
    {
        model.config.widgets[index].appearance.marquee_speed = if v {
            standard().appearance.marquee_speed
        } else {
            0.0
        };
        p.changed();
    }
    if !on {
        return;
    }
    if let Some(v) = number_setting(
        ui,
        p,
        "marquee_speed",
        icon::SYNC,
        s.get("marquee_speed.title"),
        &s.fmt("marquee_speed.value", &[("n", &format!("{speed:.0}"))]),
        speed,
        sonivitra_storage::MARQUEE_SPEED,
        5.0,
        standard().appearance.marquee_speed,
    ) {
        model.config.widgets[index].appearance.marquee_speed = v;
        p.changed();
    }
    if let Some(v) = number_setting(
        ui,
        p,
        "marquee_pause",
        icon::STOPWATCH,
        s.get("marquee_pause.title"),
        &format!("{pause:.1} s"),
        pause,
        sonivitra_storage::MARQUEE_PAUSE,
        0.5,
        standard().appearance.marquee_pause,
    ) {
        model.config.widgets[index].appearance.marquee_pause = (v * 2.0).round() / 2.0;
        p.changed();
    }
}

/// A roda do mouse sobre o widget muda o volume, e de quanto em quanto.
pub(crate) fn wheel_volume_settings(ui: &mut Ui, p: &mut PageCtx, model: &mut Model, index: usize) {
    let s = model.strings;
    // Com a passagem de cliques, a roda vai para o que está atrás.
    if model.config.widgets[index].passes_clicks() {
        let (title, desc) = (s.get("wheel_volume.title"), s.get("wheel_volume.through"));
        toggle_unavailable(ui, p, icon::AUDIO, title, desc);
        return;
    }
    let wp = &model.config.widgets[index].placement;
    let (on, step) = (wp.wheel_volume(), wp.volume_step());
    if let Some(v) = toggle_setting(
        ui,
        p,
        "wheel_volume",
        icon::AUDIO,
        s.get("wheel_volume.title"),
        "",
        on,
    ) {
        model.config.widgets[index].placement.wheel_volume = Some(v);
        p.changed();
    }
    if on
        && let Some(v) = number_setting(
            ui,
            p,
            "volume_step",
            icon::AUDIO,
            s.get("volume_step.title"),
            &format!("{step:.0}%"),
            step,
            sonivitra_storage::VOLUME_STEP,
            1.0,
            standard().placement.volume_step(),
        )
    {
        model.config.widgets[index].placement.volume_step = Some(v.round());
        p.changed();
    }
}
