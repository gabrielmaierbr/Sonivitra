//! `sonivitra-diag desktop <behind|above|owned> [verificações...]`
//!
//! Mostra um widget de teste preso ao desktop e, opcionalmente, verifica se ele
//! continua visível em situações reais do Windows:
//!
//! - sem verificações: mostra o widget até fechar (Ctrl+C)
//! - `--check-show-desktop`     Win+D duas vezes e verificação por pixel
//! - `--check-layering`         fica acima dos ícones e atrás de uma janela comum (Winver)
//! - `--check-explorer`         reinicia o Explorer e verifica a recuperação (`TaskbarCreated`)
//! - `--check-virtual-desktop`  cria uma área de trabalho virtual, verifica, fecha e volta
//! - `--check-wallpaper`        troca o papel de parede por uma cor sólida e restaura o original
//! - `--watch <segundos>`       observa eventos de DPI, monitor e área útil
//!
//! As verificações que usam Win+D minimizam e restauram as janelas abertas.
//! O widget é medido em DIP e ancorado à direita da área útil do monitor.
//!
//! Arquitetura: uma janela controladora oculta e sem dono recebe as difusões do
//! shell (`TaskbarCreated`) e reanexa ou recria o widget quando o Explorer reinicia.

use crate::probe::{self, BRAND, VirtualKey, keys, visible_at};

use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, AtomicIsize, AtomicU32, Ordering};
use std::time::{Duration, Instant};

use sonivitra_platform::desktop::{self, Strategy};
use sonivitra_platform::monitor::{self, MonitorInfo};
use sonivitra_platform::wide;
use windows::Win32::Foundation::{COLORREF, HWND, LPARAM, LRESULT, RECT, WPARAM};
use windows::Win32::Graphics::Dwm::{DWMWA_CLOAKED, DwmGetWindowAttribute};
use windows::Win32::Graphics::Gdi::{
    BeginPaint, CreateSolidBrush, DT_CENTER, DT_SINGLELINE, DT_VCENTER, DeleteObject, DrawTextW,
    EndPaint, FillRect, PAINTSTRUCT, SetBkMode, SetTextColor, TRANSPARENT,
};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::UI::HiDpi::{
    DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2, SetProcessDpiAwarenessContext,
};
use windows::Win32::UI::Input::KeyboardAndMouse::{VK_CONTROL, VK_F4, VK_LWIN};
use windows::Win32::UI::WindowsAndMessaging::{
    CreateWindowExW, DefWindowProcW, DestroyWindow, DispatchMessageW, FindWindowW, GetClientRect,
    GetMessageW, GetWindowRect, HWND_BOTTOM, IsWindow, IsWindowVisible, MSG, PostMessageW,
    PostQuitMessage, RegisterClassW, RegisterWindowMessageW, SWP_NOACTIVATE, SWP_NOZORDER,
    SetWindowPos, TranslateMessage, WINDOWPOS, WM_APP, WM_CLOSE, WM_DESTROY, WM_DISPLAYCHANGE,
    WM_DPICHANGED, WM_PAINT, WM_SETTINGCHANGE, WM_WINDOWPOSCHANGING, WNDCLASSW, WS_EX_NOACTIVATE,
    WS_EX_TOOLWINDOW, WS_POPUP, WS_VISIBLE,
};
use windows::core::w;

const WM_QUIT_ALL: u32 = WM_APP + 1;
const WM_REPOSITION: u32 = WM_APP + 2;
/// Tamanho do widget de teste em DIP.
const SIZE_DIP: (f32, f32) = (320.0, 112.0);
const MARGIN_DIP: f32 = 48.0;

static KEEP_BOTTOM: AtomicBool = AtomicBool::new(false);
static STRATEGY: AtomicU32 = AtomicU32::new(0);
static WIDGET: AtomicIsize = AtomicIsize::new(0);
static CONTROLLER: AtomicIsize = AtomicIsize::new(0);
static TASKBAR_CREATED: AtomicU32 = AtomicU32::new(0);
static RECOVERIES: AtomicU32 = AtomicU32::new(0);
static RECREATIONS: AtomicU32 = AtomicU32::new(0);
/// Monitor escolhido (nome do dispositivo); remapeado ao principal se sumir.
static MONITOR: Mutex<Option<String>> = Mutex::new(None);
static T0: Mutex<Option<Instant>> = Mutex::new(None);

