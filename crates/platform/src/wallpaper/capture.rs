//! Programas que desenham o papel de parede numa janela atrás dos ícones: acha
//! a janela e olha as cores do que ela mostra. Serve para os que não dizem
//! qual é a imagem.

use windows::Win32::Foundation::{HWND, LPARAM, RECT};
use windows::Win32::Graphics::Gdi::{
    BI_RGB, BITMAPINFO, BITMAPINFOHEADER, CreateCompatibleBitmap, CreateCompatibleDC,
    DIB_RGB_COLORS, DeleteDC, DeleteObject, GetDC, GetDIBits, HALFTONE, HBITMAP, HGDIOBJ,
    ReleaseDC, SRCCOPY, SelectObject, SetStretchBltMode, StretchBlt,
};
use windows::Win32::Storage::Xps::{PRINT_WINDOW_FLAGS, PrintWindow};
use windows::Win32::UI::WindowsAndMessaging::{
    EnumChildWindows, FindWindowExW, FindWindowW, GA_ROOT, GetAncestor, GetClassNameW,
    GetWindowRect, GetWindowThreadProcessId, IsWindowVisible,
};
use windows::core::{BOOL, w};

use crate::appearance::Rgb;

/// Lado da miniatura.
const SIDE: i32 = 64;

/// Janelas de outros programas dentro da área de trabalho, com o lugar delas.
pub fn live_windows() -> Vec<(isize, RECT)> {
    let mut found: Vec<(isize, RECT)> = Vec::new();
    unsafe {
        let out = LPARAM(&mut found as *mut _ as isize);
        let Ok(progman) = FindWindowW(w!("Progman"), None) else {
            return found;
        };
        let mut shell = 0u32;
        GetWindowThreadProcessId(progman, Some(&mut shell));
        let _ = EnumChildWindows(Some(progman), Some(visit), out);
        // Em algumas versões do Windows, elas ficam num WorkerW à parte.
        let mut after = None;
        for _ in 0..64 {
            let Ok(worker) = FindWindowExW(None, after, w!("WorkerW"), None) else {
                break;
            };
            let _ = EnumChildWindows(Some(worker), Some(visit), out);
            after = Some(worker);
        }
        let own = std::process::id();
        found.retain(|(h, _)| {
            let mut pid = 0u32;
            GetWindowThreadProcessId(HWND(*h as *mut _), Some(&mut pid));
            pid != 0 && pid != shell && pid != own
        });
    }
    found
}

unsafe extern "system" fn visit(hwnd: HWND, out: LPARAM) -> BOOL {
    unsafe {
        let found = &mut *(out.0 as *mut Vec<(isize, RECT)>);
        let mut r = RECT::default();
        let mut class = [0u16; 32];
        let n = GetClassNameW(hwnd, &mut class) as usize;
        let class = String::from_utf16_lossy(&class[..n]);
        if class != "SHELLDLL_DefView"
            && class != "WorkerW"
            && IsWindowVisible(hwnd).as_bool()
            && GetWindowRect(hwnd, &mut r).is_ok()
        {
            found.push((hwnd.0 as isize, r));
        }
    }
    true.into()
}

/// A janela que cobre a maior parte de `screen`, se houver.
pub(super) fn covering(windows: &[(isize, RECT)], screen: RECT) -> Option<isize> {
    let area =
        |r: &RECT| i64::from((r.right - r.left).max(0)) * i64::from((r.bottom - r.top).max(0));
    let shared = |r: &RECT| {
        area(&RECT {
            left: r.left.max(screen.left),
            top: r.top.max(screen.top),
            right: r.right.min(screen.right),
            bottom: r.bottom.min(screen.bottom),
        })
    };
    windows
        .iter()
        .map(|(h, r)| (*h, shared(r)))
        .filter(|(_, a)| *a * 2 > area(&screen))
        .max_by_key(|(_, a)| *a)
        .map(|(h, _)| h)
}

/// As cores do que aparece atrás dos ícones em `area` (pixels de tela), onde
/// está a janela `hwnd`; `None` se não deu para ver nada (a captura volta
/// preta ou de uma cor só).
///
/// Olha a área de trabalho em que a janela está, já montada pelo Windows: a
/// janela sozinha costuma voltar vazia. O que está por cima (outras janelas)
/// não aparece; os ícones, sim, e pesam pouco.
pub fn window_pixels(hwnd: isize, area: RECT) -> Option<Vec<Rgb>> {
    let hwnd = HWND(hwnd as *mut _);
    let root = unsafe { GetAncestor(hwnd, GA_ROOT) };
    [root, hwnd]
        .into_iter()
        .filter(|h| !h.is_invalid())
        .find_map(|h| print(h, area))
}

