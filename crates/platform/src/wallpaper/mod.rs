//! O papel de parede de cada monitor, de onde quer que ele venha: do Windows,
//! do Wallpaper Engine, do Lively Wallpaper ou de outro programa que desenhe
//! atrás dos ícones.
//!
//! Aqui só se descobre qual é a imagem; quem tira as cores é quem chama.

mod capture;
mod engine;
mod lively;
mod shell;

use std::path::{Path, PathBuf};
use std::time::SystemTime;

use windows::Win32::Foundation::RECT;

use crate::appearance::Rgb;
use crate::process::path_of;

pub use capture::{live_windows, window_pixels};
pub use shell::thumbnail;

/// De onde tirar a cor do papel de parede de um monitor.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Source {
    /// Uma imagem (a prévia, num papel de parede animado) e quando ela mudou.
    Image(PathBuf, Option<SystemTime>),
    /// Um arquivo de que o Windows sabe fazer uma miniatura (um vídeo).
    Video(PathBuf, Option<SystemTime>),
    /// A janela de um programa atrás dos ícones e o lugar do monitor na tela:
    /// só olhando o que aparece ali.
    Window(isize, RECT),
    /// Cor sólida, sem imagem.
    Color(Rgb),
}

impl Source {
    /// Imagem ou vídeo, conforme o arquivo.
    pub fn file(path: PathBuf) -> Self {
        let when = std::fs::metadata(&path).and_then(|m| m.modified()).ok();
        let ext = path.extension().and_then(|e| e.to_str()).unwrap_or("");
        let image = [
            "jpg", "jpeg", "jfif", "png", "bmp", "gif", "webp", "tif", "tiff", "heic", "avif",
        ];
        // O arquivo do Windows (`TranscodedWallpaper`) é uma imagem sem extensão.
        if ext.is_empty() || image.iter().any(|i| ext.eq_ignore_ascii_case(i)) {
            Self::Image(path, when)
        } else {
            Self::Video(path, when)
        }
    }
}

/// O papel de parede de um monitor.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Wallpaper {
    /// Monitor (ex.: `\\.\DISPLAY1`).
    pub device: String,
    pub primary: bool,
    /// Lugares para tirar a cor, do melhor ao último recurso.
    pub sources: Vec<Source>,
    /// Cor que o usuário escolheu para ele no programa de papel de parede.
    pub chosen: Option<Rgb>,
    /// Cor que o autor dele declarou, para quando a imagem não diz nada.
    pub declared: Option<Rgb>,
}

/// Monitor ligado, com os nomes que cada programa usa para ele.
#[derive(Debug, Clone)]
struct Screen {
    device: String,
    /// Caminho do aparelho (`\\?\DISPLAY#…`).
    path: String,
    primary: bool,
    bounds: RECT,
}

/// O que um programa de papel de parede diz de um monitor.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
struct Found {
    /// Arquivo de onde tirar a cor.
    file: Option<PathBuf>,
    chosen: Option<Rgb>,
    declared: Option<Rgb>,
}

/// Compara nomes de aparelho e caminhos: barras e maiúsculas não contam.
fn plain(s: &str) -> String {
    s.trim().replace('/', "\\").to_lowercase()
}

fn screens() -> Vec<Screen> {
    crate::monitor::all()
        .into_iter()
        .map(|m| Screen {
            path: interface_name(&m.device),
            device: m.device,
            primary: m.primary,
            bounds: m.bounds,
        })
        .collect()
}

fn interface_name(device: &str) -> String {
    use windows::Win32::Graphics::Gdi::{DISPLAY_DEVICEW, EnumDisplayDevicesW};
    use windows::Win32::UI::WindowsAndMessaging::EDD_GET_DEVICE_INTERFACE_NAME;
    let mut d = DISPLAY_DEVICEW {
        cb: size_of::<DISPLAY_DEVICEW>() as u32,
        ..Default::default()
    };
    let name = windows::core::HSTRING::from(device);
    let ok = unsafe { EnumDisplayDevicesW(&name, 0, &mut d, EDD_GET_DEVICE_INTERFACE_NAME) };
    if !ok.as_bool() {
        return String::new();
    }
    let n = d.DeviceID.iter().position(|&c| c == 0);
    String::from_utf16_lossy(&d.DeviceID[..n.unwrap_or(d.DeviceID.len())])
}

/// O papel de parede de cada monitor agora. Lê arquivos pequenos e a lista de
/// processos: chamar de tempos em tempos, fora da linha que desenha.
pub fn read() -> Vec<Wallpaper> {
    let screens = screens();
    let engine = path_of(&["wallpaper64.exe", "wallpaper32.exe"])
        .and_then(|p| engine::read(p.parent()?, &screens));
    let lively = path_of(&["Lively.exe", "livelywpf.exe"]).and_then(|_| lively::read(&screens));
    let windows = shell::read(&screens);
    // Só vale procurar a janela se algum programa está atrás dos ícones.
    let live = capture::live_windows();
    screens
        .iter()
        .enumerate()
        .map(|(i, s)| {
            let window = capture::covering(&live, s.bounds);
            let found = [&engine, &lively]
                .into_iter()
                .flatten()
                .find_map(|list: &Vec<Option<Found>>| list.get(i).cloned().flatten())
                .unwrap_or_default();
            let mut sources = Vec::new();
            sources.extend(found.file.map(Source::file));
            sources.extend(window.map(|w| Source::Window(w, s.bounds)));
            sources.extend(windows.get(i).cloned().flatten());
            sources.push(Source::Color(crate::appearance::desktop_color()));
            Wallpaper {
                device: s.device.clone(),
                primary: s.primary,
                sources,
                chosen: found.chosen,
                declared: found.declared,
            }
        })
        .collect()
}

/// Lê um JSON pequeno (com ou sem a marca de UTF-8 no começo).
fn json(path: &Path) -> Option<serde_json::Value> {
    let size = std::fs::metadata(path).ok()?.len();
    if size > 32 * 1024 * 1024 {
        return None;
    }
    let bytes = std::fs::read(path).ok()?;
    let text = bytes.strip_prefix(b"\xEF\xBB\xBF").unwrap_or(&bytes);
    serde_json::from_slice(text).ok()
}

#[cfg(test)]
fn screen(device: &str, path: &str, primary: bool) -> Screen {
    Screen {
        device: device.into(),
        path: path.into(),
        primary,
        bounds: Default::default(),
    }
}
