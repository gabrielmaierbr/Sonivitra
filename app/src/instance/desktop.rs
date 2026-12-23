//! Widget da área de trabalho: passagem de cliques, margem dos efeitos e o
//! atalho "mostrar".

use std::time::Instant;

use crate::instance::Instance;

impl Instance {
    /// Efeitos além das bordas: a margem deixa os cliques passarem.
    pub fn overflows(&self) -> bool {
        self.view.overflow > 0.0 && self.taskbar.is_none() && !self.is_obs()
    }

    /// Widget da área de trabalho com a passagem de cliques ligada.
    pub fn passes_clicks(&self) -> bool {
        self.click_through && self.is_widget() && self.taskbar.is_none()
    }

    /// Precisa conferir o mouse de tempos em tempos ([`Self::track_through`]).
    pub fn watches_mouse(&self) -> bool {
        let floats = self.is_widget() && self.taskbar.is_none();
        floats && (self.click_through || self.host.on_top() || self.mouse_away)
    }

    /// Passagem de cliques num widget da área de trabalho: os cliques
    /// atravessam, menos sobre os botões de reprodução. Com a janela sem
    /// receber o mouse, a posição dele é conferida daqui (botões que só
    /// aparecem com o mouse em cima também aparecem).
    pub fn track_through(&mut self) {
        let away = self.mouse_elsewhere();
        if !self.passes_clicks() {
            // Por cima de um jogo, a janela deixa de receber o mouse.
            if away != self.mouse_away {
                self.mouse_away = away;
                self.host.set_click_through(away);
            }
            return;
        }
        use windows::Win32::Foundation::RECT;
        use windows::Win32::UI::WindowsAndMessaging::GetWindowRect;
        let (cursor, p) = crate::host::cursor_pos();
        let mut r = RECT::default();
        let inside = cursor
            && !away
            && self.opacity > 0.0
            && unsafe { GetWindowRect(self.host.hwnd, &mut r).is_ok() }
            && p.x >= r.left
            && p.x < r.right
            && p.y >= r.top
            && p.y < r.bottom;
        let now = Instant::now();
        let local = inside.then(|| {
            let scale = 96.0 / self.surface.dpi();
            let (ox, oy) = self.origin();
            self.view.to_content(
                (p.x - r.left) as f32 * scale - ox,
                (p.y - r.top) as f32 * scale - oy,
            )
        });
        let button = local
            .filter(|_| !self.click_through_all)
            .and_then(|(x, y)| self.view.hit_test(x, y));
        match local {
            Some(l) if !self.mouse_inside || self.pointer_at != Some(l) => {
                self.mouse_inside = true;
                self.pointer_at = Some(l);
                self.hover = button;
                self.drawn_settled = false;
                self.next_frame = self.next_frame.min(now);
            }
            None if self.mouse_inside && self.pressed.is_none() => {
                self.mouse_inside = false;
                self.pointer_at = None;
                self.hover = None;
                self.link_hover = false;
                self.return_hover = false;
                self.drawn_settled = false;
                self.next_frame = self.next_frame.min(now);
            }
            _ => {}
        }
        let pass = button.is_none() && self.pressed.is_none();
        if pass != self.through_pass {
            self.through_pass = pass;
            self.host.set_click_through(pass);
        }
    }

    pub fn track_margin(&mut self) {
        self.host.track_margin();
    }

    /// Atalho "mostrar": por cima de tudo até `until`, aparecendo suavemente.
    /// Não ativa a janela (o foco fica onde estava).
    pub fn peek(&mut self, until: Instant) {
        if let Some(st) = &mut self.island {
            st.forced_until = Some(until);
            st.called_until = Some(until);
            self.drawn_settled = false;
            self.next_frame = Instant::now();
            return;
        }
        if self.taskbar.is_some() || self.is_obs() || self.hidden || !self.accept_peek {
            return;
        }
        if !self.on_top && self.peek_until.is_none() {
            // Atrás das janelas: some e reaparece já por cima.
            self.opacity = 0.0;
            self.host.set_peek(true);
        }
        self.peek_until = Some(until);
        self.drawn_settled = false;
        self.next_frame = Instant::now();
    }

    /// Consegue mostrar um aviso agora? Escondido (pelo usuário ou num
    /// aplicativo da lista negra) ou sem lugar na barra, não.
    pub fn can_notify(&self) -> bool {
        if self.hidden || self.global_hidden || self.app_hidden || self.is_obs() {
            return false;
        }
        match &self.island {
            // A que não abre mostra o aviso no texto da linha.
            Some(st) => {
                let i = &st.saved;
                !i.never_opens() || (i.line_text && !i.bubble())
            }
            None => self.taskbar.is_none() || self.host.has_spot(),
        }
    }

    /// Mostra o aviso até `notice.until`, por cima das janelas.
    pub fn notify(&mut self, notice: sonivitra_widgets::widget::notice::Notice) {
        let until = notice.until;
        self.view.show_notice(notice);
        if let Some(st) = &mut self.island {
            st.forced_until = Some(until);
            st.called_until = Some(until);
        } else if self.taskbar.is_none() {
            if !self.host.on_top() {
                self.opacity = 0.0;
            }
            self.host.set_peek(true);
            self.peek_until = Some(self.peek_until.map_or(until, |t| t.max(until)));
        }
        self.drawn_settled = false;
        self.next_frame = Instant::now();
    }

    /// Um clique no aviso o dispensa.
    pub(crate) fn dismiss_notice(&mut self) {
        self.view.dismiss_notice();
        let soon = Instant::now() + std::time::Duration::from_millis(350);
        if let Some(st) = &mut self.island {
            st.forced_until = st.forced_until.map(|t| t.min(soon));
            st.called_until = st.called_until.map(|t| t.min(soon));
        }
        self.peek_until = self.peek_until.map(|t| t.min(soon));
        self.drawn_settled = false;
        self.next_frame = Instant::now();
    }
}
