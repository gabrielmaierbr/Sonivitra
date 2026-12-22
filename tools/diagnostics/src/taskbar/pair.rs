//! `sonivitra-diag taskbar pair` — vários widgets dividindo a mesma barra.
//!
//! Abre `--count <n>` widgets (2) com títulos de tamanhos diferentes: o primeiro
//! curto, os demais longos, cortados com reticências. Usa
//! [`taskbar::place_overlays`] e confere:
//! - todos visíveis, sem se sobrepor e sem cobrir itens da barra;
//! - depois de fechar, nenhuma região invisível fica sobre a barra
//!   (o ponto onde cada widget estava volta a pertencer à barra).
//!
//! Opções: `--width <DIP>` (300), `--min <DIP>` (120), `--seconds <s>` mantém aberto.

use std::sync::Mutex;
use std::sync::atomic::{AtomicIsize, Ordering};
use std::time::{Duration, Instant};

use sonivitra_platform::monitor;
use sonivitra_platform::taskbar::{self, Align, OverlayPlacement, OverlayRequest, Side};
use sonivitra_platform::wide;
use windows::Win32::Foundation::{COLORREF, HWND, LPARAM, LRESULT, POINT, RECT, WPARAM};
use windows::Win32::Graphics::Gdi::{
    BeginPaint, CreateSolidBrush, DT_END_ELLIPSIS, DT_LEFT, DT_SINGLELINE, DT_VCENTER,
    DeleteObject, DrawTextW, EndPaint, FillRect, InvalidateRect, PAINTSTRUCT, SetBkMode,
    SetTextColor, TRANSPARENT,
};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::UI::HiDpi::{
    DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2, SetProcessDpiAwarenessContext,
};
use windows::Win32::UI::WindowsAndMessaging::{
    CreateWindowExW, DefWindowProcW, DestroyWindow, DispatchMessageW, GA_ROOT, GWLP_USERDATA,
    GetAncestor, GetClassNameW, GetClientRect, GetMessageW, GetWindowLongPtrW, HWND_TOPMOST,
    IsWindowVisible, KillTimer, MSG, PostMessageW, PostQuitMessage, RegisterClassW, SW_HIDE,
    SWP_NOACTIVATE, SWP_SHOWWINDOW, SetTimer, SetWindowLongPtrW, SetWindowPos, ShowWindow,
    TranslateMessage, WM_APP, WM_PAINT, WM_TIMER, WNDCLASSW, WS_EX_NOACTIVATE, WS_EX_TOOLWINDOW,
    WS_EX_TOPMOST, WS_POPUP, WindowFromPoint,
};
use windows::core::w;

use crate::probe::{BRAND, brand_visible_in};

const WM_CLOSE_ALL: u32 = WM_APP + 1;
const TIMER_RELAYOUT: usize = 1;
const MAX: usize = 4;
const CLASS: &str = "SonivitraDiagTaskbarPair";

const SHORT_TITLE: &str = "Ana";
const LONG_TITLE: &str = "Um título de faixa propositalmente muito longo — Artista com Nome Comprido feat. Outro Artista (Versão Estendida ao Vivo)";

static WIDGETS: [AtomicIsize; MAX] = [const { AtomicIsize::new(0) }; MAX];
static PLACEMENTS: Mutex<Vec<OverlayPlacement>> = Mutex::new(Vec::new());
static REQUEST: Mutex<(f32, f32)> = Mutex::new((300.0, 120.0));
static T0: Mutex<Option<Instant>> = Mutex::new(None);

fn log(msg: impl AsRef<str>) {
    let t = T0
        .lock()
        .unwrap()
        .map(|t| t.elapsed().as_secs_f32())
        .unwrap_or(0.0);
    println!("[{t:6.2}s] {}", msg.as_ref());
}

fn widget(i: usize) -> HWND {
    HWND(WIDGETS[i].load(Ordering::Relaxed) as _)
}

