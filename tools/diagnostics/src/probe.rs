//! Sondas de tela e entrada usadas pelas verificações: leitura de pixel,
//! atalhos de teclado, clique e papel de parede.

use sonivitra_platform::wide;
use windows::Win32::Graphics::Gdi::{GetDC, GetPixel, ReleaseDC};
use windows::Win32::UI::Input::KeyboardAndMouse::{
    INPUT, INPUT_0, INPUT_KEYBOARD, KEYBD_EVENT_FLAGS, KEYBDINPUT, KEYEVENTF_KEYUP, SendInput,
    VIRTUAL_KEY,
};
use windows::Win32::UI::WindowsAndMessaging::{
    SPI_GETDESKWALLPAPER, SPI_SETDESKWALLPAPER, SPIF_SENDCHANGE, SPIF_UPDATEINIFILE,
    SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS, SystemParametersInfoW,
};

/// Índigo da marca (#5B3CF0): cor dos widgets de teste e alvo das sondas de pixel.
pub const BRAND: (u8, u8, u8) = (0x5B, 0x3C, 0xF0);

/// Compara o pixel da tela com a cor da marca (tolerância para gerenciamento de cor).
pub fn visible_at((x, y): (i32, i32)) -> bool {
    unsafe {
        let dc = GetDC(None);
        let c = GetPixel(dc, x, y).0;
        ReleaseDC(None, dc);
        if std::env::var_os("SONIVITRA_DIAG_DEBUG").is_some() {
            eprintln!("  sonda ({x},{y}) = #{:06X} (BGR)", c);
        }
        let (r, g, b) = (
            (c & 0xFF) as i32,
            ((c >> 8) & 0xFF) as i32,
            ((c >> 16) & 0xFF) as i32,
        );
        (r - BRAND.0 as i32).abs() < 24
            && (g - BRAND.1 as i32).abs() < 24
            && (b - BRAND.2 as i32).abs() < 24
    }
}

pub struct VirtualKey;
impl VirtualKey {
    pub const D: VIRTUAL_KEY = VIRTUAL_KEY(0x44);
}

/// Pressiona as teclas em ordem e solta na ordem inversa (atalho).
pub fn keys(vks: &[VIRTUAL_KEY]) {
    let key = |vk: VIRTUAL_KEY, up: bool| INPUT {
        r#type: INPUT_KEYBOARD,
        Anonymous: INPUT_0 {
            ki: KEYBDINPUT {
                wVk: vk,
                wScan: 0,
                dwFlags: if up {
                    KEYEVENTF_KEYUP
                } else {
                    KEYBD_EVENT_FLAGS(0)
                },
                time: 0,
                dwExtraInfo: 0,
            },
        },
    };
    let mut inputs: Vec<INPUT> = vks.iter().map(|&k| key(k, false)).collect();
    inputs.extend(vks.iter().rev().map(|&k| key(k, true)));
    unsafe {
        SendInput(&inputs, size_of::<INPUT>() as i32);
    }
}

pub fn get_wallpaper() -> String {
    let mut buf = [0u16; 520];
    unsafe {
        let _ = SystemParametersInfoW(
            SPI_GETDESKWALLPAPER,
            buf.len() as u32,
            Some(buf.as_mut_ptr() as *mut _),
            SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS(0),
        );
    }
    let n = buf.iter().position(|&c| c == 0).unwrap_or(buf.len());
    String::from_utf16_lossy(&buf[..n])
}

pub fn set_wallpaper(path: &str) {
    let p = wide(path);
    unsafe {
        let _ = SystemParametersInfoW(
            SPI_SETDESKWALLPAPER,
            0,
            Some(p.as_ptr() as *mut _),
            SPIF_UPDATEINIFILE | SPIF_SENDCHANGE,
        );
    }
}

