//! `sonivitra-diag media` — sessões de mídia do Windows e o processo de cada uma.
//!
//! - `media [segundos]` lista as sessões a cada segundo (padrão: uma leitura).
//! - `media <play|pause|next|prev> <app_id>` envia um comando à sessão.
//! - `media watch [segundos]` mostra os eventos (sessão, faixa, capa, estado) conforme acontecem.

use sonivitra_media::{Control, MediaSessions};
use sonivitra_platform::process::{list_processes, roots_for_aumid};

pub fn run(args: &[String]) -> windows::core::Result<()> {
    if args.first().map(String::as_str) == Some("watch") {
        let secs = args.get(1).and_then(|s| s.parse().ok()).unwrap_or(20);
        return watch(secs);
    }
    let media = MediaSessions::new()?;
    let action = match args.first().map(String::as_str) {
        Some("play") => Some(Control::Play),
        Some("pause") => Some(Control::Pause),
        Some("next") => Some(Control::Next),
        Some("prev") => Some(Control::Previous),
        _ => None,
    };
    if let Some(action) = action {
        let app = args.get(1).map(String::as_str).unwrap_or("");
        let ok = media.control(app, action)?;
        println!(
            "{action:?} → {app}: {}",
            if ok { "aceito" } else { "recusado/sem sessão" }
        );
        return Ok(());
    }
    let rounds: u32 = args.first().and_then(|s| s.parse().ok()).unwrap_or(1);
    for i in 0..rounds {
        if i > 0 {
            std::thread::sleep(std::time::Duration::from_secs(1));
            println!("------------------------------------------------------------");
        }
        let procs = list_processes();
        let sessions = media.snapshot()?;
        if sessions.is_empty() {
            println!("Nenhuma sessão de mídia ativa.");
        }
        for s in sessions {
            println!(
                "{} [{:?}]{}\n  \"{}\" — {} · {}\n  posição {} / {} · capa: {}",
                s.app_id,
                s.state,
                if s.is_current {
                    " (atual do Windows)"
                } else {
                    ""
                },
                s.title,
                s.artist,
                s.album,
                fmt_ms(s.position_ms),
                fmt_ms(s.duration_ms),
                if s.has_thumbnail { "sim" } else { "não" },
            );
            let roots = roots_for_aumid(&s.app_id, &procs);
            match roots.len() {
                0 => println!("  processo: NÃO ASSOCIADO (captura por processo indisponível)"),
                1 => println!(
                    "  processo: PID {} {} ({:?})",
                    roots[0].0.pid, roots[0].0.exe, roots[0].1
                ),
                _ => {
                    println!(
                        "  processo: AMBÍGUO — {} raízes — o usuário precisa escolher",
                        roots.len()
                    );
                    for (p, k) in &roots {
                        println!("    PID {} {} ({:?})", p.pid, p.exe, k);
                    }
                }
            }
        }
    }
    Ok(())
}

fn fmt_ms(ms: i64) -> String {
    format!("{}:{:02}", ms / 60_000, (ms / 1000) % 60)
}

fn watch(secs: u64) -> windows::core::Result<()> {
    use sonivitra_media::{MediaEvent, MediaWatcher};
    use std::time::{Duration, Instant};
    let t0 = Instant::now();
    let watcher = MediaWatcher::start()?;
    let end = t0 + Duration::from_secs(secs);
    while Instant::now() < end {
        let Some(event) = watcher.next_timeout(Duration::from_millis(200)) else {
            continue;
        };
        let t = t0.elapsed().as_secs_f32();
        match event {
            MediaEvent::Added(s) => println!("[{t:6.2}s] + sessão {} ({:?})", s.app_id, s.state),
            MediaEvent::Removed { app_id } => println!("[{t:6.2}s] - sessão {app_id}"),
            MediaEvent::Track { session, thumbnail } => println!(
                "[{t:6.2}s] faixa {}: \"{}\" — {} · capa {}",
                session.app_id,
                session.title,
                session.artist,
                match &thumbnail {
                    Some(b) => format!("{} bytes ({})", b.len(), image_kind(b)),
                    None => "ausente".into(),
                }
            ),
            MediaEvent::State {
                app_id,
                state,
                controls,
                position_ms,
            } => {
                println!(
                    "[{t:6.2}s] estado {app_id}: {state:?} em {:.1} s · comandos {controls:?}",
                    position_ms as f32 / 1000.0
                )
            }
            MediaEvent::Position {
                app_id,
                position_ms,
            } => println!(
                "[{t:6.2}s] posição {app_id}: pulou para {:.1} s",
                position_ms as f32 / 1000.0
            ),
            MediaEvent::Current(id) => println!(
                "[{t:6.2}s] sessão atual do Windows: {}",
                id.as_deref().unwrap_or("nenhuma")
            ),
        }
    }
    Ok(())
}

fn image_kind(bytes: &[u8]) -> &'static str {
    match bytes {
        [0x89, b'P', b'N', b'G', ..] => "PNG",
        [0xFF, 0xD8, ..] => "JPEG",
        _ => "formato desconhecido",
    }
}
