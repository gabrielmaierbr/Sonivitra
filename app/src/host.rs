//! Janela de um widget no desktop.
//!
//! Uma janela sem bordas, possuída pelo Progman e mantida no fundo da ordem Z:
//! fica atrás das janelas comuns, acima dos ícones e sobrevive ao `Win + D`.
//! O procedimento da janela só sinaliza o que mudou ([`take_changes`]); o laço
//! principal reage.
//!
//! Na barra de tarefas a janela é outra: sempre visível, sobre um espaço livre
//! da barra ([`Host::create_on_taskbar`]); o lugar é calculado por quem chama.

use std::cell::RefCell;
use std::sync::atomic::{AtomicBool, AtomicIsize, AtomicU8, AtomicU32, Ordering};

use sonivitra_platform::desktop::{self, Strategy};
use sonivitra_platform::monitor::{self, Anchor, MonitorInfo};
use sonivitra_platform::taskbar::{self, Taskbar};
use windows::Win32::Foundation::{COLORREF, HWND, LPARAM, LRESULT, POINT, RECT, WPARAM};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::UI::Input::KeyboardAndMouse::{
    ReleaseCapture, SetCapture, TME_LEAVE, TRACKMOUSEEVENT, TrackMouseEvent,
};
use windows::Win32::UI::WindowsAndMessaging::{
    CreateWindowExW, DefWindowProcW, GWL_EXSTYLE, GetCursorPos, GetSystemMetrics,
    GetWindowLongPtrW, GetWindowRect, HTCLIENT, HWND_BOTTOM, HWND_TOPMOST, IDC_ARROW, IDC_HAND,
    IDC_SIZEALL, KillTimer, LWA_ALPHA, LoadCursorW, MA_NOACTIVATE, RegisterClassW,
    RegisterWindowMessageW, SM_CXVIRTUALSCREEN, SM_XVIRTUALSCREEN, SM_YVIRTUALSCREEN,
    SPI_SETWORKAREA, SW_HIDE, SW_SHOWNOACTIVATE, SWP_NOACTIVATE, SWP_NOMOVE, SWP_NOSIZE,
    SWP_NOZORDER, SetCursor, SetLayeredWindowAttributes, SetTimer, SetWindowLongPtrW, SetWindowPos,
    SetWindowTextW, ShowWindow, WINDOWPOS, WM_DISPLAYCHANGE, WM_DPICHANGED, WM_LBUTTONDOWN,
    WM_LBUTTONUP, WM_MOUSEACTIVATE, WM_MOUSEMOVE, WM_MOUSEWHEEL, WM_SETCURSOR, WM_SETTINGCHANGE,
    WM_TIMER, WM_WINDOWPOSCHANGING, WNDCLASSW, WS_EX_LAYERED, WS_EX_NOACTIVATE,
    WS_EX_NOREDIRECTIONBITMAP, WS_EX_TOOLWINDOW, WS_EX_TOPMOST, WS_EX_TRANSPARENT, WS_POPUP,
};
use windows::core::{PCWSTR, Result, w};

/// Pedido por `TrackMouseEvent` (definido em `UI::Controls`, que não usamos).
const WM_MOUSELEAVE: u32 = 0x02A3;

const WIDGET_CLASS: PCWSTR = w!("SonivitraWidget");
/// Classe da janela para o OBS. O método "Automático" da captura de janela
/// decide pelo nome da classe: com este, ele usa a captura que preserva a
/// transparência; com um nome próprio, usaria a antiga, sem ela.
const OBS_CLASS: PCWSTR = w!("WinUIDesktopWin32WindowClass");
/// Distância da borda dos monitores à janela para o OBS, em pixels.
const OFFSCREEN_GAP: i32 = 400;

static TASKBAR_CREATED: AtomicU32 = AtomicU32::new(0);
static CLASS_REGISTERED: AtomicBool = AtomicBool::new(false);
/// Monitor, escala ou área de trabalho mudaram.
static LAYOUT_CHANGED: AtomicBool = AtomicBool::new(false);
/// O Explorer reiniciou: é preciso prender as janelas de novo.
static SHELL_RESTARTED: AtomicBool = AtomicBool::new(false);

/// Janela sob o mouse com cursor próprio, e qual ([`Cursor`]).
static CURSOR_HWND: AtomicIsize = AtomicIsize::new(0);
static CURSOR_KIND: AtomicU8 = AtomicU8::new(0);
/// `--log-mouse`: registra o mouse e a ordem das janelas (diagnóstico).
pub static LOG_MOUSE: AtomicBool = AtomicBool::new(false);

/// Linha do registro de diagnóstico do mouse, com o tempo em ms.
pub fn log_mouse(text: std::fmt::Arguments) {
    if LOG_MOUSE.load(Ordering::Relaxed) {
        static START: std::sync::OnceLock<std::time::Instant> = std::sync::OnceLock::new();
        let t = START
            .get_or_init(std::time::Instant::now)
            .elapsed()
            .as_millis();
        eprintln!("[{t:>7}] {text}");
    }
}

/// Cursor sobre o widget.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Cursor {
    Arrow = 0,
    /// Sobre um botão.
    Hand = 1,
    /// Widget destravado: pode ser arrastado.
    Move = 2,
}

fn load_cursor(kind: u8) -> Option<windows::Win32::UI::WindowsAndMessaging::HCURSOR> {
    let id = match kind {
        1 => IDC_HAND,
        2 => IDC_SIZEALL,
        _ => IDC_ARROW,
    };
    unsafe { LoadCursorW(None, id).ok() }
}

/// Arraste em andamento: onde o cursor e a janela estavam ao começar.
#[derive(Debug, Clone, Copy)]
struct Drag {
    cursor: POINT,
    window: RECT,
}

/// Mouse sobre uma janela de widget, em pixels físicos relativos à janela.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Mouse {
    Move(i32, i32),
    Leave,
    Down(i32, i32),
    Up(i32, i32),
    /// Roda do mouse, em "dentes" (positivo = para cima).
    Wheel(f32),
}

thread_local! {
    static MOUSE: RefCell<Vec<(isize, Mouse)>> = const { RefCell::new(Vec::new()) };
}

/// Eventos de mouse desde a última consulta: (janela, evento).
pub fn take_mouse() -> Vec<(isize, Mouse)> {
    MOUSE.with(|m| std::mem::take(&mut *m.borrow_mut()))
}

fn push_mouse(hwnd: HWND, event: Mouse) {
    MOUSE.with(|m| m.borrow_mut().push((hwnd.0 as isize, event)));
}

