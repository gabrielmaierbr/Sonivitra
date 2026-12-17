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

/// "Salvar como" um estilo `.rs`, sugerindo `file_name` (e começando em
/// `folder`, se dada).
pub fn save_style(
    owner: HWND,
    title: &str,
    kind: &str,
    file_name: &str,
    folder: Option<&std::path::Path>,
) -> Option<PathBuf> {
    unsafe {
        let dialog: IFileSaveDialog =
            CoCreateInstance(&FileSaveDialog, None, CLSCTX_INPROC_SERVER).ok()?;
        let base: IFileDialog = dialog.cast().ok()?;
        prepare_with(&base, title, kind, w!("*.rs")).ok()?;
        base.SetDefaultExtension(w!("rs")).ok()?;
        if let Some(folder) = folder {
            start_in(&base, folder);
        }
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

/// "Abrir" um estilo: `.rs` e o formato anterior (`legacy`, ex.:
/// `*.sonivitra-preset`), começando em `folder` se dada.
pub fn open_style(
    owner: HWND,
    title: &str,
    kind: &str,
    legacy: &str,
    folder: Option<&std::path::Path>,
) -> Option<PathBuf> {
    let spec = HSTRING::from(format!("*.rs;{legacy}"));
    unsafe {
        let dialog: IFileOpenDialog =
            CoCreateInstance(&FileOpenDialog, None, CLSCTX_INPROC_SERVER).ok()?;
        let base: IFileDialog = dialog.cast().ok()?;
        prepare_with(&base, title, kind, PCWSTR(spec.as_ptr())).ok()?;
        if let Some(folder) = folder {
            start_in(&base, folder);
        }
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

/// "Salvar como" uma cópia de segurança, sugerindo `file_name`.
pub fn save_backup(owner: HWND, title: &str, kind: &str, file_name: &str) -> Option<PathBuf> {
    unsafe {
        let dialog: IFileSaveDialog =
            CoCreateInstance(&FileSaveDialog, None, CLSCTX_INPROC_SERVER).ok()?;
        let base: IFileDialog = dialog.cast().ok()?;
        prepare_with(&base, title, kind, w!("*.sonivitra-backup")).ok()?;
        base.SetDefaultExtension(w!("sonivitra-backup")).ok()?;
        let _ = base.SetFileName(&HSTRING::from(file_name));
        run(&base, owner)
    }
}

/// "Abrir" uma cópia de segurança.
pub fn open_backup(owner: HWND, title: &str, kind: &str) -> Option<PathBuf> {
    unsafe {
        let dialog: IFileOpenDialog =
            CoCreateInstance(&FileOpenDialog, None, CLSCTX_INPROC_SERVER).ok()?;
        let base: IFileDialog = dialog.cast().ok()?;
        prepare_with(&base, title, kind, w!("*.sonivitra-backup")).ok()?;
        run(&base, owner)
    }
}

/// "Salvar como" um widget inteiro (`.sonivitra-widget`).
pub fn save_widget(owner: HWND, title: &str, kind: &str, file_name: &str) -> Option<PathBuf> {
    unsafe {
        let dialog: IFileSaveDialog =
            CoCreateInstance(&FileSaveDialog, None, CLSCTX_INPROC_SERVER).ok()?;
        let base: IFileDialog = dialog.cast().ok()?;
        prepare_with(&base, title, kind, w!("*.sonivitra-widget")).ok()?;
        base.SetDefaultExtension(w!("sonivitra-widget")).ok()?;
        let _ = base.SetFileName(&HSTRING::from(file_name));
        run(&base, owner)
    }
}

/// "Abrir" um widget inteiro.
pub fn open_widget(owner: HWND, title: &str, kind: &str) -> Option<PathBuf> {
    unsafe {
        let dialog: IFileOpenDialog =
            CoCreateInstance(&FileOpenDialog, None, CLSCTX_INPROC_SERVER).ok()?;
        let base: IFileDialog = dialog.cast().ok()?;
        prepare_with(&base, title, kind, w!("*.sonivitra-widget")).ok()?;
        run(&base, owner)
    }
}
