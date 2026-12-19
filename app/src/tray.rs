//! Ícone na bandeja do sistema: abre a central de configurações e o menu.
//!
//! É também por ele que outra execução do programa encontra a que já está
//! aberta (uma por arquivo de configuração) e pede para mostrar a central.

use std::cell::RefCell;
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};

use windows::Win32::Foundation::{HWND, LPARAM, LRESULT, POINT, WPARAM};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::UI::HiDpi::{GetDpiForSystem, GetSystemMetricsForDpi};
use windows::Win32::UI::Shell::{
    NIF_ICON, NIF_INFO, NIF_MESSAGE, NIF_SHOWTIP, NIF_TIP, NIIF_LARGE_ICON, NIIF_USER, NIM_ADD,
    NIM_DELETE, NIM_MODIFY, NIM_SETVERSION, NOTIFYICON_VERSION_4, NOTIFYICONDATAW,
    Shell_NotifyIconW,
};
use windows::Win32::UI::WindowsAndMessaging::{
    AppendMenuW, CreatePopupMenu, CreateWindowExW, DefWindowProcW, DestroyIcon, DestroyMenu,
    DestroyWindow, FindWindowW, GetCursorPos, HICON, IMAGE_ICON, LR_DEFAULTCOLOR, LoadImageW,
    MF_SEPARATOR, MF_STRING, PostMessageW, RegisterClassW, RegisterWindowMessageW, SM_CXICON,
    SM_CXSMICON, SetForegroundWindow, SetMenuDefaultItem, TPM_RETURNCMD, TPM_RIGHTBUTTON,
    TrackPopupMenuEx, WM_APP, WM_CONTEXTMENU, WM_NULL, WM_SETTINGCHANGE, WM_SYSCOLORCHANGE,
    WM_USER, WNDCLASSW, WS_OVERLAPPED,
};
use windows::core::{HSTRING, PCWSTR, Result, w};

const CLASS: PCWSTR = w!("SonivitraTray");
/// Mensagem do ícone (clique, menu).
const WM_TRAY: u32 = WM_APP + 1;
/// Outra execução pediu para mostrar a central.
const WM_SHOW_SETTINGS: u32 = WM_APP + 2;
const NIN_SELECT: u32 = WM_USER;
const NIN_KEYSELECT: u32 = WM_USER + 1;
/// Clique na notificação.
const NIN_BALLOONUSERCLICK: u32 = WM_USER + 5;

/// A última notificação foi um lembrete: o clique nela não abre nada.
static REMINDER: AtomicBool = AtomicBool::new(false);
static TASKBAR_CREATED: AtomicU32 = AtomicU32::new(0);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TrayEvent {
    /// Clique no ícone ou pedido de outra execução.
    OpenSettings,
    /// Botão direito: mostrar o menu.
    Menu,
    /// Clique na notificação de atualização: abrir a central em Geral.
    OpenUpdate,
    /// O Explorer reiniciou: o ícone precisa ser recolocado.
    Recreate,
    /// Alguma preferência do Windows mudou (tema, contraste, texto, animações).
    Appearance,
}

thread_local! {
    static EVENTS: RefCell<Vec<TrayEvent>> = const { RefCell::new(Vec::new()) };
}

pub fn take_events() -> Vec<TrayEvent> {
    EVENTS.with(|e| std::mem::take(&mut *e.borrow_mut()))
}

/// Pede para abrir a central (ex.: escolhido no menu).
pub fn push_open() {
    push(TrayEvent::OpenSettings);
}

fn push(event: TrayEvent) {
    EVENTS.with(|e| e.borrow_mut().push(event));
}

/// Título da janela oculta: identifica a execução pelo arquivo de configuração.
fn instance_title(config_key: &str) -> HSTRING {
    // FNV-1a: curto e estável entre execuções.
    let hash = config_key
        .to_lowercase()
        .bytes()
        .fold(0xcbf29ce484222325u64, |h, b| {
            (h ^ b as u64).wrapping_mul(0x100000001b3)
        });
    HSTRING::from(format!("Sonivitra {hash:016x}"))
}

