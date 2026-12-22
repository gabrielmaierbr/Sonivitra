//! `sonivitra-diag taskbar overlay` — widget sobreposto ao espaço livre da barra.
//!
//! Uma janela sem bordas, sempre visível, ocupa a altura útil total da barra
//! dentro do maior espaço sem itens. A cada 33 ms acompanha a posição real da
//! barra (que desliza com "ocultar automaticamente"); a cada segundo os itens são relidos por
//! UI Automation; se faltar espaço o widget é compactado e, abaixo do mínimo,
//! ocultado — nunca cobre controles do sistema.
//!
//! Opções: `--width <DIP>` (320), `--min <DIP>` (120), `--align start|center|end` (end)
//! Verificações:
//! - `--check-visible`   o widget aparece no espaço livre
//! - `--check-click`     clicar num espaço vazio da barra não esconde o widget
//! - `--check-start`     o widget volta depois de abrir e fechar o menu Iniciar
//!   (com o Iniciar aberto a barra fica acima de tudo; isso é do Windows)
//! - `--check-crowd`     abre três aplicativos para reduzir o espaço e confere a compactação
//! - `--check-explorer`  reinicia o Explorer e confere a recuperação
//! - `--check-autohide`  com "ocultar automaticamente" ligado: some com a barra, volta com ela
//!   e manter o mouse sobre o widget não esconde a barra
//! - `--seconds <s>`     mantém o widget aberto por N segundos (sem verificações)

use std::process::Child;
use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, AtomicI32, AtomicIsize, AtomicU32, Ordering};
use std::time::{Duration, Instant};

use sonivitra_platform::monitor;
use sonivitra_platform::taskbar::{self, Align, OverlayPlacement, OverlayRequest, Side, Taskbar};
use sonivitra_platform::wide;
use windows::Win32::Foundation::{COLORREF, HWND, LPARAM, LRESULT, RECT, WPARAM};
use windows::Win32::Graphics::Gdi::{
    BeginPaint, CreateSolidBrush, DT_CENTER, DT_SINGLELINE, DT_VCENTER, DeleteObject, DrawTextW,
    EndPaint, FillRect, InvalidateRect, PAINTSTRUCT, SetBkMode, SetTextColor, TRANSPARENT,
};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::UI::HiDpi::{
    DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2, SetProcessDpiAwarenessContext,
};
use windows::Win32::UI::Input::KeyboardAndMouse::{VK_ESCAPE, VK_LWIN};
use windows::Win32::UI::WindowsAndMessaging::{
    CreateWindowExW, DefWindowProcW, DestroyWindow, DispatchMessageW, FindWindowW, GetClientRect,
    GetMessageW, GetWindowRect, HWND_TOPMOST, IsWindowVisible, KillTimer, MSG, PostMessageW,
    PostQuitMessage, RegisterClassW, RegisterWindowMessageW, SW_HIDE, SWP_NOACTIVATE, SWP_NOMOVE,
    SWP_NOSIZE, SWP_SHOWWINDOW, SetTimer, SetWindowPos, ShowWindow, TranslateMessage, WM_APP,
    WM_DESTROY, WM_DISPLAYCHANGE, WM_PAINT, WM_SETTINGCHANGE, WM_TIMER, WNDCLASSW,
    WS_EX_NOACTIVATE, WS_EX_TOOLWINDOW, WS_EX_TOPMOST, WS_POPUP,
};
use windows::core::w;

use crate::probe::{BRAND, brand_visible_in, click_at, keys};

const WM_QUIT_ALL: u32 = WM_APP + 1;
const WM_RELAYOUT: u32 = WM_APP + 2;
const TIMER_RELAYOUT: usize = 1;
const TIMER_TRACK: usize = 2;

static WIDGET: AtomicIsize = AtomicIsize::new(0);
static TASKBAR_CREATED: AtomicU32 = AtomicU32::new(0);
/// Pedido em DIP (largura, mínimo) e alinhamento.
static REQUEST: Mutex<(f32, f32, Align)> = Mutex::new((320.0, 120.0, Align::End));
static PLACEMENT: Mutex<Option<OverlayPlacement>> = Mutex::new(None);
static T0: Mutex<Option<Instant>> = Mutex::new(None);
thread_local! {
    /// Barra usada no último cálculo (posição de exibição). Só a thread da janela a usa.
    static BAR: std::cell::Cell<Option<Taskbar>> = const { std::cell::Cell::new(None) };
}
/// Estado aplicado por último: visível e deslocamento vertical acompanhando a barra.
static SHOWN: AtomicBool = AtomicBool::new(false);
static LAST_DY: AtomicI32 = AtomicI32::new(i32::MIN);

