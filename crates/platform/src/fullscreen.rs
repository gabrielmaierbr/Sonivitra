//! Detecção de tela cheia: um jogo, vídeo ou apresentação ocupando um monitor
//! inteiro, seja tela cheia exclusiva ou janela sem bordas do tamanho da tela.
//!
//! Basta olhar a janela em primeiro plano: quem ocupa a tela inteira é ela.
//! Janelas maximizadas não contam (deixam a barra de tarefas visível); a
//! ilha pode sumir com elas à parte ([`maximized_monitor`]).

use windows::Win32::Foundation::{CloseHandle, HWND, RECT};
use windows::Win32::Graphics::Gdi::{HMONITOR, MONITOR_DEFAULTTONULL, MonitorFromWindow};
use windows::Win32::System::Threading::{
    OpenProcess, PROCESS_NAME_WIN32, PROCESS_QUERY_LIMITED_INFORMATION, QueryFullProcessImageNameW,
};
use windows::Win32::UI::WindowsAndMessaging::{
    GetClassNameW, GetForegroundWindow, GetWindowRect, GetWindowThreadProcessId, IsIconic,
    IsWindowVisible, IsZoomed,
};

use crate::monitor;

/// Janelas do próprio Windows que cobrem a tela sem ser "tela cheia"
/// (a área de trabalho e as barras de tarefas).
const SHELL_CLASSES: [&str; 4] = [
    "Progman",
    "WorkerW",
    "Shell_TrayWnd",
    "Shell_SecondaryTrayWnd",
];

/// Ferramentas de captura de tela que cobrem o monitor por um instante
/// (Win + Shift + S, Print Screen): não são tela cheia, e tratar como tal fazia
/// o widget da barra sumir e voltar, piscando.
const CAPTURE_TOOLS: [&str; 3] = [
    "screenclippinghost.exe",
    "snippingtool.exe",
    "screensketch.exe",
];

/// Processos do shell do Windows 11 cujos painéis (bandeja expandida,
/// configurações rápidas, Iniciar, pesquisa, notificações) moram em janelas
/// transparentes do tamanho da tela: não são tela cheia, e o widget da barra
/// piscava ao abri-los.
const SHELL_PROCESSES: [&str; 6] = [
    "explorer.exe",
    "shellexperiencehost.exe",
    "startmenuexperiencehost.exe",
    "searchhost.exe",
    "shellhost.exe",
    "lockapp.exe",
];

/// Monitor ocupado por uma janela em tela cheia, se houver.
pub fn occupied_monitor() -> Option<HMONITOR> {
    unsafe {
        let hwnd = GetForegroundWindow();
        if hwnd.is_invalid() || !IsWindowVisible(hwnd).as_bool() || IsIconic(hwnd).as_bool() {
            return None;
        }
        if SHELL_CLASSES.contains(&class_name(hwnd).as_str()) {
            return None;
        }
        if process_name(hwnd).is_some_and(|n| {
            CAPTURE_TOOLS.contains(&n.as_str()) || SHELL_PROCESSES.contains(&n.as_str())
        }) {
            return None;
        }
        let mut r = RECT::default();
        GetWindowRect(hwnd, &mut r).ok()?;
        let handle = MonitorFromWindow(hwnd, MONITOR_DEFAULTTONULL);
        if handle.is_invalid() {
            return None;
        }
        covers(r, monitor::info(handle)?.bounds).then_some(handle)
    }
}

/// Monitor da janela maximizada em primeiro plano, se houver. As janelas
/// do próprio programa (a central) não contam: ela continua à vista enquanto
/// é configurada.
pub fn maximized_monitor() -> Option<HMONITOR> {
    unsafe {
        let hwnd = GetForegroundWindow();
        if hwnd.is_invalid()
            || !IsWindowVisible(hwnd).as_bool()
            || IsIconic(hwnd).as_bool()
            || !IsZoomed(hwnd).as_bool()
        {
            return None;
        }
        if SHELL_CLASSES.contains(&class_name(hwnd).as_str()) {
            return None;
        }
        let mut pid = 0u32;
        GetWindowThreadProcessId(hwnd, Some(&mut pid));
        if pid == std::process::id() {
            return None;
        }
        let handle = MonitorFromWindow(hwnd, MONITOR_DEFAULTTONULL);
        (!handle.is_invalid()).then_some(handle)
    }
}

/// Nome do executável dono da janela, em minúsculas.
pub(crate) fn process_name(hwnd: HWND) -> Option<String> {
    unsafe {
        let mut pid = 0u32;
        GetWindowThreadProcessId(hwnd, Some(&mut pid));
        let h = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid).ok()?;
        let mut buf = [0u16; 512];
        let mut len = buf.len() as u32;
        let ok = QueryFullProcessImageNameW(
            h,
            PROCESS_NAME_WIN32,
            windows::core::PWSTR(buf.as_mut_ptr()),
            &mut len,
        );
        let _ = CloseHandle(h);
        ok.ok()?;
        let path = String::from_utf16_lossy(&buf[..len as usize]);
        Some(path.rsplit('\\').next()?.to_lowercase())
    }
}

fn class_name(hwnd: HWND) -> String {
    let mut buf = [0u16; 64];
    let n = unsafe { GetClassNameW(hwnd, &mut buf) } as usize;
    String::from_utf16_lossy(&buf[..n])
}

/// A janela cobre o monitor inteiro?
fn covers(window: RECT, monitor: RECT) -> bool {
    window.left <= monitor.left
        && window.top <= monitor.top
        && window.right >= monitor.right
        && window.bottom >= monitor.bottom
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rect(left: i32, top: i32, right: i32, bottom: i32) -> RECT {
        RECT {
            left,
            top,
            right,
            bottom,
        }
    }

    #[test]
    fn cobre_o_monitor() {
        let m = rect(0, 0, 1920, 1080);
        assert!(covers(m, m));
        // Tela cheia exclusiva às vezes passa um pouco das bordas.
        assert!(covers(rect(-8, -8, 1928, 1088), m));
        // Maximizada: a barra de tarefas fica de fora.
        assert!(!covers(rect(0, 0, 1920, 1032), m));
        // Em outro monitor.
        assert!(!covers(m, rect(1920, 0, 3840, 1080)));
    }
}
