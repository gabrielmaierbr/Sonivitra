//! Monitores, área de trabalho útil e DPI por monitor.
//!
//! Medidas do widget são em DIP (unidades independentes de DPI) e convertidas
//! para pixels físicos do monitor em que ele está.

use windows::Win32::Foundation::{LPARAM, POINT, RECT};
use windows::Win32::Graphics::Gdi::{
    EnumDisplayMonitors, GetMonitorInfoW, HDC, HMONITOR, MONITOR_DEFAULTTONEAREST,
    MONITOR_DEFAULTTOPRIMARY, MONITORINFOEXW, MonitorFromPoint,
};
use windows::Win32::UI::HiDpi::{GetDpiForMonitor, MDT_EFFECTIVE_DPI};
use windows::core::BOOL;

#[derive(Debug, Clone)]
pub struct MonitorInfo {
    pub handle: HMONITOR,
    /// Nome do dispositivo, ex.: `\\.\DISPLAY1` (usado para lembrar o monitor escolhido).
    pub device: String,
    pub bounds: RECT,
    /// Área útil (sem a barra de tarefas).
    pub work: RECT,
    pub dpi: u32,
    pub primary: bool,
}

impl MonitorInfo {
    pub fn scale(&self) -> f32 {
        self.dpi as f32 / 96.0
    }
    pub fn px(&self, dip: f32) -> i32 {
        (dip * self.scale()).round() as i32
    }
}

pub fn info(handle: HMONITOR) -> Option<MonitorInfo> {
    unsafe {
        let mut mi = MONITORINFOEXW::default();
        mi.monitorInfo.cbSize = size_of::<MONITORINFOEXW>() as u32;
        if !GetMonitorInfoW(handle, &mut mi as *mut _ as *mut _).as_bool() {
            return None;
        }
        let (mut dx, mut dy) = (96u32, 96u32);
        let _ = GetDpiForMonitor(handle, MDT_EFFECTIVE_DPI, &mut dx, &mut dy);
        let n = mi
            .szDevice
            .iter()
            .position(|&c| c == 0)
            .unwrap_or(mi.szDevice.len());
        Some(MonitorInfo {
            handle,
            device: String::from_utf16_lossy(&mi.szDevice[..n]),
            bounds: mi.monitorInfo.rcMonitor,
            work: mi.monitorInfo.rcWork,
            dpi: dx,
            primary: mi.monitorInfo.dwFlags & 1 != 0,
        })
    }
}

pub fn all() -> Vec<MonitorInfo> {
    unsafe extern "system" fn cb(h: HMONITOR, _: HDC, _: *mut RECT, lp: LPARAM) -> BOOL {
        unsafe { (*(lp.0 as *mut Vec<HMONITOR>)).push(h) };
        true.into()
    }
    let mut handles: Vec<HMONITOR> = Vec::new();
    unsafe {
        let _ = EnumDisplayMonitors(
            None,
            None,
            Some(cb),
            LPARAM(&mut handles as *mut _ as isize),
        );
    }
    handles.into_iter().filter_map(info).collect()
}

/// Monitor em que a janela está (o mais perto, se ela está fora da tela).
pub fn of_window(hwnd: windows::Win32::Foundation::HWND) -> Option<MonitorInfo> {
    use windows::Win32::Graphics::Gdi::{MONITOR_DEFAULTTONEAREST, MonitorFromWindow};
    info(unsafe { MonitorFromWindow(hwnd, MONITOR_DEFAULTTONEAREST) })
}

/// Monitor pelo nome do dispositivo; se ele sumiu, cai no principal (remapeamento).
pub fn by_device_or_primary(device: Option<&str>) -> MonitorInfo {
    if let Some(m) = device.and_then(|d| all().into_iter().find(|m| m.device == d)) {
        return m;
    }
    let primary = unsafe { MonitorFromPoint(POINT { x: 0, y: 0 }, MONITOR_DEFAULTTOPRIMARY) };
    info(primary).expect("monitor principal")
}

/// Retângulo em pixels físicos, ancorado à direita e centralizado verticalmente
/// na área útil, com tamanho e margem em DIP.
pub fn anchored_right_center(
    m: &MonitorInfo,
    width_dip: f32,
    height_dip: f32,
    margin_dip: f32,
) -> RECT {
    let (w, h, margin) = (m.px(width_dip), m.px(height_dip), m.px(margin_dip));
    let right = m.work.right - margin;
    let cy = (m.work.top + m.work.bottom) / 2;
    RECT {
        left: right - w,
        top: cy - h / 2,
        right,
        bottom: cy - h / 2 + h,
    }
}

/// Ponto de referência do widget na área útil do monitor.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Anchor {
    TopLeft,
    Top,
    TopRight,
    Left,
    Center,
    #[default]
    Right,
    BottomLeft,
    Bottom,
    BottomRight,
}

impl Anchor {
    pub const ALL: [Anchor; 9] = [
        Self::TopLeft,
        Self::Top,
        Self::TopRight,
        Self::Left,
        Self::Center,
        Self::Right,
        Self::BottomLeft,
        Self::Bottom,
        Self::BottomRight,
    ];

