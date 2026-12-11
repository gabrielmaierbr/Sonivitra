//! Preferências visuais do Windows que a interface precisa respeitar: tema
//! claro/escuro, alto contraste, transparência, tamanho do texto, efeitos de
//! animação e cor de destaque.
//!
//! Tudo é lido de novo quando o Windows avisa que algo mudou
//! (`WM_SETTINGCHANGE`, `WM_SYSCOLORCHANGE`).

use windows::Win32::Graphics::Gdi::{
    COLOR_BTNFACE, COLOR_GRAYTEXT, COLOR_HIGHLIGHT, COLOR_HIGHLIGHTTEXT, COLOR_HOTLIGHT,
    COLOR_WINDOW, COLOR_WINDOWTEXT, GetSysColor, SYS_COLOR_INDEX,
};
use windows::Win32::System::Registry::{HKEY_CURRENT_USER, RRF_RT_REG_DWORD, RegGetValueW};
use windows::Win32::UI::Accessibility::{HCF_HIGHCONTRASTON, HIGHCONTRASTW};
use windows::Win32::UI::WindowsAndMessaging::{
    SPI_GETCLIENTAREAANIMATION, SPI_GETHIGHCONTRAST, SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS,
    SystemParametersInfoW,
};
use windows::core::{PCWSTR, w};

/// Cor RGB de 8 bits.
pub type Rgb = (u8, u8, u8);

/// Cores do tema de alto contraste escolhido pelo usuário.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct HighContrast {
    /// Fundo e texto das janelas.
    pub window: Rgb,
    pub text: Rgb,
    /// Seleção e texto sobre ela.
    pub highlight: Rgb,
    pub highlight_text: Rgb,
    /// Texto desabilitado.
    pub gray_text: Rgb,
    /// Links e itens com o mouse em cima.
    pub hot: Rgb,
    /// Fundo de botões.
    pub button: Rgb,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Appearance {
    /// Aplicativos em modo escuro.
    pub dark: bool,
    /// Barra de tarefas (e menu Iniciar) em modo escuro.
    pub taskbar_dark: bool,
    /// Alto contraste ligado, com as cores do tema.
    pub high_contrast: Option<HighContrast>,
    /// Efeitos de transparência ligados.
    pub transparency: bool,
    /// "Tamanho do texto" do Windows: 1.0 a 2.25.
    pub text_scale: f32,
    /// Efeitos de animação desligados: trocar estados sem movimento.
    pub reduce_motion: bool,
    /// Cor de destaque do Windows.
    pub accent: Rgb,
    /// Cor marcante do papel de parede (preenchida por quem lê a imagem).
    pub wallpaper: Option<Rgb>,
}

impl Default for Appearance {
    fn default() -> Self {
        Self {
            dark: true,
            taskbar_dark: true,
            high_contrast: None,
            transparency: true,
            text_scale: 1.0,
            reduce_motion: false,
            accent: (0x00, 0x78, 0xD4),
            wallpaper: None,
        }
    }
}

/// Arquivo do papel de parede atual; `None` com cor sólida.
pub fn wallpaper_file() -> Option<std::path::PathBuf> {
    use windows::Win32::UI::WindowsAndMessaging::SPI_GETDESKWALLPAPER;
    let mut buf = [0u16; 1024];
    unsafe {
        SystemParametersInfoW(
            SPI_GETDESKWALLPAPER,
            buf.len() as u32,
            Some(buf.as_mut_ptr().cast()),
            SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS(0),
        )
        .ok()?;
    }
    let len = buf.iter().position(|&c| c == 0).unwrap_or(buf.len());
    let path = String::from_utf16_lossy(&buf[..len]);
    (!path.trim().is_empty()).then(|| path.into())
}

/// Cor sólida da área de trabalho (sem imagem de fundo).
pub fn desktop_color() -> Rgb {
    use windows::Win32::Graphics::Gdi::COLOR_BACKGROUND;
    let c = unsafe { GetSysColor(COLOR_BACKGROUND) };
    (
        (c & 0xFF) as u8,
        ((c >> 8) & 0xFF) as u8,
        ((c >> 16) & 0xFF) as u8,
    )
}

fn dword(key: PCWSTR, value: PCWSTR) -> Option<u32> {
    let mut data = 0u32;
    let mut size = 4u32;
    unsafe {
        RegGetValueW(
            HKEY_CURRENT_USER,
            key,
            value,
            RRF_RT_REG_DWORD,
            None,
            Some(&mut data as *mut _ as *mut _),
            Some(&mut size),
        )
        .ok()
        .ok()
        .map(|_| data)
    }
}

fn sys_color(index: SYS_COLOR_INDEX) -> Rgb {
    let c = unsafe { GetSysColor(index) };
    (
        (c & 0xFF) as u8,
        ((c >> 8) & 0xFF) as u8,
        ((c >> 16) & 0xFF) as u8,
    )
}

/// Lê as preferências atuais.
pub fn read() -> Appearance {
    const PERSONALIZE: PCWSTR = w!(r"Software\Microsoft\Windows\CurrentVersion\Themes\Personalize");
    let mut hc = HIGHCONTRASTW {
        cbSize: size_of::<HIGHCONTRASTW>() as u32,
        ..Default::default()
    };
    let mut animations = windows::core::BOOL(1);
    unsafe {
        let _ = SystemParametersInfoW(
            SPI_GETHIGHCONTRAST,
            hc.cbSize,
            Some(&mut hc as *mut _ as *mut _),
            SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS(0),
        );
        let _ = SystemParametersInfoW(
            SPI_GETCLIENTAREAANIMATION,
            0,
            Some(&mut animations as *mut _ as *mut _),
            SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS(0),
        );
    }
    let high_contrast = (hc.dwFlags & HCF_HIGHCONTRASTON).0 != 0;
    // AccentColor é guardado como 0xAABBGGRR.
    let accent = dword(w!(r"Software\Microsoft\Windows\DWM"), w!("AccentColor"))
        .map(|c| {
            (
                (c & 0xFF) as u8,
                ((c >> 8) & 0xFF) as u8,
                ((c >> 16) & 0xFF) as u8,
            )
        })
        .unwrap_or(Appearance::default().accent);
    Appearance {
        dark: dword(PERSONALIZE, w!("AppsUseLightTheme")) != Some(1),
        taskbar_dark: dword(PERSONALIZE, w!("SystemUsesLightTheme")) != Some(1),
        high_contrast: high_contrast.then(|| HighContrast {
            window: sys_color(COLOR_WINDOW),
            text: sys_color(COLOR_WINDOWTEXT),
            highlight: sys_color(COLOR_HIGHLIGHT),
            highlight_text: sys_color(COLOR_HIGHLIGHTTEXT),
            gray_text: sys_color(COLOR_GRAYTEXT),
            hot: sys_color(COLOR_HOTLIGHT),
            button: sys_color(COLOR_BTNFACE),
        }),
        transparency: dword(PERSONALIZE, w!("EnableTransparency")) != Some(0),
        text_scale: dword(
            w!(r"Software\Microsoft\Accessibility"),
            w!("TextScaleFactor"),
        )
        .map_or(1.0, |p| (p as f32 / 100.0).clamp(1.0, 2.25)),
        reduce_motion: !animations.as_bool(),
        accent,
        wallpaper: None,
    }
}
