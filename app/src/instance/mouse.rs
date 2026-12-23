//! Mouse sobre o widget: botões, arraste, barra de progresso, letra e links.

use std::time::Instant;

use sonivitra_media::Control;
use sonivitra_widgets::widget::{Button, MediaWidget};

use crate::host::{Cursor, Mouse};
use crate::instance::{Instance, MouseOutcome, controls::enabled, controls::playing};
use crate::modules::links::open_url;
use crate::source::Source;

/// O ponto (DIP do desenho) está sobre a barra de progresso?
pub(crate) fn view_bar(view: &MediaWidget, x: f32, y: f32) -> bool {
    view.progress_at(x, y, false).is_some()
}

impl Instance {
    /// Trata o mouse: botões de reprodução e, com a posição destravada, arraste.
    pub fn on_mouse(&mut self, event: Mouse, source: &Source) -> MouseOutcome {
        let scale = 96.0 / self.surface.dpi();
        let (ox, oy) = self.origin();
        let view = &self.view;
        let pt = |x: i32, y: i32| view.to_content(x as f32 * scale - ox, y as f32 * scale - oy);
        let at = |x: i32, y: i32| {
            let (x, y) = pt(x, y);
            view.hit_test(x, y)
        };
        let link = |x: i32, y: i32| {
            let (x, y) = pt(x, y);
            view.link_at(x, y)
        };
        let back = |x: i32, y: i32| {
            let (x, y) = pt(x, y);
            view.lyrics_return_at(x, y)
        };
        // Mudar a posição: só se o player aceita e a duração é conhecida.
        let can_seek = source.present && source.controls.seek && source.duration_ms > 0;
        let bar = |x: i32, y: i32, loose: bool| {
            let (x, y) = pt(x, y);
            view.progress_at(x, y, loose).filter(|_| can_seek)
        };
        let open = self.open_player && source.present;
        let over_track = |x: i32, y: i32| {
            let (x, y) = pt(x, y);
            open && view.over_track(x, y)
        };
        let mut outcome = MouseOutcome::None;
        // Com um aviso à mostra, o clique o dispensa e não chega aos botões
        // que ele cobre.
        if self.view.noticing() && !self.host.is_dragging() && self.seeking.is_none() {
            if let Mouse::Down(..) = event {
                self.dismiss_notice();
            }
            self.hover = None;
            self.pressed = None;
            self.host.set_cursor(Cursor::Arrow);
            return outcome;
        }
        // A ilha que não abre só segura os cliques (e a bolha solta pode ser
        // arrastada).
        if let Some(st) = &self.island
            && st.cfg.never_opens()
            && st.t < 0.5
        {
            match event {
                Mouse::Down(..) if !self.locked => self.host.begin_drag(),
                Mouse::Wheel(_) => return outcome,
                _ if self.host.is_dragging() => {}
                _ => {
                    self.host.set_cursor(if self.locked {
                        Cursor::Arrow
                    } else {
                        Cursor::Move
                    });
                    return outcome;
                }
            }
            if matches!(event, Mouse::Down(..)) {
                return outcome;
            }
        }
        // Ilha recolhida no modo clique: o clique abre. No clique duplo, o
        // gancho de cliques é que abre; o clique só não passa adiante.
        if let (Some(st), Mouse::Down(..)) = (&mut self.island, event)
            && st.t < 0.5
        {
            if matches!(st.cfg.open.as_str(), "double_click" | "manual") {
                return outcome;
            }
            st.by_pointer = true;
            st.away_since = None;
            self.drawn_settled = false;
            self.next_frame = Instant::now();
            return outcome;
        }
        match event {
            Mouse::Move(x, y) => {
                self.mouse_inside = true;
                self.pointer_at = Some(pt(x, y));
                if self.seeking.is_some() {
                    self.seeking = bar(x, y, true);
                    self.next_frame = Instant::now();
                } else if self.host.is_dragging() {
                    self.host.drag_to_cursor();
                } else {
                    self.hover = at(x, y);
                    self.link_hover = link(x, y).is_some();
                    self.return_hover = back(x, y);
                }
            }
            Mouse::Leave => {
                if !self.host.is_dragging() && self.seeking.is_none() {
                    self.pointer_at = None;
                    self.mouse_inside = false;
                    self.hover = None;
                    self.link_hover = false;
                    self.return_hover = false;
                }
            }
            Mouse::Down(x, y) => match at(x, y) {
                Some(b) => self.pressed = Some(b).filter(|&b| enabled(source, b)),
                None if bar(x, y, false).is_some() => {
                    self.seeking = bar(x, y, false);
                    self.next_frame = Instant::now();
                }
                None if back(x, y) => self.pressed_return = true,
                None if link(x, y).is_some() => self.pressed_link = link(x, y),
                None if over_track(x, y) => self.pressed_track = true,
                None if !self.locked => {
                    self.hover = None;
                    self.host.begin_drag();
                }
                None => {}
            },
            Mouse::Wheel(notches) => {
                // Sobre a letra, rola a letra (~2 linhas por dente); no resto
                // do widget, muda o volume do player.
                let on_lyrics = self
                    .pointer_at
                    .is_some_and(|(x, y)| self.view.over_lyrics(x, y));
                // Na barra só há uma linha da letra: não há o que rolar.
                let scroll = self.taskbar.is_none()
                    && self.view.design().lyrics.visible
                    && source.now.lyrics.is_some()
                    && (on_lyrics || !self.wheel_volume);
                if !scroll && self.wheel_volume && source.present {
                    outcome = MouseOutcome::Volume(notches);
                } else if scroll {
                    let step = self.view.design().lyrics.size * self.view.design().text_scale * 2.6;
                    self.lyrics_scroll -= notches * step;
                    self.lyrics_scrolled_at = Instant::now();
                    self.next_frame = Instant::now();
                }
            }
            Mouse::Up(x, y) => {
                if let Some(frac) = self.seeking.take() {
                    let ms = (frac as f64 * source.duration_ms as f64) as i64;
                    outcome = MouseOutcome::Command(Control::Seek(ms));
                } else if self.host.is_dragging() && self.island.is_some() {
                    if let (Some(r), Some(st)) = (self.host.end_drag_fixed(), &self.island) {
                        // A bolha fica onde o widget aberto começou.
                        let g = st.geom;
                        let m = sonivitra_platform::monitor::by_device_or_primary(
                            st.monitor.as_deref(),
                        );
                        let bx = (r.left - m.work.left) as f32 / g.scale + g.collapsed.x;
                        let by = (r.top - m.work.top) as f32 / g.scale + g.collapsed.y;
                        let pos = [bx.round().max(0.0), by.round().max(0.0)];
                        outcome = MouseOutcome::IslandMoved(pos);
                    }
                    // A ilha passa a procurar o mouse no lugar novo já (o
                    // arquivo salvo só volta numa próxima mudança).
                    if let (MouseOutcome::IslandMoved(pos), Some(st)) = (&outcome, &mut self.island)
                    {
                        st.cfg.bubble_pos = *pos;
                        st.saved.bubble_pos = *pos;
                    }
                    if let Err(e) = self.layout_island() {
                        eprintln!("ilha: {e}");
                    }
                } else if self.host.is_dragging() {
                    if let Some(p) = self.host.end_drag() {
                        outcome = MouseOutcome::Moved(p);
                    }
                    self.hover = at(x, y);
                } else if std::mem::take(&mut self.pressed_return) {
                    if back(x, y) {
                        self.lyrics_scroll = 0.0;
                        self.next_frame = Instant::now();
                    }
                } else if std::mem::take(&mut self.pressed_track) {
                    if over_track(x, y) {
                        outcome = MouseOutcome::OpenPlayer;
                    }
                } else if let Some(url) = self.pressed_link.take() {
                    if link(x, y).as_ref() == Some(&url) {
                        open_url(&url);
                    }
                } else if let Some(b) = self.pressed.take()
                    && at(x, y) == Some(b)
                    && enabled(source, b)
                {
                    outcome = MouseOutcome::Command(match b {
                        Button::Previous => Control::Previous,
                        Button::Next => Control::Next,
                        Button::PlayPause if playing(source) => Control::Pause,
                        Button::PlayPause => Control::Play,
                        Button::Shuffle => Control::Shuffle(!source.controls.shuffle_on),
                        // Não → a lista → a faixa → não, como nos players.
                        Button::Repeat => Control::Repeat(match source.controls.repeat_mode {
                            0 => 2,
                            2 => 1,
                            _ => 0,
                        }),
                    });
                }
            }
        }
        let over_bar = self.seeking.is_some()
            || self
                .pointer_at
                .is_some_and(|(x, y)| view_bar(&self.view, x, y) && can_seek);
        let on_track = open
            && self
                .pointer_at
                .is_some_and(|(x, y)| self.view.over_track(x, y));
        let cursor = match self.hover {
            None if on_track || self.link_hover || self.return_hover || over_bar => Cursor::Hand,
            Some(b) if enabled(source, b) => Cursor::Hand,
            Some(_) => Cursor::Arrow,
            None if !self.locked => Cursor::Move,
            None => Cursor::Arrow,
        };
        self.host.set_cursor(cursor);
        self.drawn_settled = false;
        outcome
    }
}