fn mouse_point(lp: LPARAM) -> (i32, i32) {
    let x = (lp.0 & 0xFFFF) as u16 as i16 as i32;
    let y = ((lp.0 >> 16) & 0xFFFF) as u16 as i16 as i32;
    (x, y)
}

/// Onde o widget fica: monitor (ausente = principal), âncora e deslocamento em DIP.
#[derive(Debug, Clone, PartialEq)]
pub struct Placement {
    pub monitor: Option<String>,
    pub anchor: Anchor,
    pub offset_dip: (f32, f32),
}

/// O que mudou na tela desde a última consulta (vale para todas as janelas).
#[derive(Debug, Clone, Copy, Default)]
pub struct Changes {
    pub shell_restarted: bool,
    pub layout: bool,
}

impl Changes {
    pub fn any(self) -> bool {
        self.shell_restarted || self.layout
    }
}

/// Lê e zera os sinais deixados pelas janelas.
pub fn take_changes() -> Changes {
    Changes {
        shell_restarted: SHELL_RESTARTED.swap(false, Ordering::Relaxed),
        layout: LAYOUT_CHANGED.swap(false, Ordering::Relaxed),
    }
}

pub struct Host {
    pub hwnd: HWND,
    size_dip: (f32, f32),
    placement: Placement,
    visible: bool,
    drag: Option<Drag>,
    /// Na barra de tarefas: onde ficar e a barra que o widget acompanha.
    taskbar: Option<OnTaskbar>,
    /// Formato aplicado como região da janela, e para que tamanho.
    region: Option<(String, i32, i32, i32)>,
    /// Margem transparente em volta do widget (DIP), onde os efeitos podem
    /// passar das bordas; não recebe cliques.
    margin_dip: f32,
    /// Com margem: contorno do widget em pixels da janela. Fora dele os
    /// cliques atravessam (a região da janela cortaria o desenho).
    body: Vec<(f32, f32)>,
    /// Cliques atravessando: pedido do usuário e, agora, o cursor na margem.
    through_user: bool,
    /// Opacidade da janela inteira, com o desfoque do Windows (1 = cheia).
    fade: f32,
    through_now: bool,
    /// Sempre por cima: escolha do usuário e, por um tempo, o atalho "mostrar".
    top_user: bool,
    top_peek: bool,
    /// Por cima enquanto um aplicativo da lista branca está em uso.
    top_app: bool,
    /// Ilha: lugar fixo na tela, em pixels (calculado por quem chama), e
    /// sempre por cima.
    fixed: Option<RECT>,
    /// Parte da janela que encosta nas bordas ao arrastar (pixels a partir
    /// do canto da janela); sem ela, a janela menos a margem dos efeitos.
    snap_body: Option<RECT>,
    /// Janela para o OBS: no lugar fixo dela, mas fora da tela e sem ficar
    /// por cima.
    offscreen: bool,
}

/// Lugar na barra de tarefas, em pixels de tela com a barra exibida.
#[derive(Debug, Clone, Copy, Default)]
struct OnTaskbar {
    spot: Option<RECT>,
    bar: Option<Taskbar>,
    /// Deslocamento atual da barra ("ocultar automaticamente") e se ela
    /// está aparecendo o bastante para mostrar o widget.
    offset: (i32, i32),
    bar_shown: bool,
    /// Um jogo ou vídeo ocupa a tela inteira do monitor da barra.
    covered: bool,
}

impl Host {
    pub fn create(size_dip: (f32, f32), placement: Placement) -> Result<Self> {
        let host = Self::new_window(size_dip, placement, false)?;
        host.attach()?;
        if let Ok(mut list) = DESKTOP.lock() {
            list.push((host.hwnd.0 as isize, 0.0));
        }
        Ok(host)
    }

    /// Janela sempre visível para a barra de tarefas, oculta até receber um
    /// lugar ([`Host::set_spot`]).
    pub fn create_on_taskbar() -> Result<Self> {
        let placement = Placement {
            monitor: None,
            anchor: Anchor::default(),
            offset_dip: (0.0, 0.0),
        };
        let mut host = Self::new_window((1.0, 1.0), placement, true)?;
        host.taskbar = Some(OnTaskbar::default());
        watch_foreground(host.hwnd);
        Ok(host)
    }

    /// Janela sempre por cima num lugar fixo (a ilha), oculta até receber
    /// o lugar ([`Host::set_fixed`]).
    pub fn create_fixed() -> Result<Self> {
        let placement = Placement {
            monitor: None,
            anchor: Anchor::default(),
            offset_dip: (0.0, 0.0),
        };
        let mut host = Self::new_window((1.0, 1.0), placement, true)?;
        host.fixed = Some(RECT {
            left: 0,
            top: 0,
            right: 1,
            bottom: 1,
        });
        host.top_user = true;
        watch_foreground(host.hwnd);
        Ok(host)
    }

    /// Janela para o OBS capturar: fica fora da área visível, não recebe o
    /// mouse e não é "janela de ferramenta" (o OBS não lista essas).
    pub fn create_for_obs(name: &str) -> Result<Self> {
        let placement = Placement {
            monitor: None,
            anchor: Anchor::default(),
            offset_dip: (0.0, 0.0),
        };
        let mut host = Self::new_window_as(OBS_CLASS, (1.0, 1.0), placement, false)?;
        unsafe {
            let style = GetWindowLongPtrW(host.hwnd, GWL_EXSTYLE);
            SetWindowLongPtrW(
                host.hwnd,
                GWL_EXSTYLE,
                style & !(WS_EX_TOOLWINDOW.0 as isize),
            );
        }
        host.offscreen = true;
        host.set_click_through(true);
        host.set_title(name);
        host.set_offscreen((1, 1));
        Ok(host)
    }

    /// Título da janela para o OBS: é por ele que o OBS a encontra de novo.
    pub fn set_title(&self, name: &str) {
        let title = windows::core::HSTRING::from(obs_title(name));
        unsafe {
            let _ = SetWindowTextW(self.hwnd, &title);
        }
    }

    /// Tamanho (pixels) da janela para o OBS; ela vai para logo depois da
    /// borda direita de todos os monitores.
    pub fn set_offscreen(&mut self, (w, h): (i32, i32)) {
        let (left, top) = unsafe {
            (
                GetSystemMetrics(SM_XVIRTUALSCREEN) + GetSystemMetrics(SM_CXVIRTUALSCREEN),
                GetSystemMetrics(SM_YVIRTUALSCREEN),
            )
        };
        let left = left + OFFSCREEN_GAP;
        self.fixed = Some(RECT {
            left,
            top,
            right: left + w,
            bottom: top + h,
        });
        if self.shown() {
            self.show();
        }
    }

