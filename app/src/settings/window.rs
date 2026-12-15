//! Janela da central de configurações: janela comum do Windows com Mica.
//!
//! O conteúdo é desenhado com transparência por cima do Mica (o quadro da
//! janela é estendido sobre toda a área cliente). O procedimento da janela só
//! enfileira eventos ([`take_events`]); a central reage no laço principal.

use std::cell::RefCell;

use windows::Win32::Foundation::{HWND, LPARAM, LRESULT, RECT, WPARAM};
use windows::Win32::Graphics::Dwm::{
    DWMSBT_MAINWINDOW, DWMWA_CAPTION_COLOR, DWMWA_SYSTEMBACKDROP_TYPE,
    DWMWA_USE_IMMERSIVE_DARK_MODE, DwmExtendFrameIntoClientArea, DwmSetWindowAttribute,
};
use windows::Win32::Graphics::Gdi::{
    BeginPaint, EndPaint, MONITOR_DEFAULTTOPRIMARY, MonitorFromPoint, PAINTSTRUCT,
};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::UI::Controls::MARGINS;
use windows::Win32::UI::HiDpi::GetDpiForWindow;
use windows::Win32::UI::Input::KeyboardAndMouse::{
    GetKeyState, ReleaseCapture, SetCapture, SetFocus, TME_LEAVE, TRACKMOUSEEVENT, TrackMouseEvent,
    VK_CONTROL, VK_LWIN, VK_MENU, VK_RWIN, VK_SHIFT,
};
use windows::Win32::UI::WindowsAndMessaging::{
    CreateWindowExW, DefWindowProcW, DestroyWindow, GetClientRect, ICON_BIG, ICON_SMALL, IDC_ARROW,
    IsIconic, LoadCursorW, MINMAXINFO, RegisterClassW, SW_RESTORE, SW_SHOW, SWP_NOACTIVATE,
    SWP_NOZORDER, SendMessageW, SetForegroundWindow, SetWindowPos, ShowWindow, WINDOW_EX_STYLE,
    WM_CHAR, WM_CLOSE, WM_DPICHANGED, WM_ERASEBKGND, WM_GETMINMAXINFO, WM_KEYDOWN, WM_LBUTTONDOWN,
    WM_LBUTTONUP, WM_MOUSEMOVE, WM_MOUSEWHEEL, WM_PAINT, WM_SETICON, WM_SETTINGCHANGE, WM_SIZE,
    WM_SYSCOLORCHANGE, WM_SYSKEYDOWN, WNDCLASSW, WS_EX_NOREDIRECTIONBITMAP, WS_OVERLAPPEDWINDOW,
};
use windows::core::{HSTRING, Result, w};

use crate::tray;

const WM_MOUSELEAVE: u32 = 0x02A3;

/// Tamanho inicial e mínimo, em DIP.
pub const INITIAL_SIZE: (f32, f32) = (1000.0, 700.0);
const MIN_SIZE: (f32, f32) = (500.0, 420.0);

/// Entrada da janela, em pixels físicos.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Event {
    Move(i32, i32),
    Leave,
    Down(i32, i32),
    Up(i32, i32),
    /// Rolagem: positivo = para cima, em "cliques" (120 = 1).
    Wheel(f32),
    Key {
        vk: u16,
        shift: bool,
        ctrl: bool,
        alt: bool,
        win: bool,
    },
    /// Caractere digitado (já com o teclado e o IME aplicados).
    Char(char),
    Resized,
    /// Tema claro/escuro ou contraste mudaram.
    Theme,
    Close,
    /// O Windows pediu para redesenhar.
    Paint,
}

thread_local! {
    static EVENTS: RefCell<Vec<Event>> = const { RefCell::new(Vec::new()) };
    /// Primeira metade de um caractere fora do plano básico (ex.: emoji).
    static HIGH_SURROGATE: std::cell::Cell<u16> = const { std::cell::Cell::new(0) };
}

/// Texto da área de transferência, se houver.
pub fn clipboard_text(hwnd: HWND) -> Option<String> {
    use windows::Win32::Foundation::{HANDLE, HGLOBAL};
    use windows::Win32::System::DataExchange::{CloseClipboard, GetClipboardData, OpenClipboard};
    use windows::Win32::System::Memory::{GlobalLock, GlobalUnlock};
    use windows::Win32::System::Ole::CF_UNICODETEXT;
    unsafe {
        OpenClipboard(Some(hwnd)).ok()?;
        let text = (|| {
            let handle: HANDLE = GetClipboardData(CF_UNICODETEXT.0 as u32).ok()?;
            let global = HGLOBAL(handle.0);
            let ptr = GlobalLock(global) as *const u16;
            if ptr.is_null() {
                return None;
            }
            let mut len = 0;
            while *ptr.add(len) != 0 {
                len += 1;
            }
            let s = String::from_utf16_lossy(std::slice::from_raw_parts(ptr, len));
            let _ = GlobalUnlock(global);
            Some(s)
        })();
        let _ = CloseClipboard();
        text
    }
}

