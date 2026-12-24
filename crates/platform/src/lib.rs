//! Win32 e windows-rs: janelas, DWM, desktop, barra, monitores e bandeja.
//!
//! Todo comportamento interno ou não documentado do Windows fica isolado aqui,
//! em módulos substituíveis (ver [`desktop`]).

pub mod appearance;
pub mod apps;
pub mod autostart;
pub mod awake;
pub mod desktop;
pub mod fullscreen;
pub mod http;
pub mod icon;
pub mod monitor;
pub mod process;
pub mod taskbar;
pub mod toast;
pub mod wallpaper;

/// Converte `&str` em UTF-16 terminado em zero.
pub fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(std::iter::once(0)).collect()
}
