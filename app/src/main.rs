//! Sonivitra — widgets de música para o Windows 11.
//!
//! Lê `data\config.toml` (ao lado do executável; criado na primeira execução)
//! e abre até quatro widgets de mídia no desktop. Cada widget segue um
//! aplicativo (fixo, um de uma lista ou o atual do Windows); widgets do mesmo
//! aplicativo compartilham uma captura e uma análise.
//!
//! Fica na bandeja do sistema; a central de configurações abre por ela.
//! Uma execução por arquivo de configuração: abrir de novo mostra a central.
//!
//! Opções: `--config <arquivo>`, `--settings` abre a central ao iniciar,
//! `--seconds <s>` encerra depois de N segundos, `--demo` mostra uma faixa
//! fictícia (capa, letra e espectro gerados) em todos os widgets e
//! `--demo-paused` deixa ela pausada.

// Sem janela de console na versão final (as mensagens continuam indo para a
// saída padrão quando ela é redirecionada).
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod clicks;
mod demo;
mod host;
mod hotkeys;
mod i18n;
mod instance;
mod modules;
mod packs;
mod select;
mod settings;
mod source;
mod tray;
mod updater;

use std::collections::HashMap;
use std::path::PathBuf;
use std::time::{Duration, Instant};

use i18n::{Lang, Strings};
use instance::{Instance, MouseOutcome};
use select::{Candidate, Mode};
use settings::{Model, Settings};
use sonivitra_media::MediaWatcher;
use sonivitra_platform::taskbar;
use sonivitra_render::Graphics;
use sonivitra_storage::Config;
use sonivitra_widgets::palette::Palette;
use source::{Change, Source};
use tray::{MenuItem, Tray, TrayEvent};
use windows::Win32::System::Com::{COINIT_APARTMENTTHREADED, CoInitializeEx};
use windows::Win32::UI::HiDpi::{
    DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2, SetProcessDpiAwarenessContext,
};
use windows::Win32::UI::WindowsAndMessaging::{
    DispatchMessageW, MSG, MWMO_INPUTAVAILABLE, MsgWaitForMultipleObjectsEx, PM_REMOVE,
    PeekMessageW, QS_ALLINPUT, TranslateMessage, WM_HOTKEY, WM_QUIT,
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
    if args.iter().any(|a| a == "--log-mouse") {
        host::LOG_MOUSE.store(true, std::sync::atomic::Ordering::Relaxed);
    }
    let config_path = value("--config")
        .map(PathBuf::from)
        .map(current_data_path)
        .unwrap_or_else(sonivitra_storage::default_path);
    sonivitra_storage::set_config_path(&config_path);
    let quit_at = value("--seconds")
        .and_then(|s| s.parse().ok())
        .map(|s| Instant::now() + Duration::from_secs(s));

    let config_key = std::path::absolute(&config_path)
        .unwrap_or_else(|_| config_path.clone())
        .display()
        .to_string();
    // Depois de uma atualização, a cópia nova espera a anterior fechar.
    if let Some(pid) = value("--after-update").and_then(|p| p.parse().ok()) {
        updater::wait_for(pid);
    }
    if tray::signal_running(&config_key) {
        println!("o Sonivitra já está aberto com esta configuração; mostrando a central");
        return Ok(());
    }

    let mut config = Config::load(&config_path)?;
    let first_run = !config_path.exists();
    refresh_startup(&config_path);
    if first_run {
        config.save(&config_path)?;
        println!("configuração inicial criada em {}", config_path.display());
    } else if !args.iter().any(|a| a.starts_with("--demo"))
        && sonivitra_storage::layout::is_single_file(&config_path)
    {
        // Arquivo antigo com tudo junto: cada parte vai para a sua pasta.
        config.save(&config_path)?;
    }

    unsafe {
        CoInitializeEx(None, COINIT_APARTMENTTHREADED).ok()?;
        let _ = SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);
    }
    // `--software`: sem aceleração da placa de vídeo (diagnóstico).
    let force_software = args.iter().any(|a| a == "--software");
    let graphics = Graphics::new(force_software)?;
    if force_software {
        println!("--software: desenhando sem a placa de vídeo");
    } else if graphics.software {
        println!("sem GPU compatível: usando o rasterizador por software");
    }

    // Uma fonte por aplicativo com sessão de mídia, criada quando a sessão
    // aparece; as fontes fixas existem desde o início, à espera do aplicativo.
    let mut sources: HashMap<String, Source> = HashMap::new();
    let mut widgets = Vec::new();
    // Preferências visuais do Windows; lidas de novo quando o Windows avisa.
    // `--preview-appearance` simula preferências sem mexer no Windows, para
    // conferir a interface (ex.: `contrast,text=1.5,still,opaque,light`).
    let preview = value("--preview-appearance").cloned();
    // Papel de parede: lido de novo só quando o arquivo muda.
    let wallpaper_cache = std::cell::RefCell::new(None);
    let read_appearance = || {
        let mut a = sonivitra_platform::appearance::read();
        a.wallpaper = wallpaper_color(&graphics, &wallpaper_cache);
        match &preview {
            Some(spec) => preview_appearance(a, spec),
            None => a,
        }
    };
    let mut appearance = read_appearance();
    for w in &config.widgets {
        let instance = Instance::new(&graphics, w, &appearance)?;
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
    // Tela cheia vista agora e desde quando (só conta depois de um tempo).
    let mut fullscreen_seen: Option<(windows::Win32::Graphics::Gdi::HMONITOR, Instant)> = None;

    let mut strings = Strings::new(Lang::resolve(config.language.as_deref()));
    // `--demo`: todos os widgets seguem uma faixa fictícia.
    let demo = args.iter().any(|a| a == "--demo" || a == "--demo-at");
    if demo {
        let (lyrics, duration) = demo::lyrics(strings.get("demo.lyrics"));
        let bytes = demo::cover();
        let cover = graphics.image(&bytes).ok();
        let palette = graphics
            .thumbnail_pixels(&bytes, 32)
            .ok()
            .and_then(|px| Palette::from_cover(&px));
        let now = sonivitra_widgets::widget::NowPlaying {
            title: strings.get("demo.title").to_string(),
            artist: "Sonivitra".to_string(),
            cover,
            palette,
            lyrics: Some(std::sync::Arc::new(lyrics)),
            ..Default::default()
        };
        let mut source = Source::demo(now, duration);
        // `--demo-paused`: a faixa fictícia começa pausada.
        if args.iter().any(|a| a == "--demo-paused") {
            source.state = sonivitra_media::PlaybackState::Paused;
        }
        // `--demo-at MS`: tocando, mas parada no tempo nesse ponto (quadros
        // sempre iguais, para comparar capturas da tela).
        if let Some(ms) = value("--demo-at").and_then(|v| v.parse::<i64>().ok()) {
            source.seek_to(ms);
            source.frozen = true;
        }
        sources.insert(demo::KEY.to_string(), source);
        println!("modo de demonstração");
    }
    println!("idioma da interface: {}", strings.lang.code());
    let tray = Tray::create(&config_key, "Sonivitra")?;
    let mut settings: Option<Settings> = None;
    // Na primeira execução não há widget: a central abre para criar um.
    if first_run || args.iter().any(|a| a == "--settings") {
        settings = Some(Settings::open(&graphics, &strings, &appearance)?);
    }

    let watcher = MediaWatcher::start()?;
    // Letras: só com a opção ligada; a thread nasce na primeira busca.
    let mut lyrics: Option<sonivitra_lyrics::Fetcher> = None;
    // Leitura da barra de tarefas, só enquanto algum widget fica nela.
    let mut bar_watch: Option<taskbar::Watcher> = None;
    let mut bar: Option<taskbar::Snapshot> = None;
    let mut last_bar_track = Instant::now();
    let mut last = Instant::now();
    let mut last_capture_check = Instant::now();
    let mut stats_since = Instant::now();
    let mut updater = updater::Updater::new();
    // Dicionários de romanização baixados à parte.
    let mut packs = packs::Packs::new();
    let mut restart = false;
    let mut hotkeys = hotkeys::Registry::default();
    // Atalho "mostrar e esconder": todos os widgets escondidos.
    let mut all_hidden = false;

    'main: loop {
        let mut msg = MSG::default();
        let mut pressed: Vec<&'static str> = Vec::new();
        unsafe {
            while PeekMessageW(&mut msg, None, 0, 0, PM_REMOVE).as_bool() {
                if msg.message == WM_QUIT {
                    break 'main;
                }
                if msg.message == WM_HOTKEY {
                    pressed.extend(hotkeys.action(msg.wParam.0 as i32));
                    continue;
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
                TrayEvent::OpenUpdate => {
                    if settings.is_none() {
                        match Settings::open(&graphics, &strings, &appearance) {
                            Ok(s) => settings = Some(s),
                            Err(e) => eprintln!("não foi possível abrir a central: {e}"),
                        }
                    }
                    if let Some(s) = &mut settings {
                        s.show_general();
                    }
                }
                TrayEvent::OpenSettings => match &settings {
                    Some(s) => s.show(),
                    None => match Settings::open(&graphics, &strings, &appearance) {
                        Ok(s) => settings = Some(s),
                        Err(e) => eprintln!("não foi possível abrir a central: {e}"),
                    },
                },
                TrayEvent::Menu => {
                    const OPEN: u32 = 1;
                    const CLICK_THROUGH_OFF: u32 = 2;
                    const QUIT: u32 = 3;
                    const UPDATE: u32 = 4;
                    let mut items = vec![MenuItem::Command {
                        id: OPEN,
                        text: strings.get("tray.settings"),
                        default: true,
                    }];
                    let update_text = updater
                        .offer(&config)
                        .map(|r| strings.fmt("tray.update", &[("version", r.version.as_str())]));
                    if let Some(t) = &update_text {
                        items.push(MenuItem::Command {
                            id: UPDATE,
                            text: t,
                            default: false,
                        });
                    }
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
                        Some(OPEN | UPDATE) => tray::push_open(),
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
                TrayEvent::Appearance => {
                    let now = read_appearance();
                    if now != appearance {
                        appearance = now;
                        println!(
                            "aparência: escuro {}, alto contraste {}, transparência {}, texto {:.2}, sem animações {}",
                            now.dark,
                            now.high_contrast.is_some(),
                            now.transparency,
                            now.text_scale,
                            now.reduce_motion
                        );
                        for w in &mut widgets {
                            w.set_appearance(&appearance)?;
                        }
                        if let Some(s) = &mut settings {
                            s.set_appearance(&graphics, &appearance)?;
                        }
                    }
                }
            }
        }

        host::SNAP.store(config.snap, std::sync::atomic::Ordering::Relaxed);
        hotkeys.sync(
            &config.hotkeys,
            settings.as_ref().is_some_and(Settings::listening),
        );
        for action in pressed {
            println!("atalho: {action}");
            match action {
                "play_pause" | "next" | "previous" => {
                    let Some(source) = media_target(&sources, windows_current.as_deref()) else {
                        continue;
                    };
                    let c = &source.controls;
                    let playing = source.state == sonivitra_media::PlaybackState::Playing;
                    let command = match action {
                        "next" => c.next.then_some(sonivitra_media::Control::Next),
                        "previous" => c.previous.then_some(sonivitra_media::Control::Previous),
                        _ if playing => Some(sonivitra_media::Control::Pause),
                        _ => Some(sonivitra_media::Control::Play),
                    };
                    if let Some(command) = command {
                        watcher.control(source.app_id(), command);
                    }
                }
                // Cada widget (e a ilha) fica à vista pelo próprio tempo.
                "peek" | "island_peek" => {
                    let island = action == "island_peek";
                    let now = Instant::now();
                    for w in widgets.iter_mut().filter(|w| w.is_island() == island) {
                        let until = now + Duration::from_secs_f32(w.peek_seconds);
                        w.peek(until);
                    }
                }
                "click_through" => {
                    let on = !config
                        .widgets
                        .iter()
                        .filter(|w| !w.placement.on_island())
                        .any(|w| w.placement.click_through);
                    for w in &mut config.widgets {
                        if !w.placement.on_island() {
                            w.placement.click_through = on;
                        }
                    }
                    config_changed = true;
                }
                "island" => {
                    for w in widgets.iter_mut().filter(|w| w.is_island()) {
                        w.island_toggle();
                    }
                }
                "show_hide" => {
                    all_hidden = !all_hidden;
                    for w in &mut widgets {
                        w.global_hidden = all_hidden;
                    }
                }
                _ => {}
            }
        }

        // Atualizações: resultado das threads e a procura diária.
        let before = updater.status.clone();
        if updater.tick(&mut config) {
            config_changed = true;
        }
        if updater.status != before
            && let Some(s) = &mut settings
        {
            s.invalidate();
        }
        // Versão nova: avisa uma vez por execução, com notificação do Windows.
        if let Some(r) = updater.offer(&config)
            && updater.notified.as_deref() != Some(r.version.as_str())
        {
            let version = r.version.clone();
            tray.notify(
                &strings.fmt("update.notify.title", &[("version", &version)]),
                strings.get("update.notify.text"),
            );
            updater.notified = Some(version);
        }
        if updater.installed() {
            restart = true;
            break 'main;
        }

        // Central de configurações: as mudanças valem na hora.
        if let Some(s) = &mut settings {
            let apps = known_apps(&sources);
            let mut model = Model {
                config: &mut config,
                strings: &strings,
                apps,
                config_path: &config_path,
                update: &updater.status,
                hotkeys_failed: &hotkeys.failed,
                packs: &packs.states,
                now: now_track(&sources, windows_current.as_deref()),
            };
            let outcome = s.step(&graphics, &mut model)?;
            match outcome.update {
                Some(settings::UpdateAction::Check) => {
                    updater.check(&mut config);
                    config_changed = true;
                }
                Some(settings::UpdateAction::Install) => updater.install(),
                None => {}
            }
            match outcome.pack {
                Some(settings::PackAction::Download(i)) => packs.download(i),
                Some(settings::PackAction::Remove(i)) => {
                    // Solta os arquivos (mapeados na memória) antes de apagar.
                    packs.forget(i);
                    packs.apply(&config);
                    packs.delete(i);
                }
                None => {}
            }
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
            sync_widgets(&mut widgets, &config, &graphics, &mut sources, &appearance)?;
            for w in &mut widgets {
                w.global_hidden = all_hidden;
            }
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

        // Barra de tarefas: cada widget dela ocupa um espaço livre; sem
        // espaço suficiente, some em vez de cobrir os ícones do Windows.
        let on_bar = widgets.iter().any(Instance::on_taskbar);
        if on_bar && bar_watch.is_none() {
            bar_watch = Some(taskbar::Watcher::start());
        } else if !on_bar && bar_watch.is_some() {
            bar_watch = None;
            bar = None;
        }
        let mut relayout = config_changed;
        if let Some(watch) = &mut bar_watch {
            if changes.any() {
                watch.refresh();
            }
            if let Some(new) = watch.take() {
                bar = new;
                relayout = true;
            }
        }
        if on_bar && relayout {
            place_on_taskbar(&mut widgets, &graphics, bar.as_ref())?;
        }
        let overflowing = widgets.iter().any(|w| w.overflows());
        let islands = widgets.iter().any(Instance::is_island);
        let through = widgets.iter().any(Instance::passes_clicks);
        if (on_bar || overflowing || islands || through) && last_bar_track.elapsed() >= BAR_TRACK {
            last_bar_track = Instant::now();
            // Clique duplo: só observado se alguma ilha abre assim.
            let doubles = if widgets.iter().any(Instance::opens_on_double_click) {
                clicks::start();
                clicks::take()
            } else {
                Vec::new()
            };
            for w in widgets.iter_mut() {
                if w.on_taskbar() {
                    w.track_taskbar();
                } else if w.is_island() {
                    w.track_island(&doubles)?;
                } else {
                    w.track_through();
                    if w.overflows() {
                        w.track_margin();
                    }
                }
            }
        }

        // Mouse: botões de reprodução. O comando vai para a thread de mídia e o
        // resultado volta como evento quando o player reagir.
        for (hwnd, event) in host::take_mouse() {
            host::log_mouse(format_args!("{event:?}"));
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
                    if let sonivitra_media::Control::Seek(ms) = action
                        && let Some(s) = w.source_key.as_ref().and_then(|k| sources.get_mut(k))
                    {
                        s.seek_to(ms);
                    }
                }
                MouseOutcome::Volume(notches) => {
                    if let Some(level) = w
                        .source_key
                        .as_ref()
                        .and_then(|k| sources.get_mut(k))
                        .and_then(|s| s.change_volume(notches * 0.05))
                    {
                        w.show_volume(level);
                    }
                }
                MouseOutcome::IslandMoved(pos) => {
                    if let Some(saved) = config.widgets.iter_mut().find(|c| c.id == w.id) {
                        saved.island.bubble_pos = pos;
                        match config.save(&config_path) {
                            Ok(()) => println!("ilha movida: {pos:?}"),
                            Err(e) => eprintln!("não foi possível salvar a posição: {e}"),
                        }
                    }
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
            if demo {
                continue;
            }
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
                            Ok(i) => {
                                source.now.cover = Some(i);
                                // Cores da capa: uma miniatura basta.
                                let px = graphics.thumbnail_pixels(&b, 32);
                                if let Err(e) = &px {
                                    eprintln!("cores da capa ilegíveis: {e}");
                                }
                                source.now.palette =
                                    px.ok().and_then(|px| Palette::from_cover(&px));
                                if source.now.palette.is_none() {
                                    println!("capa sem cor marcante: cores da marca");
                                }
                            }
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
                Change::Seek => {
                    for w in &mut widgets {
                        if w.source_key.as_deref() == Some(key.as_str()) {
                            w.invalidate();
                        }
                    }
                }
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
        }
        let check_fullscreen = fullscreen_pause != FullscreenPause::Off || on_bar || islands;
        if check_fullscreen && last_fullscreen_check.elapsed() >= Duration::from_millis(500) {
            last_fullscreen_check = Instant::now();
            // Só vale a tela cheia que dura: algo que cobre a tela por um
            // instante não faz o widget da barra sumir e voltar, piscando.
            let seen = sonivitra_platform::fullscreen::occupied_monitor();
            fullscreen_seen = match (seen, fullscreen_seen) {
                (Some(m), Some((was, since))) if m == was => Some((m, since)),
                (Some(m), _) => Some((m, Instant::now())),
                (None, _) => None,
            };
            let occupied = fullscreen_seen
                .filter(|(_, since)| since.elapsed() >= FULLSCREEN_AFTER)
                .map(|(m, _)| m);
            // Os da barra ficam acima de tudo: somem com qualquer tela cheia
            // no monitor deles, mesmo com a pausa desligada.
            for w in widgets.iter_mut().filter(|w| w.on_taskbar()) {
                let covered = occupied == Some(w.monitor());
                w.set_covered(covered);
            }
            // A ilha tem a opção dela: some ou fica (nunca pausa).
            for w in widgets.iter_mut().filter(|w| w.is_island()) {
                let covered = occupied == Some(w.monitor());
                w.set_island_covered(covered);
            }
            let mut changed = 0;
            for w in widgets.iter_mut().filter(|w| !w.is_island()) {
                let pause = match (fullscreen_pause, occupied) {
                    (FullscreenPause::Off, _) => false,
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
            if demo {
                for w in &mut widgets {
                    if w.source_key.as_deref() != Some(demo::KEY) {
                        w.source_key = Some(demo::KEY.to_string());
                        w.invalidate();
                    }
                }
            } else {
                pick_sources(&mut widgets, &mut sources, windows_current.as_deref());
            }
            // A lista de aplicativos abertos na central pode ter mudado.
            if let Some(s) = &mut settings {
                s.invalidate();
            }
        }
        let romanization =
            sonivitra_widgets::widget::Romanization::parse(&config.lyrics.romanization);
        for w in &mut widgets {
            w.wheel_volume = config.wheel_volume;
            let romanization = if w.romanize {
                romanization
            } else {
                sonivitra_widgets::widget::Romanization::Off
            };
            // Letra: as opções deste widget (ou da ilha).
            let own = config
                .widgets
                .iter()
                .find(|c| c.id == w.id)
                .map(|c| c.lyrics())
                .unwrap_or_default();
            let word_sync = sonivitra_widgets::widget::WordSync::parse(&own.word_sync);
            let line_word_sync = sonivitra_widgets::widget::WordSync::parse(own.line_words());
            let gaps = sonivitra_widgets::widget::Gaps::parse(&own.gaps);
            let blur = own.blur();
            if w.romanization != romanization
                || w.word_sync != word_sync
                || w.line_word_sync != line_word_sync
                || w.gaps != gaps
                || w.blur_lyrics != blur
            {
                w.romanization = romanization;
                w.word_sync = word_sync;
                w.line_word_sync = line_word_sync;
                w.gaps = gaps;
                w.blur_lyrics = blur;
                w.invalidate();
            }
        }
        update_lyrics(&mut lyrics, &config, &strings, &mut sources, &mut widgets);
        // Romanização: línguas ligadas e dicionários prontos agora; letras
        // romanizadas com outra escolha são refeitas.
        if packs.tick()
            && let Some(s) = &mut settings
        {
            s.invalidate();
        }
        packs.apply(&config);
        let mut romanized = false;
        for s in sources.values_mut() {
            if let Some(l) = s.now.lyrics.as_ref().filter(|l| l.roman_stale()) {
                let mut l = (**l).clone();
                l.romanize();
                s.now.lyrics = Some(std::sync::Arc::new(l));
                romanized = true;
            }
        }
        if romanized {
            for w in &mut widgets {
                w.invalidate();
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

        // As animações andam na velocidade escolhida.
        let anim_speed = config.animation_speed();
        let mut next: Option<Instant> = None;
        for w in &mut widgets {
            let source = w
                .source_key
                .as_ref()
                .and_then(|k| sources.get(k))
                .unwrap_or(&nothing);
            if let Some(t) = w.step(&graphics, source, dt * anim_speed, now)? {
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
        let mut timeout = match next {
            Some(t) => t.saturating_duration_since(Instant::now()),
            None => Duration::from_millis(100),
        };
        if on_bar || islands || widgets.iter().any(|w| w.overflows()) {
            timeout = timeout.min(BAR_TRACK);
        }
        if !timeout.is_zero() {
            wait_for_input(timeout);
        }
    }
    if restart {
        // Fecha tudo (janelas e bandeja) antes de a cópia nova abrir.
        drop(widgets);
        drop(settings);
        drop(tray);
        updater::restart();
    }
    Ok(())
}

/// Linha de comando para abrir junto com o Windows (esta cópia, esta configuração).
pub(crate) fn startup_command(config_path: &std::path::Path) -> String {
    let exe = std::env::current_exe().unwrap_or_default();
    let config = std::path::absolute(config_path).unwrap_or_else(|_| config_path.to_path_buf());
    format!("\"{}\" --config \"{}\"", exe.display(), config.display())
}

/// Se a pasta do programa mudou de lugar, o registro de inicialização aponta
/// para um executável que não existe mais: passa a apontar para esta cópia.
/// Se aponta para a pasta de dados com o nome antigo, passa para a atual.
fn refresh_startup(config_path: &std::path::Path) {
    let Some(cmd) = sonivitra_platform::autostart::command() else {
        return;
    };
    let old_exe = cmd.trim_start_matches('"').split('"').next().unwrap_or("");
    let old_dir = format!("\\{}\\config.toml", sonivitra_storage::OLD_DATA_DIR);
    if !std::path::Path::new(old_exe).exists() || cmd.contains(&old_dir) {
        let _ = sonivitra_platform::autostart::set(Some(&startup_command(config_path)));
    }
}

/// `--config` apontando para a pasta de dados com o nome antigo (o registro de
/// inicialização de versões antigas guarda esse caminho): usa a pasta atual,
/// onde a configuração está de fato.
fn current_data_path(path: PathBuf) -> PathBuf {
    let Some(dir) = path.parent() else {
        return path;
    };
    let old = dir
        .file_name()
        .is_some_and(|n| n.eq_ignore_ascii_case(sonivitra_storage::OLD_DATA_DIR));
    match (old, dir.parent()) {
        (true, Some(app)) if !path.exists() || app.join(sonivitra_storage::DATA_DIR).is_dir() => {
            sonivitra_storage::data_dir(app).join(path.file_name().unwrap_or_default())
        }
        _ => path,
    }
}

/// Player que os atalhos de música controlam: o atual do Windows; senão,
/// algum que esteja tocando; senão, qualquer um aberto.
fn media_target<'a>(
    sources: &'a HashMap<String, Source>,
    windows_current: Option<&str>,
) -> Option<&'a Source> {
    let open = || sources.values().filter(|s| s.present && !s.is_demo());
    windows_current
        .and_then(|k| sources.get(k))
        .filter(|s| s.present)
        .or_else(|| open().find(|s| s.state == sonivitra_media::PlaybackState::Playing))
        .or_else(|| open().next())
}

/// Música para o rodapé da central: a sessão atual do Windows; senão, uma
/// que esteja tocando; senão, qualquer uma com título.
fn now_track(
    sources: &HashMap<String, Source>,
    windows_current: Option<&str>,
) -> Option<settings::NowTrack> {
    let shown = |s: &&Source| s.present && !s.now.title.is_empty();
    let playing = |s: &Source| s.state == sonivitra_media::PlaybackState::Playing;
    let source = windows_current
        .and_then(|k| sources.get(k))
        .filter(shown)
        .or_else(|| sources.values().filter(shown).find(|s| playing(s)))
        .or_else(|| {
            let mut open: Vec<&Source> = sources.values().filter(shown).collect();
            open.sort_by_key(|s| s.app_id().to_lowercase());
            open.first().copied()
        })?;
    Some(settings::NowTrack {
        title: source.now.title.clone(),
        artist: source.now.artist.clone(),
        cover: source.now.cover.clone(),
        playing: playing(source),
    })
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

type WallpaperCache = std::cell::RefCell<
    Option<(
        Option<(std::path::PathBuf, std::time::SystemTime)>,
        Option<sonivitra_platform::appearance::Rgb>,
    )>,
>;

/// Cor marcante do papel de parede (ou a cor sólida da área de trabalho).
fn wallpaper_color(
    graphics: &Graphics,
    cache: &WallpaperCache,
) -> Option<sonivitra_platform::appearance::Rgb> {
    use sonivitra_platform::appearance::{desktop_color, wallpaper_file};
    let key = wallpaper_file().and_then(|p| {
        let t = std::fs::metadata(&p).and_then(|m| m.modified()).ok()?;
        Some((p, t))
    });
    if let Some((k, c)) = &*cache.borrow()
        && *k == key
        && key.is_some()
    {
        return *c;
    }
    let color = match &key {
        Some((p, _)) => std::fs::read(p)
            .ok()
            .and_then(|b| graphics.thumbnail_pixels(&b, 32).ok())
            .and_then(|px| Palette::dominant_color(&px)),
        None => Some(desktop_color()),
    };
    *cache.borrow_mut() = Some((key, color));
    color
}

/// Aplica uma simulação de preferências (lista separada por vírgulas).
fn preview_appearance(
    mut a: sonivitra_platform::appearance::Appearance,
    spec: &str,
) -> sonivitra_platform::appearance::Appearance {
    use sonivitra_platform::appearance::HighContrast;
    for item in spec.split(',').map(str::trim) {
        match item.split_once('=') {
            Some(("text", v)) => a.text_scale = v.parse().unwrap_or(1.0f32).clamp(1.0, 2.25),
            _ => match item {
                "contrast" => {
                    // Cores do tema "Noite" de alto contraste do Windows 11.
                    a.high_contrast = Some(HighContrast {
                        window: (0x20, 0x20, 0x20),
                        text: (0xFF, 0xFF, 0xFF),
                        highlight: (0x8E, 0xE3, 0xF0),
                        highlight_text: (0x26, 0x3B, 0x50),
                        gray_text: (0xA6, 0xA6, 0xA6),
                        hot: (0x75, 0xE9, 0xFC),
                        button: (0x20, 0x20, 0x20),
                    })
                }
                "still" => a.reduce_motion = true,
                "opaque" => a.transparency = false,
                "light" => a.dark = false,
                "dark" => a.dark = true,
                _ => eprintln!("--preview-appearance: \"{item}\" desconhecido"),
            },
        }
    }
    a
}

/// Deixa os widgets em execução iguais à configuração: cria os novos, remove
/// os excluídos e aplica o resto sem recriar janelas.
fn sync_widgets(
    widgets: &mut Vec<Instance>,
    config: &Config,
    graphics: &Graphics,
    sources: &mut HashMap<String, Source>,
    appearance: &sonivitra_platform::appearance::Appearance,
) -> windows::core::Result<()> {
    widgets.retain(|w| config.widgets.iter().any(|c| c.id == w.id));
    for c in &config.widgets {
        if let sonivitra_storage::Source::Fixed { app } = &c.source {
            sources
                .entry(app.to_lowercase())
                .or_insert_with(|| Source::new(app));
        }
        // Trocar entre área de trabalho, barra e ilha troca a janela.
        if let Some(i) = widgets.iter().position(|w| {
            w.id == c.id
                && (w.on_taskbar() != c.placement.on_taskbar()
                    || w.is_island() != c.placement.on_island())
        }) {
            widgets[i] = Instance::new(graphics, c, appearance)?;
            println!(
                "\"{}\" agora fica {}",
                c.name,
                if c.placement.on_taskbar() {
                    "na barra de tarefas"
                } else {
                    "na área de trabalho"
                }
            );
            continue;
        }
        match widgets.iter_mut().find(|w| w.id == c.id) {
            Some(w) => w.reconfigure(graphics, c)?,
            None => {
                println!("widget \"{}\" criado", c.name);
                widgets.push(Instance::new(graphics, c, appearance)?);
            }
        }
    }
    Ok(())
}

/// Busca a letra das faixas que algum widget mostra e entrega as respostas.
fn update_lyrics(
    fetcher: &mut Option<sonivitra_lyrics::Fetcher>,
    config: &Config,
    strings: &Strings,
    sources: &mut HashMap<String, Source>,
    widgets: &mut [Instance],
) {
    use sonivitra_lyrics::Error;
    let wanted = |key: &str| {
        widgets
            .iter()
            .any(|w| w.shows_lyrics() && w.source_key.as_deref() == Some(key))
    };
    let mut changed: Vec<String> = Vec::new();
    for (key, s) in sources.iter_mut() {
        if !wanted(key) || s.is_demo() {
            continue;
        }
        if !config.lyrics.enabled {
            let note = Some(strings.get("lyrics.off").to_string());
            if s.now.lyrics.is_some() || s.now.lyrics_note != note {
                s.now.lyrics = None;
                s.now.lyrics_note = note;
                s.now.lyrics_note_brief = false;
                s.lyrics_query = None;
                changed.push(key.clone());
            }
            continue;
        }
        // Tempos por palavra quando algum widget acende as sílabas.
        let prefer_words = config.widgets.iter().any(|w| {
            let l = w.lyrics();
            l.word_sync != "off" || l.line_words() != "off"
        });
        let q = s.lyrics_query().map(|q| sonivitra_lyrics::Query {
            prefer_words,
            only: sonivitra_lyrics::Provider::parse(&config.lyrics.source),
            ..q
        });
        let retry = s.lyrics_retry.is_some_and(|t| Instant::now() >= t);
        if q == s.lyrics_query && !retry {
            continue;
        }
        s.lyrics_query = q.clone();
        s.lyrics_retry = None;
        s.now.lyrics = None;
        s.now.lyrics_note = None;
        changed.push(key.clone());
        let Some(q) = q else { continue };
        let f = fetcher.get_or_insert_with(|| {
            sonivitra_lyrics::Fetcher::start(format!("Sonivitra v{}", env!("CARGO_PKG_VERSION")))
        });
        match f.get(&q) {
            Some(outcome) => apply_lyrics(s, outcome, strings),
            None => {
                s.now.lyrics_note = Some(strings.get("lyrics.searching").to_string());
                s.now.lyrics_note_brief = false;
            }
        }
    }
    if let Some(f) = fetcher {
        for (q, outcome) in f.take() {
            if matches!(&outcome, Err(Error::Unavailable(m)) if m == "substituído") {
                continue;
            }
            for (key, s) in sources.iter_mut() {
                if s.lyrics_query.as_ref() == Some(&q) {
                    match &outcome {
                        Ok(l) => println!(
                            "letra de \"{}\": {} linhas ({:?}) · {}",
                            q.title,
                            l.lines.len(),
                            l.sync,
                            l.provider
                        ),
                        Err(e) => println!(
                            "letra de \"{}\" ({} · {} · {} s): {e:?}",
                            q.title, q.artist, q.album, q.duration_s
                        ),
                    }
                    apply_lyrics(s, outcome.clone(), strings);
                    changed.push(key.clone());
                }
            }
        }
    }
    for w in widgets.iter_mut() {
        if w.source_key.as_ref().is_some_and(|k| changed.contains(k)) {
            w.invalidate();
        }
    }
}

fn apply_lyrics(s: &mut Source, outcome: sonivitra_lyrics::Outcome, strings: &Strings) {
    use sonivitra_lyrics::Error;
    let note = |k: &str| Some(strings.get(k).to_string());
    s.now.lyrics_note_brief = true;
    match outcome {
        Ok(l) if l.instrumental => {
            s.now.lyrics = None;
            s.now.lyrics_note = note("lyrics.instrumental");
        }
        Ok(l) => {
            s.now.lyrics_credit = l.credit.as_ref().map(|c| {
                (
                    strings.fmt("lyrics.credit_from", &[("provider", l.provider)]),
                    strings.fmt("lyrics.credit_by", &[("name", c.by.as_str())]),
                )
            });
            s.now.lyrics = Some(l);
            s.now.lyrics_note = None;
        }
        Err(Error::NotFound) => {
            s.now.lyrics = None;
            s.now.lyrics_note = note("lyrics.not_found");
        }
        Err(Error::RateLimited(secs)) => {
            s.now.lyrics_note = note("lyrics.unavailable");
            s.lyrics_retry = Some(Instant::now() + Duration::from_secs(secs.max(5)));
        }
        Err(Error::Unavailable(_)) => {
            s.now.lyrics_note = note("lyrics.unavailable");
            s.lyrics_retry = Some(Instant::now() + Duration::from_secs(30));
        }
    }
}

/// De quanto em quanto tempo os widgets da barra conferem se ela deslizou
/// ("ocultar automaticamente") ou ficou por cima deles.
/// Quanto uma tela cheia precisa durar para esconder ou pausar os widgets.
const FULLSCREEN_AFTER: Duration = Duration::from_millis(1500);
const BAR_TRACK: Duration = Duration::from_millis(50);

/// Distribui os widgets da barra pelos espaços livres, na ordem da configuração.
fn place_on_taskbar(
    widgets: &mut [Instance],
    graphics: &Graphics,
    bar: Option<&taskbar::Snapshot>,
) -> windows::core::Result<()> {
    let ready = bar.filter(|b| b.ready);
    let reqs: Vec<_> = widgets
        .iter()
        .filter_map(|w| w.taskbar_request(ready.map_or(1.0, |b| b.scale)))
        .collect();
    let placed = match ready {
        Some(b) => taskbar::place_overlays(&b.bar, &b.gaps, &reqs, (8.0 * b.scale).round() as i32),
        None => vec![taskbar::OverlayPlacement::Hidden; reqs.len()],
    };
    for (w, p) in widgets.iter_mut().filter(|w| w.on_taskbar()).zip(placed) {
        let what = match p {
            taskbar::OverlayPlacement::Full(r) => format!("{} px", r.right - r.left),
            taskbar::OverlayPlacement::Compact(r) => format!("compactado, {} px", r.right - r.left),
            taskbar::OverlayPlacement::Hidden if ready.is_none() => {
                "oculto (barra carregando)".into()
            }
            taskbar::OverlayPlacement::Hidden => "oculto (sem espaço)".into(),
        };
        println!("\"{}\" na barra: {what}", w.name);
        w.place_on_taskbar(graphics, p, bar)?;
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