    /// Novo lugar da janela fixa, em pixels de tela.
    pub fn set_fixed(&mut self, rect: RECT) {
        if self.fixed.is_none() || self.fixed == Some(rect) {
            return;
        }
        self.fixed = Some(rect);
        self.region = None;
        if self.shown() {
            self.show();
        }
    }

    /// Parte da janela que o ímã usa ao arrastar.
    pub fn set_snap_body(&mut self, body: Option<RECT>) {
        self.snap_body = body;
    }

    /// Termina o arraste da janela fixa; devolve onde ela ficou, se saiu do
    /// lugar.
    pub fn end_drag_fixed(&mut self) -> Option<RECT> {
        let d = self.drag.take()?;
        let mut r = RECT::default();
        unsafe { GetWindowRect(self.hwnd, &mut r).ok()? };
        if (r.left, r.top) == (d.window.left, d.window.top) {
            return None;
        }
        self.fixed = Some(r);
        Some(r)
    }

    fn new_window(size_dip: (f32, f32), placement: Placement, topmost: bool) -> Result<Self> {
        Self::new_window_as(WIDGET_CLASS, size_dip, placement, topmost)
    }

    fn new_window_as(
        class: PCWSTR,
        size_dip: (f32, f32),
        placement: Placement,
        topmost: bool,
    ) -> Result<Self> {
        unsafe {
            let instance = GetModuleHandleW(None)?;
            if !CLASS_REGISTERED.swap(true, Ordering::Relaxed) {
                TASKBAR_CREATED.store(
                    RegisterWindowMessageW(w!("TaskbarCreated")),
                    Ordering::Relaxed,
                );
                for name in [WIDGET_CLASS, OBS_CLASS] {
                    RegisterClassW(&WNDCLASSW {
                        lpfnWndProc: Some(window_proc),
                        hInstance: instance.into(),
                        lpszClassName: name,
                        hCursor: LoadCursorW(None, IDC_ARROW).unwrap_or_default(),
                        ..Default::default()
                    });
                }
            }
            let mut ex = WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE | WS_EX_NOREDIRECTIONBITMAP;
            if topmost {
                ex |= WS_EX_TOPMOST;
            }
            let hwnd = CreateWindowExW(
                ex,
                class,
                w!("Sonivitra"),
                WS_POPUP,
                0,
                0,
                1,
                1,
                None,
                None,
                Some(instance.into()),
                None,
            )?;
            Ok(Self {
                hwnd,
                size_dip,
                placement,
                visible: false,
                drag: None,
                taskbar: None,
                region: None,
                margin_dip: 0.0,
                body: Vec::new(),
                through_user: false,
                fade: 1.0,
                through_now: false,
                top_user: false,
                top_peek: false,
                top_app: false,
                fixed: None,
                snap_body: None,
                offscreen: false,
            })
        }
    }

    pub fn monitor(&self) -> MonitorInfo {
        if let Some(t) = &self.taskbar {
            let r = t.bar.map(|b| b.rect).unwrap_or_default();
            if let Some(m) = monitor::at_point((r.left + r.right) / 2, (r.top + r.bottom) / 2) {
                return m;
            }
        }
        monitor::by_device_or_primary(self.placement.monitor.as_deref())
    }

    /// Monitor em que a janela está agora.
    pub fn monitor_handle(&self) -> windows::Win32::Graphics::Gdi::HMONITOR {
        use windows::Win32::Graphics::Gdi::{MONITOR_DEFAULTTONEAREST, MonitorFromWindow};
        unsafe { MonitorFromWindow(self.hwnd, MONITOR_DEFAULTTONEAREST) }
    }

    /// Posição desejada em pixels físicos.
    pub fn target_rect(&self) -> RECT {
        if let Some(r) = self.fixed {
            return r;
        }
        if let Some(t) = &self.taskbar {
            let r = t.spot.unwrap_or(RECT {
                left: 0,
                top: 0,
                right: 1,
                bottom: 1,
            });
            return RECT {
                left: r.left + t.offset.0,
                top: r.top + t.offset.1,
                right: r.right + t.offset.0,
                bottom: r.bottom + t.offset.1,
            };
        }
        let p = &self.placement;
        let m = self.monitor();
        let r = monitor::anchored(&m, self.size_dip, p.anchor, p.offset_dip);
        let e = self.margin_px(&m);
        RECT {
            left: r.left - e,
            top: r.top - e,
            right: r.right + e,
            bottom: r.bottom + e,
        }
    }

    fn margin_px(&self, m: &MonitorInfo) -> i32 {
        (self.margin_dip * m.dpi as f32 / 96.0).round() as i32
    }

    /// Nova margem em volta do widget, em DIP.
    pub fn set_margin_dip(&mut self, margin: f32) {
        if margin != self.margin_dip {
            self.margin_dip = margin;
            if let Ok(mut list) = DESKTOP.lock()
                && let Some(e) = list.iter_mut().find(|e| e.0 == self.hwnd.0 as isize)
            {
                e.1 = margin;
            }
            self.region = None;
            self.apply(Changes {
                layout: true,
                ..Default::default()
            });
        }
    }

    fn attach(&self) -> Result<()> {
        let layout = desktop::discover()?;
        desktop::attach(
            self.hwnd,
            Strategy::OwnedBottom,
            &layout,
            self.target_rect(),
        )?;
        if self.on_top() {
            desktop::set_owned(self.hwnd, false);
            raise(self.hwnd);
        }
        // `attach` exibe a janela; quem decide é `set_visible`.
        if !self.visible {
            unsafe {
                let _ = ShowWindow(self.hwnd, SW_HIDE);
            }
        }
        Ok(())
    }

