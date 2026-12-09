//! Geometria da barra de tarefas: posição, estado e espaços livres.
//!
//! O conteúdo da barra do Windows 11 é desenhado em XAML dentro do Explorer;
//! os botões não são janelas Win32. Os itens são lidos por UI Automation
//! (API pública de acessibilidade), sem modificar o Explorer.

use windows::Win32::Foundation::{HWND, RECT};
use windows::Win32::System::Com::{
    CLSCTX_INPROC_SERVER, COINIT_MULTITHREADED, CoCreateInstance, CoInitializeEx,
};
use windows::Win32::UI::Accessibility::{CUIAutomation, IUIAutomation, TreeScope_Descendants};
use windows::Win32::UI::Shell::{
    ABE_LEFT, ABE_RIGHT, ABE_TOP, ABM_GETSTATE, ABM_GETTASKBARPOS, ABS_AUTOHIDE, APPBARDATA,
    SHAppBarMessage,
};
use windows::Win32::UI::WindowsAndMessaging::FindWindowW;
use windows::core::w;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Edge {
    Bottom,
    Top,
    Left,
    Right,
}

impl Edge {
    pub fn is_horizontal(self) -> bool {
        matches!(self, Edge::Bottom | Edge::Top)
    }
}

#[derive(Debug, Clone, Copy)]
pub struct Taskbar {
    pub hwnd: HWND,
    pub rect: RECT,
    pub edge: Edge,
    pub auto_hide: bool,
}

/// Barra de tarefas principal (`Shell_TrayWnd`).
pub fn primary() -> windows::core::Result<Taskbar> {
    unsafe {
        let hwnd = FindWindowW(w!("Shell_TrayWnd"), None)?;
        let mut data = APPBARDATA {
            cbSize: size_of::<APPBARDATA>() as u32,
            hWnd: hwnd,
            ..Default::default()
        };
        SHAppBarMessage(ABM_GETTASKBARPOS, &mut data);
        let edge = match data.uEdge {
            ABE_TOP => Edge::Top,
            ABE_LEFT => Edge::Left,
            ABE_RIGHT => Edge::Right,
            _ => Edge::Bottom,
        };
        let state = SHAppBarMessage(ABM_GETSTATE, &mut data) as u32;
        Ok(Taskbar {
            hwnd,
            rect: data.rc,
            edge,
            auto_hide: state & ABS_AUTOHIDE != 0,
        })
    }
}

/// Elemento visível dentro da barra (botão, área de notificação, relógio…).
#[derive(Debug, Clone)]
pub struct Item {
    pub name: String,
    pub class: String,
    pub automation_id: String,
    pub rect: RECT,
}

/// Lê os elementos da barra por UI Automation.
pub fn items(bar: &Taskbar) -> windows::core::Result<Vec<Item>> {
    unsafe {
        let _ = CoInitializeEx(None, COINIT_MULTITHREADED);
        let uia: IUIAutomation = CoCreateInstance(&CUIAutomation, None, CLSCTX_INPROC_SERVER)?;
        let root = uia.ElementFromHandle(bar.hwnd)?;
        let all = root.FindAll(TreeScope_Descendants, &uia.CreateTrueCondition()?)?;
        let mut out = Vec::new();
        for i in 0..all.Length()? {
            let e = all.GetElement(i)?;
            if e.CurrentIsOffscreen().map(|b| b.as_bool()).unwrap_or(false) {
                continue;
            }
            let Ok(rect) = e.CurrentBoundingRectangle() else {
                continue;
            };
            if rect.right <= rect.left || rect.bottom <= rect.top {
                continue;
            }
            out.push(Item {
                name: e
                    .CurrentName()
                    .map(|s| String::from_utf16_lossy(&s))
                    .unwrap_or_default(),
                class: e
                    .CurrentClassName()
                    .map(|s| String::from_utf16_lossy(&s))
                    .unwrap_or_default(),
                automation_id: e
                    .CurrentAutomationId()
                    .map(|s| String::from_utf16_lossy(&s))
                    .unwrap_or_default(),
                rect,
            });
        }
        Ok(out)
    }
}

/// A barra terminou de carregar? Logo após o Explorer reiniciar ela existe
/// sem itens; posicionar nesse momento cobriria a bandeja que ainda vai aparecer.
pub fn is_ready(items: &[Item]) -> bool {
    let has_start = items.iter().any(|i| i.automation_id == "StartButton");
    let has_tray = items.iter().any(|i| i.class.starts_with("SystemTray"));
    has_start && has_tray
}