pub fn run(args: &[String]) -> windows::core::Result<()> {
    *T0.lock().unwrap() = Some(Instant::now());
    let value = |flag: &str| {
        args.iter()
            .position(|a| a == flag)
            .and_then(|i| args.get(i + 1))
    };
    let count = value("--count")
        .and_then(|s| s.parse().ok())
        .unwrap_or(2usize)
        .clamp(1, MAX);
    let seconds: Option<u64> = value("--seconds").and_then(|s| s.parse().ok());
    {
        let mut r = REQUEST.lock().unwrap();
        if let Some(v) = value("--width").and_then(|s| s.parse().ok()) {
            r.0 = v;
        }
        if let Some(v) = value("--min").and_then(|s| s.parse().ok()) {
            r.1 = v;
        }
    }

    unsafe {
        let _ = SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);
        let hinst = GetModuleHandleW(None)?;
        RegisterClassW(&WNDCLASSW {
            lpfnWndProc: Some(widget_proc),
            hInstance: hinst.into(),
            lpszClassName: w!("SonivitraDiagTaskbarPair"),
            ..Default::default()
        });
        for (i, slot) in WIDGETS.iter().enumerate().take(count) {
            let hwnd = CreateWindowExW(
                WS_EX_TOOLWINDOW | WS_EX_TOPMOST | WS_EX_NOACTIVATE,
                w!("SonivitraDiagTaskbarPair"),
                w!("Sonivitra diagnóstico — par na barra"),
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
            SetWindowLongPtrW(hwnd, GWLP_USERDATA, i as isize);
            slot.store(hwnd.0 as isize, Ordering::Relaxed);
        }
        relayout(count, true);
        SetTimer(Some(widget(0)), TIMER_RELAYOUT, 1000, None);
    }

    let checker = std::thread::spawn(move || {
        let results = if let Some(s) = seconds {
            std::thread::sleep(Duration::from_secs(s));
            Vec::new()
        } else {
            std::thread::sleep(Duration::from_millis(1500));
            check_open(count)
        };
        unsafe {
            let _ = PostMessageW(Some(widget(0)), WM_CLOSE_ALL, WPARAM(0), LPARAM(0));
        }
        results
    });

    unsafe {
        let mut msg = MSG::default();
        while GetMessageW(&mut msg, None, 0, 0).as_bool() {
            let _ = TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }
    }
    let mut results = checker.join().unwrap_or_default();
    if seconds.is_none() {
        results.push(("Sem regiões invisíveis ao fechar", check_closed()));
    }
    if !results.is_empty() {
        println!("\n===== RESULTADO (vários widgets) =====");
        for (name, ok) in results {
            println!("  {name:<34} {}", if ok { "APROVADO" } else { "REPROVADO" });
        }
    }
    Ok(())
}

fn relayout(count: usize, verbose: bool) {
    let Ok(bar) = taskbar::primary() else { return };
    let items = taskbar::items(&bar).unwrap_or_default();
    let m = monitor::by_device_or_primary(None);
    let (w_dip, min_dip) = *REQUEST.lock().unwrap();
    let reqs: Vec<OverlayRequest> = (0..count)
        .map(|_| OverlayRequest {
            width: m.px(w_dip),
            min_width: m.px(min_dip),
            align: Align::End,
            side: Side::Auto,
            shift: 0,
        })
        .collect();
    let placements = if taskbar::is_ready(&items) {
        let gaps = taskbar::free_gaps(&bar, &items, m.px(4.0));
        let apps = taskbar::apps_span(&items);
        taskbar::place_overlays(&bar, &gaps, apps, &reqs, m.px(8.0))
            .into_iter()
            .map(|(p, _)| p)
            .collect()
    } else {
        vec![OverlayPlacement::Hidden; count]
    };
    let changed = *PLACEMENTS.lock().unwrap() != placements;
    for (i, p) in placements.iter().enumerate() {
        unsafe {
            match *p {
                OverlayPlacement::Full(r) | OverlayPlacement::Compact(r) => {
                    let _ = SetWindowPos(
                        widget(i),
                        Some(HWND_TOPMOST),
                        r.left,
                        r.top,
                        r.right - r.left,
                        r.bottom - r.top,
                        SWP_NOACTIVATE | SWP_SHOWWINDOW,
                    );
                    if changed {
                        let _ = InvalidateRect(Some(widget(i)), None, true);
                    }
                }
                OverlayPlacement::Hidden => {
                    let _ = ShowWindow(widget(i), SW_HIDE);
                }
            }
        }
        if changed || verbose {
            log(format!("widget {}: {}", i + 1, describe(*p, m.scale())));
        }
    }
    *PLACEMENTS.lock().unwrap() = placements;
}

fn describe(p: OverlayPlacement, scale: f32) -> String {
    let r = |r: RECT| {
        format!(
            "x {}..{} ({:.0} DIP)",
            r.left,
            r.right,
            (r.right - r.left) as f32 / scale
        )
    };
    match p {
        OverlayPlacement::Full(x) => format!("inteiro {}", r(x)),
        OverlayPlacement::Compact(x) => format!("COMPACTADO {}", r(x)),
        OverlayPlacement::Hidden => "OCULTO".into(),
    }
}

fn rects() -> Vec<Option<RECT>> {
    PLACEMENTS
        .lock()
        .unwrap()
        .iter()
        .map(|p| match *p {
            OverlayPlacement::Full(r) | OverlayPlacement::Compact(r) => Some(r),
            OverlayPlacement::Hidden => None,
        })
        .collect()
}

