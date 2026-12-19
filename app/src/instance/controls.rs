//! Botões de reprodução: como devem ficar agora e a aproximação animada.

use std::time::Instant;

use sonivitra_media::PlaybackState;
use sonivitra_storage::WidgetConfig;
use sonivitra_widgets::widget::{Button, ControlsPlacement, ControlsView};

use crate::instance::{CONTROLS_TAU, Instance, MORPH_TAU};
use crate::source::Source;

/// Na barra os botões são um item da lista, sempre à vista.
pub(crate) fn controls_for(config: &WidgetConfig) -> ControlsPlacement {
    if config.placement.on_taskbar() {
        return if config
            .placement
            .taskbar_items
            .iter()
            .any(|i| i == "controls")
        {
            ControlsPlacement::Inline
        } else {
            ControlsPlacement::None
        };
    }
    if config.placement.on_obs() {
        // Quem assiste não clica.
        return ControlsPlacement::None;
    }
    ControlsPlacement::parse(&config.appearance.controls).unwrap_or_default()
}

pub(crate) fn playing(source: &Source) -> bool {
    source.state == PlaybackState::Playing
}

/// O player aceita o comando deste botão agora?
pub(crate) fn enabled(source: &Source, b: Button) -> bool {
    let c = source.controls;
    match b {
        Button::Previous => c.previous,
        Button::Next => c.next,
        Button::PlayPause if playing(source) => c.pause,
        Button::PlayPause => c.play,
        Button::Shuffle => c.shuffle,
        Button::Repeat => c.repeat,
    }
}

/// Aproxima cada valor do alvo (decaimento exponencial); devolve `true` quando
/// tudo chegou.
pub(crate) fn animate(shown: &mut ControlsView, target: &ControlsView, dt: f32) -> bool {
    let mut done = true;
    let mut step_with = |v: &mut f32, t: f32, tau: f32| {
        *v += (t - *v) * (1.0 - (-dt / tau).exp());
        if (t - *v).abs() < 0.004 {
            *v = t;
        } else {
            done = false;
        }
    };
    // Tocar↔pausar um pouco mais lento, para a transformação ser percebida.
    step_with(&mut shown.playing, target.playing, MORPH_TAU);
    let mut step = |v: &mut f32, t: f32| step_with(v, t, CONTROLS_TAU);
    step(&mut shown.reveal, target.reveal);
    step(&mut shown.pointer, target.pointer);
    step(&mut shown.shuffle, target.shuffle);
    for i in 0..target.enabled.len() {
        step(&mut shown.enabled[i], target.enabled[i]);
        step(&mut shown.hover[i], target.hover[i]);
        step(&mut shown.press[i], target.press[i]);
    }
    if shown.repeat != target.repeat {
        shown.repeat = target.repeat;
        done = false;
    }
    done
}

impl Instance {
    /// Volume novo do player: a barra aparece por um instante.
    pub fn show_volume(&mut self, level: f32) {
        self.view
            .volume_hint
            .set(Some((level, std::time::Instant::now())));
        self.drawn_settled = false;
        self.next_frame = Instant::now();
        if let Some(card) = self.open_card() {
            card.show_volume(level);
        }
    }

    /// Como os botões devem ficar agora (o desenho chega lá aos poucos).
    pub(crate) fn controls_target(&self, source: &Source) -> ControlsView {
        let mut v = ControlsView {
            reveal: match self.view.controls {
                ControlsPlacement::None => 0.0,
                p if p.on_hover() && !self.mouse_inside => 0.0,
                // Sobre a capa: só com o mouse em cima dela.
                ControlsPlacement::Cover
                    if self.view.design().cover.visible
                        && !self
                            .pointer_at
                            .is_some_and(|(x, y)| self.view.over_cover(x, y)) =>
                {
                    0.0
                }
                _ => 1.0,
            },
            playing: if playing(source) { 1.0 } else { 0.0 },
            pointer: if self.mouse_inside { 1.0 } else { 0.0 },
            shuffle: if source.controls.shuffle_on { 1.0 } else { 0.0 },
            repeat: source.controls.repeat_mode,
            ..Default::default()
        };
        for b in Button::ALL {
            let i = b.index();
            v.enabled[i] = if enabled(source, b) { 1.0 } else { 0.0 };
            v.hover[i] = if self.hover == Some(b) { 1.0 } else { 0.0 };
            v.press[i] = if self.pressed == Some(b) { 1.0 } else { 0.0 };
        }
        v
    }
}
