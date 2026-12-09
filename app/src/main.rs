//! Sonivitra — widgets de música para o Windows 11.
//!
//! Nesta versão: um widget de mídia no desktop, ligado a um aplicativo
//! (padrão: Spotify). Mostra capa, título, artista e o espectro do áudio do
//! processo do player; some suavemente quando o player fecha e volta quando
//! ele abre de novo.
//!
//! Opções: `--app <id>` (padrão `Spotify.exe`), `--fps <n>` (padrão 60; 0 = frequência
//! do monitor), `--bars low-high|high-low` (graves à esquerda ou à direita),
//! `--seconds <s>` encerra depois de N segundos.

mod host;
mod source;

use std::time::{Duration, Instant};

use host::Host;
use sonivitra_media::{MediaWatcher, PlaybackState};
use sonivitra_render::{Color, Graphics};
use sonivitra_widgets::media::{self, BarOrder, MediaWidget, NowPlaying};
use source::{Change, Source};
use windows::Win32::System::Com::{COINIT_APARTMENTTHREADED, CoInitializeEx};
use windows::Win32::UI::HiDpi::{
    DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2, SetProcessDpiAwarenessContext,
};
use windows::Win32::UI::WindowsAndMessaging::{
    DispatchMessageW, MSG, MWMO_INPUTAVAILABLE, MsgWaitForMultipleObjectsEx, PM_REMOVE,
    PeekMessageW, QS_ALLINPUT, TranslateMessage, WM_QUIT,
};

/// Duração do aparecer/sumir (ver estados visuais).
const FADE: Duration = Duration::from_millis(400);

fn main() {
    if let Err(e) = run() {
        eprintln!("erro: {e}");
        std::process::exit(1);
    }
}

fn run() -> windows::core::Result<()> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let value = |flag: &str| {
        args.iter()
            .position(|a| a == flag)
            .and_then(|i| args.get(i + 1))
    };
    let app_id = value("--app")
        .cloned()
        .unwrap_or_else(|| "Spotify.exe".into());
    let fps: u32 = value("--fps").and_then(|s| s.parse().ok()).unwrap_or(60);
    let frame_interval = (fps > 0).then(|| Duration::from_secs_f64(1.0 / fps as f64));
    let quit_at = value("--seconds")
        .and_then(|s| s.parse().ok())
        .map(|s| Instant::now() + Duration::from_secs(s));

    unsafe {
        CoInitializeEx(None, COINIT_APARTMENTTHREADED).ok()?;
        let _ = SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);
    }

    let graphics = Graphics::new()?;
    if graphics.software {
        println!("sem GPU compatível: usando o rasterizador por software");
    }
    let mut host = Host::create(media::SIZE)?;
    let (mut surface, _) = new_surface(&graphics, &host)?;
    let mut widget = MediaWidget::new(&graphics)?;
    if let Some(order) = value("--bars").and_then(|s| BarOrder::parse(s)) {
        widget.bar_order = order;
    }
    let watcher = MediaWatcher::start()?;
    let mut source = Source::new(&app_id);
    let mut now = NowPlaying::default();
    println!(
        "Sonivitra {} · widget ligado a {app_id}",
        env!("CARGO_PKG_VERSION")
    );

    let bands = source
        .analyzer
        .lock()
        .map(|a| a.config().bands)
        .unwrap_or(32);
    let mut levels = vec![0.0f32; bands];
    let mut peaks = vec![0.0f32; bands];
    let mut opacity = 0.0f32;
    let mut last = Instant::now();
    let mut last_capture_check = Instant::now();
    let mut stats = Stats::new();

    'main: loop {
        // Mensagens da janela.
        let mut msg = MSG::default();
        unsafe {
            while PeekMessageW(&mut msg, None, 0, 0, PM_REMOVE).as_bool() {
                if msg.message == WM_QUIT {
                    break 'main;
                }
                let _ = TranslateMessage(&msg);
                DispatchMessageW(&msg);
            }
        }
        if quit_at.is_some_and(|t| Instant::now() >= t) {
            break;
        }
        if host.poll_changes() {
            let r = host.target_rect();
            let dpi = host.monitor().dpi as f32;
            surface.resize((r.right - r.left) as u32, (r.bottom - r.top) as u32, dpi)?;
        }

        // Eventos de mídia.
        while let Some(event) = watcher.try_next() {
            match source.handle(event) {
                Change::Track { session, thumbnail } => {
                    apply_track(&graphics, &surface, &mut now, session, thumbnail)
                }
                Change::Gone => println!("sessão de {app_id} encerrada: sumindo"),
                Change::None => {}
            }
        }
        if last_capture_check.elapsed() >= Duration::from_secs(1) {
            last_capture_check = Instant::now();
            source.keep_capturing();
        }

        // Animação.
        let dt = last.elapsed().as_secs_f32().min(0.1);
        last = Instant::now();
        let target = if source.present { 1.0 } else { 0.0 };
        let step = dt / FADE.as_secs_f32();
        opacity = if opacity < target {
            (opacity + step).min(target)
        } else {
            (opacity - step).max(target)
        };
        let spectrum_idle = match source.analyzer.lock() {
            Ok(mut a) => {
                a.update(dt);
                levels.copy_from_slice(a.levels());
                peaks.copy_from_slice(a.peaks());
                a.is_idle()
            }
            Err(_) => true,
        };

        if opacity <= 0.0 {
            // Sem fonte: nada na tela, nada desenhado.
            host.set_visible(false);
            wait_for_input(Duration::from_millis(100));
            continue;
        }
        let settled = opacity == target && spectrum_idle && source.state != PlaybackState::Playing;
        if settled && stats.drawn_settled {
            // Parado e já desenhado: economiza até chegar algo novo.
            wait_for_input(Duration::from_millis(100));
            continue;
        }

        // Limita a taxa: espera até a hora do próximo quadro; o Present sincroniza com a tela.
        if let Some(interval) = frame_interval {
            let due = stats.last_frame + interval;
            let now_t = Instant::now();
            if due > now_t {
                std::thread::sleep(due - now_t);
            }
        }
        stats.last_frame = Instant::now();
        let frame = surface.begin(&graphics, Color::TRANSPARENT);
        widget.paint(&frame, &now, &levels, &peaks, opacity);
        frame.present()?;
        host.set_visible(true);
        if stats.total == 0 && std::env::var_os("SONIVITRA_DEBUG").is_some() {
            host.debug_print();
        }
        stats.drawn_settled = settled;
        stats.frame();
    }
    Ok(())
}

