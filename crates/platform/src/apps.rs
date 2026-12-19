//! Aplicativos com janela: o que está em uso agora e os que estão abertos
//! (para escolher onde um widget ou a ilha some).

use windows::Win32::Foundation::{HWND, LPARAM};
use windows::Win32::UI::WindowsAndMessaging::{
    EnumWindows, GW_OWNER, GWL_EXSTYLE, GetForegroundWindow, GetWindow, GetWindowLongW,
    GetWindowTextLengthW, GetWindowTextW, GetWindowThreadProcessId, IsIconic, IsWindowVisible,
    SW_RESTORE, SW_SHOWNORMAL, SetForegroundWindow, ShowWindow, WS_EX_TOOLWINDOW,
};
use windows::core::{BOOL, HSTRING, PWSTR, w};

/// Processos do Windows com janelas que não são aplicativos para escolher.
const SYSTEM: [&str; 7] = [
    "explorer.exe",
    "applicationframehost.exe",
    "textinputhost.exe",
    "shellexperiencehost.exe",
    "startmenuexperiencehost.exe",
    "searchhost.exe",
    "lockapp.exe",
];

/// Executável (em minúsculas, ex.: `chrome.exe`) da janela em primeiro
/// plano.
pub fn foreground() -> Option<String> {
    let hwnd = unsafe { GetForegroundWindow() };
    if hwnd.is_invalid() {
        return None;
    }
    crate::fullscreen::process_name(hwnd)
}

/// Janelas de aplicativo abertas (visíveis, com título, sem dona), da frente
/// para trás, com o processo de cada uma; fora as do próprio programa.
fn windows() -> Vec<(HWND, u32)> {
    unsafe extern "system" fn each(hwnd: HWND, data: LPARAM) -> BOOL {
        unsafe {
            let list = &mut *(data.0 as *mut Vec<(HWND, u32)>);
            let tool = GetWindowLongW(hwnd, GWL_EXSTYLE) as u32 & WS_EX_TOOLWINDOW.0 != 0;
            let owned = GetWindow(hwnd, GW_OWNER).is_ok_and(|o| !o.is_invalid());
            if IsWindowVisible(hwnd).as_bool() && GetWindowTextLengthW(hwnd) > 0 && !tool && !owned
            {
                let mut pid = 0u32;
                GetWindowThreadProcessId(hwnd, Some(&mut pid));
                if pid != std::process::id() {
                    list.push((hwnd, pid));
                }
            }
        }
        BOOL(1)
    }
    let mut list: Vec<(HWND, u32)> = Vec::new();
    unsafe {
        let _ = EnumWindows(Some(each), LPARAM(&mut list as *mut _ as isize));
    }
    list
}

/// Como o player foi trazido para a frente.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Activated {
    /// A janela dele, que já estava aberta.
    Window,
    /// Sem janela à vista (na bandeja, por exemplo): pedido para abrir.
    Launched,
    NotFound,
}

/// Traz para a frente o aplicativo de uma sessão de mídia (`app_id`). Com
/// várias janelas, a que tem o nome da música (`title`) no título; senão, a
/// usada por último. Chamar em resposta a um clique: o Windows só deixa
/// trocar a janela ativa quem acabou de receber um.
pub fn activate(app_id: &str, title: &str) -> Activated {
    use crate::process::{MatchKind, list_processes, roots_for_aumid, tree_of};
    let procs = list_processes();
    let roots = roots_for_aumid(app_id, &procs);
    let pids: Vec<u32> = roots
        .iter()
        .flat_map(|(p, _)| tree_of(p.pid, &procs))
        .collect();
    let title = title.trim().to_lowercase();
    let playing = |h: HWND| !title.is_empty() && caption(h).to_lowercase().contains(&title);
    let open = windows();
    let mine = || open.iter().filter(|(_, pid)| pids.contains(pid));
    let window = mine()
        .find(|(h, _)| playing(*h))
        .or_else(|| mine().next())
        // Aplicativo que não diz qual é o processo dele: só pelo título.
        .or_else(|| open.iter().find(|(h, _)| pids.is_empty() && playing(*h)));
    if let Some((h, _)) = window {
        unsafe {
            if IsIconic(*h).as_bool() {
                let _ = ShowWindow(*h, SW_RESTORE);
            }
            let _ = SetForegroundWindow(*h);
        }
        return Activated::Window;
    }
    // Abrir de novo um player que já está rodando mostra a janela dele.
    let target = match roots.first() {
        Some((_, MatchKind::PackagedAumid)) => Some(format!("shell:AppsFolder\\{app_id}")),
        Some((p, MatchKind::ExeName)) => image_path(p.pid),
        None => None,
    };
    match target {
        Some(t) if launch(&t) => Activated::Launched,
        _ => Activated::NotFound,
    }
}

fn caption(hwnd: HWND) -> String {
    let mut buf = [0u16; 512];
    let n = unsafe { GetWindowTextW(hwnd, &mut buf) }.max(0) as usize;
    String::from_utf16_lossy(&buf[..n])
}

/// Caminho do executável de um processo.
fn image_path(pid: u32) -> Option<String> {
    use windows::Win32::Foundation::CloseHandle;
    use windows::Win32::System::Threading::{
        OpenProcess, PROCESS_NAME_WIN32, PROCESS_QUERY_LIMITED_INFORMATION,
        QueryFullProcessImageNameW,
    };
    unsafe {
        let h = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid).ok()?;
        let mut buf = vec![0u16; 1024];
        let mut len = buf.len() as u32;
        let ok =
            QueryFullProcessImageNameW(h, PROCESS_NAME_WIN32, PWSTR(buf.as_mut_ptr()), &mut len)
                .is_ok();
        let _ = CloseHandle(h);
        ok.then(|| String::from_utf16_lossy(&buf[..len as usize]))
    }
}

fn launch(target: &str) -> bool {
    use windows::Win32::UI::Shell::ShellExecuteW;
    let r = unsafe {
        ShellExecuteW(
            None,
            w!("open"),
            &HSTRING::from(target),
            None,
            None,
            SW_SHOWNORMAL,
        )
    };
    // Até 32 é código de erro.
    r.0 as isize > 32
}

/// Executáveis das janelas abertas (visíveis, com título, fora as do
/// próprio programa), sem repetir, em ordem alfabética.
pub fn open() -> Vec<String> {
    let mut names: Vec<String> = windows()
        .into_iter()
        .map(|(h, _)| h)
        .filter_map(crate::fullscreen::process_name)
        .filter(|n| !SYSTEM.contains(&n.as_str()))
        .collect();
    names.sort();
    names.dedup();
    names
}
