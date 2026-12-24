//! Enumeração de processos e associação aplicativo ↔ processo.
//!
//! A sessão de mídia (GSMTC) identifica o aplicativo por AUMID; a captura de
//! áudio usa PID. Este módulo faz a ponte entre os dois.

use windows::Win32::Foundation::{CloseHandle, ERROR_INSUFFICIENT_BUFFER, ERROR_SUCCESS};
use windows::Win32::Storage::Packaging::Appx::GetApplicationUserModelId;
use windows::Win32::System::Diagnostics::ToolHelp::{
    CreateToolhelp32Snapshot, PROCESSENTRY32W, Process32FirstW, Process32NextW, TH32CS_SNAPPROCESS,
};
use windows::Win32::System::Threading::{OpenProcess, PROCESS_QUERY_LIMITED_INFORMATION};
use windows::core::PWSTR;

#[derive(Debug, Clone)]
pub struct ProcessInfo {
    pub pid: u32,
    pub parent_pid: u32,
    /// Nome do executável, ex.: `Spotify.exe`.
    pub exe: String,
    /// AUMID de aplicativos empacotados (ex.: Apple Music), se houver.
    pub aumid: Option<String>,
}

/// Lista todos os processos visíveis ao usuário atual.
pub fn list_processes() -> Vec<ProcessInfo> {
    let mut out = Vec::new();
    unsafe {
        let Ok(snap) = CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0) else {
            return out;
        };
        let mut entry = PROCESSENTRY32W {
            dwSize: size_of::<PROCESSENTRY32W>() as u32,
            ..Default::default()
        };
        if Process32FirstW(snap, &mut entry).is_ok() {
            loop {
                let len = entry
                    .szExeFile
                    .iter()
                    .position(|&c| c == 0)
                    .unwrap_or(entry.szExeFile.len());
                let pid = entry.th32ProcessID;
                out.push(ProcessInfo {
                    pid,
                    parent_pid: entry.th32ParentProcessID,
                    exe: String::from_utf16_lossy(&entry.szExeFile[..len]),
                    aumid: aumid_of(pid),
                });
                if Process32NextW(snap, &mut entry).is_err() {
                    break;
                }
            }
        }
        let _ = CloseHandle(snap);
    }
    out
}

/// AUMID de um processo empacotado; `None` para Win32 clássico.
pub fn aumid_of(pid: u32) -> Option<String> {
    if pid == 0 {
        return None;
    }
    unsafe {
        let h = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid).ok()?;
        let mut len = 0u32;
        let r = GetApplicationUserModelId(h, &mut len, None);
        let result = if r == ERROR_INSUFFICIENT_BUFFER && len > 0 {
            let mut buf = vec![0u16; len as usize];
            if GetApplicationUserModelId(h, &mut len, Some(PWSTR(buf.as_mut_ptr())))
                == ERROR_SUCCESS
            {
                let n = buf.iter().position(|&c| c == 0).unwrap_or(buf.len());
                Some(String::from_utf16_lossy(&buf[..n]))
            } else {
                None
            }
        } else {
            None
        };
        let _ = CloseHandle(h);
        result
    }
}

/// Como um processo foi associado a um AUMID.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MatchKind {
    /// AUMID do processo empacotado é idêntico ao da sessão.
    PackagedAumid,
    /// AUMID da sessão é o nome do executável (Win32 clássico, ex.: `Spotify.exe`).
    ExeName,
}

/// O processo e todos os descendentes dele.
pub fn tree_of(root: u32, procs: &[ProcessInfo]) -> Vec<u32> {
    let mut out = vec![root];
    let mut i = 0;
    while i < out.len() {
        let parent = out[i];
        for p in procs {
            if p.parent_pid == parent && p.pid != parent && !out.contains(&p.pid) {
                out.push(p.pid);
            }
        }
        i += 1;
    }
    out
}

/// Processos-raiz que correspondem ao AUMID de uma sessão de mídia.
///
/// Retorna apenas raízes da árvore (processo cujo pai não está no conjunto),
/// porque a captura usa `INCLUDE_TARGET_PROCESS_TREE` e já cobre os filhos.
/// Mais de uma raiz = associação ambígua: o usuário deve escolher o processo,
/// para nunca exibir dados de outro aplicativo.
pub fn roots_for_aumid(aumid: &str, procs: &[ProcessInfo]) -> Vec<(ProcessInfo, MatchKind)> {
    let lower = aumid.to_ascii_lowercase();
    let matches: Vec<(ProcessInfo, MatchKind)> = procs
        .iter()
        .filter_map(|p| {
            if p.aumid
                .as_deref()
                .is_some_and(|a| a.eq_ignore_ascii_case(aumid))
            {
                Some((p.clone(), MatchKind::PackagedAumid))
            } else if p.aumid.is_none() && exe_matches(&lower, &p.exe) {
                Some((p.clone(), MatchKind::ExeName))
            } else {
                None
            }
        })
        .collect();
    let pids: Vec<u32> = matches.iter().map(|(p, _)| p.pid).collect();
    matches
        .into_iter()
        .filter(|(p, _)| !pids.contains(&p.parent_pid))
        .collect()
}