    /// Fundo desfocado (acrílico do compositor) atrás do conteúdo, com os
    /// cantos arredondados pelo Windows; `false` volta ao fundo transparente.
    pub fn set_blur(&self, on: bool) {
        use windows::Win32::Graphics::Dwm::{
            DWMWA_WINDOW_CORNER_PREFERENCE, DWMWCP_DONOTROUND, DWMWCP_ROUND, DwmSetWindowAttribute,
        };
        #[repr(C)]
        struct Accent {
            state: u32,
            flags: u32,
            /// ABGR do tom; quase transparente: o tom quem desenha é o widget.
            gradient: u32,
            animation: u32,
        }
        #[repr(C)]
        struct Data {
            attribute: u32,
            data: *mut Accent,
            size: usize,
        }
        // `SetWindowCompositionAttribute` não tem cabeçalho público, mas é o
        // único caminho para acrílico numa janela que nunca fica ativa (o
        // fundo do sistema, DWMWA_SYSTEMBACKDROP_TYPE, apaga-se sem foco).
        type SetWca = unsafe extern "system" fn(HWND, *mut Data) -> i32;
        const WCA_ACCENT_POLICY: u32 = 19;
        const ACCENT_DISABLED: u32 = 0;
        const ACCENT_ENABLE_ACRYLICBLURBEHIND: u32 = 4;
        unsafe {
            let Ok(user32) = GetModuleHandleW(w!("user32.dll")) else {
                return;
            };
            let Some(f) = windows::Win32::System::LibraryLoader::GetProcAddress(
                user32,
                windows::core::s!("SetWindowCompositionAttribute"),
            ) else {
                return;
            };
            let set: SetWca = std::mem::transmute(f);
            let mut accent = Accent {
                state: if on {
                    ACCENT_ENABLE_ACRYLICBLURBEHIND
                } else {
                    ACCENT_DISABLED
                },
                flags: 0,
                gradient: 0x0100_0000,
                animation: 0,
            };
            let mut data = Data {
                attribute: WCA_ACCENT_POLICY,
                data: &mut accent,
                size: size_of::<Accent>(),
            };
            set(self.hwnd, &mut data);
            let corner = if on { DWMWCP_ROUND } else { DWMWCP_DONOTROUND };
            let _ = DwmSetWindowAttribute(
                self.hwnd,
                DWMWA_WINDOW_CORNER_PREFERENCE,
                (&raw const corner).cast(),
                size_of_val(&corner) as u32,
            );
        }
    }

    /// Só a parte dentro do formato recebe cliques; o resto passa para o que
    /// estiver atrás. `shape` é o formato do fundo (ver
    /// [`sonivitra_widgets::modules::shapes::outline`]) num desenho de `size` DIP.
    /// `margin` é a margem em volta, nas mesmas unidades de `size`.
    pub fn set_shape(&mut self, shape: &str, size: (f32, f32), radius: f32, margin: f32) {
        use windows::Win32::Graphics::Gdi::{CreatePolygonRgn, SetWindowRgn, WINDING};
        let mut r = RECT::default();
        unsafe {
            let _ = windows::Win32::UI::WindowsAndMessaging::GetClientRect(self.hwnd, &mut r);
        }
        let (cw, ch) = (r.right - r.left, r.bottom - r.top);
        let key = (shape.to_string(), cw, ch, (margin * 10.0) as i32);
        if margin > 0.0 {
            // Região cortaria os efeitos: os cliques seguem o cursor.
            if self.region.as_ref() != Some(&key) {
                let poly =
                    sonivitra_widgets::modules::shapes::outline(shape, size.0, size.1, radius)
                        .unwrap_or_else(|| {
                            sonivitra_widgets::modules::shapes::rounded_outline(
                                size.0, size.1, radius,
                            )
                        });
                let (sx, sy) = (
                    cw as f32 / (size.0 + 2.0 * margin),
                    ch as f32 / (size.1 + 2.0 * margin),
                );
                self.body = poly
                    .iter()
                    .map(|&(x, y)| ((x + margin) * sx, (y + margin) * sy))
                    .collect();
                unsafe {
                    windows::Win32::Graphics::Gdi::SetWindowRgn(self.hwnd, None, true);
                }
                self.region = Some(key);
            }
            return;
        }
        self.body.clear();
        if self.through_now {
            self.through_now = false;
            self.apply_through(self.through_user);
        }
        if self.region.as_ref() == Some(&key) || cw <= 0 || ch <= 0 {
            return;
        }
        // Com margem, até o retângulo de sempre precisa de região: fora do
        // widget os cliques passam.
        let points = sonivitra_widgets::modules::shapes::outline(shape, size.0, size.1, radius)
            .or_else(|| {
                (margin > 0.0).then(|| {
                    sonivitra_widgets::modules::shapes::rounded_outline(size.0, size.1, radius)
                })
            });
        unsafe {
            match points {
                Some(p) => {
                    let (sx, sy) = (
                        cw as f32 / (size.0 + 2.0 * margin),
                        ch as f32 / (size.1 + 2.0 * margin),
                    );
                    let (mx, my) = (cw as f32 / 2.0, ch as f32 / 2.0);
                    // Um pixel a mais para fora: a borda suave não é cortada.
                    let pts: Vec<POINT> = p
                        .iter()
                        .map(|&(x, y)| {
                            let (x, y) = ((x + margin) * sx, (y + margin) * sy);
                            let (dx, dy) = (x - mx, y - my);
                            let len = (dx * dx + dy * dy).sqrt().max(1.0);
                            POINT {
                                x: (x + dx / len * 1.5).round() as i32,
                                y: (y + dy / len * 1.5).round() as i32,
                            }
                        })
                        .collect();
                    let rgn = CreatePolygonRgn(&pts, WINDING);
                    // A janela fica dona da região.
                    SetWindowRgn(self.hwnd, Some(rgn), true);
                }
                None => {
                    SetWindowRgn(self.hwnd, None, true);
                }
            }
        }
        self.region = Some(key);
    }

    /// Novo tamanho em DIP (ex.: o tamanho do texto do Windows mudou).
    pub fn set_size_dip(&mut self, size_dip: (f32, f32)) {
        self.size_dip = size_dip;
        self.apply(Changes {
            layout: true,
            ..Default::default()
        });
    }

    /// Outro monitor, âncora ou distância (escolhidos na central).
    pub fn set_placement(&mut self, placement: Placement) {
        if self.drag.is_none() && placement != self.placement {
            self.placement = placement;
            self.apply(Changes {
                layout: true,
                ..Default::default()
            });
        }
    }

    /// Reage a mudanças de tela e ao reinício do Explorer ([`take_changes`]).
    pub fn apply(&self, changes: Changes) {
        if changes.shell_restarted && self.fixed.is_some() && !self.offscreen && !self.on_top() {
            // A ilha atrás das janelas é presa à área de trabalho.
            self.sink();
        }
        if self.taskbar.is_some() || self.fixed.is_some() {
            // Quem posiciona é o laço principal, com a leitura da barra.
            return;
        }
        if changes.shell_restarted {
            let _ = self.attach();
        } else if changes.layout {
            let r = self.target_rect();
            unsafe {
                let _ = SetWindowPos(
                    self.hwnd,
                    None,
                    r.left,
                    r.top,
                    r.right - r.left,
                    r.bottom - r.top,
                    SWP_NOZORDER | SWP_NOACTIVATE,
                );
            }
        }
    }