/// Intervalo livre ao longo da barra horizontal, em pixels de tela.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Gap {
    pub start: i32,
    pub end: i32,
}

impl Gap {
    pub fn len(&self) -> i32 {
        self.end - self.start
    }
    pub fn is_empty(&self) -> bool {
        self.len() <= 0
    }
}

/// Espaços horizontais sem itens, do maior para o menor.
///
/// Contêineres que cobrem mais da metade da barra são ignorados (são o fundo,
/// não conteúdo). `padding` afasta o espaço livre dos itens vizinhos.
pub fn free_gaps(bar: &Taskbar, items: &[Item], padding: i32) -> Vec<Gap> {
    let r = bar.rect;
    let width = r.right - r.left;
    let mut occupied: Vec<(i32, i32)> = items
        .iter()
        .filter(|i| i.rect.right - i.rect.left < width / 2)
        .filter(|i| {
            i.rect.bottom > r.top
                && i.rect.top < r.bottom
                && i.rect.right > r.left
                && i.rect.left < r.right
        })
        .map(|i| {
            (
                i.rect.left.max(r.left) - padding,
                i.rect.right.min(r.right) + padding,
            )
        })
        .collect();
    occupied.sort();
    let mut gaps = Vec::new();
    let mut cursor = r.left;
    for (a, b) in occupied {
        if a > cursor {
            gaps.push(Gap {
                start: cursor,
                end: a,
            });
        }
        cursor = cursor.max(b);
    }
    if r.right > cursor {
        gaps.push(Gap {
            start: cursor,
            end: r.right,
        });
    }
    gaps.sort_by_key(|g| std::cmp::Reverse(g.len()));
    gaps
}

/// Alinhamento do widget dentro do espaço livre escolhido.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Align {
    /// Junto ao início do espaço (perto dos aplicativos).
    Start,
    Center,
    /// Junto ao fim do espaço (perto da bandeja).
    End,
}

impl Align {
    pub fn parse(s: &str) -> Option<Self> {
        match s {
            "start" => Some(Self::Start),
            "center" => Some(Self::Center),
            "end" => Some(Self::End),
            _ => None,
        }
    }
}

/// Pedido de espaço para um widget sobreposto, em pixels de tela.
#[derive(Debug, Clone, Copy)]
pub struct OverlayRequest {
    pub width: i32,
    /// Abaixo desta largura o widget é ocultado em vez de cobrir controles do sistema.
    pub min_width: i32,
    pub align: Align,
}

/// Onde o widget sobreposto deve ficar.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OverlayPlacement {
    /// Cabe na largura pedida.
    Full(RECT),
    /// Não cabe inteiro: compactado à largura disponível (≥ mínimo).
    Compact(RECT),
    /// Sem espaço suficiente: ocultar.
    Hidden,
}

/// Escolhe o maior espaço livre e posiciona o widget com a altura útil total da barra.
///
/// Chame só com a barra pronta ([`is_ready`]); caso contrário, oculte o widget.
/// Barras laterais sempre resultam em [`OverlayPlacement::Hidden`].
pub fn place_overlay(bar: &Taskbar, gaps: &[Gap], req: &OverlayRequest) -> OverlayPlacement {
    // Na barra lateral não há largura para um widget de mídia: fica oculto.
    if !bar.edge.is_horizontal() {
        return OverlayPlacement::Hidden;
    }
    let Some(gap) = gaps.iter().max_by_key(|g| g.len()) else {
        return OverlayPlacement::Hidden;
    };
    if gap.len() < req.min_width {
        return OverlayPlacement::Hidden;
    }
    let width = req.width.min(gap.len());
    let left = match req.align {
        Align::Start => gap.start,
        Align::Center => gap.start + (gap.len() - width) / 2,
        Align::End => gap.end - width,
    };
    let rect = RECT {
        left,
        top: bar.rect.top,
        right: left + width,
        bottom: bar.rect.bottom,
    };
    if width < req.width {
        OverlayPlacement::Compact(rect)
    } else {
        OverlayPlacement::Full(rect)
    }
}