fn exe_matches(aumid_lower: &str, exe: &str) -> bool {
    let exe = exe.to_ascii_lowercase();
    let stem = exe.trim_end_matches(".exe");
    aumid_lower == exe || aumid_lower == stem || aumid_lower.ends_with(&format!("\\{exe}"))
}

/// Processos do aplicativo `app_id`, e só dele: pela associação direta
/// ([`roots_for_aumid`]); sem ela, pelo executável do atalho dele no menu
/// Iniciar, pelas janelas que se dizem dele ou pelo nome do executável
/// escrito no identificador. Vazio quando nada disso acha: nunca um palpite
/// que possa ser outro aplicativo.
pub fn app_roots(app_id: &str, procs: &[ProcessInfo]) -> Vec<u32> {
    let direct: Vec<u32> = roots_for_aumid(app_id, procs)
        .into_iter()
        .map(|(p, _)| p.pid)
        .collect();
    if !direct.is_empty() {
        return direct;
    }
    let by_path = shortcut_target(app_id).map_or(Vec::new(), |exe| {
        let name = exe.rsplit('\\').next().unwrap_or(&exe);
        procs
            .iter()
            .filter(|p| p.exe.eq_ignore_ascii_case(name))
            .filter(|p| image_path(p.pid).is_none_or(|i| i.eq_ignore_ascii_case(&exe)))
            .map(|p| p.pid)
            .collect()
    });
    if !by_path.is_empty() {
        return only_roots(by_path, procs);
    }
    let by_window = windows_of(app_id);
    if !by_window.is_empty() {
        return only_roots(by_window, procs);
    }
    let named = procs
        .iter()
        .filter(|p| p.aumid.is_none() && names_exe(app_id, &p.exe))
        .map(|p| p.pid)
        .collect();
    only_roots(named, procs)
}

/// Tira de `pids` os que são filhos de outro da lista.
fn only_roots(pids: Vec<u32>, procs: &[ProcessInfo]) -> Vec<u32> {
    pids.iter()
        .copied()
        .filter(|pid| {
            !procs
                .iter()
                .any(|p| p.pid == *pid && p.parent_pid != *pid && pids.contains(&p.parent_pid))
        })
        .collect()
}

/// O identificador traz o nome do executável inteiro como uma das palavras
/// (aplicativos web instalados, como `msedge.exe` em `MSEdge._crx_…`).
fn names_exe(app_id: &str, exe: &str) -> bool {
    let exe = exe.to_ascii_lowercase();
    let stem = exe.trim_end_matches(".exe");
    stem.len() >= 4
        && app_id
            .to_ascii_lowercase()
            .split(|c: char| !c.is_ascii_alphanumeric())
            .any(|word| word == stem)
}

/// Caminho completo do executável de um processo.
pub(crate) fn image_path(pid: u32) -> Option<String> {
    use windows::Win32::System::Threading::{PROCESS_NAME_WIN32, QueryFullProcessImageNameW};
    unsafe {
        let h = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid).ok()?;
        let mut buf = vec![0u16; 1024];
        let mut len = buf.len() as u32;
        let ok =
            QueryFullProcessImageNameW(h, PROCESS_NAME_WIN32, PWSTR(buf.as_mut_ptr()), &mut len);
        let _ = CloseHandle(h);
        ok.ok()?;
        Some(String::from_utf16_lossy(&buf[..len as usize]))
    }
}

/// Executável do atalho do aplicativo no menu Iniciar (o Firefox, por
/// exemplo, tem um número como identificador). A resposta é guardada.
fn shortcut_target(app_id: &str) -> Option<String> {
    use std::collections::HashMap;
    use std::sync::{Mutex, OnceLock};
    use windows::Win32::Foundation::PROPERTYKEY;
    use windows::Win32::UI::Shell::{IShellItem2, SHCreateItemFromParsingName};
    use windows::core::{GUID, HSTRING};
    /// `System.Link.TargetParsingPath`.
    const TARGET: PROPERTYKEY = PROPERTYKEY {
        fmtid: GUID::from_u128(0xB9B4B3FC_2B51_4A42_B5D8_324146AFCF25),
        pid: 2,
    };
    static KNOWN: OnceLock<Mutex<HashMap<String, Option<String>>>> = OnceLock::new();
    let known = KNOWN.get_or_init(Default::default);
    if let Some(found) = known.lock().ok()?.get(app_id) {
        return found.clone();
    }
    let path = HSTRING::from(format!("shell:AppsFolder\\{app_id}"));
    let found = unsafe {
        SHCreateItemFromParsingName::<_, _, IShellItem2>(&path, None)
            .and_then(|item| item.GetString(&TARGET))
            .ok()
            .and_then(|p| {
                let s = p.to_string().ok();
                windows::Win32::System::Com::CoTaskMemFree(Some(p.0 as *const _));
                s
            })
            .filter(|s| s.to_ascii_lowercase().ends_with(".exe"))
    };
    known.lock().ok()?.insert(app_id.into(), found.clone());
    found
}