fn new_surface(
    graphics: &Graphics,
    host: &Host,
) -> windows::core::Result<(sonivitra_render::Surface, f32)> {
    let r = host.target_rect();
    let dpi = host.monitor().dpi as f32;
    let surface = graphics.surface(
        host.hwnd,
        (r.right - r.left) as u32,
        (r.bottom - r.top) as u32,
        dpi,
    )?;
    Ok((surface, dpi))
}

/// Atualiza texto e capa. Campos vazios durante a troca de faixa são ignorados
/// para o widget não piscar; a capa anterior fica até a nova chegar.
fn apply_track(
    graphics: &Graphics,
    surface: &sonivitra_render::Surface,
    now: &mut NowPlaying,
    session: sonivitra_media::SessionSnapshot,
    thumbnail: Option<Vec<u8>>,
) {
    if !session.title.is_empty() {
        now.title = session.title;
        now.artist = session.artist;
    }
    if let Some(bytes) = thumbnail {
        match graphics.image(surface, &bytes) {
            Ok(image) => now.cover = Some(image),
            Err(e) => eprintln!("capa ilegível: {e}"),
        }
    }
    println!("faixa: {} — {}", now.title, now.artist);
}

/// Espera uma mensagem da janela ou o tempo acabar, sem gastar CPU.
fn wait_for_input(timeout: Duration) {
    unsafe {
        MsgWaitForMultipleObjectsEx(
            None,
            timeout.as_millis() as u32,
            QS_ALLINPUT,
            MWMO_INPUTAVAILABLE,
        );
    }
}

/// Quadros por segundo, impressos a cada 5 s.
struct Stats {
    since: Instant,
    frames: u32,
    total: u64,
    last_frame: Instant,
    drawn_settled: bool,
}

impl Stats {
    fn new() -> Self {
        Self {
            since: Instant::now(),
            frames: 0,
            total: 0,
            last_frame: Instant::now(),
            drawn_settled: false,
        }
    }

    fn frame(&mut self) {
        self.frames += 1;
        self.total += 1;
        let elapsed = self.since.elapsed();
        if elapsed >= Duration::from_secs(5) {
            println!(
                "{:.0} quadros/s",
                self.frames as f32 / elapsed.as_secs_f32()
            );
            self.frames = 0;
            self.since = Instant::now();
        }
    }
}