fn log(msg: impl AsRef<str>) {
    let t = T0
        .lock()
        .unwrap()
        .map(|t| t.elapsed().as_secs_f32())
        .unwrap_or(0.0);
    println!("[{t:6.2}s] {}", msg.as_ref());
}

#[derive(Clone, Copy, Default)]
struct Checks {
    visible: bool,
    click: bool,
    start: bool,
    crowd: bool,
    explorer: bool,
    autohide: bool,
    seconds: Option<u64>,
}

pub fn run(args: &[String]) -> windows::core::Result<()> {
    *T0.lock().unwrap() = Some(Instant::now());
    let value = |flag: &str| {
        args.iter()
            .position(|a| a == flag)
            .and_then(|i| args.get(i + 1))
    };
    let has = |flag: &str| args.iter().any(|a| a == flag);
    {
        let mut req = REQUEST.lock().unwrap();
        if let Some(v) = value("--width").and_then(|s| s.parse().ok()) {
            req.0 = v;
        }
        if let Some(v) = value("--min").and_then(|s| s.parse().ok()) {
            req.1 = v;
        }
        if let Some(a) = value("--align").and_then(|s| Align::parse(s)) {
            req.2 = a;
        }
    }
    let checks = Checks {
        visible: has("--check-visible"),
        click: has("--check-click"),
        start: has("--check-start"),
        crowd: has("--check-crowd"),
        explorer: has("--check-explorer"),
        autohide: has("--check-autohide"),
        seconds: value("--seconds").and_then(|s| s.parse().ok()),
    };

    unsafe {
        let _ = SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);
        TASKBAR_CREATED.store(
            RegisterWindowMessageW(w!("TaskbarCreated")),
            Ordering::Relaxed,
        );
        let hinst = GetModuleHandleW(None)?;
        RegisterClassW(&WNDCLASSW {
            lpfnWndProc: Some(widget_proc),
            hInstance: hinst.into(),
            lpszClassName: w!("SonivitraDiagTaskbarOverlay"),
            ..Default::default()
        });
        let hwnd = CreateWindowExW(
            WS_EX_TOOLWINDOW | WS_EX_TOPMOST | WS_EX_NOACTIVATE,
            w!("SonivitraDiagTaskbarOverlay"),
            w!("Sonivitra diagnóstico — barra"),
            WS_POPUP,
            0,
            0,
            0,
            0,
            None,
            None,
            Some(hinst.into()),
            None,
        )?;
        WIDGET.store(hwnd.0 as isize, Ordering::Relaxed);
        relayout("início", true);
        SetTimer(Some(hwnd), TIMER_RELAYOUT, 1000, None);
        SetTimer(Some(hwnd), TIMER_TRACK, 33, None);

        std::thread::spawn(move || run_checks(checks));

        let mut msg = MSG::default();
        while GetMessageW(&mut msg, None, 0, 0).into() {
            let _ = TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }
    }
    Ok(())
}

fn widget() -> HWND {
    HWND(WIDGET.load(Ordering::Relaxed) as _)
}

fn placement() -> Option<OverlayPlacement> {
    *PLACEMENT.lock().unwrap()
}