/// Processos com uma janela que se identifica como `app_id` na barra de
/// tarefas (aplicativos web instalados e os que escolhem o identificador).
fn windows_of(app_id: &str) -> Vec<u32> {
    use windows::Win32::Foundation::{HWND, LPARAM, PROPERTYKEY};
    use windows::Win32::UI::Shell::PropertiesSystem::{
        IPropertyStore, SHGetPropertyStoreForWindow,
    };
    use windows::Win32::UI::WindowsAndMessaging::{
        EnumWindows, GetWindowThreadProcessId, IsWindowVisible,
    };
    use windows::core::{BOOL, GUID};
    /// `System.AppUserModel.ID`.
    const ID: PROPERTYKEY = PROPERTYKEY {
        fmtid: GUID::from_u128(0x9F4C2855_9F79_4B39_A8D0_E1D42DE1D5F3),
        pid: 5,
    };
    unsafe extern "system" fn each(hwnd: HWND, list: LPARAM) -> BOOL {
        let list = unsafe { &mut *(list.0 as *mut Vec<HWND>) };
        if unsafe { IsWindowVisible(hwnd) }.as_bool() {
            list.push(hwnd);
        }
        BOOL(1)
    }
    let mut windows: Vec<HWND> = Vec::new();
    let mut out = Vec::new();
    unsafe {
        let _ = EnumWindows(Some(each), LPARAM(&mut windows as *mut _ as isize));
        for hwnd in windows {
            let id = SHGetPropertyStoreForWindow::<IPropertyStore>(hwnd)
                .and_then(|store| store.GetValue(&ID))
                .map(|v| v.to_string())
                .unwrap_or_default();
            if id.is_empty() || !id.eq_ignore_ascii_case(app_id) {
                continue;
            }
            let mut pid = 0;
            GetWindowThreadProcessId(hwnd, Some(&mut pid));
            if pid != 0 && !out.contains(&pid) {
                out.push(pid);
            }
        }
    }
    out
}

/// Caminho do primeiro processo aberto com um destes nomes de executável. Só
/// os que têm o nome são consultados; os outros nem são abertos.
pub fn path_of(names: &[&str]) -> Option<std::path::PathBuf> {
    use windows::Win32::Foundation::CloseHandle;
    use windows::Win32::System::Threading::{
        OpenProcess, PROCESS_NAME_WIN32, PROCESS_QUERY_LIMITED_INFORMATION,
        QueryFullProcessImageNameW,
    };
    unsafe {
        let snap = CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0).ok()?;
        let mut entry = PROCESSENTRY32W {
            dwSize: size_of::<PROCESSENTRY32W>() as u32,
            ..Default::default()
        };
        let mut found = None;
        let mut more = Process32FirstW(snap, &mut entry).is_ok();
        while more && found.is_none() {
            let n = entry.szExeFile.iter().position(|&c| c == 0);
            let name = String::from_utf16_lossy(&entry.szExeFile[..n.unwrap_or(0)]);
            if names.iter().any(|w| w.eq_ignore_ascii_case(&name))
                && let Ok(p) = OpenProcess(
                    PROCESS_QUERY_LIMITED_INFORMATION,
                    false,
                    entry.th32ProcessID,
                )
            {
                let mut buf = [0u16; 1024];
                let mut len = buf.len() as u32;
                let out = windows::core::PWSTR(buf.as_mut_ptr());
                if QueryFullProcessImageNameW(p, PROCESS_NAME_WIN32, out, &mut len).is_ok() {
                    found = Some(String::from_utf16_lossy(&buf[..len as usize]).into());
                }
                let _ = CloseHandle(p);
            }
            more = Process32NextW(snap, &mut entry).is_ok();
        }
        let _ = CloseHandle(snap);
        found
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn process(pid: u32, parent_pid: u32, exe: &str) -> ProcessInfo {
        ProcessInfo {
            pid,
            parent_pid,
            exe: exe.into(),
            aumid: None,
        }
    }

    #[test]
    fn nunca_acha_outro_aplicativo() {
        let procs = [
            process(10, 1, "Spotify.exe"),
            process(11, 10, "Spotify.exe"),
            process(20, 1, "app.exe"),
            process(21, 1, "chrome.exe"),
            process(22, 21, "chrome.exe"),
        ];
        assert_eq!(app_roots("Spotify.exe", &procs), [10]);
        // O fim comum dos identificadores de pacote não é o nome de ninguém.
        assert!(app_roots("Empresa.Tocador_abc123!App", &procs).is_empty());
        assert!(app_roots("308046B0AF4A39CB-inexistente", &procs).is_empty());
        // Aplicativo web instalado: o navegador dele.
        assert_eq!(app_roots("Chrome._crx_inexistente", &procs), [21]);
    }
}
