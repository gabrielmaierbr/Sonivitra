//! O papel de parede do Windows em cada monitor (também o da apresentação de
//! slides) e a miniatura que ele faz de um vídeo.

use std::path::Path;

use windows::Win32::Foundation::SIZE;
use windows::Win32::Graphics::Gdi::{DeleteObject, HGDIOBJ};
use windows::Win32::System::Com::{
    CLSCTX_ALL, COINIT_MULTITHREADED, CoCreateInstance, CoInitializeEx, CoTaskMemFree,
};
use windows::Win32::UI::Shell::{
    DesktopWallpaper, IDesktopWallpaper, IShellItemImageFactory, SHCreateItemFromParsingName,
    SIIGBF_BIGGERSIZEOK, SIIGBF_THUMBNAILONLY,
};
use windows::core::{HSTRING, PWSTR};

use super::{Screen, Source, plain};
use crate::appearance::Rgb;

fn text(p: PWSTR) -> String {
    unsafe {
        let s = p.to_string().unwrap_or_default();
        CoTaskMemFree(Some(p.0.cast()));
        s
    }
}

/// Um por monitor, na ordem de `screens`; `None` com cor sólida.
pub(super) fn read(screens: &[Screen]) -> Vec<Option<Source>> {
    let each = per_monitor(screens).unwrap_or_default();
    let whole = crate::appearance::wallpaper_file().filter(|p| p.is_file());
    (0..screens.len())
        .map(|i| {
            let own = each.get(i).cloned().flatten();
            own.or_else(|| whole.clone()).map(Source::file)
        })
        .collect()
}

fn per_monitor(screens: &[Screen]) -> windows::core::Result<Vec<Option<std::path::PathBuf>>> {
    unsafe {
        let _ = CoInitializeEx(None, COINIT_MULTITHREADED);
        let desktop: IDesktopWallpaper = CoCreateInstance(&DesktopWallpaper, None, CLSCTX_ALL)?;
        let ids: Vec<String> = (0..desktop.GetMonitorDevicePathCount()?)
            .filter_map(|i| desktop.GetMonitorDevicePathAt(i).ok())
            .map(text)
            .collect();
        Ok(screens
            .iter()
            .map(|s| {
                let id = ids.iter().find(|id| plain(id) == plain(&s.path))?;
                let file = text(desktop.GetWallpaper(&HSTRING::from(id.as_str())).ok()?);
                let path = std::path::PathBuf::from(file);
                path.is_file().then_some(path)
            })
            .collect())
    }
}

/// Pixels da miniatura que o Windows faz de `file` (um vídeo, por exemplo).
pub fn thumbnail(file: &Path) -> Option<Vec<Rgb>> {
    const SIDE: i32 = 96;
    unsafe {
        let _ = CoInitializeEx(None, COINIT_MULTITHREADED);
        let item: IShellItemImageFactory =
            SHCreateItemFromParsingName(&HSTRING::from(file.as_os_str()), None).ok()?;
        let size = SIZE { cx: SIDE, cy: SIDE };
        // Só a miniatura: o ícone do programa de vídeo não diz nada.
        let bitmap = item
            .GetImage(size, SIIGBF_THUMBNAILONLY | SIIGBF_BIGGERSIZEOK)
            .ok()?;
        let pixels = super::capture::bitmap_pixels(bitmap, None);
        let _ = DeleteObject(HGDIOBJ(bitmap.0));
        pixels
    }
}