fn log(msg: impl AsRef<str>) {
    let t = T0
        .lock()
        .unwrap()
        .map(|t| t.elapsed().as_secs_f32())
        .unwrap_or(0.0);
    println!("[{t:6.2}s] {}", msg.as_ref());
}

pub fn run(args: &[String]) -> windows::core::Result<()> {
    *T0.lock().unwrap() = Some(Instant::now());
    let strategy = args.first().and_then(|s| Strategy::parse(s)).unwrap_or_else(|| {
        eprintln!("uso: sonivitra-diag desktop <behind|above|owned> [--check-show-desktop] [--check-explorer] [--check-virtual-desktop] [--check-wallpaper] [--check-layering] [--watch <segundos>]");
        std::process::exit(2);
    });
    let has = |f: &str| args.iter().any(|a| a == f);
    let watch = args
        .iter()
        .position(|a| a == "--watch")
        .and_then(|i| args.get(i + 1))
        .and_then(|s| s.parse::<u64>().ok());
    let tests = Tests {
        win_d: has("--check-show-desktop"),
        layering: has("--check-layering"),
        explorer: has("--check-explorer"),
        vd: has("--check-virtual-desktop"),
        wallpaper: has("--check-wallpaper"),
        watch,
    };
    STRATEGY.store(
        Strategy::ALL.iter().position(|s| *s == strategy).unwrap() as u32,
        Ordering::Relaxed,
    );
    KEEP_BOTTOM.store(strategy == Strategy::OwnedBottom, Ordering::Relaxed);

    unsafe {
        let _ = SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);
        TASKBAR_CREATED.store(
            RegisterWindowMessageW(w!("TaskbarCreated")),
            Ordering::Relaxed,
        );
        let hinst = GetModuleHandleW(None)?;
        for (name, proc_) in [
            (
                w!("SonivitraDiagWidget"),
                widget_proc as unsafe extern "system" fn(_, _, _, _) -> _,
            ),
            (w!("SonivitraDiagController"), controller_proc),
        ] {
            RegisterClassW(&WNDCLASSW {
                lpfnWndProc: Some(proc_),
                hInstance: hinst.into(),
                lpszClassName: name,
                ..Default::default()
            });
        }
        // Controladora: nível superior, oculta, sem dono → recebe difusões do shell.
        let controller = CreateWindowExW(
            WS_EX_TOOLWINDOW,
            w!("SonivitraDiagController"),
            w!("Sonivitra diagnóstico — controladora"),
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
        CONTROLLER.store(controller.0 as isize, Ordering::Relaxed);

        for m in monitor::all() {
            log(format!(
                "monitor {} principal={} limites={:?} útil={:?} DPI={} ({}%)",
                m.device,
                m.primary,
                m.bounds,
                m.work,
                m.dpi,
                m.dpi * 100 / 96
            ));
        }
        let m = monitor::by_device_or_primary(None);
        *MONITOR.lock().unwrap() = Some(m.device.clone());

        let hwnd = create_widget()?;
        log(format!(
            "estratégia '{}' aplicada · HWND {:?} · {}",
            strategy.name(),
            hwnd,
            describe(hwnd)
        ));

        if tests.any() {
            std::thread::spawn(move || run_tests(strategy, tests));
        }

        let mut msg = MSG::default();
        while GetMessageW(&mut msg, None, 0, 0).into() {
            let _ = TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }
    }
    Ok(())
}

#[derive(Clone, Copy)]
struct Tests {
    win_d: bool,
    explorer: bool,
    vd: bool,
    wallpaper: bool,
    layering: bool,
    watch: Option<u64>,
}

impl Tests {
    fn any(&self) -> bool {
        self.win_d
            || self.explorer
            || self.vd
            || self.wallpaper
            || self.layering
            || self.watch.is_some()
    }
}

fn current_monitor() -> MonitorInfo {
    monitor::by_device_or_primary(MONITOR.lock().unwrap().as_deref())
}

fn target_rect() -> RECT {
    monitor::anchored_right_center(&current_monitor(), SIZE_DIP.0, SIZE_DIP.1, MARGIN_DIP)
}

fn current_strategy() -> Strategy {
    Strategy::ALL[STRATEGY.load(Ordering::Relaxed) as usize]
}

fn widget() -> HWND {
    HWND(WIDGET.load(Ordering::Relaxed) as _)
}

