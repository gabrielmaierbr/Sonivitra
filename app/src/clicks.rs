//! Cliques duplos em qualquer lugar da tela, para abrir a ilha com clique
//! duplo mesmo com a passagem de cliques (quando os cliques nem chegam à
//! janela dela). Um gancho de mouse de baixo nível, numa thread própria só
//! com o laço de mensagens dele (assim o mouse nunca espera pelo desenho);
//! só nasce quando alguma ilha usa o clique duplo. Ele só olha: nenhum
//! clique é retido nem alterado.

use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

use windows::Win32::Foundation::{LPARAM, LRESULT, POINT, WPARAM};
use windows::Win32::UI::Input::KeyboardAndMouse::GetDoubleClickTime;
use windows::Win32::UI::WindowsAndMessaging::{
    CallNextHookEx, DispatchMessageW, GetMessageW, GetSystemMetrics, HC_ACTION, MSG,
    MSLLHOOKSTRUCT, SM_CXDOUBLECLK, SM_CYDOUBLECLK, SetWindowsHookExW, TranslateMessage,
    WH_MOUSE_LL, WM_LBUTTONDOWN,
};

static STARTED: AtomicBool = AtomicBool::new(false);
/// Último clique (para comparar com o seguinte) e os cliques duplos ainda
/// não lidos, em pixels da tela.
static STATE: Mutex<State> = Mutex::new(State {
    last: None,
    doubles: Vec::new(),
});

struct State {
    last: Option<(Instant, POINT)>,
    doubles: Vec<(Instant, POINT)>,
}

/// Começa a observar (uma vez só).
pub fn start() {
    if STARTED.swap(true, Ordering::Relaxed) {
        return;
    }
    let _ = std::thread::Builder::new()
        .name("clique-duplo".into())
        .spawn(|| unsafe {
            let Ok(_hook) = SetWindowsHookExW(WH_MOUSE_LL, Some(hook), None, 0) else {
                STARTED.store(false, Ordering::Relaxed);
                return;
            };
            let mut msg = MSG::default();
            while GetMessageW(&mut msg, None, 0, 0).as_bool() {
                let _ = TranslateMessage(&msg);
                DispatchMessageW(&msg);
            }
        });
}

/// Cliques duplos desde a última leitura (os de mais de um segundo atrás
/// são descartados).
pub fn take() -> Vec<POINT> {
    #[cfg(debug_assertions)]
    if let Some(p) = test_double() {
        return vec![p];
    }
    let Ok(mut s) = STATE.lock() else {
        return Vec::new();
    };
    let now = Instant::now();
    s.doubles
        .drain(..)
        .filter(|(t, _)| now.duration_since(*t) < Duration::from_secs(1))
        .map(|(_, p)| p)
        .collect()
}

/// Testes sem mexer no mouse: `SONIVITRA_TEST_DOUBLE` aponta para um arquivo
/// com "x,y"; ele vale como um clique duplo ali e é apagado.
#[cfg(debug_assertions)]
fn test_double() -> Option<POINT> {
    let path = std::env::var("SONIVITRA_TEST_DOUBLE").ok()?;
    let text = std::fs::read_to_string(&path).ok()?;
    let _ = std::fs::remove_file(&path);
    let mut it = text.trim().split(',').filter_map(|v| v.trim().parse().ok());
    Some(POINT {
        x: it.next()?,
        y: it.next()?,
    })
}

unsafe extern "system" fn hook(code: i32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    if code == HC_ACTION as i32 && wparam.0 as u32 == WM_LBUTTONDOWN {
        let info = unsafe { &*(lparam.0 as *const MSLLHOOKSTRUCT) };
        let now = Instant::now();
        let p = info.pt;
        if let Ok(mut s) = STATE.lock() {
            let limit = Duration::from_millis(unsafe { GetDoubleClickTime() } as u64);
            let (dx, dy) = unsafe {
                (
                    GetSystemMetrics(SM_CXDOUBLECLK) / 2,
                    GetSystemMetrics(SM_CYDOUBLECLK) / 2,
                )
            };
            let double = s.last.is_some_and(|(t, q)| {
                now.duration_since(t) <= limit && (p.x - q.x).abs() <= dx && (p.y - q.y).abs() <= dy
            });
            if double {
                s.doubles.push((now, p));
                s.last = None;
            } else {
                s.last = Some((now, p));
            }
        }
    }
    unsafe { CallNextHookEx(None, code, wparam, lparam) }
}
