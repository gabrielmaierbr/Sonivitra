//! Janela da central de configurações: janela comum do Windows, com a barra
//! de título feita pela central.
//!
//! A área cliente cobre também a barra de título (o fundo passa por trás
//! dos botões); as bordas de redimensionar continuam as do Windows. A faixa
//! de cima arrasta a janela e os botões minimizar, maximizar e fechar são
//! desenhados pela central ([`CaptionButton`]), respondendo como os do
//! Windows (inclusive os layouts do Windows 11 sobre o maximizar). O
//! procedimento da janela só enfileira eventos ([`take_events`]); a central
//! reage no laço principal.

use std::cell::RefCell;

use windows::Win32::Foundation::{HWND, LPARAM, LRESULT, POINT, RECT, WPARAM};
use windows::Win32::Graphics::Dwm::{
    DWMSBT_MAINWINDOW, DWMWA_CAPTION_COLOR, DWMWA_SYSTEMBACKDROP_TYPE,
    DWMWA_USE_IMMERSIVE_DARK_MODE, DwmExtendFrameIntoClientArea, DwmSetWindowAttribute,
};
use windows::Win32::Graphics::Gdi::{
    BeginPaint, EndPaint, MONITOR_DEFAULTTOPRIMARY, MonitorFromPoint, PAINTSTRUCT, ScreenToClient,
};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::UI::Controls::MARGINS;
use windows::Win32::UI::HiDpi::{GetDpiForWindow, GetSystemMetricsForDpi};
use windows::Win32::UI::Input::KeyboardAndMouse::{
    GetKeyState, ReleaseCapture, SetCapture, SetFocus, TME_LEAVE, TME_NONCLIENT, TRACKMOUSEEVENT,
    TrackMouseEvent, VK_CONTROL, VK_LWIN, VK_MENU, VK_RWIN, VK_SHIFT,
};
use windows::Win32::UI::WindowsAndMessaging::{
    CreateWindowExW, DefWindowProcW, DestroyWindow, GetClientRect, HTCAPTION, HTCLIENT, HTCLOSE,
    HTMAXBUTTON, HTMINBUTTON, HTTOP, ICON_BIG, ICON_SMALL, IDC_ARROW, IsIconic, IsZoomed,
    LoadCursorW, MINMAXINFO, NCCALCSIZE_PARAMS, PostMessageW, RegisterClassW, SC_CLOSE,
    SC_MAXIMIZE, SC_MINIMIZE, SC_RESTORE, SM_CXPADDEDBORDER, SM_CYSIZEFRAME, SW_RESTORE, SW_SHOW,
    SWP_FRAMECHANGED, SWP_NOACTIVATE, SWP_NOMOVE, SWP_NOSIZE, SWP_NOZORDER, SendMessageW,
    SetForegroundWindow, SetWindowPos, ShowWindow, WINDOW_EX_STYLE, WM_CHAR, WM_CLOSE,
    WM_DPICHANGED, WM_ERASEBKGND, WM_GETMINMAXINFO, WM_KEYDOWN, WM_LBUTTONDOWN, WM_LBUTTONUP,
    WM_MOUSEMOVE, WM_MOUSEWHEEL, WM_NCCALCSIZE, WM_NCHITTEST, WM_NCLBUTTONDBLCLK, WM_NCLBUTTONDOWN,
    WM_NCLBUTTONUP, WM_NCMOUSEMOVE, WM_PAINT, WM_SETICON, WM_SETTINGCHANGE, WM_SIZE,
    WM_SYSCOLORCHANGE, WM_SYSCOMMAND, WM_SYSKEYDOWN, WM_XBUTTONUP, WNDCLASSW,
    WS_EX_NOREDIRECTIONBITMAP, WS_OVERLAPPEDWINDOW,
};
use windows::core::{HSTRING, Result, w};

use crate::tray;

const WM_MOUSELEAVE: u32 = 0x02A3;
const WM_NCMOUSELEAVE: u32 = 0x02A2;

/// Altura da faixa de cima, que arrasta a janela, em DIP.
pub const CAPTION_H: f32 = 36.0;
/// Tamanho de cada botão da janela, em DIP.
pub const CAPTION_BUTTON: (f32, f32) = (46.0, 32.0);

/// Botões da janela, no canto de cima à direita.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CaptionButton {
    Minimize,
    Maximize,
    Close,
}

impl CaptionButton {
    pub const ALL: [Self; 3] = [Self::Minimize, Self::Maximize, Self::Close];

