//! Janela de um widget no desktop.
//!
//! Uma janela sem bordas, possuída pelo Progman e mantida no fundo da ordem Z:
//! fica atrás das janelas comuns, acima dos ícones e sobrevive ao `Win + D`.
//! O procedimento da janela só sinaliza o que mudou ([`take_changes`]); o laço
//! principal reage.

use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};

use sonivitra_platform::desktop::{self, Strategy};
use sonivitra_platform::monitor::{self, Anchor, MonitorInfo};
use windows::Win32::Foundation::{HWND, LPARAM, LRESULT, RECT, WPARAM};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::UI::WindowsAndMessaging::{
    CreateWindowExW, DefWindowProcW, HWND_BOTTOM, RegisterClassW, RegisterWindowMessageW,
    SPI_SETWORKAREA, SW_HIDE, SW_SHOWNOACTIVATE, SWP_NOACTIVATE, SWP_NOZORDER, SetWindowPos,
    ShowWindow, WINDOWPOS, WM_DISPLAYCHANGE, WM_DPICHANGED, WM_SETTINGCHANGE, WM_WINDOWPOSCHANGING,
    WNDCLASSW, WS_EX_NOACTIVATE, WS_EX_NOREDIRECTIONBITMAP, WS_EX_TOOLWINDOW, WS_POPUP,
};
use windows::core::{Result, w};

static TASKBAR_CREATED: AtomicU32 = AtomicU32::new(0);
static CLASS_REGISTERED: AtomicBool = AtomicBool::new(false);
/// Monitor, escala ou área de trabalho mudaram.
static LAYOUT_CHANGED: AtomicBool = AtomicBool::new(false);
/// O Explorer reiniciou: é preciso prender as janelas de novo.
static SHELL_RESTARTED: AtomicBool = AtomicBool::new(false);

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
            _ if msg != 0 && msg == TASKBAR_CREATED.load(Ordering::Relaxed) => {
                SHELL_RESTARTED.store(true, Ordering::Relaxed);
                LRESULT(0)
            }
            _ => DefWindowProcW(hwnd, msg, wp, lp),
        }
    }
}
