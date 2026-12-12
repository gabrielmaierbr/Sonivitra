//! Caixas de diálogo do Windows para escolher onde salvar ou o que abrir
//! (presets e imagens). Modais: enquanto abertas, o laço principal espera.

use std::path::PathBuf;

use windows::Win32::Foundation::HWND;
use windows::Win32::System::Com::{CLSCTX_INPROC_SERVER, CoCreateInstance, CoTaskMemFree};
use windows::Win32::UI::Shell::Common::COMDLG_FILTERSPEC;
use windows::Win32::UI::Shell::{
    FileOpenDialog, FileSaveDialog, IFileDialog, IFileOpenDialog, IFileSaveDialog, IShellItem,
    SHCreateItemFromParsingName, SIGDN_FILESYSPATH,
};
use windows::core::{HSTRING, Interface, PCWSTR, w};

fn prepare(dialog: &IFileDialog, title: &str, kind: &str) -> windows::core::Result<()> {
    prepare_with(dialog, title, kind, w!("*.sonivitra-preset"))?;
    unsafe { dialog.SetDefaultExtension(w!("sonivitra-preset")) }
}

fn prepare_with(
    dialog: &IFileDialog,
    title: &str,
    kind: &str,
    spec: PCWSTR,
) -> windows::core::Result<()> {
    let kind = HSTRING::from(kind);
    unsafe {
        dialog.SetTitle(&HSTRING::from(title))?;
        dialog.SetFileTypes(&[COMDLG_FILTERSPEC {
            pszName: PCWSTR(kind.as_ptr()),
            pszSpec: spec,
        }])?;
    }
    Ok(())
}

/// Mostra o diálogo e devolve o caminho escolhido (`None` se cancelado).
fn run(dialog: &IFileDialog, owner: HWND) -> Option<PathBuf> {
    unsafe {
        dialog.Show(Some(owner)).ok()?;
        let item = dialog.GetResult().ok()?;
        let name = item.GetDisplayName(SIGDN_FILESYSPATH).ok()?;
        let path = name.to_string().ok();
        CoTaskMemFree(Some(name.0 as *const _));
        path.map(PathBuf::from)
    }
}

/// "Salvar como", sugerindo `file_name`.
pub fn save(owner: HWND, title: &str, kind: &str, file_name: &str) -> Option<PathBuf> {
    unsafe {
        let dialog: IFileSaveDialog =
            CoCreateInstance(&FileSaveDialog, None, CLSCTX_INPROC_SERVER).ok()?;
        let base: IFileDialog = dialog.cast().ok()?;
        prepare(&base, title, kind).ok()?;
        let _ = base.SetFileName(&HSTRING::from(file_name));
        run(&base, owner)
    }
}

/// "Abrir" uma imagem (PNG, JPEG, GIF, WebP, BMP).
pub fn open_image(owner: HWND, title: &str, kind: &str) -> Option<PathBuf> {
    unsafe {
        let dialog: IFileOpenDialog =
            CoCreateInstance(&FileOpenDialog, None, CLSCTX_INPROC_SERVER).ok()?;
        let base: IFileDialog = dialog.cast().ok()?;
        prepare_with(
            &base,
            title,
            kind,
            w!("*.png;*.jpg;*.jpeg;*.gif;*.webp;*.bmp"),
        )
        .ok()?;
        run(&base, owner)
    }
}

/// "Abrir" um preset.
pub fn open(owner: HWND, title: &str, kind: &str) -> Option<PathBuf> {
    unsafe {
        let dialog: IFileOpenDialog =
            CoCreateInstance(&FileOpenDialog, None, CLSCTX_INPROC_SERVER).ok()?;
        let base: IFileDialog = dialog.cast().ok()?;
        prepare(&base, title, kind).ok()?;
        run(&base, owner)
    }
}

/// Abre o diálogo em `folder` (criada se preciso).
fn start_in(dialog: &IFileDialog, folder: &std::path::Path) {
    let _ = std::fs::create_dir_all(folder);
    let Ok(folder) = std::path::absolute(folder) else {
        return;
    };
    unsafe {
        if let Ok(item) = SHCreateItemFromParsingName::<_, _, IShellItem>(
            &HSTRING::from(folder.as_os_str()),
            None,
        ) {
            let _ = dialog.SetFolder(&item);
        }
    }
}

/// "Salvar como" um `.toml`, começando em `folder`.
pub fn save_toml(
    owner: HWND,
    title: &str,
    kind: &str,
    file_name: &str,
    folder: &std::path::Path,
) -> Option<PathBuf> {
    unsafe {
        let dialog: IFileSaveDialog =
            CoCreateInstance(&FileSaveDialog, None, CLSCTX_INPROC_SERVER).ok()?;
        let base: IFileDialog = dialog.cast().ok()?;
        prepare_with(&base, title, kind, w!("*.toml")).ok()?;
        base.SetDefaultExtension(w!("toml")).ok()?;
        start_in(&base, folder);
        let _ = base.SetFileName(&HSTRING::from(file_name));
        run(&base, owner)
    }
}

/// "Abrir" um `.toml`, começando em `folder`.
pub fn open_toml(
    owner: HWND,
    title: &str,
    kind: &str,
    folder: &std::path::Path,
) -> Option<PathBuf> {
    unsafe {
        let dialog: IFileOpenDialog =
            CoCreateInstance(&FileOpenDialog, None, CLSCTX_INPROC_SERVER).ok()?;
        let base: IFileDialog = dialog.cast().ok()?;
        prepare_with(&base, title, kind, w!("*.toml")).ok()?;
        start_in(&base, folder);
        run(&base, owner)
    }
}