    /// Posição na janela de largura `width` (DIP): `(x, y, w, h)`.
    pub fn rect(self, width: f32) -> (f32, f32, f32, f32) {
        let (w, h) = CAPTION_BUTTON;
        let from_right = match self {
            Self::Minimize => 3.0,
            Self::Maximize => 2.0,
            Self::Close => 1.0,
        };
        (width - from_right * w, 0.0, w, h)
    }

    fn at(x: f32, y: f32, width: f32) -> Option<Self> {
        Self::ALL.into_iter().find(|b| {
            let (bx, by, bw, bh) = b.rect(width);
            x >= bx && x < bx + bw && y >= by && y < by + bh
        })
    }

    /// Código do Windows para o lugar (os layouts do Windows 11 aparecem
    /// sobre `HTMAXBUTTON`).
    fn hit(self) -> u32 {
        match self {
            Self::Minimize => HTMINBUTTON,
            Self::Maximize => HTMAXBUTTON,
            Self::Close => HTCLOSE,
        }
    }

    fn from_hit(hit: usize) -> Option<Self> {
        Self::ALL.into_iter().find(|b| b.hit() as usize == hit)
    }
}

/// Botão da janela sob o mouse e o apertado agora.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct CaptionState {
    pub hover: Option<CaptionButton>,
    pub pressed: Option<CaptionButton>,
}

/// Tamanho inicial e mínimo, em DIP.
pub const INITIAL_SIZE: (f32, f32) = (1000.0, 700.0);
const MIN_SIZE: (f32, f32) = (500.0, 560.0);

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
    /// O mouse entrou, saiu ou apertou um botão da janela.
    Caption(CaptionState),
    /// Botão lateral "voltar" do mouse.
    Back,
    /// Botão lateral da frente.
    Forward,
}

thread_local! {
    static EVENTS: RefCell<Vec<Event>> = const { RefCell::new(Vec::new()) };
    /// Primeira metade de um caractere fora do plano básico (ex.: emoji).
    static HIGH_SURROGATE: std::cell::Cell<u16> = const { std::cell::Cell::new(0) };
    static CAPTION: std::cell::Cell<CaptionState> =
        const { std::cell::Cell::new(CaptionState { hover: None, pressed: None }) };
}

fn set_caption_state(state: CaptionState) {
    if CAPTION.with(|c| c.replace(state)) != state {
        push(Event::Caption(state));
    }
}

