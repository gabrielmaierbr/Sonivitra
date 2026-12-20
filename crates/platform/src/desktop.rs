//! Integração com a camada do desktop.
//!
//! Depende de comportamento interno do Explorer (mensagem 0x052C ao Progman,
//! hierarquia WorkerW/SHELLDLL_DefView), por isso fica isolado aqui.
//! Há três estratégias; `OwnedBottom` é a recomendada no Windows 11 24H2+
//! (as outras não aparecem quando o Progman é composto por DirectComposition).

use windows::Win32::Foundation::{HWND, LPARAM, RECT, WPARAM};
use windows::Win32::Graphics::Gdi::{
    RDW_ERASE, RDW_FRAME, RDW_INVALIDATE, RDW_UPDATENOW, RedrawWindow,
};
use windows::Win32::UI::WindowsAndMessaging::{
    EnumWindows, FindWindowExW, FindWindowW, GWL_STYLE, GWLP_HWNDPARENT, GetWindowLongPtrW,
    HWND_BOTTOM, SMTO_NORMAL, SWP_FRAMECHANGED, SWP_NOACTIVATE, SWP_SHOWWINDOW,
    SendMessageTimeoutW, SetParent, SetWindowLongPtrW, SetWindowPos, WS_CHILD, WS_POPUP,
};
use windows::core::w;

/// Como o widget se prende ao desktop.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Strategy {
    /// Filho da camada do papel de parede, atrás dos ícones (estilo wallpaper engine).
    BehindIcons,
    /// Filho do mesmo pai de SHELLDLL_DefView, acima dos ícones.
    AboveIcons,
    /// Janela de nível superior, com dono = Progman, mantida no fundo da ordem Z.
    OwnedBottom,
}

impl Strategy {
    pub const ALL: [Strategy; 3] = [
        Strategy::BehindIcons,
        Strategy::AboveIcons,
        Strategy::OwnedBottom,
    ];

    pub fn parse(s: &str) -> Option<Self> {
        match s {
            "behind" => Some(Self::BehindIcons),
            "above" => Some(Self::AboveIcons),
            "owned" => Some(Self::OwnedBottom),
            _ => None,
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            Self::BehindIcons => "behind",
            Self::AboveIcons => "above",
            Self::OwnedBottom => "owned",
        }
    }
}

/// Topologia das janelas do shell encontrada após o 0x052C.
#[derive(Debug, Clone, Copy)]
pub struct ShellLayout {
    pub progman: HWND,
    /// Pai de SHELLDLL_DefView (Progman ou um WorkerW).
    pub defview_parent: HWND,
    pub defview: HWND,
    /// WorkerW que desenha o papel de parede.
    pub wallpaper_worker: Option<HWND>,
    /// `true` quando o WorkerW é filho do Progman (Windows 11 24H2+).
    pub worker_inside_progman: bool,
}

/// Pede ao Progman que crie o WorkerW do papel de parede e mapeia a hierarquia.
pub fn discover() -> windows::core::Result<ShellLayout> {
    unsafe {
        let progman = FindWindowW(w!("Progman"), None)?;
        // Mensagem não documentada usada por wallpaper engines para separar o WorkerW.
        SendMessageTimeoutW(
            progman,
            0x052C,
            WPARAM(0xD),
            LPARAM(0x1),
            SMTO_NORMAL,
            1000,
            None,
        );

        // 24H2+: WorkerW é filho do Progman.
        let inner_worker = FindWindowExW(Some(progman), None, w!("WorkerW"), None).ok();

        // Localiza a janela de nível superior que contém SHELLDLL_DefView.
        let mut found: (HWND, HWND) = (HWND::default(), HWND::default());
        let _ = EnumWindows(
            Some(enum_find_defview),
            LPARAM(&mut found as *mut _ as isize),
        );
        let (defview_parent, defview) = if found.1.is_invalid() {
            let dv = FindWindowExW(Some(progman), None, w!("SHELLDLL_DefView"), None)?;
            (progman, dv)
        } else {
            found
        };

        let wallpaper_worker = match inner_worker {
            Some(w) => Some(w),
            // Clássico: WorkerW irmão logo após o que contém DefView.
            None => FindWindowExW(None, Some(defview_parent), w!("WorkerW"), None).ok(),
        };

        Ok(ShellLayout {
            progman,
            defview_parent,
            defview,
            wallpaper_worker,
            worker_inside_progman: inner_worker.is_some(),
        })
    }
}