fn describe(hwnd: HWND) -> String {
    let mut r = RECT::default();
    unsafe {
        let _ = GetWindowRect(hwnd, &mut r);
    }
    let m = current_monitor();
    format!(
        "rect=({},{})-({},{}) {}x{} px = {:.0}x{:.0} DIP no {} a {}%",
        r.left,
        r.top,
        r.right,
        r.bottom,
        r.right - r.left,
        r.bottom - r.top,
        (r.right - r.left) as f32 / m.scale(),
        (r.bottom - r.top) as f32 / m.scale(),
        m.device,
        m.dpi * 100 / 96
    )
}

unsafe fn create_widget() -> windows::core::Result<HWND> {
    unsafe {
        let rect = target_rect();
        let hwnd = CreateWindowExW(
            WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE,
            w!("SonivitraDiagWidget"),
            w!("Sonivitra diagnóstico"),
            WS_POPUP | WS_VISIBLE,
            rect.left,
            rect.top,
            rect.right - rect.left,
            rect.bottom - rect.top,
            None,
            None,
            Some(GetModuleHandleW(None)?.into()),
            None,
        )?;
        WIDGET.store(hwnd.0 as isize, Ordering::Relaxed);
        attach(hwnd)?;
        Ok(hwnd)
    }
}

unsafe fn attach(hwnd: HWND) -> windows::core::Result<()> {
    let layout = desktop::discover()?;
    desktop::attach(hwnd, current_strategy(), &layout, target_rect())
}

/// Recalcula posição e tamanho (DIP → px) no monitor escolhido ou no principal.
unsafe fn reposition(reason: &str) {
    unsafe {
        let hwnd = widget();
        let r = target_rect();
        let _ = SetWindowPos(
            hwnd,
            None,
            r.left,
            r.top,
            r.right - r.left,
            r.bottom - r.top,
            SWP_NOZORDER | SWP_NOACTIVATE,
        );
        log(format!("{reason} → reposicionado · {}", describe(hwnd)));
    }
}

/// Chamado quando o Explorer volta: reanexa o widget ou recria se foi destruído.
unsafe fn recover() {
    unsafe {
        let hwnd = widget();
        if !hwnd.is_invalid() && IsWindow(Some(hwnd)).as_bool() {
            match attach(hwnd) {
                Ok(()) => {
                    RECOVERIES.fetch_add(1, Ordering::Relaxed);
                    log("TaskbarCreated → widget existente reanexado");
                }
                Err(e) => log(format!("TaskbarCreated → falha ao reanexar: {e}")),
            }
        } else {
            match create_widget() {
                Ok(h) => {
                    RECREATIONS.fetch_add(1, Ordering::Relaxed);
                    log(format!("TaskbarCreated → widget recriado ({h:?})"));
                }
                Err(e) => log(format!("TaskbarCreated → falha ao recriar: {e}")),
            }
        }
    }
}

fn wait(ms: u64) {
    std::thread::sleep(Duration::from_millis(ms));
}

/// O widget está visível se a cor da marca aparece nos três cantos internos
/// (longe do texto central, que é branco).
fn widget_visible() -> bool {
    let mut r = RECT::default();
    unsafe {
        let _ = GetWindowRect(widget(), &mut r);
    }
    let inset = 8;
    [
        (r.left + inset, r.top + inset),
        (r.right - inset, r.top + inset),
        (r.left + inset, r.bottom - inset),
    ]
    .into_iter()
    .all(visible_at)
}

fn cloaked() -> bool {
    let mut v = 0u32;
    unsafe {
        let _ = DwmGetWindowAttribute(widget(), DWMWA_CLOAKED, &mut v as *mut _ as *mut _, 4);
    }
    v != 0
}

