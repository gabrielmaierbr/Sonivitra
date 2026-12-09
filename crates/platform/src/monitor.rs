//! Monitores, área de trabalho útil e DPI por monitor.
//!
//! Medidas do widget são em DIP (unidades independentes de DPI) e convertidas
//! para pixels físicos do monitor em que ele está (plano §4).

use windows::Win32::Foundation::{LPARAM, POINT, RECT};
use windows::Win32::Graphics::Gdi::{
    EnumDisplayMonitors, GetMonitorInfoW, HDC, HMONITOR, MONITOR_DEFAULTTOPRIMARY, MONITORINFOEXW,
    MonitorFromPoint,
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