fn check_open(count: usize) -> Vec<(&'static str, bool)> {
    let rects = rects();
    let placed: Vec<RECT> = rects.iter().flatten().copied().collect();
    // Os que receberam lugar precisam aparecer; os demais ficam ocultos por falta de espaço.
    let all_visible = rects.iter().enumerate().all(|(i, r)| {
        let shown = unsafe { IsWindowVisible(widget(i)).as_bool() };
        match r {
            Some(r) => shown && brand_visible_in(*r, 6),
            None => !shown,
        }
    });
    log(format!(
        "{} de {count} widgets com lugar na barra; os demais ocultos",
        placed.len()
    ));

    let overlap = placed.iter().enumerate().any(|(i, a)| {
        placed[i + 1..]
            .iter()
            .any(|b| a.left < b.right && b.left < a.right)
    });
    log(format!(
        "widgets se sobrepõem = {}",
        if overlap { "sim" } else { "não" }
    ));

    let covered: Vec<String> = taskbar::primary()
        .ok()
        .map(|bar| {
            let width = bar.rect.right - bar.rect.left;
            taskbar::items(&bar)
                .unwrap_or_default()
                .into_iter()
                .filter(|i| i.rect.right - i.rect.left < width / 2)
                .filter(|i| {
                    placed
                        .iter()
                        .any(|r| i.rect.left < r.right && r.left < i.rect.right)
                })
                .map(|i| i.name.lines().next().unwrap_or("").to_string())
                .collect()
        })
        .unwrap_or_default();
    log(format!("itens cobertos = {covered:?}"));

    vec![
        ("Visíveis onde há espaço", all_visible),
        ("Sem sobreposição entre widgets", !overlap),
        ("Nunca cobre itens da barra", covered.is_empty()),
    ]
}

/// Depois de fechar: o ponto central de cada widget volta a ser da barra.
fn check_closed() -> bool {
    std::thread::sleep(Duration::from_millis(400));
    let mut ok = true;
    for r in rects().into_iter().flatten() {
        let p = POINT {
            x: (r.left + r.right) / 2,
            y: (r.top + r.bottom) / 2,
        };
        let class = unsafe {
            let hit = WindowFromPoint(p);
            let root = GetAncestor(hit, GA_ROOT);
            let mut buf = [0u16; 128];
            let n = GetClassNameW(root, &mut buf) as usize;
            String::from_utf16_lossy(&buf[..n])
        };
        log(format!(
            "após fechar, ({}, {}) pertence a {class}",
            p.x, p.y
        ));
        ok &= class != CLASS;
    }
    ok
}

extern "system" fn widget_proc(hwnd: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    unsafe {
        match msg {
            WM_PAINT => {
                let mut ps = PAINTSTRUCT::default();
                let hdc = BeginPaint(hwnd, &mut ps);
                let mut rc = RECT::default();
                let _ = GetClientRect(hwnd, &mut rc);
                let brush = CreateSolidBrush(COLORREF(
                    BRAND.0 as u32 | (BRAND.1 as u32) << 8 | (BRAND.2 as u32) << 16,
                ));
                FillRect(hdc, &rc, brush);
                let _ = DeleteObject(brush.into());
                SetBkMode(hdc, TRANSPARENT);
                SetTextColor(hdc, COLORREF(0x00FF_FFFF));
                let index = GetWindowLongPtrW(hwnd, GWLP_USERDATA) as usize;
                let title = if index == 0 { SHORT_TITLE } else { LONG_TITLE };
                let mut text = wide(title);
                text.pop(); // DrawTextW recebe o texto sem o terminador
                rc.left += 12;
                rc.right -= 12;
                DrawTextW(
                    hdc,
                    &mut text,
                    &mut rc,
                    DT_LEFT | DT_SINGLELINE | DT_VCENTER | DT_END_ELLIPSIS,
                );
                let _ = EndPaint(hwnd, &ps);
                LRESULT(0)
            }
            WM_TIMER if wp.0 == TIMER_RELAYOUT => {
                let count = WIDGETS
                    .iter()
                    .filter(|w| w.load(Ordering::Relaxed) != 0)
                    .count();
                relayout(count, false);
                LRESULT(0)
            }
            WM_CLOSE_ALL => {
                let _ = KillTimer(Some(hwnd), TIMER_RELAYOUT);
                for i in 0..MAX {
                    let w = widget(i);
                    if !w.0.is_null() {
                        let _ = DestroyWindow(w);
                    }
                }
                PostQuitMessage(0);
                LRESULT(0)
            }
            _ => DefWindowProcW(hwnd, msg, wp, lp),
        }
    }
}