pub fn take_events() -> Vec<Event> {
    EVENTS.with(|e| std::mem::take(&mut *e.borrow_mut()))
}

fn push(event: Event) {
    EVENTS.with(|e| e.borrow_mut().push(event));
}

fn point(lp: LPARAM) -> (i32, i32) {
    (
        (lp.0 & 0xFFFF) as u16 as i16 as i32,
        ((lp.0 >> 16) & 0xFFFF) as u16 as i16 as i32,
    )
}

pub struct Window {
    pub hwnd: HWND,
}

impl Window {
    pub fn create(title: &str, dark: bool) -> Result<Self> {
        unsafe {
            let instance = GetModuleHandleW(None)?;
            RegisterClassW(&WNDCLASSW {
                lpfnWndProc: Some(window_proc),
                hInstance: instance.into(),
                lpszClassName: w!("SonivitraSettings"),
                hCursor: LoadCursorW(None, IDC_ARROW).unwrap_or_default(),
                ..Default::default()
            });
            // Começa no monitor principal; o tamanho certo vem depois de saber o DPI.
            let monitor = MonitorFromPoint(Default::default(), MONITOR_DEFAULTTOPRIMARY);
            let info = sonivitra_platform::monitor::info(monitor);
            let (dpi, work) = info
                .map(|m| (m.dpi, m.work))
                .unwrap_or((96, RECT::default()));
            let scale = dpi as f32 / 96.0;
            let (w, h) = (
                ((INITIAL_SIZE.0 * scale) as i32).min(work.right - work.left),
                ((INITIAL_SIZE.1 * scale) as i32).min(work.bottom - work.top),
            );
            let hwnd = CreateWindowExW(
                WS_EX_NOREDIRECTIONBITMAP | WINDOW_EX_STYLE(0),
                w!("SonivitraSettings"),
                &HSTRING::from(title),
                WS_OVERLAPPEDWINDOW,
                work.left + (work.right - work.left - w) / 2,
                work.top + (work.bottom - work.top - h) / 2,
                w,
                h,
                None,
                None,
                Some(instance.into()),
                None,
            )?;
            let window = Self { hwnd };
            window.set_dark(dark);
            // Mica atrás de toda a janela.
            let backdrop = DWMSBT_MAINWINDOW;
            let _ = DwmSetWindowAttribute(
                hwnd,
                DWMWA_SYSTEMBACKDROP_TYPE,
                &backdrop as *const _ as *const _,
                size_of_val(&backdrop) as u32,
            );
            let _ = DwmExtendFrameIntoClientArea(
                hwnd,
                &MARGINS {
                    cxLeftWidth: -1,
                    cxRightWidth: -1,
                    cyTopHeight: -1,
                    cyBottomHeight: -1,
                },
            );
            let (small, big) = tray::icon_sizes(GetDpiForWindow(hwnd));
            for (kind, size) in [(ICON_SMALL, small), (ICON_BIG, big)] {
                if let Some(icon) = tray::app_icon(size) {
                    SendMessageW(
                        hwnd,
                        WM_SETICON,
                        Some(WPARAM(kind as usize)),
                        Some(LPARAM(icon.0 as isize)),
                    );
                }
            }
            Ok(window)
        }
    }

    /// Barra de título escura ou clara, acompanhando o tema.
    pub fn set_dark(&self, dark: bool) {
        let value: i32 = dark.into();
        unsafe {
            let _ = DwmSetWindowAttribute(
                self.hwnd,
                DWMWA_USE_IMMERSIVE_DARK_MODE,
                &value as *const _ as *const _,
                4,
            );
        }
    }

    /// Cor da barra de título (a do fundo da central); `None` = a do Windows.
    pub fn set_caption(&self, color: Option<sonivitra_render::Color>) {
        let value: u32 = match color {
            Some(c) => {
                let byte = |v: f32| (v.clamp(0.0, 1.0) * 255.0).round() as u32;
                byte(c.r) | (byte(c.g) << 8) | (byte(c.b) << 16)
            }
            None => 0xFFFF_FFFF,
        };
        unsafe {
            let _ = DwmSetWindowAttribute(
                self.hwnd,
                DWMWA_CAPTION_COLOR,
                &value as *const _ as *const _,
                4,
            );
        }
    }

    pub fn show(&self) {
        unsafe {
            if IsIconic(self.hwnd).as_bool() {
                let _ = ShowWindow(self.hwnd, SW_RESTORE);
            } else {
                let _ = ShowWindow(self.hwnd, SW_SHOW);
            }
            let _ = SetForegroundWindow(self.hwnd);
            let _ = SetFocus(Some(self.hwnd));
        }
    }