/// Win+D, verifica o pixel com o desktop exposto, Win+D de novo.
///
/// Consulta a tela a cada 100 ms por até 4 s, em vez de esperar um tempo fixo
/// (a animação do Win+D varia). Se o Windows abrir o Iniciar em vez de mostrar o
/// desktop (atalho recebido só como `Win`), fecha o menu e tenta mais uma vez.
fn visible_with_desktop_shown() -> bool {
    for attempt in 1..=2 {
        keys(&[VK_LWIN, VirtualKey::D]);
        let t0 = Instant::now();
        let seen = poll(Duration::from_secs(4), widget_visible);
        let fg = probe::foreground_description();
        if seen {
            log(format!(
                "  desktop exposto e widget visível em {:.1} s",
                t0.elapsed().as_secs_f32()
            ));
        } else {
            log(format!(
                "  widget não visto em 4 s (tentativa {attempt}) · primeiro plano: {fg}"
            ));
        }
        // Restaura as janelas e espera o desktop deixar de ser o primeiro plano.
        keys(&[VK_LWIN, VirtualKey::D]);
        poll(Duration::from_secs(3), || !probe::desktop_is_foreground());
        wait(300);
        if seen {
            return true;
        }
        if probe::start_menu_is_open(&fg) {
            log("  o Iniciar abriu no lugar do Win+D; fechando e repetindo");
            keys(&[windows::Win32::UI::Input::KeyboardAndMouse::VK_ESCAPE]);
            wait(800);
            continue;
        }
        return false;
    }
    false
}

/// Repete `check` a cada 100 ms até ser verdadeiro ou o prazo acabar.
fn poll(timeout: Duration, mut check: impl FnMut() -> bool) -> bool {
    let t0 = Instant::now();
    loop {
        if check() {
            return true;
        }
        if t0.elapsed() >= timeout {
            return false;
        }
        wait(100);
    }
}

/// `a` está acima de `b` na ordem Z (percorrendo de `a` para baixo encontra `b`)?
fn is_above(a: HWND, b: HWND) -> bool {
    use windows::Win32::UI::WindowsAndMessaging::{GW_HWNDNEXT, GetWindow};
    let mut h = a;
    while let Ok(next) = unsafe { GetWindow(h, GW_HWNDNEXT) } {
        if next == b {
            return true;
        }
        h = next;
    }
    false
}

/// Janela de nível superior visível de um processo.
fn window_of_process(pid: u32) -> Option<HWND> {
    use windows::Win32::UI::WindowsAndMessaging::{EnumWindows, GetWindowThreadProcessId};
    use windows::core::BOOL;
    struct Search {
        pid: u32,
        found: Option<HWND>,
    }
    extern "system" fn each(h: HWND, lp: LPARAM) -> BOOL {
        let s = unsafe { &mut *(lp.0 as *mut Search) };
        let mut pid = 0;
        unsafe { GetWindowThreadProcessId(h, Some(&mut pid)) };
        if pid == s.pid && unsafe { IsWindowVisible(h).as_bool() } {
            s.found = Some(h);
            return false.into();
        }
        true.into()
    }
    let mut s = Search { pid, found: None };
    unsafe {
        let _ = EnumWindows(Some(each), LPARAM(&mut s as *mut Search as isize));
    }
    s.found
}

/// Camadas: o widget fica acima da janela que hospeda os ícones do desktop e
/// abaixo de uma janela comum colocada por cima dele.
fn check_layering(results: &mut Vec<(String, bool)>) {
    // Os ícones ficam em SHELLDLL_DefView; a janela de nível superior que o
    // contém (Progman, ou um WorkerW) é a camada dos ícones.
    let icons_host = desktop::discover().ok().map(|l| unsafe {
        windows::Win32::UI::WindowsAndMessaging::GetAncestor(
            l.defview,
            windows::Win32::UI::WindowsAndMessaging::GA_ROOT,
        )
    });
    let above_icons = icons_host.is_some_and(|h| is_above(widget(), h));
    log(format!(
        "acima da janela dos ícones = {} ({:?})",
        yes(above_icons),
        icons_host.map(|h| h.0)
    ));
    results.push(("Acima dos ícones".into(), above_icons));

    let mut wr = RECT::default();
    unsafe {
        let _ = GetWindowRect(widget(), &mut wr);
    }
    let Ok(mut child) = std::process::Command::new("winver.exe").spawn() else {
        log("não foi possível abrir o Winver");
        return;
    };
    let t0 = Instant::now();
    let mut win = None;
    while win.is_none() && t0.elapsed() < Duration::from_secs(5) {
        wait(100);
        win = window_of_process(child.id());
    }
    let Some(win) = win else {
        log("janela do Winver não encontrada");
        let _ = child.kill();
        return;
    };
    unsafe {
        let _ = SetWindowPos(
            win,
            None,
            wr.left + 20,
            wr.top + 10,
            0,
            0,
            windows::Win32::UI::WindowsAndMessaging::SWP_NOSIZE | SWP_NOZORDER | SWP_NOACTIVATE,
        );
    }
    wait(600);
    let behind = is_above(win, widget());
    let probe_x = wr.left + 40;
    let probe_y = wr.top + 30;
    let covered = !visible_at((probe_x, probe_y));
    log(format!(
        "Winver por cima: ordem Z abaixo = {} · pixel do widget escondido = {}",
        yes(behind),
        yes(covered)
    ));
    let _ = child.kill();
    let _ = child.wait();
    results.push(("Atrás de janelas comuns".into(), behind && covered));
}

