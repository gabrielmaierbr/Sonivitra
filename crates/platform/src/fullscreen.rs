//! Detecção de tela cheia: um jogo, vídeo ou apresentação ocupando um monitor
//! inteiro, seja tela cheia exclusiva ou janela sem bordas do tamanho da tela.
//!
//! Basta olhar a janela em primeiro plano: quem ocupa a tela inteira é ela.
//! Janelas maximizadas não contam (deixam a barra de tarefas visível).

use windows::Win32::Foundation::{HWND, RECT};
use windows::Win32::Graphics::Gdi::{HMONITOR, MONITOR_DEFAULTTONULL, MonitorFromWindow};
use windows::Win32::UI::WindowsAndMessaging::{
    GetClassNameW, GetForegroundWindow, GetWindowRect, IsIconic, IsWindowVisible,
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
        let mut r = RECT::default();
        GetWindowRect(hwnd, &mut r).ok()?;
        let handle = MonitorFromWindow(hwnd, MONITOR_DEFAULTTONULL);
        if handle.is_invalid() {
            return None;
        }
        covers(r, monitor::info(handle)?.bounds).then_some(handle)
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