    /// Nome usado na configuração: `top-left`, `top`, …, `bottom-right`.
    pub fn name(self) -> &'static str {
        const NAMES: [&str; 9] = [
            "top-left",
            "top",
            "top-right",
            "left",
            "center",
            "right",
            "bottom-left",
            "bottom",
            "bottom-right",
        ];
        NAMES[Self::ALL.iter().position(|&a| a == self).unwrap_or(5)]
    }

    pub fn parse(s: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|a| a.name() == s)
    }

    /// Posição relativa: 0 = início, 1 = meio, 2 = fim (horizontal, vertical).
    fn grid(self) -> (i32, i32) {
        let i = Self::ALL.iter().position(|&a| a == self).unwrap_or(5) as i32;
        (i % 3, i / 3)
    }
}

/// Retângulo em pixels físicos com tamanho em DIP, preso a `anchor` na área útil
/// e deslocado por `offset_dip` (positivo afasta da borda da âncora; nas posições
/// centrais, desloca para a direita/baixo).
pub fn anchored(
    m: &MonitorInfo,
    size_dip: (f32, f32),
    anchor: Anchor,
    offset_dip: (f32, f32),
) -> RECT {
    let (w, h) = (m.px(size_dip.0), m.px(size_dip.1));
    let (dx, dy) = (m.px(offset_dip.0), m.px(offset_dip.1));
    let work = m.work;
    let (gx, gy) = anchor.grid();
    let left = match gx {
        0 => work.left + dx,
        1 => (work.left + work.right - w) / 2 + dx,
        _ => work.right - w - dx,
    };
    let top = match gy {
        0 => work.top + dy,
        1 => (work.top + work.bottom - h) / 2 + dy,
        _ => work.bottom - h - dy,
    };
    RECT {
        left,
        top,
        right: left + w,
        bottom: top + h,
    }
}

/// Monitor que contém o ponto (em pixels físicos), ou o mais próximo dele.
pub fn at_point(x: i32, y: i32) -> Option<MonitorInfo> {
    info(unsafe { MonitorFromPoint(POINT { x, y }, MONITOR_DEFAULTTONEAREST) })
}

/// Inverso de [`anchored`]: a âncora do terço da área útil em que fica o centro
/// de `rect` e o deslocamento em DIP que reproduz `rect` a partir dela.
///
/// Ancorar no ponto mais próximo mantém o widget junto da mesma borda quando a
/// resolução ou a barra de tarefas mudam.
pub fn placement_of(m: &MonitorInfo, rect: RECT) -> (Anchor, (f32, f32)) {
    let work = m.work;
    let (w, h) = (rect.right - rect.left, rect.bottom - rect.top);
    let third = |pos: i32, start: i32, end: i32| {
        let t = (pos - start) as f32 / (end - start).max(1) as f32;
        if t < 1.0 / 3.0 {
            0
        } else if t < 2.0 / 3.0 {
            1
        } else {
            2
        }
    };
    let gx = third((rect.left + rect.right) / 2, work.left, work.right);
    let gy = third((rect.top + rect.bottom) / 2, work.top, work.bottom);
    let dx = match gx {
        0 => rect.left - work.left,
        1 => rect.left - (work.left + work.right - w) / 2,
        _ => work.right - w - rect.left,
    };
    let dy = match gy {
        0 => rect.top - work.top,
        1 => rect.top - (work.top + work.bottom - h) / 2,
        _ => work.bottom - h - rect.top,
    };
    let s = m.scale();
    (
        Anchor::ALL[(gy * 3 + gx) as usize],
        (dx as f32 / s, dy as f32 / s),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    fn monitor(dpi: u32) -> MonitorInfo {
        let work = RECT {
            left: 0,
            top: 0,
            right: 2560,
            bottom: 1392,
        };
        MonitorInfo {
            handle: HMONITOR::default(),
            device: "teste".into(),
            bounds: work,
            work,
            dpi,
            primary: true,
        }
    }

    #[test]
    fn posicao_salva_reproduz_o_retangulo() {
        for dpi in [96, 120, 144] {
            let m = monitor(dpi);
            for (x, y) in [(40, 30), (1200, 600), (2000, 1100), (2100, 20), (5, 700)] {
                let r = RECT {
                    left: x,
                    top: y,
                    right: x + m.px(360.0),
                    bottom: y + m.px(136.0),
                };
                let (anchor, offset) = placement_of(&m, r);
                let back = anchored(&m, (360.0, 136.0), anchor, offset);
                assert_eq!(
                    (back.left, back.top, back.right, back.bottom),
                    (r.left, r.top, r.right, r.bottom),
                    "dpi {dpi}, {anchor:?}"
                );
            }
        }
    }

    #[test]
    fn ancora_pelo_terco_da_tela() {
        let m = monitor(96);
        let at = |x, y| {
            placement_of(
                &m,
                RECT {
                    left: x,
                    top: y,
                    right: x + 360,
                    bottom: y + 136,
                },
            )
            .0
        };
        assert_eq!(at(10, 10), Anchor::TopLeft);
        assert_eq!(at(1100, 620), Anchor::Center);
        assert_eq!(at(2150, 620), Anchor::Right);
        assert_eq!(at(2150, 1200), Anchor::BottomRight);
    }
}