fn run_tests(strategy: Strategy, t: Tests) {
    let mut results: Vec<(String, bool)> = Vec::new();
    wait(1200);

    if t.layering {
        check_layering(&mut results);
    }

    if t.win_d || t.explorer {
        let ok = visible_with_desktop_shown();
        log(format!("Win+D: visível = {}", yes(ok)));
        results.push(("Win+D".into(), ok));
    }

    if t.explorer {
        let old = widget();
        log("reiniciando o Explorer…");
        let _ = std::process::Command::new("taskkill")
            .args(["/f", "/im", "explorer.exe"])
            .output();
        wait(1500);
        let survived = unsafe { IsWindow(Some(old)).as_bool() };
        log(format!(
            "widget após encerrar o Explorer: {}",
            if survived { "existe" } else { "destruído" }
        ));
        let _ = std::process::Command::new("explorer.exe").spawn();
        let t0 = Instant::now();
        while t0.elapsed() < Duration::from_secs(20) {
            let ready = unsafe { FindWindowW(w!("Shell_TrayWnd"), None).is_ok() };
            if ready && RECOVERIES.load(Ordering::Relaxed) + RECREATIONS.load(Ordering::Relaxed) > 0
            {
                break;
            }
            wait(250);
        }
        log(format!(
            "shell de volta em {:.1} s",
            t0.elapsed().as_secs_f32()
        ));
        wait(2500);
        let ok = visible_with_desktop_shown();
        log(format!("após Explorer: visível = {}", yes(ok)));
        results.push(("Reinício do Explorer".into(), ok));
    }

    if t.vd {
        log("criando área de trabalho virtual (Win+Ctrl+D)…");
        keys(&[VK_LWIN, VK_CONTROL, VirtualKey::D]);
        wait(2500);
        // Área nova não tem janelas: o desktop fica exposto sem precisar de Win+D.
        let on_new = widget_visible();
        let cl = cloaked();
        log(format!(
            "na área nova: visível = {} · cloaked = {}",
            yes(on_new),
            yes(cl)
        ));
        log("fechando a área virtual (Win+Ctrl+F4)…");
        keys(&[VK_LWIN, VK_CONTROL, VK_F4]);
        wait(2500);
        let back = visible_with_desktop_shown();
        log(format!(
            "de volta à área original: visível com Win+D = {} · cloaked = {}",
            yes(back),
            yes(cloaked())
        ));
        results.push(("Área virtual nova".into(), on_new));
        results.push(("Volta à área original".into(), back));
    }

    if t.wallpaper {
        let original = probe::get_wallpaper();
        log(format!("papel de parede original: {original}"));
        let test = std::env::temp_dir().join("sonivitra-diag-wallpaper.bmp");
        probe::write_solid_bmp(&test, (0x20, 0x60, 0x50));
        probe::set_wallpaper(&test.to_string_lossy());
        wait(2500);
        let during = visible_with_desktop_shown();
        log(format!(
            "com papel de parede de teste: visível = {}",
            yes(during)
        ));
        probe::set_wallpaper(&original);
        wait(2500);
        let restored = probe::get_wallpaper();
        let after = visible_with_desktop_shown();
        log(format!(
            "original restaurado = {} · visível = {}",
            yes(restored.eq_ignore_ascii_case(&original)),
            yes(after)
        ));
        let _ = std::fs::remove_file(&test);
        results.push(("Troca de papel de parede".into(), during && after));
        results.push((
            "Papel de parede restaurado".into(),
            restored.eq_ignore_ascii_case(&original),
        ));
    }

    if let Some(secs) = t.watch {
        log(format!(
            "observando eventos por {secs} s — mude a escala (Configurações › Tela) ou conecte/desconecte monitores agora"
        ));
        wait(secs * 1000);
        let ok = visible_with_desktop_shown();
        log(format!(
            "ao fim da observação: {} · visível com Win+D = {}",
            describe(widget()),
            yes(ok)
        ));
        results.push(("Após eventos de DPI/monitor".into(), ok));
    }

    let alive =
        unsafe { IsWindow(Some(widget())).as_bool() && IsWindowVisible(widget()).as_bool() };
    results.push(("Janela viva ao final".into(), alive));
    println!("\n===== RESULTADO ({}) =====", strategy.name());
    for (name, ok) in &results {
        println!(
            "  {:<28} {}",
            name,
            if *ok { "APROVADO" } else { "REPROVADO" }
        );
    }
    unsafe {
        let _ = PostMessageW(
            Some(HWND(CONTROLLER.load(Ordering::Relaxed) as _)),
            WM_QUIT_ALL,
            WPARAM(0),
            LPARAM(0),
        );
    }
}