    /// Cursor enquanto o mouse está sobre esta janela.
    pub fn set_cursor(&self, kind: Cursor) {
        CURSOR_HWND.store(self.hwnd.0 as isize, Ordering::Relaxed);
        CURSOR_KIND.store(kind as u8, Ordering::Relaxed);
        // Só com o mouse mesmo sobre ela: fora daí (a saída do mouse, a janela
        // deixando os cliques passarem) o cursor é do programa que está
        // atrás, e um jogo que o escondeu o via aparecer.
        let ours = !passing(self.hwnd) && cursor_inside(self.hwnd) && !cursor_hidden();
        if let Some(c) = load_cursor(kind as u8).filter(|_| ours) {
            unsafe {
                SetCursor(Some(c));
            }
        }
    }

    /// Começa a arrastar a janela a partir da posição atual do cursor.
    pub fn begin_drag(&mut self) {
        unsafe {
            let mut window = RECT::default();
            let (ok, cursor) = cursor_pos();
            if ok && GetWindowRect(self.hwnd, &mut window).is_ok() {
                self.drag = Some(Drag { cursor, window });
            }
        }
    }

    pub fn is_dragging(&self) -> bool {
        self.drag.is_some()
    }

    /// Acompanha o cursor durante o arraste. Com o ímã ligado, o widget
    /// encaixa na grade e prende nas bordas da tela e dos outros widgets.
    pub fn drag_to_cursor(&self) {
        let Some(d) = self.drag else { return };
        unsafe {
            let (ok, p) = cursor_pos();
            if ok {
                let mut x = d.window.left + p.x - d.cursor.x;
                let mut y = d.window.top + p.y - d.cursor.y;
                if SNAP.load(Ordering::Relaxed) {
                    (x, y) = self.snapped(x, y, &d.window);
                }
                let _ = SetWindowPos(
                    self.hwnd,
                    None,
                    x,
                    y,
                    0,
                    0,
                    SWP_NOSIZE | SWP_NOZORDER | SWP_NOACTIVATE,
                );
            }
        }
    }

    /// Posição da janela `(x, y)` presa à grade e às bordas próximas.
    fn snapped(&self, x: i32, y: i32, window: &RECT) -> (i32, i32) {
        let (w, h) = (window.right - window.left, window.bottom - window.top);
        let e = self.margin_px(&self.monitor());
        // O widget em si, sem a margem dos efeitos.
        let body = |x: i32, y: i32| match self.snap_body {
            Some(b) => (x + b.left, y + b.top, x + b.right, y + b.bottom),
            None => (x + e, y + e, x + w - e, y + h - e),
        };
        let (l, t, r, b) = body(x, y);
        let Some(m) = monitor::at_point((l + r) / 2, (t + b) / 2) else {
            return (x, y);
        };
        let k = m.scale();
        let grid = (GRID_DIP * k).round().max(1.0) as i32;
        let reach = (SNAP_DIP * k).round() as i32;
        let work = m.work;
        // Bordas onde prender: as da área útil e as dos outros widgets
        // (encostado ou alinhado).
        let mut xs = vec![work.left, work.right];
        let mut ys = vec![work.top, work.bottom];
        let others = DESKTOP.lock().map(|l| l.clone()).unwrap_or_default();
        for (h, margin) in others {
            if h == self.hwnd.0 as isize {
                continue;
            }
            let mut o = RECT::default();
            if unsafe { GetWindowRect(HWND(h as *mut _), &mut o) }.is_err() {
                continue;
            }
            let oe = (margin * k).round() as i32;
            xs.extend([o.left + oe, o.right - oe]);
            ys.extend([o.top + oe, o.bottom - oe]);
        }
        let near = |a: i32, b: i32, lines: &[i32]| -> Option<i32> {
            // Deslocamento que encosta a borda `a` ou `b` na linha mais perto.
            lines
                .iter()
                .flat_map(|&c| [c - a, c - b])
                .filter(|d| d.abs() <= reach)
                .min_by_key(|d| d.abs())
        };
        let to_grid = |v: i32, origin: i32| {
            origin + ((v - origin) as f32 / grid as f32).round() as i32 * grid
        };
        let dx = near(l, r, &xs).unwrap_or_else(|| to_grid(l, work.left) - l);
        let dy = near(t, b, &ys).unwrap_or_else(|| to_grid(t, work.top) - t);
        (x + dx, y + dy)
    }

    /// Termina o arraste e devolve a nova posição (âncora mais próxima, no
    /// monitor em que o widget ficou), ou `None` se ele não saiu do lugar.
    pub fn end_drag(&mut self) -> Option<Placement> {
        let d = self.drag.take()?;
        let mut r = RECT::default();
        unsafe { GetWindowRect(self.hwnd, &mut r).ok()? };
        if (r.left, r.top) == (d.window.left, d.window.top) {
            return None;
        }
        // A posição guardada é a do widget, sem a margem dos efeitos.
        let e = self.margin_px(&self.monitor());
        let r = RECT {
            left: r.left + e,
            top: r.top + e,
            right: r.right - e,
            bottom: r.bottom - e,
        };
        let m = monitor::at_point((r.left + r.right) / 2, (r.top + r.bottom) / 2)?;
        let (anchor, offset_dip) = monitor::placement_of(&m, r);
        self.placement = Placement {
            monitor: (!m.primary).then(|| m.device.clone()),
            anchor,
            offset_dip,
        };
        // Ajuste fino (arredondamento, DPI de outro monitor).
        self.apply(Changes {
            layout: true,
            ..Default::default()
        });
        Some(self.placement.clone())
    }

    /// Fica por cima das outras janelas agora?
    pub fn on_top(&self) -> bool {
        self.top_user || self.top_peek || self.top_app
    }

    /// Sempre por cima das outras janelas (escolha do usuário).
    pub fn set_on_top(&mut self, on: bool) {
        let was = self.on_top();
        self.top_user = on;
        self.restack(was);
    }

    /// Por cima de tudo por um tempo (atalho "mostrar").
    pub fn set_peek(&mut self, on: bool) {
        let was = self.on_top();
        self.top_peek = on;
        self.restack(was);
    }

    /// Por cima enquanto um aplicativo da lista branca está em uso.
    pub fn set_app_top(&mut self, on: bool) {
        let was = self.on_top();
        self.top_app = on;
        self.restack(was);
    }

    /// Passa para cima de tudo ou volta para o fundo, se mudou.
    fn restack(&mut self, was: bool) {
        let now = self.on_top();
        if self.taskbar.is_some() || now == was {
            return;
        }
        if let Ok(mut list) = OVERLAYS.lock() {
            list.retain(|&h| h != self.hwnd.0 as isize);
        }
        if now {
            watch_foreground(self.hwnd);
        }
        if now {
            // A janela do OBS não é presa à área de trabalho.
            if !self.offscreen {
                desktop::set_owned(self.hwnd, false);
            }
            raise(self.hwnd);
        } else {
            self.sink();
        }
    }

