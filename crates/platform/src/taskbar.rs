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
use windows::Win32::UI::WindowsAndMessaging::{FindWindowExW, FindWindowW};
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

/// As barras dos outros monitores (`Shell_SecondaryTrayWnd`), quando o Windows
/// mostra a barra em todos.
pub fn secondary(auto_hide: bool) -> Vec<Taskbar> {
    let mut out = Vec::new();
    let mut after = None;
    // O limite só evita um laço sem fim se as janelas mudarem no meio.
    for _ in 0..16 {
        let found = unsafe { FindWindowExW(None, after, w!("Shell_SecondaryTrayWnd"), None) }.ok();
        let Some(hwnd) = found.filter(|h| !h.is_invalid()) else {
            break;
        };
        after = Some(hwnd);
        let mut bar = Taskbar {
            hwnd,
            rect: RECT::default(),
            edge: Edge::Bottom,
            auto_hide,
        };
        let now = current_rect(&bar);
        let middle = ((now.left + now.right) / 2, (now.top + now.bottom) / 2);
        if let Some(m) = crate::monitor::of_window(hwnd) {
            (bar.rect, bar.edge) = docked(now, middle, m.bounds);
            out.push(bar);
        }
    }
    out
}

/// Onde a barra do tamanho de `now` fica quando exibida em `screen`, e em que
/// borda (escondida, ela está quase toda fora da tela).
fn docked(now: RECT, middle: (i32, i32), screen: RECT) -> (RECT, Edge) {
    let (w, h) = (now.right - now.left, now.bottom - now.top);
    let edge = if w >= h {
        if middle.1 > (screen.top + screen.bottom) / 2 {
            Edge::Bottom
        } else {
            Edge::Top
        }
    } else if middle.0 > (screen.left + screen.right) / 2 {
        Edge::Right
    } else {
        Edge::Left
    };
    let mut r = now;
    match edge {
        Edge::Bottom => (r.top, r.bottom) = (screen.bottom - h, screen.bottom),
        Edge::Top => (r.top, r.bottom) = (screen.top, screen.top + h),
        Edge::Left => (r.left, r.right) = (screen.left, screen.left + w),
        Edge::Right => (r.left, r.right) = (screen.right - w, screen.right),
    }
    (r, edge)
}

/// Simulação de [`centered`] (`--preview-appearance bar=center`): 0 = sem, 1 = à
/// esquerda, 2 = no centro.
pub static SIMULATED: std::sync::atomic::AtomicU8 = std::sync::atomic::AtomicU8::new(0);

