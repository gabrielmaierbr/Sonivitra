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
