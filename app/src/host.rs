//! Janela do widget no desktop.
//!
//! Uma janela sem bordas, possuída pelo Progman e mantida no fundo da ordem Z:
//! fica atrás das janelas comuns, acima dos ícones e sobrevive ao `Win + D`.
//! O procedimento da janela só sinaliza o que mudou; o laço principal reage.

use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};

use sonivitra_platform::desktop::{self, Strategy};
use sonivitra_platform::monitor::{self, MonitorInfo};
use windows::Win32::Foundation::{HWND, LPARAM, LRESULT, RECT, WPARAM};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::UI::WindowsAndMessaging::{
    CreateWindowExW, DefWindowProcW, HWND_BOTTOM, PostQuitMessage, RegisterClassW,
    RegisterWindowMessageW, SPI_SETWORKAREA, SW_HIDE, SW_SHOWNOACTIVATE, SWP_NOACTIVATE,
    SWP_NOZORDER, SetWindowPos, ShowWindow, WINDOWPOS, WM_DESTROY, WM_DISPLAYCHANGE, WM_DPICHANGED,
    WM_SETTINGCHANGE, WM_WINDOWPOSCHANGING, WNDCLASSW, WS_EX_NOACTIVATE, WS_EX_NOREDIRECTIONBITMAP,
    WS_EX_TOOLWINDOW, WS_POPUP,
};
use windows::core::{Result, w};

/// Distância da borda direita da área de trabalho, em DIP.
const MARGIN_DIP: f32 = 48.0;

static TASKBAR_CREATED: AtomicU32 = AtomicU32::new(0);
/// Monitor, escala ou área de trabalho mudaram.
static LAYOUT_CHANGED: AtomicBool = AtomicBool::new(false);
/// O Explorer reiniciou: é preciso prender a janela de novo.
static SHELL_RESTARTED: AtomicBool = AtomicBool::new(false);

pub struct Host {
    pub hwnd: HWND,
    size_dip: (f32, f32),
    visible: bool,
}

impl Host {
    pub fn create(size_dip: (f32, f32)) -> Result<Self> {
        unsafe {
            TASKBAR_CREATED.store(
                RegisterWindowMessageW(w!("TaskbarCreated")),
                Ordering::Relaxed,
            );
            let instance = GetModuleHandleW(None)?;
            RegisterClassW(&WNDCLASSW {
                lpfnWndProc: Some(window_proc),
                hInstance: instance.into(),
                lpszClassName: w!("SonivitraWidget"),
                ..Default::default()
            });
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
                visible: false,
            };
            host.attach()?;
            Ok(host)
        }
    }

    pub fn monitor(&self) -> MonitorInfo {
        monitor::by_device_or_primary(None)
    }

    /// Posição desejada em pixels físicos.
    pub fn target_rect(&self) -> RECT {
        monitor::anchored_right_center(
            &self.monitor(),
            self.size_dip.0,
            self.size_dip.1,
            MARGIN_DIP,
        )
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

    /// Reage a mudanças de tela e ao reinício do Explorer.
    /// Devolve `true` se tamanho ou DPI podem ter mudado.
    pub fn poll_changes(&self) -> bool {
        if SHELL_RESTARTED.swap(false, Ordering::Relaxed) {
            let _ = self.attach();
            return true;
        }
        if LAYOUT_CHANGED.swap(false, Ordering::Relaxed) {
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
            return true;
        }
        false
    }

    /// Estado da janela, para diagnóstico (`SONIVITRA_DEBUG`).
    pub fn debug_print(&self) {
        use windows::Win32::UI::WindowsAndMessaging::{
            GW_OWNER, GetWindow, GetWindowRect, IsWindowVisible,
        };
        let mut r = RECT::default();
        unsafe {
            let _ = GetWindowRect(self.hwnd, &mut r);
            println!(
                "janela {:?} · visível {} · ({},{})-({},{}) · dono {:?}",
                self.hwnd.0,
                IsWindowVisible(self.hwnd).as_bool(),
                r.left,
                r.top,
                r.right,
                r.bottom,
                GetWindow(self.hwnd, GW_OWNER).map(|h| h.0).ok()
            );
        }
    }

    pub fn set_visible(&mut self, visible: bool) {
        if self.visible != visible {
            self.visible = visible;
            println!("widget {}", if visible { "visível" } else { "oculto" });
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
            WM_DESTROY => {
                PostQuitMessage(0);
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
