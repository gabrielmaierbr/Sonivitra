//! Aplicativos com janela: o que está em uso agora e os que estão abertos
//! (para escolher onde um widget ou a ilha some).

use windows::Win32::Foundation::{HWND, LPARAM};
use windows::Win32::UI::WindowsAndMessaging::{
    EnumWindows, GW_OWNER, GWL_EXSTYLE, GetForegroundWindow, GetWindow, GetWindowLongW,
    GetWindowTextLengthW, GetWindowThreadProcessId, IsWindowVisible, WS_EX_TOOLWINDOW,
};
use windows::core::BOOL;

/// Processos do Windows com janelas que não são aplicativos para escolher.
const SYSTEM: [&str; 7] = [
    "explorer.exe",
    "applicationframehost.exe",
    "textinputhost.exe",
    "shellexperiencehost.exe",
    "startmenuexperiencehost.exe",
    "searchhost.exe",
    "lockapp.exe",
];

/// Executável (em minúsculas, ex.: `chrome.exe`) da janela em primeiro
/// plano.
pub fn foreground() -> Option<String> {
    let hwnd = unsafe { GetForegroundWindow() };
    if hwnd.is_invalid() {
        return None;
    }
    crate::fullscreen::process_name(hwnd)
}

/// Executáveis das janelas abertas (visíveis, com título, fora as do
/// próprio programa), sem repetir, em ordem alfabética.
pub fn open() -> Vec<String> {
    unsafe extern "system" fn each(hwnd: HWND, data: LPARAM) -> BOOL {
        unsafe {
            let list = &mut *(data.0 as *mut Vec<HWND>);
            let tool = GetWindowLongW(hwnd, GWL_EXSTYLE) as u32 & WS_EX_TOOLWINDOW.0 != 0;
            let owned = GetWindow(hwnd, GW_OWNER).is_ok_and(|o| !o.is_invalid());
            if IsWindowVisible(hwnd).as_bool() && GetWindowTextLengthW(hwnd) > 0 && !tool && !owned
            {
                list.push(hwnd);
            }
        }
        BOOL(1)
    }
    let mut windows: Vec<HWND> = Vec::new();
    unsafe {
        let _ = EnumWindows(Some(each), LPARAM(&mut windows as *mut _ as isize));
    }
    let me = std::process::id();
    let mut names: Vec<String> = windows
        .into_iter()
        .filter(|&h| {
            let mut pid = 0u32;
            unsafe { GetWindowThreadProcessId(h, Some(&mut pid)) };
            pid != me
        })
        .filter_map(crate::fullscreen::process_name)
        .filter(|n| !SYSTEM.contains(&n.as_str()))
        .collect();
    names.sort();
    names.dedup();
    names
}
