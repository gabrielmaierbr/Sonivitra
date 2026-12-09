//! Sonivitra — widgets de música para o Windows 11.
//!
//! Lê `dados\config.toml` (ao lado do executável; criado na primeira execução)
//! e abre até quatro widgets de mídia no desktop. Cada widget segue um
//! aplicativo (fixo, um de uma lista ou o atual do Windows); widgets do mesmo
//! aplicativo compartilham uma captura e uma análise.
//!
//! Fica na bandeja do sistema; a central de configurações abre por ela.
//! Uma execução por arquivo de configuração: abrir de novo mostra a central.
//!
//! Opções: `--config <arquivo>`, `--settings` abre a central ao iniciar,
//! `--seconds <s>` encerra depois de N segundos.

// Sem janela de console na versão final (as mensagens continuam indo para a
// saída padrão quando ela é redirecionada).
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod host;
mod i18n;
mod instance;
mod select;
mod settings;
mod source;
mod tray;

use std::collections::HashMap;
use std::path::PathBuf;
use std::time::{Duration, Instant};

use i18n::{Lang, Strings};
use instance::{Instance, MouseOutcome};
use select::{Candidate, Mode};
use settings::{Model, Settings};
use sonivitra_media::MediaWatcher;
use sonivitra_render::Graphics;
use sonivitra_storage::Config;
use source::{Change, Source};
use tray::{MenuItem, Tray, TrayEvent};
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

    let config_key = std::path::absolute(&config_path)
        .unwrap_or_else(|_| config_path.clone())
        .display()
        .to_string();
    if tray::signal_running(&config_key) {
        println!("o Sonivitra já está aberto com esta configuração; mostrando a central");
        return Ok(());
    }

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

    // Uma fonte por aplicativo com sessão de mídia, criada quando a sessão
    // aparece; as fontes fixas existem desde o início, à espera do aplicativo.
    let mut sources: HashMap<String, Source> = HashMap::new();
    let mut widgets = Vec::new();
    for w in &config.widgets {
        let instance = Instance::new(&graphics, w)?;
        if let sonivitra_storage::Source::Fixed { app } = &w.source {
            sources
                .entry(app.to_lowercase())
                .or_insert_with(|| Source::new(app));
        }
        println!("widget \"{}\" → {}", w.name, instance.mode.describe());
        widgets.push(instance);
    }
    println!(
        "Sonivitra {} · {} widget(s) · {}",
        env!("CARGO_PKG_VERSION"),
        widgets.len(),
        config_path.display()
    );
    // Widget sem fonte permitida: some, como um aplicativo fechado.
    let nothing = Source::new("");
    let mut windows_current: Option<String> = None;
    let mut reselect = true;
    let mut last_fullscreen_check = Instant::now();

    let mut strings = Strings::new(Lang::resolve(config.language.as_deref()));
    println!("idioma da interface: {}", strings.lang.code());
    let tray = Tray::create(&config_key, "Sonivitra")?;
    let mut settings: Option<Settings> = None;
    if args.iter().any(|a| a == "--settings") {
        settings = Some(Settings::open(&graphics, &strings)?);
    }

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

        // Bandeja: abrir a central, menu, Explorer reiniciado.
        let mut config_changed = false;
        for event in tray::take_events() {
            match event {
                TrayEvent::OpenSettings => match &settings {
                    Some(s) => s.show(),
                    None => match Settings::open(&graphics, &strings) {
                        Ok(s) => settings = Some(s),
                        Err(e) => eprintln!("não foi possível abrir a central: {e}"),
                    },
                },
                TrayEvent::Menu => {
                    const OPEN: u32 = 1;
                    const CLICK_THROUGH_OFF: u32 = 2;
                    const QUIT: u32 = 3;
                    let mut items = vec![MenuItem::Command {
                        id: OPEN,
                        text: strings.get("tray.settings"),
                        default: true,
                    }];
                    if config.widgets.iter().any(|w| w.placement.click_through) {
                        items.push(MenuItem::Command {
                            id: CLICK_THROUGH_OFF,
                            text: strings.get("tray.clickthrough_off"),
                            default: false,
                        });
                    }
                    items.push(MenuItem::Separator);
                    items.push(MenuItem::Command {
                        id: QUIT,
                        text: strings.get("tray.quit"),
                        default: false,
                    });
                    match tray.menu(&items) {
                        Some(OPEN) => tray::push_open(),
                        Some(CLICK_THROUGH_OFF) => {
                            for w in &mut config.widgets {
                                w.placement.click_through = false;
                            }
                            config_changed = true;
                        }
                        Some(QUIT) => break 'main,
                        _ => {}
                    }
                }
                TrayEvent::Recreate => tray.add(),
            }
        }

        // Central de configurações: as mudanças valem na hora.
        if let Some(s) = &mut settings {
            let apps = known_apps(&sources);
            let mut model = Model {
                config: &mut config,
                strings: &strings,
                apps,
                config_path: &config_path,
            };
            let outcome = s.step(&graphics, &mut model)?;
            if outcome.language {
                strings = Strings::new(Lang::resolve(config.language.as_deref()));
                println!("idioma da interface: {}", strings.lang.code());
            }
            if outcome.changed {
                config_changed = true;
            }
            if outcome.closed {
                settings = None;
            }
        }
        if config_changed {
            match config.save(&config_path) {
                Ok(()) => println!("configuração salva"),
                Err(e) => eprintln!("não foi possível salvar a configuração: {e}"),
            }
            sync_widgets(&mut widgets, &config, &graphics, &mut sources)?;
            reselect = true;
            if let Some(s) = &mut settings {
                s.invalidate();
            }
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
            let source = w
                .source_key
                .as_ref()
                .and_then(|k| sources.get(k))
                .unwrap_or(&nothing);
            match w.on_mouse(event, source) {
                MouseOutcome::Command(action) if source.present => {
                    println!("{}: {action:?}", source.app_id());
                    watcher.control(source.app_id(), action);
                }
                MouseOutcome::Moved(p) => {
                    // A posição de cada widget é salva assim que ele é solto.
                    let Some(saved) = config.widgets.iter_mut().find(|c| c.id == w.id) else {
                        continue;
                    };
                    let saved = &mut saved.placement;
                    saved.monitor = p.monitor;
                    saved.anchor = p.anchor.name().to_string();
                    saved.offset = [p.offset_dip.0.round(), p.offset_dip.1.round()];
                    let summary = format!("{} {:?}", saved.anchor, saved.offset);
                    match config.save(&config_path) {
                        Ok(()) => println!("\"{}\" movido: {summary}", w.name),
                        Err(e) => eprintln!("não foi possível salvar a posição: {e}"),
                    }
                }
                _ => {}
            }
        }

        // Eventos de mídia: cada um vai para a fonte do aplicativo (criada se for
        // novo) e, se mudou a faixa, os widgets dessa fonte redesenham.
        while let Some(event) = watcher.try_next() {
            let Some(app_id) = event.app_id() else {
                if let sonivitra_media::MediaEvent::Current(id) = event {
                    windows_current = id.map(|s| s.to_lowercase());
                    reselect = true;
                }
                continue;
            };
            let key = app_id.to_lowercase();
            let source = sources
                .entry(key.clone())
                .or_insert_with(|| Source::new(app_id));
            match source.handle(event) {
                Change::Track { session, thumbnail } => {
                    if let Some(b) = thumbnail {
                        match graphics.image(&b) {
                            Ok(i) => source.now.cover = Some(i),
                            Err(e) => eprintln!("capa ilegível: {e}"),
                        }
                    }
                    println!(
                        "{}: {} — {}",
                        source.app_id(),
                        session.title,
                        session.artist
                    );
                    for w in &mut widgets {
                        if w.source_key.as_deref() == Some(key.as_str()) {
                            w.invalidate();
                        }
                    }
                }
                Change::Gone => {
                    println!("sessão de {} encerrada", source.app_id());
                    reselect = true;
                }
                Change::Playing => reselect = true,
                Change::None => {}
            }
        }
        let fullscreen_pause = match config.fullscreen_pause.as_str() {
            "off" => FullscreenPause::Off,
            "all" => FullscreenPause::All,
            _ => FullscreenPause::Monitor,
        };
        if fullscreen_pause == FullscreenPause::Off {
            for w in &mut widgets {
                if w.set_paused(false) {
                    reselect = true;
                }
            }
        } else if last_fullscreen_check.elapsed() >= Duration::from_millis(500) {
            last_fullscreen_check = Instant::now();
            let occupied = sonivitra_platform::fullscreen::occupied_monitor();
            let mut changed = 0;
            for w in &mut widgets {
                let pause = match (fullscreen_pause, occupied) {
                    (_, None) => false,
                    (FullscreenPause::All, Some(_)) => true,
                    (_, Some(m)) => w.monitor() == m,
                };
                if w.set_paused(pause) {
                    changed += 1;
                }
            }
            if changed > 0 {
                let paused = occupied.is_some();
                println!(
                    "tela cheia {}: {changed} widget(s) {}",
                    if paused { "detectada" } else { "encerrada" },
                    if paused { "pausado(s)" } else { "retomado(s)" }
                );
                reselect = true;
            }
        }
        if reselect {
            reselect = false;
            pick_sources(&mut widgets, &mut sources, windows_current.as_deref());
            // A lista de aplicativos abertos na central pode ter mudado.
            if let Some(s) = &mut settings {
                s.invalidate();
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
            let source = w
                .source_key
                .as_ref()
                .and_then(|k| sources.get(k))
                .unwrap_or(&nothing);
            if let Some(t) = w.step(&graphics, source, dt, now)? {
                next = Some(next.map_or(t, |n| n.min(t)));
            }
        }

        // A central quer outro quadro (animação ou entrada): sem dormir.
        if settings.as_ref().is_some_and(Settings::wants_frame) {
            next = Some(now);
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

/// Aplicativos com sessão de mídia agora, em ordem alfabética.
fn known_apps(sources: &HashMap<String, Source>) -> Vec<String> {
    let mut apps: Vec<String> = sources
        .values()
        .filter(|s| s.present)
        .map(|s| s.app_id().to_string())
        .collect();
    apps.sort_by_key(|a| a.to_lowercase());
    apps
}

/// Deixa os widgets em execução iguais à configuração: cria os novos, remove
/// os excluídos e aplica o resto sem recriar janelas.
fn sync_widgets(
    widgets: &mut Vec<Instance>,
    config: &Config,
    graphics: &Graphics,
    sources: &mut HashMap<String, Source>,
) -> windows::core::Result<()> {
    widgets.retain(|w| config.widgets.iter().any(|c| c.id == w.id));
    for c in &config.widgets {
        if let sonivitra_storage::Source::Fixed { app } = &c.source {
            sources
                .entry(app.to_lowercase())
                .or_insert_with(|| Source::new(app));
        }
        match widgets.iter_mut().find(|w| w.id == c.id) {
            Some(w) => w.reconfigure(c),
            None => {
                println!("widget \"{}\" criado", c.name);
                widgets.push(Instance::new(graphics, c)?);
            }
        }
    }
    Ok(())
}

/// O que pausar quando um jogo ou vídeo ocupa a tela inteira.
#[derive(Clone, Copy, PartialEq, Eq)]
enum FullscreenPause {
    /// Só os widgets do monitor ocupado.
    Monitor,
    /// Todos.
    All,
    /// Nunca pausa.
    Off,
}

/// Escolhe a fonte de cada widget e liga a captura só das fontes seguidas.
fn pick_sources(
    widgets: &mut [Instance],
    sources: &mut HashMap<String, Source>,
    windows_current: Option<&str>,
) {
    let candidates: Vec<Candidate> = sources
        .iter()
        .map(|(key, s)| Candidate {
            key,
            present: s.present,
            playing: s.state == sonivitra_media::PlaybackState::Playing,
            started: s.started,
        })
        .collect();
    let picks: Vec<Option<String>> = widgets
        .iter()
        .map(|w| {
            select::choose(
                &w.mode,
                w.source_key.as_deref(),
                &candidates,
                windows_current,
            )
        })
        .collect();
    drop(candidates);
    for (w, pick) in widgets.iter_mut().zip(picks) {
        if w.source_key != pick {
            if !matches!(w.mode, Mode::Fixed(_)) {
                println!(
                    "\"{}\" agora segue {}",
                    w.name,
                    pick.as_deref().unwrap_or("nenhuma fonte")
                );
            }
            w.source_key = pick;
            w.invalidate();
        }
    }
    for (key, s) in sources.iter_mut() {
        s.set_wanted(
            widgets
                .iter()
                .any(|w| w.consumes() && w.source_key.as_ref() == Some(key)),
        );
    }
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
