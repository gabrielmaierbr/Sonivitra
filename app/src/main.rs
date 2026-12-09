//! Sonivitra — widgets de música para o Windows 11.
//!
//! Lê `dados\config.toml` (ao lado do executável; criado na primeira execução)
//! e abre até quatro widgets de mídia no desktop. Cada widget segue um
//! aplicativo; widgets do mesmo aplicativo compartilham uma captura e uma análise.
//!
//! Opções: `--config <arquivo>`, `--seconds <s>` encerra depois de N segundos.

mod host;
mod instance;
mod source;

use std::collections::HashMap;
use std::path::PathBuf;
use std::time::{Duration, Instant};

use instance::{Instance, MouseOutcome};
use sonivitra_media::MediaWatcher;
use sonivitra_render::Graphics;
use sonivitra_storage::{Config, Source as SourceConfig};
use source::{Change, Source};
use windows::Win32::System::Com::{COINIT_APARTMENTTHREADED, CoInitializeEx};
use windows::Win32::UI::HiDpi::{
    DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2, SetProcessDpiAwarenessContext,
};
use windows::Win32::UI::WindowsAndMessaging::{
    DispatchMessageW, MSG, MWMO_INPUTAVAILABLE, MsgWaitForMultipleObjectsEx, PM_REMOVE,
    PeekMessageW, QS_ALLINPUT, TranslateMessage, WM_QUIT,
};

fn main() {
    if let Err(e) = run() {
        eprintln!("erro: {e}");
        std::process::exit(1);
    }
}

fn run() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let value = |flag: &str| {
        args.iter()
            .position(|a| a == flag)
            .and_then(|i| args.get(i + 1))
    };
    let config_path = value("--config")
        .map(PathBuf::from)
        .unwrap_or_else(sonivitra_storage::default_path);
    let quit_at = value("--seconds")
        .and_then(|s| s.parse().ok())
        .map(|s| Instant::now() + Duration::from_secs(s));

    let mut config = Config::load(&config_path)?;
    if !config_path.exists() {
        config.save(&config_path)?;
        println!("configuração inicial criada em {}", config_path.display());
    }

    unsafe {
        CoInitializeEx(None, COINIT_APARTMENTTHREADED).ok()?;
        let _ = SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);
    }
    let graphics = Graphics::new()?;
    if graphics.software {
        println!("sem GPU compatível: usando o rasterizador por software");
    }

    let mut sources: HashMap<String, Source> = HashMap::new();
    let mut widgets = Vec::new();
    for w in &config.widgets {
        let SourceConfig::Fixed { app } = &w.source;
        let instance = Instance::new(&graphics, w, app)?;
        sources
            .entry(instance.source_key.clone())
            .or_insert_with(|| Source::new(app));
        println!("widget \"{}\" → {app}", w.name);
        widgets.push(instance);
    }
    println!(
        "Sonivitra {} · {} widget(s), {} fonte(s) · {}",
        env!("CARGO_PKG_VERSION"),
        widgets.len(),
        sources.len(),
        config_path.display()
    );

    let watcher = MediaWatcher::start()?;
    let mut last = Instant::now();
    let mut last_capture_check = Instant::now();
    let mut stats_since = Instant::now();

    'main: loop {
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

        let changes = host::take_changes();
        if changes.any() {
            for w in &mut widgets {
                w.apply_changes(changes)?;
            }
        }

        // Mouse: botões de reprodução. O comando vai para a thread de mídia e o
        // resultado volta como evento quando o player reagir.
        for (hwnd, event) in host::take_mouse() {
            let Some(i) = widgets.iter().position(|w| w.hwnd() == hwnd) else {
                continue;
            };
            let w = &mut widgets[i];
            let source = &sources[&w.source_key];
            match w.on_mouse(event, source) {
                MouseOutcome::Command(action) => {
                    println!("{}: {action:?}", source.app_id());
                    watcher.control(source.app_id(), action);
                }
                MouseOutcome::Moved(p) => {
                    // A posição de cada widget é salva assim que ele é solto.
                    let saved = &mut config.widgets[i].placement;
                    saved.monitor = p.monitor;
                    saved.anchor = p.anchor.name().to_string();
                    saved.offset = [p.offset_dip.0.round(), p.offset_dip.1.round()];
                    let summary = format!("{} {:?}", saved.anchor, saved.offset);
                    match config.save(&config_path) {
                        Ok(()) => println!("\"{}\" movido: {summary}", w.name),
                        Err(e) => eprintln!("não foi possível salvar a posição: {e}"),
                    }
                }
                MouseOutcome::None => {}
            }
        }

        // Eventos de mídia: cada um vai para a fonte do aplicativo e, se mudou a
        // faixa, para todos os widgets dessa fonte (a capa é decodificada uma vez).
        while let Some(event) = watcher.try_next() {
            let key = event.app_id().to_lowercase();
            let Some(source) = sources.get_mut(&key) else {
                continue;
            };
            match source.handle(event) {
                Change::Track { session, thumbnail } => {
                    let cover = thumbnail.and_then(|b| match graphics.image(&b) {
                        Ok(i) => Some(i),
                        Err(e) => {
                            eprintln!("capa ilegível: {e}");
                            None
                        }
                    });
                    println!(
                        "{}: {} — {}",
                        source.app_id(),
                        session.title,
                        session.artist
                    );
                    for w in widgets.iter_mut().filter(|w| w.source_key == key) {
                        // Campos vazios durante a troca de faixa são ignorados para não
                        // piscar; a capa anterior fica até a nova chegar.
                        if !session.title.is_empty() {
                            w.now.title = session.title.clone();
                            w.now.artist = session.artist.clone();
                        }
                        if cover.is_some() {
                            w.now.cover = cover.clone();
                        }
                        w.invalidate();
                    }
                }
                Change::Gone => println!("sessão de {} encerrada", source.app_id()),
                Change::None => {}
            }
        }
        if last_capture_check.elapsed() >= Duration::from_secs(1) {
            last_capture_check = Instant::now();
            for s in sources.values_mut() {
                s.keep_capturing();
            }
        }

        let now = Instant::now();
        let dt = (now - last).as_secs_f32().min(0.1);
        last = now;
        for s in sources.values_mut() {
            s.tick(dt);
        }

        let mut next: Option<Instant> = None;
        for w in &mut widgets {
            let source = &sources[&w.source_key];
            if let Some(t) = w.step(&graphics, source, dt, now)? {
                next = Some(next.map_or(t, |n| n.min(t)));
            }
        }

        if stats_since.elapsed() >= Duration::from_secs(5) {
            let secs = stats_since.elapsed().as_secs_f32();
            let fps: Vec<String> = widgets
                .iter_mut()
                .map(|w| {
                    let f = format!("{}: {:.0}", w.name, w.frames as f32 / secs);
                    w.frames = 0;
                    f
                })
                .collect();
            println!("quadros/s · {}", fps.join(" · "));
            stats_since = Instant::now();
        }

        // Dorme até o próximo quadro devido; sem nenhum, até 100 ms ou uma mensagem.
        let timeout = match next {
            Some(t) => t.saturating_duration_since(Instant::now()),
            None => Duration::from_millis(100),
        };
        if !timeout.is_zero() {
            wait_for_input(timeout);
        }
    }
    Ok(())
}

/// Espera uma mensagem da janela ou o tempo acabar, sem gastar CPU.
fn wait_for_input(timeout: Duration) {
    unsafe {
        MsgWaitForMultipleObjectsEx(
            None,
            timeout.as_millis().max(1) as u32,
            QS_ALLINPUT,
            MWMO_INPUTAVAILABLE,
        );
    }
}