/// Posiciona vários widgets, na ordem do pedido: cada um ocupa o maior espaço
/// livre que sobrou depois dos anteriores, separados por `spacing` pixels.
/// Os primeiros têm prioridade; os que não couberem ficam ocultos.
pub fn place_overlays(
    bar: &Taskbar,
    gaps: &[Gap],
    reqs: &[OverlayRequest],
    spacing: i32,
) -> Vec<OverlayPlacement> {
    let mut free: Vec<Gap> = gaps.to_vec();
    reqs.iter()
        .map(|req| {
            let placed = place_overlay(bar, &free, req);
            if let OverlayPlacement::Full(r) | OverlayPlacement::Compact(r) = placed {
                free = carve(&free, r.left - spacing, r.right + spacing);
            }
            placed
        })
        .collect()
}

/// Remove o intervalo `[a, b)` dos espaços livres.
fn carve(gaps: &[Gap], a: i32, b: i32) -> Vec<Gap> {
    let mut out = Vec::new();
    for g in gaps {
        if b <= g.start || a >= g.end {
            out.push(*g);
            continue;
        }
        if a > g.start {
            out.push(Gap {
                start: g.start,
                end: a,
            });
        }
        if b < g.end {
            out.push(Gap {
                start: b,
                end: g.end,
            });
        }
    }
    out
}

/// Retângulo atual da janela da barra. Com "ocultar automaticamente", ele
/// desliza para fora da tela; o retângulo de [`primary`] é sempre o de exibição.
pub fn current_rect(bar: &Taskbar) -> RECT {
    let mut r = RECT::default();
    unsafe {
        let _ = windows::Win32::UI::WindowsAndMessaging::GetWindowRect(bar.hwnd, &mut r);
    }
    r
}