fn print(hwnd: HWND, area: RECT) -> Option<Vec<Rgb>> {
    /// Pede também o que a placa de vídeo desenhou.
    const RENDER_FULL_CONTENT: PRINT_WINDOW_FLAGS = PRINT_WINDOW_FLAGS(2);
    unsafe {
        let mut r = RECT::default();
        GetWindowRect(hwnd, &mut r).ok()?;
        let (w, h) = (r.right - r.left, r.bottom - r.top);
        if w <= 0 || h <= 0 || i64::from(w) * i64::from(h) > 64_000_000 {
            return None;
        }
        let part = RECT {
            left: (area.left - r.left).clamp(0, w),
            top: (area.top - r.top).clamp(0, h),
            right: (area.right - r.left).clamp(0, w),
            bottom: (area.bottom - r.top).clamp(0, h),
        };
        if part.right <= part.left || part.bottom <= part.top {
            return None;
        }
        let screen = GetDC(None);
        let dc = CreateCompatibleDC(Some(screen));
        let bitmap = CreateCompatibleBitmap(screen, w, h);
        let old = SelectObject(dc, HGDIOBJ(bitmap.0));
        let drawn = PrintWindow(hwnd, dc, RENDER_FULL_CONTENT).as_bool();
        SelectObject(dc, old);
        let pixels = if drawn {
            bitmap_pixels(bitmap, Some(part))
        } else {
            None
        };
        let _ = DeleteObject(HGDIOBJ(bitmap.0));
        let _ = DeleteDC(dc);
        ReleaseDC(None, screen);
        pixels.filter(|p| varied(p))
    }
}

/// Há mais de uma cor (uma captura que falhou é toda igual)?
fn varied(pixels: &[Rgb]) -> bool {
    let range = |get: fn(&Rgb) -> u8| {
        let (lo, hi) = pixels
            .iter()
            .map(get)
            .fold((255u8, 0u8), |(lo, hi), v| (lo.min(v), hi.max(v)));
        hi.saturating_sub(lo)
    };
    range(|p| p.0).max(range(|p| p.1)).max(range(|p| p.2)) > 12
}

/// A imagem (ou só `part` dela) reduzida a [`SIDE`] × [`SIDE`] pixels.
pub(super) fn bitmap_pixels(bitmap: HBITMAP, part: Option<RECT>) -> Option<Vec<Rgb>> {
    use windows::Win32::Graphics::Gdi::{BITMAP, GetObjectW};
    unsafe {
        let mut info = BITMAP::default();
        let size = size_of::<BITMAP>() as i32;
        if GetObjectW(HGDIOBJ(bitmap.0), size, Some((&raw mut info).cast())) == 0 {
            return None;
        }
        let part = part.unwrap_or(RECT {
            left: 0,
            top: 0,
            right: info.bmWidth,
            bottom: info.bmHeight,
        });
        let screen = GetDC(None);
        let (from, to) = (
            CreateCompatibleDC(Some(screen)),
            CreateCompatibleDC(Some(screen)),
        );
        let small = CreateCompatibleBitmap(screen, SIDE, SIDE);
        let (old_from, old_to) = (
            SelectObject(from, HGDIOBJ(bitmap.0)),
            SelectObject(to, HGDIOBJ(small.0)),
        );
        // Faz a média dos pixels em vez de pular.
        SetStretchBltMode(to, HALFTONE);
        let ok = StretchBlt(
            to,
            0,
            0,
            SIDE,
            SIDE,
            Some(from),
            part.left,
            part.top,
            part.right - part.left,
            part.bottom - part.top,
            SRCCOPY,
        )
        .as_bool();
        SelectObject(from, old_from);
        SelectObject(to, old_to);
        let mut header = BITMAPINFO {
            bmiHeader: BITMAPINFOHEADER {
                biSize: size_of::<BITMAPINFOHEADER>() as u32,
                biWidth: SIDE,
                biHeight: SIDE,
                biPlanes: 1,
                biBitCount: 32,
                biCompression: BI_RGB.0,
                ..Default::default()
            },
            ..Default::default()
        };
        let mut buf = vec![0u8; (SIDE * SIDE * 4) as usize];
        let lines = GetDIBits(
            to,
            small,
            0,
            SIDE as u32,
            Some(buf.as_mut_ptr().cast()),
            &mut header,
            DIB_RGB_COLORS,
        );
        let _ = DeleteObject(HGDIOBJ(small.0));
        let _ = DeleteDC(from);
        let _ = DeleteDC(to);
        ReleaseDC(None, screen);
        (ok && lines > 0).then(|| {
            buf.as_chunks::<4>()
                .0
                .iter()
                .map(|p| (p[2], p[1], p[0]))
                .collect()
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn so_a_janela_que_cobre_o_monitor() {
        let r = |left, top, right, bottom| RECT {
            left,
            top,
            right,
            bottom,
        };
        let list = [
            (1, r(0, 0, 300, 200)),
            (2, r(0, 0, 1920, 1080)),
            (3, r(1920, 0, 3840, 1080)),
        ];
        assert_eq!(covering(&list, r(0, 0, 1920, 1080)), Some(2));
        assert_eq!(covering(&list, r(1920, 0, 3840, 1080)), Some(3));
        assert_eq!(covering(&list, r(-1920, 0, 0, 1080)), None);
        // Uma janela só, esticada pelos dois.
        let whole = [(9, r(0, 0, 3840, 1080))];
        assert_eq!(covering(&whole, r(1920, 0, 3840, 1080)), Some(9));
    }

    #[test]
    fn captura_vazia_nao_vale() {
        assert!(!varied(&[(0, 0, 0); 16]));
        assert!(!varied(&[(30, 30, 34); 16]));
        assert!(varied(&[(0, 0, 0), (40, 0, 0)]));
    }
}