/// Os aplicativos ficam no centro da barra (o normal do Windows 11) ou à
/// esquerda?
pub fn centered() -> bool {
    use windows::Win32::System::Registry::{HKEY_CURRENT_USER, RRF_RT_REG_DWORD, RegGetValueW};
    match SIMULATED.load(std::sync::atomic::Ordering::Relaxed) {
        0 => {}
        n => return n == 2,
    }
    let mut value = 1u32;
    let mut size = size_of::<u32>() as u32;
    let found = unsafe {
        RegGetValueW(
            HKEY_CURRENT_USER,
            w!(r"Software\Microsoft\Windows\CurrentVersion\Explorer\Advanced"),
            w!("TaskbarAl"),
            RRF_RT_REG_DWORD,
            None,
            Some((&raw mut value).cast()),
            Some(&mut size),
        )
    };
    found.is_err() || value != 0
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

/// De onde a onde vão os botões de aplicativos (com o Iniciar, a pesquisa e a
/// visão de tarefas), em pixels de tela.
pub fn apps_span(items: &[Item]) -> Option<(i32, i32)> {
    let ids = ["StartButton", "SearchButton", "TaskViewButton"];
    items
        .iter()
        .filter(|i| ids.contains(&i.automation_id.as_str()) || i.class.contains("TaskListButton"))
        .map(|i| (i.rect.left, i.rect.right))
        .reduce(|a, b| (a.0.min(b.0), a.1.max(b.1)))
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

/// Em qual espaço livre o widget fica.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Side {
    /// O maior.
    #[default]
    Auto,
    /// Antes dos aplicativos (só existe com eles no centro).
    Before,
    /// Entre os aplicativos e a bandeja.
    After,
}

impl Side {
    pub fn parse(s: &str) -> Self {
        match s {
            "before" => Self::Before,
            "after" => Self::After,
            _ => Self::Auto,
        }
    }

    /// O espaço `gap` é deste lado dos aplicativos?
    pub fn holds(self, gap: &Gap, apps: Option<(i32, i32)>) -> bool {
        match (self, apps) {
            (Self::Before, Some((start, _))) => gap.end <= start,
            (Self::After, Some((_, end))) => gap.start >= end,
            _ => true,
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
    pub side: Side,
    /// Quanto anda a partir do lugar escolhido, sem sair do espaço livre.
    pub shift: i32,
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

/// Escolhe o espaço livre (o maior do lado pedido; se nele não couber, o maior
/// de todos) e posiciona o widget com a altura útil total da barra. `apps` é
/// a faixa dos aplicativos ([`apps_span`]). Devolve também quanto ele pode
/// andar para cada lado a partir do lugar sem deslocamento.
///
/// Chame só com a barra pronta ([`is_ready`]); caso contrário, oculte o widget.
/// Barras laterais sempre resultam em [`OverlayPlacement::Hidden`].
pub fn place_overlay(
    bar: &Taskbar,
    gaps: &[Gap],
    apps: Option<(i32, i32)>,
    req: &OverlayRequest,
) -> (OverlayPlacement, (i32, i32)) {
    const HIDDEN: (OverlayPlacement, (i32, i32)) = (OverlayPlacement::Hidden, (0, 0));
    // Na barra lateral não há largura para um widget de mídia: fica oculto.
    if !bar.edge.is_horizontal() {
        return HIDDEN;
    }
    let fits = |g: &&Gap| g.len() >= req.min_width;
    let largest = |side: Side| {
        gaps.iter()
            .filter(fits)
            .filter(|g| side.holds(g, apps))
            .max_by_key(|g| g.len())
    };
    let Some(gap) = largest(req.side).or_else(|| largest(Side::Auto)) else {
        return HIDDEN;
    };
    let width = req.width.min(gap.len());
    let left = match req.align {
        Align::Start => gap.start,
        Align::Center => gap.start + (gap.len() - width) / 2,
        Align::End => gap.end - width,
    };
    let travel = (gap.start - left, gap.end - width - left);
    let left = left + req.shift.clamp(travel.0, travel.1);
    let rect = RECT {
        left,
        top: bar.rect.top,
        right: left + width,
        bottom: bar.rect.bottom,
    };
    let placed = if width < req.width {
        OverlayPlacement::Compact(rect)
    } else {
        OverlayPlacement::Full(rect)
    };
    (placed, travel)
}

/// Posiciona vários widgets, na ordem do pedido ([`place_overlay`]): cada um
/// ocupa um espaço livre que sobrou depois dos anteriores, separados por `spacing` pixels.
/// Os primeiros têm prioridade; os que não couberem ficam ocultos.
pub fn place_overlays(
    bar: &Taskbar,
    gaps: &[Gap],
    apps: Option<(i32, i32)>,
    reqs: &[OverlayRequest],
    spacing: i32,
) -> Vec<(OverlayPlacement, (i32, i32))> {
    let mut free: Vec<Gap> = gaps.to_vec();
    reqs.iter()
        .map(|req| {
            let placed = place_overlay(bar, &free, apps, req);
            if let OverlayPlacement::Full(r) | OverlayPlacement::Compact(r) = placed.0 {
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
            side: Side::Auto,
            shift: 0,
        }
    }

    fn rect_of(p: (OverlayPlacement, (i32, i32))) -> RECT {
        match p.0 {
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
        let p = place_overlays(&bar(), &gaps, None, &[req(400, 150), req(400, 150)], 8);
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
            None,
            &[req(400, 150), req(400, 150), req(400, 150)],
            8,
        );
        assert!(matches!(p[0].0, OverlayPlacement::Full(_)));
        assert!(matches!(p[1].0, OverlayPlacement::Compact(_)));
        assert_eq!(rect_of(p[1]).right - rect_of(p[1]).left, 292);
        assert_eq!(p[2].0, OverlayPlacement::Hidden);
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
            None,
            &[req(400, 150)],
            8,
        );
        assert_eq!(p[0].0, OverlayPlacement::Hidden);
    }

    #[test]
    fn barra_no_centro_tem_dois_lados() {
        // Aplicativos no meio: o espaço da esquerda é o maior.
        let gaps = [
            Gap {
                start: 0,
                end: 1096,
            },
            Gap {
                start: 1504,
                end: 2156,
            },
        ];
        let apps = Some((1100, 1500));
        let at = |side, align, shift| {
            let r = OverlayRequest {
                side,
                align,
                shift,
                ..req(300, 150)
            };
            let (p, travel) = place_overlay(&bar(), &gaps, apps, &r);
            (rect_of((p, travel)).left, travel)
        };
        // O de sempre: o maior espaço.
        assert_eq!(at(Side::Auto, Align::End, 0).0, 796);
        assert_eq!(at(Side::Before, Align::Start, 0), (0, (0, 796)));
        assert_eq!(at(Side::After, Align::Start, 0).0, 1504);
        // Perto do relógio, e andando até o fim do espaço.
        assert_eq!(at(Side::After, Align::End, 0), (1856, (-352, 0)));
        assert_eq!(at(Side::After, Align::End, 50).0, 1856);
        assert_eq!(at(Side::After, Align::End, -100).0, 1756);
        // Do lado pedido não cabe: fica no outro.
        let (p, travel) = place_overlay(
            &bar(),
            &gaps[..1],
            apps,
            &OverlayRequest {
                side: Side::After,
                ..req(300, 150)
            },
        );
        assert_eq!(rect_of((p, travel)).left, 796);
    }

    #[test]
    fn barra_de_outro_monitor_escondida() {
        let screen = RECT {
            left: 2560,
            top: 0,
            right: 4480,
            bottom: 1080,
        };
        // Escondida, só dois pixels aparecem embaixo.
        let now = RECT {
            left: 2560,
            top: 1078,
            right: 4480,
            bottom: 1126,
        };
        let (r, edge) = docked(now, (3520, 1102), screen);
        assert_eq!((r.top, r.bottom, edge), (1032, 1080, Edge::Bottom));
        assert_eq!((r.left, r.right), (2560, 4480));
    }
}

// O identificador de janela é só um número; lido de outra thread, no máximo
// aponta para uma barra que já não existe (e as chamadas falham sem efeito).
unsafe impl Send for Taskbar {}

/// Leitura da barra num instante: posição, espaços livres e se já carregou.
#[derive(Debug, Clone)]
pub struct Snapshot {
    pub bar: Taskbar,
    /// Monitor em que ela está (ex.: `\\\\.\\DISPLAY1`) e se é a principal.
    pub device: String,
    pub primary: bool,
    pub gaps: Vec<Gap>,
    /// Faixa dos aplicativos ([`apps_span`]).
    pub apps: Option<(i32, i32)>,
    /// Iniciar e bandeja visíveis ([`is_ready`]).
    pub ready: bool,
    /// Pixels por DIP no monitor da barra.
    pub scale: f32,
}

/// A barra do monitor `device`, ou a principal.
pub fn on_monitor<'a>(bars: &'a [Snapshot], device: Option<&str>) -> Option<&'a Snapshot> {
    device
        .and_then(|d| bars.iter().find(|b| b.device == d))
        .or_else(|| bars.iter().find(|b| b.primary))
}

/// Última leitura das barras, para quem só quer saber como elas estão.
static LATEST: std::sync::Mutex<Vec<Snapshot>> = std::sync::Mutex::new(Vec::new());

/// As barras como estavam na última leitura do [`Watcher`]; vazio sem ele.
pub fn latest() -> Vec<Snapshot> {
    LATEST.lock().map(|l| l.clone()).unwrap_or_default()
}

/// Lê as barras em segundo plano, uma vez por segundo ou quando pedido
/// ([`Watcher::refresh`]). A leitura por UI Automation leva dezenas de
/// milissegundos e não pode travar o desenho dos widgets.
pub struct Watcher {
    latest: std::sync::Arc<std::sync::Mutex<(u64, Vec<Snapshot>)>>,
    wake: std::sync::mpsc::Sender<()>,
    /// Ler também as barras dos outros monitores.
    every: std::sync::Arc<std::sync::atomic::AtomicBool>,
    seen: u64,
}

impl Watcher {
    pub fn start() -> Self {
        use std::sync::atomic::{AtomicBool, Ordering};
        use std::sync::{Arc, Mutex, mpsc};
        let latest = Arc::new(Mutex::new((0u64, Vec::<Snapshot>::new())));
        let every = Arc::new(AtomicBool::new(false));
        let (wake, wakes) = mpsc::channel::<()>();
        let (shared, all) = (latest.clone(), every.clone());
        std::thread::Builder::new()
            .name("barra de tarefas".into())
            .spawn(move || {
                loop {
                    let before = shared.lock().unwrap().1.clone();
                    let now = read_all(all.load(Ordering::Relaxed), &before);
                    let equal = now.len() == before.len()
                        && now.iter().zip(&before).all(|(a, b)| same(a, b));
                    if !equal {
                        if let Ok(mut l) = LATEST.lock() {
                            l.clone_from(&now);
                        }
                        let mut l = shared.lock().unwrap();
                        l.0 += 1;
                        l.1 = now;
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
            every,
            seen: 0,
        }
    }

    /// Lê também as barras dos outros monitores (só se algum widget fica
    /// nelas: cada barra é uma leitura a mais).
    pub fn set_every(&self, every: bool) {
        use std::sync::atomic::Ordering;
        if self.every.swap(every, Ordering::Relaxed) != every {
            self.refresh();
        }
    }

    /// Pede uma leitura já (Explorer reiniciado, configuração mudou).
    pub fn refresh(&self) {
        let _ = self.wake.send(());
    }

    /// Leitura nova desde a última chamada, se houver; vazia = sem barra.
    pub fn take(&mut self) -> Option<Vec<Snapshot>> {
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
        && a.device == b.device
        && a.gaps == b.gaps
        && a.apps == b.apps
        && a.ready == b.ready
        && a.scale == b.scale
}

/// A barra principal e, com `every`, as outras. A que está escondida
/// continua com a leitura de `before`.
fn read_all(every: bool, before: &[Snapshot]) -> Vec<Snapshot> {
    let Ok(main) = primary() else {
        return Vec::new();
    };
    let mut bars = vec![(main, true)];
    if every {
        bars.extend(secondary(main.auto_hide).into_iter().map(|b| (b, false)));
    }
    bars.into_iter()
        .filter_map(|(bar, primary)| {
            let old = before.iter().find(|s| s.bar.hwnd == bar.hwnd);
            read_snapshot(bar, primary).or_else(|| old.cloned())
        })
        .collect()
}

/// `None` = nada novo a dizer (barra escondida).
fn read_snapshot(bar: Taskbar, primary: bool) -> Option<Snapshot> {
    let dpi = unsafe { windows::Win32::UI::HiDpi::GetDpiForWindow(bar.hwnd) };
    let scale = dpi.max(96) as f32 / 96.0;
    let items = items(&bar).unwrap_or_default();
    // As dos outros monitores podem não ter bandeja nem relógio.
    let ready =
        is_ready(&items) || (!primary && items.iter().any(|i| i.automation_id == "StartButton"));
    // Com a barra escondida ("ocultar automaticamente"), os botões não são
    // listados: a leitura anterior continua valendo até ela voltar.
    if !ready && bar.auto_hide && shown_fraction(&bar, current_rect(&bar)) < 0.95 {
        return None;
    }
    Some(Snapshot {
        device: crate::monitor::of_window(bar.hwnd)
            .map(|m| m.device)
            .unwrap_or_default(),
        primary,
        gaps: free_gaps(&bar, &items, (4.0 * scale).round() as i32),
        apps: apps_span(&items),
        ready,
        bar,
        scale,
    })
}