/// Fração da barra visível na tela (0,0 = oculta, 1,0 = totalmente exibida),
/// comparando a posição atual com a posição de exibição.
pub fn shown_fraction(bar: &Taskbar, current: RECT) -> f32 {
    let (full, moved) = match bar.edge {
        Edge::Bottom => (
            bar.rect.bottom - bar.rect.top,
            (current.top - bar.rect.top).max(0),
        ),
        Edge::Top => (
            bar.rect.bottom - bar.rect.top,
            (bar.rect.top - current.top).max(0),
        ),
        Edge::Left => (
            bar.rect.right - bar.rect.left,
            (bar.rect.left - current.left).max(0),
        ),
        Edge::Right => (
            bar.rect.right - bar.rect.left,
            (current.left - bar.rect.left).max(0),
        ),
    };
    if full <= 0 {
        0.0
    } else {
        (1.0 - moved as f32 / full as f32).clamp(0.0, 1.0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn bar() -> Taskbar {
        Taskbar {
            hwnd: HWND::default(),
            rect: RECT {
                left: 0,
                top: 1380,
                right: 2560,
                bottom: 1440,
            },
            edge: Edge::Bottom,
            auto_hide: false,
        }
    }

    fn req(width: i32, min_width: i32) -> OverlayRequest {
        OverlayRequest {
            width,
            min_width,
            align: Align::End,
        }
    }

    fn rect_of(p: OverlayPlacement) -> RECT {
        match p {
            OverlayPlacement::Full(r) | OverlayPlacement::Compact(r) => r,
            OverlayPlacement::Hidden => panic!("esperava widget posicionado"),
        }
    }

    #[test]
    fn dois_widgets_lado_a_lado_sem_sobrepor() {
        let gaps = [Gap {
            start: 700,
            end: 2200,
        }];
        let p = place_overlays(&bar(), &gaps, &[req(400, 150), req(400, 150)], 8);
        let (a, b) = (rect_of(p[0]), rect_of(p[1]));
        assert_eq!((a.left, a.right), (1800, 2200));
        assert_eq!((b.left, b.right), (1392, 1792));
        assert!(b.right + 8 <= a.left);
    }

    #[test]
    fn segundo_compacta_e_terceiro_some_quando_falta_espaco() {
        let gaps = [Gap {
            start: 1000,
            end: 1700,
        }];
        let p = place_overlays(
            &bar(),
            &gaps,
            &[req(400, 150), req(400, 150), req(400, 150)],
            8,
        );
        assert!(matches!(p[0], OverlayPlacement::Full(_)));
        assert!(matches!(p[1], OverlayPlacement::Compact(_)));
        assert_eq!(rect_of(p[1]).right - rect_of(p[1]).left, 292);
        assert_eq!(p[2], OverlayPlacement::Hidden);
    }

    #[test]
    fn barra_lateral_oculta_todos() {
        let mut b = bar();
        b.edge = Edge::Left;
        let p = place_overlays(
            &b,
            &[Gap {
                start: 0,
                end: 2000,
            }],
            &[req(400, 150)],
            8,
        );
        assert_eq!(p, vec![OverlayPlacement::Hidden]);
    }
}

// O identificador de janela é só um número; lido de outra thread, no máximo
// aponta para uma barra que já não existe (e as chamadas falham sem efeito).
unsafe impl Send for Taskbar {}

/// Leitura da barra num instante: posição, espaços livres e se já carregou.
#[derive(Debug, Clone)]
pub struct Snapshot {
    pub bar: Taskbar,
    pub gaps: Vec<Gap>,
    /// Iniciar e bandeja visíveis ([`is_ready`]).
    pub ready: bool,
    /// Pixels por DIP no monitor da barra.
    pub scale: f32,
}

/// Lê a barra em segundo plano, uma vez por segundo ou quando pedido
/// ([`Watcher::refresh`]). A leitura por UI Automation leva dezenas de
/// milissegundos e não pode travar o desenho dos widgets.
pub struct Watcher {
    latest: std::sync::Arc<std::sync::Mutex<(u64, Option<Snapshot>)>>,
    wake: std::sync::mpsc::Sender<()>,
    seen: u64,
}

impl Watcher {
    pub fn start() -> Self {
        use std::sync::{Arc, Mutex, mpsc};
        let latest = Arc::new(Mutex::new((0u64, None::<Snapshot>)));
        let (wake, wakes) = mpsc::channel::<()>();
        let shared = latest.clone();
        std::thread::Builder::new()
            .name("barra de tarefas".into())
            .spawn(move || {
                loop {
                    if let Some(snapshot) = read_snapshot() {
                        let mut l = shared.lock().unwrap();
                        let changed = match (&l.1, &snapshot) {
                            (Some(a), Some(b)) => !same(a, b),
                            (None, None) => false,
                            _ => true,
                        };
                        if changed {
                            l.0 += 1;
                            l.1 = snapshot;
                        }
                    }
                    match wakes.recv_timeout(std::time::Duration::from_secs(1)) {
                        Err(mpsc::RecvTimeoutError::Disconnected) => break,
                        _ => while wakes.try_recv().is_ok() {},
                    }
                }
            })
            .expect("thread da barra de tarefas");
        Self {
            latest,
            wake,
            seen: 0,
        }
    }

    /// Pede uma leitura já (Explorer reiniciado, configuração mudou).
    pub fn refresh(&self) {
        let _ = self.wake.send(());
    }

    /// Leitura nova desde a última chamada, se houver.
    pub fn take(&mut self) -> Option<Option<Snapshot>> {
        let l = self.latest.lock().unwrap();
        if l.0 == self.seen {
            return None;
        }
        self.seen = l.0;
        Some(l.1.clone())
    }
}

fn same(a: &Snapshot, b: &Snapshot) -> bool {
    a.bar.hwnd == b.bar.hwnd
        && a.bar.rect == b.bar.rect
        && a.bar.edge == b.bar.edge
        && a.bar.auto_hide == b.bar.auto_hide
        && a.gaps == b.gaps
        && a.ready == b.ready
        && a.scale == b.scale
}

/// `Some(None)` = sem barra; `None` = nada novo a dizer (barra escondida).
fn read_snapshot() -> Option<Option<Snapshot>> {
    let Ok(bar) = primary() else {
        return Some(None);
    };
    let dpi = unsafe { windows::Win32::UI::HiDpi::GetDpiForWindow(bar.hwnd) };
    let scale = dpi.max(96) as f32 / 96.0;
    let items = items(&bar).unwrap_or_default();
    let ready = is_ready(&items);
    // Com a barra escondida ("ocultar automaticamente"), os botões não são
    // listados: a leitura anterior continua valendo até ela voltar.
    if !ready && bar.auto_hide && shown_fraction(&bar, current_rect(&bar)) < 0.95 {
        return None;
    }
    Some(Some(Snapshot {
        gaps: free_gaps(&bar, &items, (4.0 * scale).round() as i32),
        ready,
        bar,
        scale,
    }))
}
