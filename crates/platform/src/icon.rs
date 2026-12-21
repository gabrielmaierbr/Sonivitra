//! Ícone de um aplicativo, como o Windows o mostra no menu Iniciar.

use windows::Win32::Foundation::SIZE;
use windows::Win32::Graphics::Gdi::{
    BI_RGB, BITMAP, BITMAPINFO, BITMAPINFOHEADER, DIB_RGB_COLORS, DeleteObject, GetDC, GetDIBits,
    GetObjectW, HBITMAP, ReleaseDC,
};
use windows::Win32::UI::Shell::{
    IShellItemImageFactory, SHCreateItemFromParsingName, SIIGBF_BIGGERSIZEOK, SIIGBF_ICONONLY,
};
use windows::core::HSTRING;

use crate::process::{app_roots, image_path, list_processes};

/// Imagem em BGRA com o alfa pré-multiplicado, de cima para baixo.
#[derive(Debug, Clone, PartialEq)]
pub struct Pixels {
    pub width: u32,
    pub height: u32,
    pub data: Vec<u8>,
}

/// Lado pedido ao Windows, em pixels.
const SIDE: i32 = 128;

/// Ícone do aplicativo de uma sessão de mídia: o do menu Iniciar ou, sem um
/// atalho lá, o do executável dele. Pode demorar: chamar fora da linha
/// principal, com o COM iniciado.
pub fn of_app(app_id: &str) -> Option<Pixels> {
    if app_id.is_empty() {
        return None;
    }
    from_shell(&format!("shell:AppsFolder\\{app_id}")).or_else(|| {
        let root = app_roots(app_id, &list_processes()).into_iter().next()?;
        from_shell(&image_path(root)?)
    })
}

/// Ícone do item `path` do Windows, sem as margens vazias.
fn from_shell(path: &str) -> Option<Pixels> {
    unsafe {
        let item: IShellItemImageFactory =
            SHCreateItemFromParsingName(&HSTRING::from(path), None).ok()?;
        let size = SIZE { cx: SIDE, cy: SIDE };
        let bitmap = item
            .GetImage(size, SIIGBF_ICONONLY | SIIGBF_BIGGERSIZEOK)
            .ok()?;
        let pixels = read(bitmap);
        let _ = DeleteObject(bitmap.into());
        pixels.and_then(trim)
    }
}

fn read(bitmap: HBITMAP) -> Option<Pixels> {
    unsafe {
        let mut info = BITMAP::default();
        let n = std::mem::size_of::<BITMAP>() as i32;
        if GetObjectW(bitmap.into(), n, Some(&mut info as *mut _ as *mut _)) == 0 {
            return None;
        }
        let (w, h) = (info.bmWidth, info.bmHeight.abs());
        if w <= 0 || h <= 0 || w > 1024 || h > 1024 {
            return None;
        }
        let mut data = vec![0u8; (w * h * 4) as usize];
        let mut bi = BITMAPINFO {
            bmiHeader: BITMAPINFOHEADER {
                biSize: std::mem::size_of::<BITMAPINFOHEADER>() as u32,
                biWidth: w,
                // Negativa: de cima para baixo.
                biHeight: -h,
                biPlanes: 1,
                biBitCount: 32,
                biCompression: BI_RGB.0,
                ..Default::default()
            },
            ..Default::default()
        };
        let dc = GetDC(None);
        let lines = GetDIBits(
            dc,
            bitmap,
            0,
            h as u32,
            Some(data.as_mut_ptr() as *mut _),
            &mut bi,
            DIB_RGB_COLORS,
        );
        ReleaseDC(None, dc);
        if lines != h {
            return None;
        }
        // Ícone antigo, sem transparência: o alfa vem todo em zero.
        if data.iter().skip(3).step_by(4).all(|a| *a == 0) {
            data.iter_mut().skip(3).step_by(4).for_each(|a| *a = 255);
        }
        Some(Pixels {
            width: w as u32,
            height: h as u32,
            data,
        })
    }
}

/// Tira as bordas transparentes: cada aplicativo deixa uma margem diferente,
/// e sem ela os ícones ficam todos do mesmo tamanho. `None` se está vazio.
fn trim(p: Pixels) -> Option<Pixels> {
    let (w, h) = (p.width as usize, p.height as usize);
    let solid = |x: usize, y: usize| p.data[(y * w + x) * 4 + 3] > 12;
    let left = (0..w).find(|&x| (0..h).any(|y| solid(x, y)))?;
    let right = (0..w).rfind(|&x| (0..h).any(|y| solid(x, y)))?;
    let top = (0..h).find(|&y| (0..w).any(|x| solid(x, y)))?;
    let bottom = (0..h).rfind(|&y| (0..w).any(|x| solid(x, y)))?;
    let data = (top..=bottom)
        .flat_map(|y| {
            p.data[(y * w + left) * 4..(y * w + right + 1) * 4]
                .iter()
                .copied()
        })
        .collect();
    Some(Pixels {
        width: (right - left + 1) as u32,
        height: (bottom - top + 1) as u32,
        data,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tira_so_as_margens_vazias() {
        // 5 x 4 com um retângulo de 2 x 1 em (1, 2).
        let mut data = vec![0u8; 5 * 4 * 4];
        for x in [1usize, 2] {
            data[(2 * 5 + x) * 4..][..4].copy_from_slice(&[x as u8, 0, 0, 255]);
        }
        let p = trim(Pixels {
            width: 5,
            height: 4,
            data,
        })
        .unwrap();
        assert_eq!((p.width, p.height), (2, 1));
        assert_eq!(p.data, [1, 0, 0, 255, 2, 0, 0, 255]);
        let empty = Pixels {
            width: 3,
            height: 3,
            data: vec![0; 36],
        };
        assert_eq!(trim(empty), None);
    }

    #[test]
    fn acha_o_icone_de_um_programa_do_windows() {
        use windows::Win32::System::Com::{COINIT_APARTMENTTHREADED, CoInitializeEx};
        unsafe {
            let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
        }
        let dir = std::env::var("WINDIR").unwrap_or_else(|_| "C:\\Windows".into());
        let p = from_shell(&format!("{dir}\\explorer.exe")).unwrap();
        assert!(p.width > 16 && p.height > 16);
        assert_eq!(p.data.len(), (p.width * p.height * 4) as usize);
        assert_eq!(of_app(""), None);
    }
}