    /// Perde o "sempre no topo" e volta para trás das janelas, presa à área
    /// de trabalho.
    fn sink(&self) {
        unsafe {
            let _ = SetWindowPos(
                self.hwnd,
                Some(HWND_BOTTOM),
                0,
                0,
                0,
                0,
                SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE,
            );
        }
        if !self.offscreen {
            desktop::set_owned(self.hwnd, true);
        }
    }

    /// Volta para cima das outras "sempre no topo" (um jogo que se pôs por
    /// cima ao entrar).
    pub fn lift(&self) {
        if self.shown() && self.on_top() {
            raise(self.hwnd);
        }
    }

    /// Cliques atravessam o widget até a área de trabalho (sem botões nem arraste).
    pub fn set_click_through(&mut self, on: bool) {
        self.through_user = on;
        self.apply_through(on || self.through_now);
    }

    /// Com margem para os efeitos: cliques atravessam enquanto o cursor está
    /// na margem, fora do widget. Chamado de tempos em tempos.
    pub fn track_margin(&mut self) {
        if self.body.is_empty() {
            return;
        }
        let mut p = POINT::default();
        let mut r = RECT::default();
        let outside = unsafe {
            GetCursorPos(&mut p).is_ok()
                && GetWindowRect(self.hwnd, &mut r).is_ok()
                && p.x >= r.left
                && p.x < r.right
                && p.y >= r.top
                && p.y < r.bottom
                && !inside(&self.body, ((p.x - r.left) as f32, (p.y - r.top) as f32))
        };
        if outside != self.through_now {
            self.through_now = outside;
            self.apply_through(self.through_user || outside);
        }
    }

    /// Opacidade da janela inteira, com o desfoque que o Windows põe atrás.
    pub fn set_fade(&mut self, fade: f32) {
        if self.fade != fade {
            self.fade = fade;
            self.apply_through(self.through_user || self.through_now);
        }
    }

    fn apply_through(&self, on: bool) {
        unsafe {
            let style = GetWindowLongPtrW(self.hwnd, GWL_EXSTYLE);
            let flags = (WS_EX_LAYERED.0 | WS_EX_TRANSPARENT.0) as isize;
            let mut style = if on { style | flags } else { style & !flags };
            let layered = on || self.fade < 1.0;
            if layered {
                style |= WS_EX_LAYERED.0 as isize;
            }
            SetWindowLongPtrW(self.hwnd, GWL_EXSTYLE, style);
            if layered {
                let alpha = (self.fade * 255.0).round() as u8;
                // Janela em camadas precisa de opacidade definida para continuar visível.
                let _ = SetLayeredWindowAttributes(self.hwnd, COLORREF(0), alpha, LWA_ALPHA);
            }
        }
    }

    pub fn set_visible(&mut self, visible: bool) {
        if self.visible != visible {
            self.visible = visible;
            self.show();
        }
    }

    /// Visível de fato: o widget quer aparecer e, na barra, tem lugar e a
    /// barra está à mostra.
    pub fn shown(&self) -> bool {
        self.visible
            && self
                .taskbar
                .is_none_or(|t| t.spot.is_some() && t.bar_shown && !t.covered)
    }

    fn show(&self) {
        unsafe {
            if self.shown() {
                let r = self.target_rect();
                let top = (self.taskbar.is_some() || self.on_top()).then_some(HWND_TOPMOST);
                let _ = SetWindowPos(
                    self.hwnd,
                    top,
                    r.left,
                    r.top,
                    r.right - r.left,
                    r.bottom - r.top,
                    SWP_NOACTIVATE
                        | if top.is_none() {
                            SWP_NOZORDER
                        } else {
                            Default::default()
                        },
                );
                let _ = ShowWindow(self.hwnd, SW_SHOWNOACTIVATE);
            } else {
                let _ = ShowWindow(self.hwnd, SW_HIDE);
            }
        }
    }

    /// Tela cheia no monitor da barra: some, como a própria barra do Windows.
    pub fn set_covered(&mut self, covered: bool) {
        let Some(t) = &mut self.taskbar else { return };
        if t.covered != covered {
            t.covered = covered;
            self.show();
        }
    }

    /// Na barra: tem lugar, e ela está à mostra.
    pub fn has_spot(&self) -> bool {
        self.taskbar
            .is_some_and(|t| t.spot.is_some() && t.bar_shown && !t.covered)
    }

    /// Novo lugar na barra (`None` = sem espaço: oculto).
    pub fn set_spot(&mut self, spot: Option<RECT>, bar: Option<Taskbar>) {
        let Some(t) = &mut self.taskbar else { return };
        t.spot = spot;
        t.bar = bar;
        self.track_taskbar(true);
    }

    /// Acompanha a barra deslizando ("ocultar automaticamente") e mantém o
    /// widget acima dela (clicar na barra a traz para a frente).
    pub fn track_taskbar(&mut self, force: bool) {
        let Some(t) = &mut self.taskbar else { return };
        let (offset, shown) = match t.bar {
            Some(bar) => {
                let now = taskbar::current_rect(&bar);
                (
                    (now.left - bar.rect.left, now.top - bar.rect.top),
                    taskbar::shown_fraction(&bar, now) > 0.05,
                )
            }
            None => ((0, 0), false),
        };
        let moved = offset != t.offset || shown != t.bar_shown;
        t.offset = offset;
        t.bar_shown = shown;
        let bar_hwnd = t.bar.map(|b| b.hwnd);
        if force || moved {
            self.show();
        } else if self.shown() && !bar_hwnd.is_some_and(|b| above(self.hwnd, b)) {
            // Só quando a barra passou por cima: reordenar a janela sob o
            // cursor faz o Windows avisar que o mouse saiu, e o destaque dos
            // botões piscava.
            log_mouse(format_args!("barra por cima: volta para o topo"));
            unsafe {
                let _ = SetWindowPos(
                    self.hwnd,
                    Some(HWND_TOPMOST),
                    0,
                    0,
                    0,
                    0,
                    SWP_NOACTIVATE | SWP_NOMOVE | SWP_NOSIZE,
                );
            }
        }
    }
}

impl Drop for Host {
    fn drop(&mut self) {
        if let Ok(mut list) = OVERLAYS.lock() {
            list.retain(|&h| h != self.hwnd.0 as isize);
        }
        if let Ok(mut list) = DESKTOP.lock() {
            list.retain(|e| e.0 != self.hwnd.0 as isize);
        }
        unsafe {
            let _ = windows::Win32::UI::WindowsAndMessaging::DestroyWindow(self.hwnd);
        }
    }
}