/// Se já há uma execução com esta configuração, pede que ela mostre a central
/// e devolve `true`.
pub fn signal_running(config_key: &str) -> bool {
    unsafe {
        match FindWindowW(CLASS, &instance_title(config_key)) {
            Ok(hwnd) if !hwnd.is_invalid() => {
                let _ = PostMessageW(Some(hwnd), WM_SHOW_SETTINGS, WPARAM(0), LPARAM(0));
                true
            }
            _ => false,
        }
    }
}

/// Ícone do programa (recurso 1 do executável) no tamanho pedido.
pub fn app_icon(size: i32) -> Option<HICON> {
    unsafe {
        let instance = GetModuleHandleW(None).ok()?;
        LoadImageW(
            Some(instance.into()),
            // MAKEINTRESOURCE(1): o número do recurso no lugar do ponteiro.
            #[allow(clippy::manual_dangling_ptr)]
            PCWSTR(1 as *const u16),
            IMAGE_ICON,
            size,
            size,
            LR_DEFAULTCOLOR,
        )
        .ok()
        .map(|h| HICON(h.0))
    }
}

/// Tamanhos de ícone pequeno e grande do sistema, em pixels.
pub fn icon_sizes(dpi: u32) -> (i32, i32) {
    unsafe {
        (
            GetSystemMetricsForDpi(SM_CXSMICON, dpi),
            GetSystemMetricsForDpi(SM_CXICON, dpi),
        )
    }
}

/// Item do menu da bandeja.
pub enum MenuItem<'a> {
    Command {
        id: u32,
        text: &'a str,
        default: bool,
    },
    Separator,
}

pub struct Tray {
    hwnd: HWND,
    icon: Option<HICON>,
    tip: String,
}

impl Tray {
    pub fn create(config_key: &str, tip: &str) -> Result<Self> {
        unsafe {
            let instance = GetModuleHandleW(None)?;
            TASKBAR_CREATED.store(
                RegisterWindowMessageW(w!("TaskbarCreated")),
                Ordering::Relaxed,
            );
            RegisterClassW(&WNDCLASSW {
                lpfnWndProc: Some(window_proc),
                hInstance: instance.into(),
                lpszClassName: CLASS,
                ..Default::default()
            });
            // Janela comum que nunca aparece: janelas só de mensagens não
            // recebem o aviso de reinício do Explorer.
            let hwnd = CreateWindowExW(
                Default::default(),
                CLASS,
                &instance_title(config_key),
                WS_OVERLAPPED,
                0,
                0,
                0,
                0,
                None,
                None,
                Some(instance.into()),
                None,
            )?;
            let tray = Self {
                hwnd,
                icon: app_icon(icon_sizes(GetDpiForSystem()).0),
                tip: tip.to_string(),
            };
            tray.add();
            Ok(tray)
        }
    }

    fn data(&self) -> NOTIFYICONDATAW {
        let mut data = NOTIFYICONDATAW {
            cbSize: size_of::<NOTIFYICONDATAW>() as u32,
            hWnd: self.hwnd,
            uID: 1,
            uFlags: NIF_ICON | NIF_MESSAGE | NIF_TIP | NIF_SHOWTIP,
            uCallbackMessage: WM_TRAY,
            hIcon: self.icon.unwrap_or_default(),
            ..Default::default()
        };
        for (dst, src) in data.szTip.iter_mut().zip(self.tip.encode_utf16().take(127)) {
            *dst = src;
        }
        data.Anonymous.uVersion = NOTIFYICON_VERSION_4;
        data
    }

    /// Notificação do Windows saindo do ícone (o clique vira
    /// [`TrayEvent::OpenUpdate`]).
    pub fn notify(&self, title: &str, text: &str) {
        REMINDER.store(false, Ordering::Relaxed);
        self.balloon(title, text);
    }