unsafe extern "system" fn enum_find_defview(hwnd: HWND, lparam: LPARAM) -> windows::core::BOOL {
    unsafe {
        if let Ok(dv) = FindWindowExW(Some(hwnd), None, w!("SHELLDLL_DefView"), None) {
            let out = &mut *(lparam.0 as *mut (HWND, HWND));
            *out = (hwnd, dv);
            return false.into();
        }
    }
    true.into()
}

/// Prende uma janela já criada (estilo WS_POPUP, coordenadas de tela) ao desktop.
///
/// `screen_rect` é a posição desejada em pixels físicos da tela.
pub fn attach(
    hwnd: HWND,
    strategy: Strategy,
    layout: &ShellLayout,
    screen_rect: RECT,
) -> windows::core::Result<()> {
    unsafe {
        let w = screen_rect.right - screen_rect.left;
        let h = screen_rect.bottom - screen_rect.top;
        match strategy {
            Strategy::BehindIcons | Strategy::AboveIcons => {
                let parent = match strategy {
                    Strategy::BehindIcons if !layout.worker_inside_progman => {
                        layout.wallpaper_worker.unwrap_or(layout.progman)
                    }
                    Strategy::BehindIcons => layout.progman,
                    _ => layout.defview_parent,
                };
                make_child(hwnd);
                SetParent(hwnd, Some(parent))?;
                let origin = client_origin(parent);
                let after = match strategy {
                    // 24H2+: entre DefView (ícones) e WorkerW (papel de parede).
                    Strategy::BehindIcons if layout.worker_inside_progman => Some(layout.defview),
                    Strategy::BehindIcons => Some(HWND_BOTTOM),
                    // Acima de DefView: topo dos irmãos.
                    _ => Some(HWND::default()),
                };
                SetWindowPos(
                    hwnd,
                    after,
                    screen_rect.left - origin.0,
                    screen_rect.top - origin.1,
                    w,
                    h,
                    SWP_NOACTIVATE | SWP_FRAMECHANGED | SWP_SHOWWINDOW,
                )?;
                let _ = RedrawWindow(
                    Some(hwnd),
                    None,
                    None,
                    RDW_INVALIDATE | RDW_ERASE | RDW_FRAME | RDW_UPDATENOW,
                );
            }
            Strategy::OwnedBottom => {
                SetWindowLongPtrW(hwnd, GWLP_HWNDPARENT, layout.progman.0 as isize);
                SetWindowPos(
                    hwnd,
                    Some(HWND_BOTTOM),
                    screen_rect.left,
                    screen_rect.top,
                    w,
                    h,
                    SWP_NOACTIVATE,
                )?;
            }
        }
        Ok(())
    }
}

/// Prende a janela à área de trabalho ou a solta dela. Uma janela por cima de
/// tudo precisa ficar solta: quando qualquer outra presa vai para o fundo, o
/// Windows tira o "sempre no topo" de todas as que têm a mesma dona.
pub fn set_owned(hwnd: HWND, owned: bool) {
    unsafe {
        let owner = if owned {
            FindWindowW(w!("Progman"), None).map_or(0, |h| h.0 as isize)
        } else {
            0
        };
        SetWindowLongPtrW(hwnd, GWLP_HWNDPARENT, owner);
    }
}

unsafe fn make_child(hwnd: HWND) {
    use windows::Win32::UI::WindowsAndMessaging::{
        GWL_EXSTYLE, LWA_ALPHA, SetLayeredWindowAttributes, WS_EX_LAYERED,
    };
    unsafe {
        let style = GetWindowLongPtrW(hwnd, GWL_STYLE) as u32;
        let style = (style & !WS_POPUP.0) | WS_CHILD.0;
        SetWindowLongPtrW(hwnd, GWL_STYLE, style as isize);
        // 24H2+: o Progman não tem bitmap de redirecionamento; filhos só aparecem
        // se forem camadas (layered) próprias.
        let ex = GetWindowLongPtrW(hwnd, GWL_EXSTYLE) as u32 | WS_EX_LAYERED.0;
        SetWindowLongPtrW(hwnd, GWL_EXSTYLE, ex as isize);
        let _ = SetLayeredWindowAttributes(hwnd, Default::default(), 255, LWA_ALPHA);
    }
}

/// Origem (em coordenadas de tela) da área cliente do pai.
fn client_origin(parent: HWND) -> (i32, i32) {
    use windows::Win32::Foundation::POINT;
    use windows::Win32::Graphics::Gdi::ClientToScreen;
    let mut p = POINT { x: 0, y: 0 };
    unsafe {
        let _ = ClientToScreen(parent, &mut p);
    }
    (p.x, p.y)
}