    pub fn dpi(&self) -> f32 {
        unsafe { GetDpiForWindow(self.hwnd) as f32 }
    }

    /// Área cliente em pixels físicos.
    pub fn client_size(&self) -> (u32, u32) {
        let mut r = RECT::default();
        unsafe {
            let _ = GetClientRect(self.hwnd, &mut r);
        }
        (
            (r.right - r.left).max(1) as u32,
            (r.bottom - r.top).max(1) as u32,
        )
    }

    pub fn set_title(&self, title: &str) {
        unsafe {
            let _ = windows::Win32::UI::WindowsAndMessaging::SetWindowTextW(
                self.hwnd,
                &HSTRING::from(title),
            );
        }
    }
}

impl Drop for Window {
    fn drop(&mut self) {
        unsafe {
            let _ = DestroyWindow(self.hwnd);
        }
    }
}

unsafe extern "system" fn window_proc(hwnd: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    unsafe {
        match msg {
            WM_MOUSEMOVE => {
                let _ = TrackMouseEvent(&mut TRACKMOUSEEVENT {
                    cbSize: size_of::<TRACKMOUSEEVENT>() as u32,
                    dwFlags: TME_LEAVE,
                    hwndTrack: hwnd,
                    dwHoverTime: 0,
                });
                let (x, y) = point(lp);
                push(Event::Move(x, y));
                LRESULT(0)
            }
            WM_MOUSELEAVE => {
                push(Event::Leave);
                LRESULT(0)
            }
            WM_LBUTTONDOWN => {
                SetCapture(hwnd);
                let (x, y) = point(lp);
                push(Event::Down(x, y));
                LRESULT(0)
            }
            WM_LBUTTONUP => {
                let _ = ReleaseCapture();
                let (x, y) = point(lp);
                push(Event::Up(x, y));
                LRESULT(0)
            }
            WM_MOUSEWHEEL => {
                let delta = ((wp.0 >> 16) & 0xFFFF) as u16 as i16;
                push(Event::Wheel(delta as f32 / 120.0));
                LRESULT(0)
            }
            WM_KEYDOWN | WM_SYSKEYDOWN => {
                let down = |vk: u16| GetKeyState(vk as i32) < 0;
                push(Event::Key {
                    vk: wp.0 as u16,
                    shift: down(VK_SHIFT.0),
                    ctrl: down(VK_CONTROL.0),
                    alt: down(VK_MENU.0),
                    win: down(VK_LWIN.0) || down(VK_RWIN.0),
                });
                if msg == WM_SYSKEYDOWN {
                    // Alt+F4 e o menu da janela continuam funcionando.
                    return DefWindowProcW(hwnd, msg, wp, lp);
                }
                LRESULT(0)
            }
            WM_CHAR => {
                let unit = wp.0 as u16;
                HIGH_SURROGATE.with(|h| {
                    if (0xD800..0xDC00).contains(&unit) {
                        h.set(unit);
                    } else {
                        let units = if (0xDC00..0xE000).contains(&unit) {
                            vec![h.replace(0), unit]
                        } else {
                            vec![unit]
                        };
                        for c in char::decode_utf16(units).flatten() {
                            push(Event::Char(c));
                        }
                    }
                });
                LRESULT(0)
            }
            WM_SIZE => {
                push(Event::Resized);
                LRESULT(0)
            }
            WM_DPICHANGED => {
                let r = &*(lp.0 as *const RECT);
                let _ = SetWindowPos(
                    hwnd,
                    None,
                    r.left,
                    r.top,
                    r.right - r.left,
                    r.bottom - r.top,
                    SWP_NOZORDER | SWP_NOACTIVATE,
                );
                push(Event::Resized);
                LRESULT(0)
            }
            WM_GETMINMAXINFO => {
                let info = &mut *(lp.0 as *mut MINMAXINFO);
                let scale = GetDpiForWindow(hwnd).max(96) as f32 / 96.0;
                info.ptMinTrackSize.x = (MIN_SIZE.0 * scale) as i32;
                info.ptMinTrackSize.y = (MIN_SIZE.1 * scale) as i32;
                LRESULT(0)
            }
            WM_SETTINGCHANGE | WM_SYSCOLORCHANGE => {
                push(Event::Theme);
                DefWindowProcW(hwnd, msg, wp, lp)
            }
            WM_PAINT => {
                let mut ps = PAINTSTRUCT::default();
                BeginPaint(hwnd, &mut ps);
                let _ = EndPaint(hwnd, &ps);
                push(Event::Paint);
                LRESULT(0)
            }
            WM_ERASEBKGND => LRESULT(1),
            WM_CLOSE => {
                push(Event::Close);
                LRESULT(0)
            }
            _ => DefWindowProcW(hwnd, msg, wp, lp),
        }
    }
}