    /// Notificação que só avisa: o clique nela não faz nada.
    pub fn remind(&self, title: &str, text: &str) {
        REMINDER.store(true, Ordering::Relaxed);
        self.balloon(title, text);
    }

    fn balloon(&self, title: &str, text: &str) {
        let mut data = self.data();
        data.uFlags |= NIF_INFO;
        data.dwInfoFlags = NIIF_USER | NIIF_LARGE_ICON;
        data.hBalloonIcon = app_icon(256).unwrap_or_default();
        for (dst, src) in data
            .szInfoTitle
            .iter_mut()
            .zip(title.encode_utf16().take(63))
        {
            *dst = src;
        }
        for (dst, src) in data.szInfo.iter_mut().zip(text.encode_utf16().take(255)) {
            *dst = src;
        }
        unsafe {
            let _ = Shell_NotifyIconW(NIM_MODIFY, &data);
        }
    }

    /// Coloca o ícone (de novo, depois de o Explorer reiniciar).
    pub fn add(&self) {
        let data = self.data();
        unsafe {
            let _ = Shell_NotifyIconW(NIM_ADD, &data);
            let _ = Shell_NotifyIconW(NIM_SETVERSION, &data);
        }
    }

    /// Mostra o menu no cursor; devolve o comando escolhido.
    pub fn menu(&self, items: &[MenuItem]) -> Option<u32> {
        unsafe {
            let menu = CreatePopupMenu().ok()?;
            for item in items {
                match item {
                    MenuItem::Command { id, text, default } => {
                        let _ = AppendMenuW(menu, MF_STRING, *id as usize, &HSTRING::from(*text));
                        if *default {
                            let _ = SetMenuDefaultItem(menu, *id, 0);
                        }
                    }
                    MenuItem::Separator => {
                        let _ = AppendMenuW(menu, MF_SEPARATOR, 0, None);
                    }
                }
            }
            let mut p = POINT::default();
            let _ = GetCursorPos(&mut p);
            // Sem isso o menu não fecha ao clicar fora.
            let _ = SetForegroundWindow(self.hwnd);
            let cmd = TrackPopupMenuEx(
                menu,
                (TPM_RETURNCMD | TPM_RIGHTBUTTON).0,
                p.x,
                p.y,
                self.hwnd,
                None,
            );
            let _ = PostMessageW(Some(self.hwnd), WM_NULL, WPARAM(0), LPARAM(0));
            let _ = DestroyMenu(menu);
            (cmd.0 > 0).then_some(cmd.0 as u32)
        }
    }
}

impl Drop for Tray {
    fn drop(&mut self) {
        unsafe {
            let _ = Shell_NotifyIconW(NIM_DELETE, &self.data());
            if let Some(icon) = self.icon {
                let _ = DestroyIcon(icon);
            }
            let _ = DestroyWindow(self.hwnd);
        }
    }
}

unsafe extern "system" fn window_proc(hwnd: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    match msg {
        WM_TRAY => {
            match (lp.0 & 0xFFFF) as u32 {
                NIN_SELECT | NIN_KEYSELECT => push(TrayEvent::OpenSettings),
                NIN_BALLOONUSERCLICK if !REMINDER.load(Ordering::Relaxed) => {
                    push(TrayEvent::OpenUpdate)
                }
                WM_CONTEXTMENU => push(TrayEvent::Menu),
                _ => {}
            }
            LRESULT(0)
        }
        WM_SHOW_SETTINGS => {
            push(TrayEvent::OpenSettings);
            LRESULT(0)
        }
        WM_SETTINGCHANGE | WM_SYSCOLORCHANGE => {
            push(TrayEvent::Appearance);
            unsafe { DefWindowProcW(hwnd, msg, wp, lp) }
        }
        _ if msg != 0 && msg == TASKBAR_CREATED.load(Ordering::Relaxed) => {
            push(TrayEvent::Recreate);
            LRESULT(0)
        }
        _ => unsafe { DefWindowProcW(hwnd, msg, wp, lp) },
    }
}