/// Espessura da borda de redimensionar em cima, em pixels.
fn frame_thickness(hwnd: HWND) -> i32 {
    unsafe {
        let dpi = GetDpiForWindow(hwnd);
        GetSystemMetricsForDpi(SM_CYSIZEFRAME, dpi) + GetSystemMetricsForDpi(SM_CXPADDEDBORDER, dpi)
    }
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

/// Põe `text` na área de transferência; `false` se não deu.
pub fn copy_text(hwnd: HWND, text: &str) -> bool {
    use windows::Win32::Foundation::{GlobalFree, HANDLE};
    use windows::Win32::System::DataExchange::{
        CloseClipboard, EmptyClipboard, OpenClipboard, SetClipboardData,
    };
    use windows::Win32::System::Memory::{GMEM_MOVEABLE, GlobalAlloc, GlobalLock, GlobalUnlock};
    use windows::Win32::System::Ole::CF_UNICODETEXT;
    let wide: Vec<u16> = text.encode_utf16().chain(std::iter::once(0)).collect();
    unsafe {
        if OpenClipboard(Some(hwnd)).is_err() {
            return false;
        }
        let done = (|| {
            EmptyClipboard().ok()?;
            let global = GlobalAlloc(GMEM_MOVEABLE, wide.len() * 2).ok()?;
            let ptr = GlobalLock(global) as *mut u16;
            if ptr.is_null() {
                let _ = GlobalFree(Some(global));
                return None;
            }
            std::ptr::copy_nonoverlapping(wide.as_ptr(), ptr, wide.len());
            let _ = GlobalUnlock(global);
            // Aceito, o bloco passa a ser do Windows.
            if SetClipboardData(CF_UNICODETEXT.0 as u32, Some(HANDLE(global.0))).is_err() {
                let _ = GlobalFree(Some(global));
                return None;
            }
            Some(())
        })();
        let _ = CloseClipboard();
        done.is_some()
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
            // Recalcula o quadro: a barra de título passa a ser da central.
            let _ = SetWindowPos(
                hwnd,
                None,
                0,
                0,
                0,
                0,
                SWP_FRAMECHANGED | SWP_NOMOVE | SWP_NOSIZE | SWP_NOZORDER | SWP_NOACTIVATE,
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

    /// A janela está maximizada (o botão mostra "restaurar").
    pub fn maximized(&self) -> bool {
        unsafe { IsZoomed(self.hwnd).as_bool() }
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
            // Sem a barra de título do Windows: a área cliente sobe até o
            // topo; as outras bordas continuam as dele.
            WM_NCCALCSIZE if wp.0 != 0 => {
                let params = &mut *(lp.0 as *mut NCCALCSIZE_PARAMS);
                let top = params.rgrc[0].top;
                let _ = DefWindowProcW(hwnd, msg, wp, lp);
                params.rgrc[0].top = top;
                // Maximizada, a janela passa da tela pela espessura da borda.
                if IsZoomed(hwnd).as_bool() {
                    params.rgrc[0].top += frame_thickness(hwnd);
                }
                LRESULT(0)
            }
            WM_NCHITTEST => {
                let hit = DefWindowProcW(hwnd, msg, wp, lp);
                if hit.0 != HTCLIENT as isize {
                    return hit;
                }
                let (sx, sy) = point(lp);
                let mut pt = POINT { x: sx, y: sy };
                let _ = ScreenToClient(hwnd, &mut pt);
                let mut rc = RECT::default();
                let _ = GetClientRect(hwnd, &mut rc);
                let k = GetDpiForWindow(hwnd).max(96) as f32 / 96.0;
                let (x, y) = (pt.x as f32 / k, pt.y as f32 / k);
                let maximized = IsZoomed(hwnd).as_bool();
                if !maximized && pt.y < frame_thickness(hwnd) {
                    return LRESULT(HTTOP as isize);
                }
                if let Some(b) = CaptionButton::at(x, y, rc.right as f32 / k) {
                    return LRESULT(b.hit() as isize);
                }
                if y < CAPTION_H {
                    return LRESULT(HTCAPTION as isize);
                }
                LRESULT(HTCLIENT as isize)
            }
            // Botões da janela: a central desenha; aqui só o estado e a ação.
            WM_NCMOUSEMOVE => {
                let _ = TrackMouseEvent(&mut TRACKMOUSEEVENT {
                    cbSize: size_of::<TRACKMOUSEEVENT>() as u32,
                    dwFlags: TME_LEAVE | TME_NONCLIENT,
                    hwndTrack: hwnd,
                    dwHoverTime: 0,
                });
                let hover = CaptionButton::from_hit(wp.0);
                let pressed = CAPTION
                    .with(|c| c.get().pressed)
                    .filter(|_| hover.is_some());
                set_caption_state(CaptionState { hover, pressed });
                if hover.is_some() {
                    LRESULT(0)
                } else {
                    DefWindowProcW(hwnd, msg, wp, lp)
                }
            }
            WM_NCMOUSELEAVE => {
                set_caption_state(CaptionState::default());
                DefWindowProcW(hwnd, msg, wp, lp)
            }
            WM_NCLBUTTONDOWN | WM_NCLBUTTONDBLCLK if CaptionButton::from_hit(wp.0).is_some() => {
                let b = CaptionButton::from_hit(wp.0);
                set_caption_state(CaptionState {
                    hover: b,
                    pressed: b,
                });
                LRESULT(0)
            }
            WM_NCLBUTTONUP if CaptionButton::from_hit(wp.0).is_some() => {
                let b = CaptionButton::from_hit(wp.0);
                if CAPTION.with(|c| c.get().pressed) == b {
                    let command = match b {
                        Some(CaptionButton::Minimize) => SC_MINIMIZE,
                        Some(CaptionButton::Maximize) if IsZoomed(hwnd).as_bool() => SC_RESTORE,
                        Some(CaptionButton::Maximize) => SC_MAXIMIZE,
                        _ => SC_CLOSE,
                    };
                    let _ = PostMessageW(
                        Some(hwnd),
                        WM_SYSCOMMAND,
                        WPARAM(command as usize),
                        LPARAM(0),
                    );
                }
                set_caption_state(CaptionState {
                    hover: b,
                    pressed: None,
                });
                LRESULT(0)
            }
            WM_MOUSEMOVE => {
                set_caption_state(CaptionState::default());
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
            // Botões laterais: o de trás volta uma página e o da frente
            // retorna a ela.
            WM_XBUTTONUP => {
                match (wp.0 >> 16) & 0xFFFF {
                    1 => push(Event::Back),
                    2 => push(Event::Forward),
                    _ => {}
                }
                LRESULT(1)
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