/// Ímã ao arrastar: grade de [`GRID_DIP`] e bordas a até [`SNAP_DIP`].
pub static SNAP: AtomicBool = AtomicBool::new(true);
const GRID_DIP: f32 = 16.0;
const SNAP_DIP: f32 = 12.0;
/// Widgets da área de trabalho (janela e margem dos efeitos, em DIP), para
/// prender um no outro ao arrastar.
static DESKTOP: std::sync::Mutex<Vec<(isize, f32)>> = std::sync::Mutex::new(Vec::new());

/// Janelas na barra de tarefas, para voltarem por cima dela na hora.
static OVERLAYS: std::sync::Mutex<Vec<isize>> = std::sync::Mutex::new(Vec::new());

/// A janela fica por cima das outras (barra de tarefas ou "sempre por cima")?
fn pinned(hwnd: HWND) -> bool {
    OVERLAYS
        .lock()
        .is_ok_and(|l| l.contains(&(hwnd.0 as isize)))
}

/// Ao clicar na barra, ela vira a janela ativa e passa por cima de tudo que
/// é "sempre no topo", inclusive dos widgets: sem esperar a próxima
/// verificação, eles voltam para cima assim que o Windows avisa da troca.
fn watch_foreground(hwnd: HWND) {
    use windows::Win32::UI::Accessibility::SetWinEventHook;
    use windows::Win32::UI::WindowsAndMessaging::{EVENT_SYSTEM_FOREGROUND, WINEVENT_OUTOFCONTEXT};
    static HOOKED: AtomicBool = AtomicBool::new(false);
    if let Ok(mut list) = OVERLAYS.lock() {
        list.push(hwnd.0 as isize);
    }
    if !HOOKED.swap(true, Ordering::Relaxed) {
        unsafe {
            SetWinEventHook(
                EVENT_SYSTEM_FOREGROUND,
                EVENT_SYSTEM_FOREGROUND,
                None,
                Some(on_foreground),
                0,
                0,
                WINEVENT_OUTOFCONTEXT,
            );
        }
    }
}

unsafe extern "system" fn on_foreground(
    _hook: windows::Win32::UI::Accessibility::HWINEVENTHOOK,
    _event: u32,
    _hwnd: HWND,
    _object: i32,
    _child: i32,
    _thread: u32,
    _time: u32,
) {
    use windows::Win32::UI::WindowsAndMessaging::IsWindowVisible;
    log_mouse(format_args!(
        "janela ativa mudou: widgets da barra voltam ao topo"
    ));
    let list = OVERLAYS.lock().map(|l| l.clone()).unwrap_or_default();
    for h in list {
        let h = HWND(h as *mut _);
        if unsafe { IsWindowVisible(h) }.as_bool() {
            raise(h);
        }
    }
}

/// O ponto está dentro do polígono (regra par-ímpar)?
fn inside(poly: &[(f32, f32)], (x, y): (f32, f32)) -> bool {
    let mut is_in = false;
    let mut j = poly.len().saturating_sub(1);
    for i in 0..poly.len() {
        let (xi, yi) = poly[i];
        let (xj, yj) = poly[j];
        if (yi > y) != (yj > y) && x < (xj - xi) * (y - yi) / (yj - yi) + xi {
            is_in = !is_in;
        }
        j = i;
    }
    is_in
}

/// `hwnd` está acima de `other` na ordem Z?
fn above(hwnd: HWND, other: HWND) -> bool {
    use windows::Win32::UI::WindowsAndMessaging::{GW_HWNDNEXT, GetWindow};
    let mut h = hwnd;
    // As janelas "sempre no topo" vêm primeiro; a barra fica perto (mas pode
    // haver muitas dicas de ferramenta ocultas no caminho).
    for _ in 0..10_000 {
        match unsafe { GetWindow(h, GW_HWNDNEXT) } {
            Ok(next) if next == other => return true,
            Ok(next) if !next.is_invalid() => h = next,
            _ => return false,
        }
    }
    false
}

/// O cursor está sobre esta janela (e não sobre outra por cima dela)?
/// Temporizador que confere se o mouse saiu de fato (widget da barra).
const LEAVE_TIMER: usize = 1;

fn track_leave(hwnd: HWND) {
    unsafe {
        let _ = TrackMouseEvent(&mut TRACKMOUSEEVENT {
            cbSize: size_of::<TRACKMOUSEEVENT>() as u32,
            dwFlags: TME_LEAVE,
            hwndTrack: hwnd,
            dwHoverTime: 0,
        });
    }
}

/// Põe a janela "sempre no topo" acima das outras, sem mexer no resto.
fn raise(hwnd: HWND) {
    unsafe {
        let _ = SetWindowPos(
            hwnd,
            Some(HWND_TOPMOST),
            0,
            0,
            0,
            0,
            SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE,
        );
    }
}

/// O cursor está no retângulo da janela, coberta ou não?
fn cursor_in_rect(hwnd: HWND) -> bool {
    let mut p = POINT::default();
    let mut r = RECT::default();
    unsafe {
        GetCursorPos(&mut p).is_ok()
            && GetWindowRect(hwnd, &mut r).is_ok()
            && p.x >= r.left
            && p.x < r.right
            && p.y >= r.top
            && p.y < r.bottom
    }
}

/// Os cliques atravessam a janela agora?
fn passing(hwnd: HWND) -> bool {
    unsafe { GetWindowLongPtrW(hwnd, GWL_EXSTYLE) & WS_EX_TRANSPARENT.0 as isize != 0 }
}

fn cursor_inside(hwnd: HWND) -> bool {
    use windows::Win32::UI::WindowsAndMessaging::WindowFromPoint;
    unsafe {
        let mut p = POINT::default();
        GetCursorPos(&mut p).is_ok() && WindowFromPoint(p) == hwnd
    }
}