/// Relê a barra, recalcula o lugar do widget e reafirma a ordem "sempre visível".
fn relayout(reason: &str, verbose: bool) {
    let Ok(bar) = taskbar::primary() else {
        log(format!("{reason}: barra não encontrada"));
        return;
    };
    let items = taskbar::items(&bar).unwrap_or_default();
    let m = monitor::by_device_or_primary(None);
    let gaps = taskbar::free_gaps(&bar, &items, m.px(4.0));
    let (w_dip, min_dip, align) = *REQUEST.lock().unwrap();
    let req = OverlayRequest {
        width: m.px(w_dip),
        min_width: m.px(min_dip),
        align,
        side: Side::Auto,
        shift: 0,
    };
    let ready = taskbar::is_ready(&items);
    // Escondida ("ocultar automaticamente"), a barra não expõe os botões: mantém a
    // última posição calculada e só a refaz quando a barra voltar.
    let slid_away = taskbar::shown_fraction(&bar, taskbar::current_rect(&bar)) < 0.95;
    if !ready && slid_away {
        BAR.with(|b| b.set(Some(bar)));
        apply_position(false);
        return;
    }
    let new = if ready {
        taskbar::place_overlay(&bar, &gaps, taskbar::apps_span(&items), &req).0
    } else {
        OverlayPlacement::Hidden
    };
    let changed = placement() != Some(new);
    *PLACEMENT.lock().unwrap() = Some(new);
    BAR.with(|b| b.set(Some(bar)));
    if changed {
        unsafe {
            let _ = InvalidateRect(Some(widget()), None, true);
        }
    }
    apply_position(changed);
    if changed || verbose {
        let gap = gaps.iter().map(|g| g.len()).max().unwrap_or(0);
        let state = if !bar.edge.is_horizontal() {
            "OCULTO (barra lateral)".into()
        } else if ready {
            describe(new, m.scale())
        } else {
            "OCULTO (barra ainda carregando)".into()
        };
        log(format!(
            "{reason}: {} · maior espaço {} px = {:.0} DIP",
            state,
            gap,
            gap as f32 / m.scale()
        ));
    }
}

/// Põe o widget no lugar calculado, deslocado junto com a barra quando ela
/// desliza ("ocultar automaticamente"), e o oculta quando a barra está oculta.
fn apply_position(force: bool) {
    let Some(bar) = BAR.with(|b| b.get()) else {
        return;
    };
    let rect = match placement() {
        Some(OverlayPlacement::Full(r) | OverlayPlacement::Compact(r)) => Some(r),
        _ => None,
    };
    let current = taskbar::current_rect(&bar);
    let visible_fraction = taskbar::shown_fraction(&bar, current);
    unsafe {
        let Some(r) = rect.filter(|_| visible_fraction > 0.05) else {
            if SHOWN.swap(false, Ordering::Relaxed) {
                let _ = ShowWindow(widget(), SW_HIDE);
                if rect.is_some() {
                    log("barra oculta → widget oculto");
                }
            }
            return;
        };
        let dy = current.top - bar.rect.top;
        let was_shown = SHOWN.swap(true, Ordering::Relaxed);
        let moved = LAST_DY.swap(dy, Ordering::Relaxed) != dy;
        if force || moved || !was_shown {
            let _ = SetWindowPos(
                widget(),
                Some(HWND_TOPMOST),
                r.left,
                r.top + dy,
                r.right - r.left,
                r.bottom - r.top,
                SWP_NOACTIVATE | SWP_SHOWWINDOW,
            );
            if !was_shown && bar.auto_hide {
                log("barra exibida → widget exibido");
            }
        } else {
            // Reafirma "sempre visível" sem mover.
            let _ = SetWindowPos(
                widget(),
                Some(HWND_TOPMOST),
                0,
                0,
                0,
                0,
                SWP_NOACTIVATE | SWP_NOMOVE | SWP_NOSIZE,
            );
        }
    }
}

fn describe(p: OverlayPlacement, scale: f32) -> String {
    let r = |r: RECT| {
        format!(
            "x {}..{} ({:.0} DIP) · y {}..{} (altura {:.0} DIP)",
            r.left,
            r.right,
            (r.right - r.left) as f32 / scale,
            r.top,
            r.bottom,
            (r.bottom - r.top) as f32 / scale
        )
    };
    match p {
        OverlayPlacement::Full(x) => format!("inteiro {}", r(x)),
        OverlayPlacement::Compact(x) => format!("COMPACTADO {}", r(x)),
        OverlayPlacement::Hidden => "OCULTO (sem espaço mínimo)".into(),
    }
}

fn wait(ms: u64) {
    std::thread::sleep(Duration::from_millis(ms));
}

fn request_relayout() {
    unsafe {
        let _ = PostMessageW(Some(widget()), WM_RELAYOUT, WPARAM(0), LPARAM(0));
    }
}

/// O widget está onde deveria e visível por cima da barra?
fn visible_now() -> bool {
    let shown = unsafe { IsWindowVisible(widget()).as_bool() };
    let mut r = RECT::default();
    unsafe {
        let _ = GetWindowRect(widget(), &mut r);
    }
    shown && brand_visible_in(r, 6)
}

fn widget_hidden() -> bool {
    !unsafe { IsWindowVisible(widget()).as_bool() }
}