fn yes(b: bool) -> &'static str {
    if b { "sim" } else { "não" }
}

unsafe extern "system" fn controller_proc(hwnd: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    unsafe {
        if msg != 0 && msg == TASKBAR_CREATED.load(Ordering::Relaxed) {
            recover();
            return LRESULT(0);
        }
        match msg {
            WM_QUIT_ALL => {
                if IsWindow(Some(widget())).as_bool() {
                    let _ = DestroyWindow(widget());
                }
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

unsafe extern "system" fn widget_proc(hwnd: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    unsafe {
        match msg {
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
                let mut text = wide("Sonivitra · diagnóstico do desktop");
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
            WM_DPICHANGED => {
                let dpi = (wp.0 & 0xFFFF) as u32;
                log(format!("WM_DPICHANGED → {dpi} DPI ({}%)", dpi * 100 / 96));
                // Recalcula pelo DIP em vez de usar o retângulo sugerido (mantém a âncora).
                let _ = PostMessageW(Some(hwnd), WM_REPOSITION, WPARAM(0), LPARAM(0));
                LRESULT(0)
            }
            WM_DISPLAYCHANGE => {
                log(format!(
                    "WM_DISPLAYCHANGE → {}x{} · monitores: {}",
                    lp.0 & 0xFFFF,
                    (lp.0 >> 16) & 0xFFFF,
                    monitor::all().len()
                ));
                // Se o monitor escolhido sumiu, `current_monitor` remapeia para o principal.
                let still = monitor::all()
                    .iter()
                    .any(|m| Some(&m.device) == MONITOR.lock().unwrap().as_ref());
                if !still {
                    log("monitor do widget desconectado → remapeado para o principal");
                }
                let _ = PostMessageW(Some(hwnd), WM_REPOSITION, WPARAM(0), LPARAM(0));
                LRESULT(0)
            }
            WM_SETTINGCHANGE => {
                match wp.0 as u32 {
                    0x2F => {
                        log("WM_SETTINGCHANGE SPI_SETWORKAREA (área útil mudou)");
                        let _ = PostMessageW(Some(hwnd), WM_REPOSITION, WPARAM(0), LPARAM(0));
                    }
                    0x14 => log("WM_SETTINGCHANGE SPI_SETDESKWALLPAPER (papel de parede mudou)"),
                    _ => {}
                }
                DefWindowProcW(hwnd, msg, wp, lp)
            }
            WM_REPOSITION => {
                reposition("evento de tela");
                LRESULT(0)
            }
            WM_WINDOWPOSCHANGING if KEEP_BOTTOM.load(Ordering::Relaxed) => {
                let pos = &mut *(lp.0 as *mut WINDOWPOS);
                if pos.flags & SWP_NOZORDER == Default::default() {
                    pos.hwndInsertAfter = HWND_BOTTOM;
                }
                LRESULT(0)
            }
            WM_CLOSE => {
                let _ = PostMessageW(
                    Some(HWND(CONTROLLER.load(Ordering::Relaxed) as _)),
                    WM_QUIT_ALL,
                    WPARAM(0),
                    LPARAM(0),
                );
                LRESULT(0)
            }
            // O widget pode ser destruído junto com o dono (Explorer); não encerra o app.
            WM_DESTROY => LRESULT(0),
            _ => DefWindowProcW(hwnd, msg, wp, lp),
        }
    }
}
