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
//! `--demo-paused` deixa ela pausada e `--demo-no-lyrics`, sem letra
//! (`--demo-line-lyrics`, com tempo só por linha).

// Sem janela de console na versão final (as mensagens continuam indo para a
// saída padrão quando ela é redirecionada).
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod app_icons;
mod clicks;
mod demo;
mod extras;
mod host;
mod hotkeys;
mod i18n;
mod instance;
mod modules;
mod packs;
mod select;
mod sessions;
mod settings;
mod source;
mod tray;
mod updater;
mod wallpaper;

use std::collections::HashMap;
use std::path::PathBuf;
use std::time::{Duration, Instant};

use i18n::{Lang, Strings};
use instance::{Instance, MouseOutcome};
use sessions::{known_apps, media_target, pick_sources, update_lyrics};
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
    let quit_at = value("--seconds")
        .and_then(|s| s.parse().ok())
        .map(|s| Instant::now() + Duration::from_secs(s));

    // Depois de uma atualização, a cópia nova espera a anterior fechar.
    if let Some(pid) = value("--after-update").and_then(|p| p.parse().ok()) {
        updater::wait_for(pid);
    }
    // Sem `--config`, ou com o de antes (ao lado do executável), vale a pasta
    // dos dados do usuário.
    let own = value("--config")
        .map(PathBuf::from)
        .filter(|p| !sonivitra_storage::home::is_beside(p));
    let config_path = match own {
        Some(p) => p,
        None => {
            // Uma versão antiga ainda aberta está usando os dados: mostra ela
            // em vez de copiar no meio do uso.
            if let Some(old) = sonivitra_storage::home::pending()
                && tray::signal_running(&instance_key(&old))
            {
                println!("uma versão anterior do Sonivitra está aberta; mostrando a central");
                return Ok(());
            }
            match sonivitra_storage::home::prepare() {
                Ok(Some(old)) => println!("dados copiados de {}", old.display()),
                Ok(None) => {}
                Err(e) => eprintln!("dados continuam ao lado do programa: {e}"),
            }
            sonivitra_storage::default_path()
        }
    };
    sonivitra_storage::set_config_path(&config_path);
    let config_key = instance_key(&config_path);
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
    let read_appearance = || {
        let mut a = sonivitra_platform::appearance::read();
        a.wallpaper = wallpaper::of(None);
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
        let (mut lyrics, duration) = demo::lyrics(strings.get("demo.lyrics"));
        if args.iter().any(|a| a == "--demo-line-lyrics") {
            lyrics.lines.iter_mut().for_each(|l| l.words.clear());
        }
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
            app_icon: graphics.image(demo::APP_ICON).ok(),
            palette,
            // `--demo-no-lyrics`: como uma música sem letra.
            lyrics: (!args.iter().any(|a| a == "--demo-no-lyrics"))
                .then(|| std::sync::Arc::new(lyrics)),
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
    let mut bars: Vec<taskbar::Snapshot> = Vec::new();
    let mut last_bar_track = Instant::now();
    let mut last_paper = Instant::now();
    let mut last = Instant::now();
    let mut last_capture_check = Instant::now();
    let mut stats_since = Instant::now();
    let mut updater = updater::Updater::new();
    // Cor do papel de parede; com `--preview-appearance wallpaper=…`, a dada.
    let fixed_wallpaper = preview.as_ref().is_some_and(|p| p.contains("wallpaper="));
    let mut papers = wallpaper::Watcher::new();
    // Dicionários de romanização baixados à parte.
    let mut packs = packs::Packs::new();
    let mut restart = false;
    let mut hotkeys = hotkeys::Registry::default();
    // Atalho "mostrar e esconder": todos os widgets escondidos.
    let mut all_hidden = false;

    let mut extras = extras::Extras::default();
    let mut app_icons = app_icons::AppIcons::default();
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
                        s.show_updates();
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
                    papers.refresh();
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
                        .filter(|w| w.placement.is_widget())
                        .any(|w| w.placement.click_through);
                    for w in &mut config.widgets {
                        if w.placement.is_widget() {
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
                        w.global_hidden = all_hidden && !w.is_obs();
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
            if outcome.remind {
                let water = &config.extras.water;
                extras::remind(water, &tray, &strings, &mut widgets, &graphics);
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
            // O widget do lembrete foi removido: volta à notificação, para não
            // passar a um novo que herde o número dele.
            let wid = config.extras.water.widget;
            if wid != 0 && !config.widgets.iter().any(|w| w.id == wid) {
                config.extras.water.widget = 0;
            }
            match config.save(&config_path) {
                Ok(()) => println!("configuração salva"),
                Err(e) => eprintln!("não foi possível salvar a configuração: {e}"),
            }
            sync_widgets(&mut widgets, &config, &graphics, &mut sources, &appearance)?;
            for w in &mut widgets {
                w.global_hidden = all_hidden && !w.is_obs();
            }
            reselect = true;
            if let Some(s) = &mut settings {
                s.invalidate();
            }
        }

        // Papel de parede: só acompanhado enquanto alguém usa a cor dele.
        if !fixed_wallpaper {
            let uses = |w: &sonivitra_storage::WidgetConfig| {
                w.appearance.colors == "wallpaper"
                    || (w.placement.on_island() && w.island.color == "wallpaper")
            };
            papers.want(settings.is_some() || config.widgets.iter().any(uses));
            let changed = papers.take();
            if changed {
                appearance.wallpaper = wallpaper::of(None);
                if let Some(s) = &mut settings {
                    s.set_wallpaper(appearance.wallpaper);
                }
            }
            if changed || last_paper.elapsed() >= Duration::from_secs(1) {
                last_paper = Instant::now();
                for w in &mut widgets {
                    w.follow_wallpaper();
                }
            }
        }

        extras.step(&config.extras, &tray, &strings, &mut widgets, &graphics);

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
            bars.clear();
        }
        let mut relayout = config_changed;
        if let Some(watch) = &mut bar_watch {
            if changes.any() {
                watch.refresh();
            }
            let main = sonivitra_platform::monitor::by_device_or_primary(None).device;
            watch.set_every(
                widgets
                    .iter()
                    .any(|w| w.on_taskbar() && w.bar_monitor().is_some_and(|m| m != main)),
            );
            if let Some(new) = watch.take() {
                bars = new;
                relayout = true;
            }
        }
        if on_bar && relayout {
            place_on_taskbar(&mut widgets, &graphics, &bars)?;
        }
        let overflowing = widgets.iter().any(|w| w.overflows());
        let islands = widgets.iter().any(Instance::is_island);
        let through = widgets.iter().any(Instance::watches_mouse);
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
                    w.track_flyout(&graphics)?;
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
            let Some(i) = widgets.iter().position(|w| w.owns(hwnd)) else {
                continue;
            };
            let w = &mut widgets[i];
            let source = w
                .source_key
                .as_ref()
                .and_then(|k| sources.get(k))
                .unwrap_or(&nothing);
            match w.on_mouse_in(hwnd, event, source) {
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
                        .and_then(|s| {
                            let step = config
                                .widgets
                                .iter()
                                .find(|c| c.id == w.id)
                                .map_or(5.0, |c| c.placement.volume_step());
                            s.change_volume(notches * step / 100.0)
                        })
                    {
                        w.show_volume(level);
                    }
                }
                // Procurar a janela leva uns milissegundos: fora do laço.
                MouseOutcome::OpenPlayer => {
                    let (app, title) = (source.app_id().to_string(), source.now.title.clone());
                    std::thread::spawn(move || {
                        let found = sonivitra_platform::apps::activate(&app, &title);
                        println!("abrir {app}: {found:?}");
                    });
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
        let watch_apps = widgets.iter().any(Instance::watches_apps);
        let check_fullscreen =
            fullscreen_pause != FullscreenPause::Off || on_bar || islands || watch_apps || through;
        if check_fullscreen && last_fullscreen_check.elapsed() >= Duration::from_millis(500) {
            last_fullscreen_check = Instant::now();
            // Só vale a tela cheia que dura: algo que cobre a tela por um
            // instante não faz o widget da barra sumir e voltar, piscando.
            let seen = sonivitra_platform::fullscreen::occupied_monitor();
            // O mouse é do jogo assim que ele entra, sem esperar.
            for w in &mut widgets {
                let on = seen == Some(w.monitor());
                w.set_under_fullscreen(on);
            }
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
            // A ilha tem as opções dela: some ou fica (nunca pausa), com a
            // tela cheia e com uma janela maximizada.
            let maximized = if islands {
                sonivitra_platform::fullscreen::maximized_monitor()
            } else {
                None
            };
            // Aplicativos em que o widget ou a ilha some ou fica à vista.
            let app = if watch_apps {
                sonivitra_platform::apps::foreground()
            } else {
                None
            };
            for w in &mut widgets {
                w.set_foreground_app(app.as_deref());
            }
            for w in widgets.iter_mut().filter(|w| w.is_island()) {
                let m = Some(w.monitor());
                w.set_island_covered(occupied == m, maximized == m);
            }
            let mut changed = 0;
            // A janela para o OBS segue desenhando: é com o jogo em tela
            // cheia que ela é vista.
            for w in widgets.iter_mut().filter(|w| w.is_widget()) {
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
            w.wheel_volume = config
                .widgets
                .iter()
                .find(|c| c.id == w.id)
                .is_none_or(|c| c.placement.wheel_volume());
            w.lyrics_offset = config.lyrics.offset_ms as i64;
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
                .map(|c| config.lyrics_of(c))
                .unwrap_or_default();
            let word_sync = sonivitra_widgets::widget::WordSync::parse(&own.word_sync);
            let line_word_sync = sonivitra_widgets::widget::WordSync::parse(own.line_words());
            let gaps = sonivitra_widgets::widget::Gaps::parse(&own.gaps);
            let line_gaps = sonivitra_widgets::widget::Gaps::parse(own.line_gaps());
            if w.view.line_gaps.get() != line_gaps {
                w.view.line_gaps.set(line_gaps);
                w.invalidate();
            }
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
        app_icons.update(&graphics, &config, &mut sources, &mut widgets);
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
        // Barra: a largura adaptativa segue a música e a letra.
        let mut refit = false;
        for w in &mut widgets {
            if let Some(s) = w.source_key.as_ref().and_then(|k| sources.get(k)) {
                refit |= w.fit_taskbar(s);
            }
        }
        if refit {
            place_on_taskbar(&mut widgets, &graphics, &bars)?;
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

        // As animações andam na velocidade escolhida em cada widget.
        let mut next: Option<Instant> = None;
        for w in &mut widgets {
            let source = w
                .source_key
                .as_ref()
                .and_then(|k| sources.get(k))
                .unwrap_or(&nothing);
            if let Some(t) = w.step(&graphics, source, dt * w.anim_speed, now)? {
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
/// Se é esta cópia com a pasta de dados de antes, passa para a atual.
fn refresh_startup(config_path: &std::path::Path) {
    let Some(cmd) = sonivitra_platform::autostart::command() else {
        return;
    };
    let old_exe = cmd.trim_start_matches('"').split('"').next().unwrap_or("");
    let missing = !std::path::Path::new(old_exe).exists();
    let home = config_path == sonivitra_storage::default_path();
    let this = std::env::current_exe().is_ok_and(|e| e.as_os_str().eq_ignore_ascii_case(old_exe));
    let command = startup_command(config_path);
    if missing || (home && this && cmd != command) {
        let _ = sonivitra_platform::autostart::set(Some(&command));
    }
}

/// O que distingue esta execução de outra: a configuração que ela usa.
fn instance_key(config_path: &std::path::Path) -> String {
    std::path::absolute(config_path)
        .unwrap_or_else(|_| config_path.to_path_buf())
        .display()
        .to_string()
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
            Some(("bar", v)) => {
                let n = if v == "center" { 2 } else { 1 };
                taskbar::SIMULATED.store(n, std::sync::atomic::Ordering::Relaxed);
            }
            Some(("wallpaper", v)) => a.wallpaper = sonivitra_storage::parse_hex(v),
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
                    || w.is_island() != c.placement.on_island()
                    || w.is_obs() != c.placement.on_obs())
        }) {
            widgets[i] = Instance::new(graphics, c, appearance)?;
            println!(
                "\"{}\" agora fica {}",
                c.name,
                if c.placement.on_taskbar() {
                    "na barra de tarefas"
                } else if c.placement.on_obs() {
                    "numa janela para o OBS"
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

/// De quanto em quanto tempo os widgets da barra conferem se ela deslizou
/// ("ocultar automaticamente") ou ficou por cima deles.
/// Quanto uma tela cheia precisa durar para esconder ou pausar os widgets.
const FULLSCREEN_AFTER: Duration = Duration::from_millis(1500);
const BAR_TRACK: Duration = Duration::from_millis(50);

/// Distribui os widgets da barra pelos espaços livres da barra do monitor de
/// cada um, na ordem da configuração.
fn place_on_taskbar(
    widgets: &mut [Instance],
    graphics: &Graphics,
    bars: &[taskbar::Snapshot],
) -> windows::core::Result<()> {
    let hidden = (taskbar::OverlayPlacement::Hidden, (0, 0));
    let mut travels = Vec::new();
    // Quem fica em cada barra; sem barra nenhuma, todos escondidos.
    let bar_of = |w: &Instance| {
        let found = taskbar::on_monitor(bars, w.bar_monitor());
        found.map(|b| b.bar.hwnd.0 as isize)
    };
    let mut groups: Vec<Option<&taskbar::Snapshot>> = bars.iter().map(Some).collect();
    groups.push(None);
    for bar in groups {
        let key = bar.map(|b| b.bar.hwnd.0 as isize);
        let mut here: Vec<&mut Instance> = widgets
            .iter_mut()
            .filter(|w| w.on_taskbar() && bar_of(w) == key)
            .collect();
        let ready = bar.filter(|b| b.ready);
        let scale = ready.map_or(1.0, |b| b.scale);
        let reqs: Vec<_> = here
            .iter()
            .filter_map(|w| w.taskbar_request(scale))
            .collect();
        let placed = match ready {
            Some(b) => {
                let spacing = (8.0 * b.scale).round() as i32;
                taskbar::place_overlays(&b.bar, &b.gaps, b.apps, &reqs, spacing)
            }
            None => vec![hidden; reqs.len()],
        };
        for (w, (p, (lo, hi))) in here.iter_mut().zip(placed) {
            let what = match p {
                taskbar::OverlayPlacement::Full(r) => format!("{} px", r.right - r.left),
                taskbar::OverlayPlacement::Compact(r) => {
                    format!("compactado, {} px", r.right - r.left)
                }
                taskbar::OverlayPlacement::Hidden if ready.is_none() => {
                    "oculto (barra carregando)".into()
                }
                taskbar::OverlayPlacement::Hidden => "oculto (sem espaço)".into(),
            };
            println!("\"{}\" na barra: {what}", w.name);
            travels.push((w.id, (lo as f32 / scale, hi as f32 / scale)));
            w.place_on_taskbar(graphics, p, bar)?;
        }
    }
    instance::taskbar::set_travel(travels);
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