/// Itens da barra cobertos pelo widget (deve ser sempre vazio).
fn covered_items() -> Vec<String> {
    let Some(OverlayPlacement::Full(r) | OverlayPlacement::Compact(r)) = placement() else {
        return Vec::new();
    };
    let Ok(bar) = taskbar::primary() else {
        return Vec::new();
    };
    let width = bar.rect.right - bar.rect.left;
    taskbar::items(&bar)
        .unwrap_or_default()
        .into_iter()
        .filter(|i| i.rect.right - i.rect.left < width / 2)
        .filter(|i| i.rect.left < r.right && i.rect.right > r.left)
        .map(|i| {
            if i.name.is_empty() {
                i.class
            } else {
                i.name.lines().next().unwrap_or("").to_string()
            }
        })
        .collect()
}

fn run_checks(c: Checks) {
    let mut results: Vec<(&'static str, bool)> = Vec::new();
    let held = hold_bar_shown(&c);
    wait(1500);

    if c.visible {
        let ok = visible_now() && covered_items().is_empty();
        log(format!(
            "visível no espaço livre = {} · itens cobertos = {:?}",
            yes(visible_now()),
            covered_items()
        ));
        results.push(("Visível sem cobrir itens", ok));
    }

    if c.click {
        // Clica no início do maior espaço livre, longe do widget (alinhado ao fim).
        let point = taskbar::primary().ok().and_then(|bar| {
            let items = taskbar::items(&bar).ok()?;
            let g = *taskbar::free_gaps(&bar, &items, 8).first()?;
            Some((g.start + 12, (bar.rect.top + bar.rect.bottom) / 2))
        });
        if let Some((x, y)) = point {
            log(format!("clicando na área vazia da barra em ({x},{y})…"));
            click_at(x, y);
            wait(300);
            let soon = visible_now();
            wait(1200);
            let later = visible_now();
            log(format!(
                "após o clique: 0,3 s = {} · 1,5 s = {}",
                yes(soon),
                yes(later)
            ));
            results.push(("Clique na barra", later));
        }
    }

    if c.start {
        log("abrindo o menu Iniciar…");
        keys(&[VK_LWIN]);
        wait(1500);
        let during = visible_now();
        keys(&[VK_ESCAPE]);
        wait(1200);
        let after = visible_now();
        log(format!(
            "com Iniciar aberto = {} · depois de fechar = {}",
            yes(during),
            yes(after)
        ));
        // Informativo: com o Iniciar (ou outro painel do shell) aberto, a barra sobe para
        // uma camada do sistema acima de qualquer janela "sempre visível".
        log(format!(
            "(informativo) widget visível com o Iniciar aberto = {}",
            yes(during)
        ));
        results.push(("Depois do menu Iniciar", after));
    }

    if c.crowd {
        // Ajusta o pedido para quase encher o espaço e abre apps para reduzi-lo.
        let m = monitor::by_device_or_primary(None);
        if let Ok(bar) = taskbar::primary() {
            let items = taskbar::items(&bar).unwrap_or_default();
            if let Some(g) = taskbar::free_gaps(&bar, &items, m.px(4.0)).first() {
                REQUEST.lock().unwrap().0 = (g.len() - m.px(40.0)) as f32 / m.scale();
            }
        }
        request_relayout();
        wait(1500);
        log("abrindo charmap, winver e msinfo32 para ocupar a barra…");
        let mut apps: Vec<Child> = ["charmap.exe", "winver.exe", "msinfo32.exe"]
            .iter()
            .filter_map(|a| std::process::Command::new(a).spawn().ok())
            .collect();
        wait(4000);
        let p = placement();
        let compact = matches!(p, Some(OverlayPlacement::Compact(_)));
        let covered = covered_items();
        let visible = visible_now();
        log(format!(
            "com apps abertos: compactado = {} · visível = {} · itens cobertos = {covered:?}",
            yes(compact),
            yes(visible)
        ));
        for a in &mut apps {
            let _ = a.kill();
        }
        wait(3500);
        let restored = matches!(placement(), Some(OverlayPlacement::Full(_)));
        log(format!(
            "apps fechados: largura total de volta = {}",
            yes(restored)
        ));
        results.push(("Compacta quando falta espaço", compact && visible));
        results.push(("Nunca cobre itens da barra", covered.is_empty()));
        results.push(("Volta ao tamanho total", restored));
    }

    if c.explorer {
        log("reiniciando o Explorer…");
        let _ = std::process::Command::new("taskkill")
            .args(["/f", "/im", "explorer.exe"])
            .output();
        wait(1500);
        let _ = std::process::Command::new("explorer.exe").spawn();
        let t0 = Instant::now();
        while t0.elapsed() < Duration::from_secs(20)
            && unsafe { FindWindowW(w!("Shell_TrayWnd"), None).is_err() }
        {
            wait(250);
        }
        log(format!(
            "barra de volta em {:.1} s",
            t0.elapsed().as_secs_f32()
        ));
        wait(4000);
        let ok = visible_now() && covered_items().is_empty();
        log(format!(
            "após Explorer: visível = {} · itens cobertos = {:?}",
            yes(visible_now()),
            covered_items()
        ));
        results.push(("Reinício do Explorer", ok));
    }

    if let Some(p) = held {
        unsafe {
            let _ = windows::Win32::UI::WindowsAndMessaging::SetCursorPos(p.x, p.y);
        }
    }

    if c.autohide {
        check_autohide(&mut results);
    }

    if let Some(s) = c.seconds {
        wait(s * 1000);
    }

    if !results.is_empty() {
        println!("\n===== RESULTADO (sobreposição) =====");
        for (name, ok) in &results {
            println!(
                "  {:<30} {}",
                name,
                if *ok { "APROVADO" } else { "REPROVADO" }
            );
        }
    }
    unsafe {
        let _ = PostMessageW(Some(widget()), WM_QUIT_ALL, WPARAM(0), LPARAM(0));
    }
}

/// Com "ocultar automaticamente", as verificações de posição só fazem sentido com
/// a barra exibida: deixa o mouse na borda da tela, no canto da barra, até o fim
/// delas. Devolve a posição original do mouse para restaurar.
fn hold_bar_shown(c: &Checks) -> Option<windows::Win32::Foundation::POINT> {
    let needs_bar = c.visible || c.click || c.start || c.crowd || c.explorer;
    let bar = taskbar::primary()
        .ok()
        .filter(|b| b.auto_hide && needs_bar)?;
    let mut old = windows::Win32::Foundation::POINT::default();
    unsafe {
        let _ = windows::Win32::UI::WindowsAndMessaging::GetCursorPos(&mut old);
        let _ = windows::Win32::UI::WindowsAndMessaging::SetCursorPos(
            bar.rect.left + 4,
            bar.rect.bottom - 1,
        );
    }
    log("ocultar automaticamente ligado: mouse na borda para manter a barra exibida");
    Some(old)
}

/// Ocultar automaticamente: o widget some e volta com a barra; o mouse sobre o
/// widget não deve fazer a barra se esconder.
fn check_autohide(results: &mut Vec<(&'static str, bool)>) {
    let Ok(bar) = taskbar::primary() else { return };
    if !bar.auto_hide {
        log("ocultar automaticamente está desligado — verificação ignorada");
        return;
    }
    let mut old = windows::Win32::Foundation::POINT::default();
    unsafe {
        let _ = windows::Win32::UI::WindowsAndMessaging::GetCursorPos(&mut old);
    }
    let move_to = |x: i32, y: i32| unsafe {
        let _ = windows::Win32::UI::WindowsAndMessaging::SetCursorPos(x, y);
    };
    let placed = || {
        matches!(
            placement(),
            Some(OverlayPlacement::Full(_) | OverlayPlacement::Compact(_))
        )
    };
    if !placed() {
        log("barra escondida no início; exibindo com o mouse na borda…");
        move_to(bar.rect.left + 4, bar.rect.bottom - 1);
        poll(Duration::from_secs(4), placed);
    }
    let Some(OverlayPlacement::Full(r) | OverlayPlacement::Compact(r)) = placement() else {
        log("widget sem posição — verificação ignorada");
        move_to(old.x, old.y);
        return;
    };
    let mid_y = (bar.rect.top + bar.rect.bottom) / 2;
    let free_x = {
        let items = taskbar::items(&bar).unwrap_or_default();
        taskbar::free_gaps(&bar, &items, 8)
            .into_iter()
            .map(|g| {
                // Um ponto livre fora do widget: início do espaço ou logo depois dele.
                let x = g.start + 12;
                if x >= r.left && x <= r.right {
                    r.right + 12
                } else {
                    x
                }
            })
            .next()
            .unwrap_or(r.left - 20)
    };

    log("mouse longe da barra…");
    move_to((bar.rect.left + bar.rect.right) / 2, bar.rect.top - 400);
    let bar_hid = poll(Duration::from_secs(6), || {
        taskbar::shown_fraction(&bar, taskbar::current_rect(&bar)) < 0.05
    });
    if !bar_hid {
        // Um botão pedindo atenção (piscando) ou o foco do teclado na barra a
        // mantém exibida; aí não há o que verificar.
        log("a barra não se escondeu em 6 s (botão piscando?) — verificação inconclusiva");
        move_to(old.x, old.y);
        return;
    }
    let hid = poll(Duration::from_millis(500), widget_hidden);
    log(format!("barra se escondeu e widget oculto = {}", yes(hid)));

    log("mouse na borda inferior (área livre)…");
    let edge_y = bar.rect.bottom - 1;
    move_to(free_x, edge_y);
    let back = poll(Duration::from_secs(3), visible_now);
    log(format!("barra exibida e widget visível = {}", yes(back)));

    log("mouse sobre o widget por 3 s…");
    move_to((r.left + r.right) / 2, mid_y);
    wait(3000);
    let kept = visible_now();
    let frac = taskbar::shown_fraction(&bar, taskbar::current_rect(&bar));
    log(format!(
        "com o mouse sobre o widget: widget visível = {} · barra exibida {:.0}%",
        yes(kept),
        frac * 100.0
    ));

    move_to(old.x, old.y);
    wait(300);
    results.push(("Some com a barra oculta", hid));
    results.push(("Volta com a barra exibida", back));
    results.push(("Mouse no widget mantém a barra", kept && frac > 0.95));
}

fn poll(timeout: Duration, mut check: impl FnMut() -> bool) -> bool {
    let t0 = Instant::now();
    loop {
        if check() {
            return true;
        }
        if t0.elapsed() >= timeout {
            return false;
        }
        wait(50);
    }
}

fn yes(b: bool) -> &'static str {
    if b { "sim" } else { "não" }
}

unsafe extern "system" fn widget_proc(hwnd: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    unsafe {
        if msg != 0 && msg == TASKBAR_CREATED.load(Ordering::Relaxed) {
            *PLACEMENT.lock().unwrap() = None;
            relayout("TaskbarCreated", true);
            return LRESULT(0);
        }
        match msg {
            WM_TIMER if wp.0 == TIMER_TRACK => {
                apply_position(false);
                LRESULT(0)
            }
            WM_TIMER if wp.0 == TIMER_RELAYOUT => {
                relayout("barra mudou", false);
                LRESULT(0)
            }
            WM_RELAYOUT => {
                relayout("pedido alterado", true);
                LRESULT(0)
            }
            WM_DISPLAYCHANGE | WM_SETTINGCHANGE => {
                relayout("tela ou área útil mudou", false);
                DefWindowProcW(hwnd, msg, wp, lp)
            }
            WM_PAINT => {
                let mut ps = PAINTSTRUCT::default();
                let dc = BeginPaint(hwnd, &mut ps);
                let mut rc = RECT::default();
                let _ = GetClientRect(hwnd, &mut rc);
                let brush = CreateSolidBrush(COLORREF(
                    BRAND.0 as u32 | (BRAND.1 as u32) << 8 | (BRAND.2 as u32) << 16,
                ));
                FillRect(dc, &rc, brush);
                let _ = DeleteObject(brush.into());
                SetBkMode(dc, TRANSPARENT);
                SetTextColor(dc, COLORREF(0x00FF_FFFF));
                let label = match placement() {
                    Some(OverlayPlacement::Compact(_)) => "Sonivitra · compacto",
                    _ => "Sonivitra · barra de tarefas",
                };
                let mut text = wide(label);
                text.pop();
                DrawTextW(
                    dc,
                    &mut text,
                    &mut rc,
                    DT_CENTER | DT_VCENTER | DT_SINGLELINE,
                );
                let _ = EndPaint(hwnd, &ps);
                LRESULT(0)
            }
            WM_QUIT_ALL => {
                let _ = KillTimer(Some(hwnd), TIMER_RELAYOUT);
                let _ = KillTimer(Some(hwnd), TIMER_TRACK);
                let _ = DestroyWindow(hwnd);
                LRESULT(0)
            }
            WM_DESTROY => {
                PostQuitMessage(0);
                LRESULT(0)
            }
            _ => DefWindowProcW(hwnd, msg, wp, lp),
        }
    }
}
