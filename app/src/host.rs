//! Janela de um widget no desktop.
//!
//! Uma janela sem bordas, possuída pelo Progman e mantida no fundo da ordem Z:
//! fica atrás das janelas comuns, acima dos ícones e sobrevive ao `Win + D`.
//! O procedimento da janela só sinaliza o que mudou ([`take_changes`]); o laço
//! principal reage.

use std::cell::RefCell;
use std::sync::atomic::{AtomicBool, AtomicIsize, AtomicU32, Ordering};

use sonivitra_platform::desktop::{self, Strategy};
use sonivitra_platform::monitor::{self, Anchor, MonitorInfo};
use windows::Win32::Foundation::{HWND, LPARAM, LRESULT, RECT, WPARAM};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::UI::Input::KeyboardAndMouse::{
    ReleaseCapture, SetCapture, TME_LEAVE, TRACKMOUSEEVENT, TrackMouseEvent,
};
use windows::Win32::UI::WindowsAndMessaging::{
    CreateWindowExW, DefWindowProcW, HTCLIENT, HWND_BOTTOM, IDC_ARROW, IDC_HAND, LoadCursorW,
    MA_NOACTIVATE, RegisterClassW, RegisterWindowMessageW, SPI_SETWORKAREA, SW_HIDE,
    SW_SHOWNOACTIVATE, SWP_NOACTIVATE, SWP_NOZORDER, SetCursor, SetWindowPos, ShowWindow,
    WINDOWPOS, WM_DISPLAYCHANGE, WM_DPICHANGED, WM_LBUTTONDOWN, WM_LBUTTONUP, WM_MOUSEACTIVATE,
    WM_MOUSEMOVE, WM_SETCURSOR, WM_SETTINGCHANGE, WM_WINDOWPOSCHANGING, WNDCLASSW,
    WS_EX_NOACTIVATE, WS_EX_NOREDIRECTIONBITMAP, WS_EX_TOOLWINDOW, WS_POPUP,
};
use windows::core::{Result, w};

/// Pedido por `TrackMouseEvent` (definido em `UI::Controls`, que não usamos).
const WM_MOUSELEAVE: u32 = 0x02A3;

static TASKBAR_CREATED: AtomicU32 = AtomicU32::new(0);
static CLASS_REGISTERED: AtomicBool = AtomicBool::new(false);
/// Monitor, escala ou área de trabalho mudaram.
static LAYOUT_CHANGED: AtomicBool = AtomicBool::new(false);
/// O Explorer reiniciou: é preciso prender as janelas de novo.
static SHELL_RESTARTED: AtomicBool = AtomicBool::new(false);

/// Janela cujo cursor deve ser a mão (há um botão sob o mouse).
static HAND_CURSOR: AtomicIsize = AtomicIsize::new(0);

/// Mouse sobre uma janela de widget, em pixels físicos relativos à janela.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Mouse {
    Move(i32, i32),
    Leave,
    Down(i32, i32),
    Up(i32, i32),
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
#[derive(Debug, Clone)]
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
}

impl Host {
    pub fn create(size_dip: (f32, f32), placement: Placement) -> Result<Self> {
        unsafe {
            let instance = GetModuleHandleW(None)?;
            if !CLASS_REGISTERED.swap(true, Ordering::Relaxed) {
                TASKBAR_CREATED.store(
                    RegisterWindowMessageW(w!("TaskbarCreated")),
                    Ordering::Relaxed,
                );
                RegisterClassW(&WNDCLASSW {
                    lpfnWndProc: Some(window_proc),
                    hInstance: instance.into(),
                    lpszClassName: w!("SonivitraWidget"),
                    hCursor: LoadCursorW(None, IDC_ARROW).unwrap_or_default(),
                    ..Default::default()
                });
            }
            let hwnd = CreateWindowExW(
                WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE | WS_EX_NOREDIRECTIONBITMAP,
                w!("SonivitraWidget"),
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
            let host = Self {
                hwnd,
                size_dip,
                placement,
                visible: false,
            };
            host.attach()?;
            Ok(host)
        }
    }

    pub fn monitor(&self) -> MonitorInfo {
        monitor::by_device_or_primary(self.placement.monitor.as_deref())
    }

    /// Posição desejada em pixels físicos.
    pub fn target_rect(&self) -> RECT {
        let p = &self.placement;
        monitor::anchored(&self.monitor(), self.size_dip, p.anchor, p.offset_dip)
    }

    fn attach(&self) -> Result<()> {
        let layout = desktop::discover()?;
        desktop::attach(
            self.hwnd,
            Strategy::OwnedBottom,
            &layout,
            self.target_rect(),
        )?;
        // `attach` exibe a janela; quem decide é `set_visible`.
        if !self.visible {
            unsafe {
                let _ = ShowWindow(self.hwnd, SW_HIDE);
            }
        }
        Ok(())
    }

    /// Reage a mudanças de tela e ao reinício do Explorer ([`take_changes`]).
    pub fn apply(&self, changes: Changes) {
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

    /// Cursor de mão enquanto há um botão sob o mouse.
    pub fn set_hand_cursor(&self, hand: bool) {
        let me = self.hwnd.0 as isize;
        if hand {
            HAND_CURSOR.store(me, Ordering::Relaxed);
        } else {
            let _ = HAND_CURSOR.compare_exchange(me, 0, Ordering::Relaxed, Ordering::Relaxed);
        }
        unsafe {
            let cursor = if hand { IDC_HAND } else { IDC_ARROW };
            if let Ok(c) = LoadCursorW(None, cursor) {
                SetCursor(Some(c));
            }
        }
    }

    pub fn set_visible(&mut self, visible: bool) {
        if self.visible != visible {
            self.visible = visible;
            unsafe {
                let _ = ShowWindow(self.hwnd, if visible { SW_SHOWNOACTIVATE } else { SW_HIDE });
            }
        }
    }
}

unsafe extern "system" fn window_proc(hwnd: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    unsafe {
        match msg {
            // Mantém no fundo da ordem Z: atrás de todas as janelas comuns.
            WM_WINDOWPOSCHANGING => {
                let pos = &mut *(lp.0 as *mut WINDOWPOS);
                if pos.flags & SWP_NOZORDER == Default::default() {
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
                let (x, y) = mouse_point(lp);
                push_mouse(hwnd, Mouse::Move(x, y));
                LRESULT(0)
            }
            WM_MOUSELEAVE => {
                push_mouse(hwnd, Mouse::Leave);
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
            WM_SETCURSOR
                if (lp.0 & 0xFFFF) as u32 == HTCLIENT
                    && HAND_CURSOR.load(Ordering::Relaxed) == hwnd.0 as isize =>
            {
                if let Ok(c) = LoadCursorW(None, IDC_HAND) {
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