unsafe extern "system" fn window_proc(hwnd: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    unsafe {
        match msg {
            // Mantém no fundo da ordem Z: atrás de todas as janelas comuns.
            WM_WINDOWPOSCHANGING => {
                let pos = &mut *(lp.0 as *mut WINDOWPOS);
                // Na barra de tarefas e com "sempre por cima", o contrário.
                let topmost = GetWindowLongPtrW(hwnd, GWL_EXSTYLE) & WS_EX_TOPMOST.0 as isize != 0
                    || pinned(hwnd);
                if !topmost && pos.flags & SWP_NOZORDER == Default::default() {
                    pos.hwndInsertAfter = HWND_BOTTOM;
                }
                LRESULT(0)
            }
            WM_DPICHANGED | WM_DISPLAYCHANGE => {
                LAYOUT_CHANGED.store(true, Ordering::Relaxed);
                LRESULT(0)
            }
            WM_SETTINGCHANGE if wp.0 as u32 == SPI_SETWORKAREA.0 => {
                LAYOUT_CHANGED.store(true, Ordering::Relaxed);
                LRESULT(0)
            }
            // Clicar não ativa a janela nem a traz para a frente.
            WM_MOUSEACTIVATE => LRESULT(MA_NOACTIVATE as isize),
            WM_MOUSEMOVE => {
                let _ = TrackMouseEvent(&mut TRACKMOUSEEVENT {
                    cbSize: size_of::<TRACKMOUSEEVENT>() as u32,
                    dwFlags: TME_LEAVE,
                    hwndTrack: hwnd,
                    dwHoverTime: 0,
                });
                let _ = KillTimer(Some(hwnd), LEAVE_TIMER);
                let (x, y) = mouse_point(lp);
                push_mouse(hwnd, Mouse::Move(x, y));
                LRESULT(0)
            }
            WM_MOUSELEAVE => {
                // Aviso falso (a janela mudou de lugar na ordem Z com o mouse
                // em cima): continua acompanhando em vez de apagar o destaque.
                let inside = cursor_inside(hwnd);
                let topmost = GetWindowLongPtrW(hwnd, GWL_EXSTYLE) & WS_EX_TOPMOST.0 as isize != 0;
                log_mouse(format_args!("WM_MOUSELEAVE, cursor dentro: {inside}"));
                if passing(hwnd) {
                    // Deixando os cliques passarem (a ilha recolhida, por
                    // exemplo), a saída é de verdade: sem isso, a janela se
                    // punha por cima de novo a cada instante enquanto o
                    // mouse estivesse no retângulo dela.
                    let _ = KillTimer(Some(hwnd), LEAVE_TIMER);
                    push_mouse(hwnd, Mouse::Leave);
                } else if inside {
                    track_leave(hwnd);
                } else if topmost && cursor_in_rect(hwnd) {
                    // Na barra de tarefas: o Explorer pôs a barra por cima por um
                    // instante. O mouse continua sobre o widget; ele volta para
                    // cima e confere de novo daqui a pouco.
                    log_mouse(format_args!("barra cobriu o widget sob o mouse"));
                    raise(hwnd);
                    SetTimer(Some(hwnd), LEAVE_TIMER, 80, None);
                } else {
                    push_mouse(hwnd, Mouse::Leave);
                }
                LRESULT(0)
            }
            WM_TIMER if wp.0 == LEAVE_TIMER => {
                if passing(hwnd) {
                    let _ = KillTimer(Some(hwnd), LEAVE_TIMER);
                    push_mouse(hwnd, Mouse::Leave);
                } else if cursor_inside(hwnd) {
                    let _ = KillTimer(Some(hwnd), LEAVE_TIMER);
                    track_leave(hwnd);
                } else if cursor_in_rect(hwnd) {
                    raise(hwnd);
                } else {
                    let _ = KillTimer(Some(hwnd), LEAVE_TIMER);
                    push_mouse(hwnd, Mouse::Leave);
                }
                LRESULT(0)
            }
            WM_LBUTTONDOWN => {
                SetCapture(hwnd);
                let (x, y) = mouse_point(lp);
                push_mouse(hwnd, Mouse::Down(x, y));
                LRESULT(0)
            }
            WM_LBUTTONUP => {
                let _ = ReleaseCapture();
                let (x, y) = mouse_point(lp);
                push_mouse(hwnd, Mouse::Up(x, y));
                LRESULT(0)
            }
            WM_MOUSEWHEEL => {
                let delta = ((wp.0 >> 16) & 0xFFFF) as u16 as i16;
                push_mouse(hwnd, Mouse::Wheel(delta as f32 / 120.0));
                LRESULT(0)
            }
            WM_SETCURSOR
                if (lp.0 & 0xFFFF) as u32 == HTCLIENT
                    && CURSOR_HWND.load(Ordering::Relaxed) == hwnd.0 as isize =>
            {
                if !cursor_hidden()
                    && let Some(c) = load_cursor(CURSOR_KIND.load(Ordering::Relaxed))
                {
                    SetCursor(Some(c));
                }
                LRESULT(1)
            }
            _ if msg != 0 && msg == TASKBAR_CREATED.load(Ordering::Relaxed) => {
                SHELL_RESTARTED.store(true, Ordering::Relaxed);
                LRESULT(0)
            }
            _ => DefWindowProcW(hwnd, msg, wp, lp),
        }
    }
}

/// Posição do cursor na tela. Nas compilações de desenvolvimento, um arquivo
/// com "x,y" em `SONIVITRA_TEST_CURSOR` toma o lugar do mouse (para testar a
/// ilha sem mexer no mouse de verdade).
pub fn cursor_pos() -> (bool, windows::Win32::Foundation::POINT) {
    let mut p = windows::Win32::Foundation::POINT::default();
    #[cfg(debug_assertions)]
    if let Ok(path) = std::env::var("SONIVITRA_TEST_CURSOR") {
        let text = std::fs::read_to_string(path).unwrap_or_default();
        let mut it = text.trim().split(',').filter_map(|v| v.trim().parse().ok());
        if let (Some(x), Some(y)) = (it.next(), it.next()) {
            p.x = x;
            p.y = y;
            return (true, p);
        }
    }
    let ok = unsafe { GetCursorPos(&mut p).is_ok() };
    (ok && !cursor_hidden(), p)
}

/// O programa em uso escondeu o cursor (um jogo olhando com o mouse, um
/// vídeo)? Escondido pelo toque na tela não conta: o dedo ainda usa a ilha.
pub fn cursor_hidden() -> bool {
    use windows::Win32::UI::WindowsAndMessaging::{CURSORINFO, GetCursorInfo};
    let mut info = CURSORINFO {
        cbSize: size_of::<CURSORINFO>() as u32,
        ..Default::default()
    };
    unsafe { GetCursorInfo(&mut info).is_ok() && info.flags.0 == 0 }
}

/// O programa em uso prende o mouse numa parte da tela (jogos em janela)?
pub fn cursor_confined() -> bool {
    use windows::Win32::UI::WindowsAndMessaging::{GetClipCursor, SM_CYVIRTUALSCREEN};
    let mut r = RECT::default();
    unsafe {
        GetClipCursor(&mut r).is_ok()
            && (r.right - r.left < GetSystemMetrics(SM_CXVIRTUALSCREEN)
                || r.bottom - r.top < GetSystemMetrics(SM_CYVIRTUALSCREEN))
    }
}

/// Título da janela para o OBS: é por ele que o OBS a encontra na lista.
pub fn obs_title(name: &str) -> String {
    format!("Sonivitra OBS - {name}")
}