/// BMP 24 bits de cor sólida (64×64), sem dependências.
pub fn write_solid_bmp(path: &std::path::Path, (r, g, b): (u8, u8, u8)) {
    let (w, h) = (64u32, 64u32);
    let row = w * 3;
    let size = 54 + row * h;
    let mut d = Vec::with_capacity(size as usize);
    d.extend_from_slice(b"BM");
    d.extend_from_slice(&size.to_le_bytes());
    d.extend_from_slice(&[0; 4]);
    d.extend_from_slice(&54u32.to_le_bytes());
    d.extend_from_slice(&40u32.to_le_bytes());
    d.extend_from_slice(&(w as i32).to_le_bytes());
    d.extend_from_slice(&(h as i32).to_le_bytes());
    d.extend_from_slice(&1u16.to_le_bytes());
    d.extend_from_slice(&24u16.to_le_bytes());
    d.extend_from_slice(&[0; 24]);
    for _ in 0..w * h {
        d.extend_from_slice(&[b, g, r]);
    }
    let _ = std::fs::write(path, d);
}

/// Clique esquerdo em coordenadas de tela, devolvendo o cursor à posição original.
pub fn click_at(x: i32, y: i32) {
    use windows::Win32::Foundation::POINT;
    use windows::Win32::UI::Input::KeyboardAndMouse::{
        INPUT_MOUSE, MOUSEEVENTF_LEFTDOWN, MOUSEEVENTF_LEFTUP, MOUSEINPUT,
    };
    use windows::Win32::UI::WindowsAndMessaging::{GetCursorPos, SetCursorPos};
    let mouse = |flags| INPUT {
        r#type: INPUT_MOUSE,
        Anonymous: INPUT_0 {
            mi: MOUSEINPUT {
                dwFlags: flags,
                ..Default::default()
            },
        },
    };
    unsafe {
        let mut old = POINT::default();
        let _ = GetCursorPos(&mut old);
        let _ = SetCursorPos(x, y);
        std::thread::sleep(std::time::Duration::from_millis(50));
        SendInput(
            &[mouse(MOUSEEVENTF_LEFTDOWN), mouse(MOUSEEVENTF_LEFTUP)],
            size_of::<INPUT>() as i32,
        );
        std::thread::sleep(std::time::Duration::from_millis(50));
        let _ = SetCursorPos(old.x, old.y);
    }
}

/// A cor da marca aparece nos três cantos internos do retângulo?
pub fn brand_visible_in(r: windows::Win32::Foundation::RECT, inset: i32) -> bool {
    [
        (r.left + inset, r.top + inset),
        (r.right - inset, r.top + inset),
        (r.left + inset, r.bottom - inset),
    ]
    .into_iter()
    .all(visible_at)
}

/// Classe e título da janela em primeiro plano, para diagnóstico.
pub fn foreground_description() -> String {
    use windows::Win32::UI::WindowsAndMessaging::{
        GetClassNameW, GetForegroundWindow, GetWindowTextW,
    };
    unsafe {
        let hwnd = GetForegroundWindow();
        let mut class = [0u16; 256];
        let mut title = [0u16; 256];
        let c = GetClassNameW(hwnd, &mut class) as usize;
        let t = GetWindowTextW(hwnd, &mut title) as usize;
        format!(
            "{} \"{}\"",
            String::from_utf16_lossy(&class[..c]),
            String::from_utf16_lossy(&title[..t])
        )
    }
}

/// O desktop (Progman/WorkerW) é a janela em primeiro plano?
pub fn desktop_is_foreground() -> bool {
    let d = foreground_description();
    d.starts_with("Progman") || d.starts_with("WorkerW")
}

/// A descrição de primeiro plano indica o menu Iniciar aberto?
pub fn start_menu_is_open(foreground: &str) -> bool {
    foreground.starts_with("Windows.UI.Core.CoreWindow")
        && (foreground.contains("Iniciar")
            || foreground.contains("Start")
            || foreground.contains("Pesquisar"))
}
