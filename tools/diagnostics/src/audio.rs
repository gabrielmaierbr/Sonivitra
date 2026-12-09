//! `sonivitra-diag audio <pid> [segundos] [--bars]` — nível do áudio de um processo.
//!
//! Mostra RMS e pico a cada 250 ms usando a captura por processo.
//! Com `--bars`, mostra o espectro (16 barras) em vez do nível.
//! Com `--switch <pid2>`, usa a captura contínua: A → B → A, 3 s cada, conferindo
//! início, parada e troca de processo.
//! Validação: com dois players abertos e só um tocando, o outro deve ficar em silêncio.

use std::time::{Duration, Instant};

pub fn run(args: &[String]) {
    if let Some(i) = args.iter().position(|a| a == "--switch") {
        return run_switch(args.first(), args.get(i + 1));
    }
    if args.iter().any(|a| a == "--bars") {
        let rest: Vec<String> = args.iter().filter(|a| *a != "--bars").cloned().collect();
        return run_bars(&rest);
    }
    let mut args = args.iter();
    let Some(pid) = args.next().and_then(|s| s.parse::<u32>().ok()) else {
        eprintln!("uso: sonivitra-diag audio <pid> [segundos]");
        std::process::exit(2);
    };
    let secs: u64 = args.next().and_then(|s| s.parse().ok()).unwrap_or(5);

    let mut acc_sq = 0.0f64;
    let mut acc_n = 0usize;
    let mut peak = 0.0f32;
    let mut last = Instant::now();
    let mut total_frames = 0usize;
    let mut audible_windows = 0u32;
    let mut windows_count = 0u32;

    let res = sonivitra_audio::capture_process(pid, Duration::from_secs(secs), |b| {
        for &s in b.samples {
            acc_sq += (s as f64) * (s as f64);
            peak = peak.max(s.abs());
        }
        acc_n += b.samples.len();
        total_frames += b.samples.len() / 2;
        if last.elapsed() >= Duration::from_millis(250) {
            let rms = if acc_n > 0 {
                (acc_sq / acc_n as f64).sqrt()
            } else {
                0.0
            };
            let db = if rms > 0.0 {
                20.0 * rms.log10()
            } else {
                -120.0
            };
            let bar = "#".repeat(((db + 60.0).max(0.0) / 2.0) as usize);
            println!("RMS {:>7.1} dBFS · pico {:.3} |{}", db, peak, bar);
            windows_count += 1;
            if db > -50.0 {
                audible_windows += 1;
            }
            acc_sq = 0.0;
            acc_n = 0;
            peak = 0.0;
            last = Instant::now();
        }
    });
    match res {
        Ok(()) => println!(
            "OK · PID {pid} · {total_frames} quadros recebidos · {audible_windows}/{windows_count} janelas audíveis (> -50 dBFS)"
        ),
        Err(e) => {
            eprintln!("ERRO na captura do PID {pid}: {e}");
            std::process::exit(1);
        }
    }
}

/// Espectro no terminal: 16 barras, atualizado a cada 250 ms.
fn run_bars(args: &[String]) {
    use sonivitra_spectrum::{Analyzer, Config};
    let Some(pid) = args.first().and_then(|s| s.parse::<u32>().ok()) else {
        eprintln!("uso: sonivitra-diag audio <pid> [segundos] --bars");
        std::process::exit(2);
    };
    let secs: u64 = args.get(1).and_then(|s| s.parse().ok()).unwrap_or(5);
    let mut analyzer = Analyzer::new(
        sonivitra_audio::SAMPLE_RATE,
        Config {
            bands: 16,
            ..Config::default()
        },
    );
    const LEVELS: [char; 9] = [' ', '▁', '▂', '▃', '▄', '▅', '▆', '▇', '█'];
    let mut last = Instant::now();
    let mut frame = Instant::now();
    let res = sonivitra_audio::capture_process(pid, Duration::from_secs(secs), |b| {
        if b.samples.is_empty() {
            analyzer.push_silence();
        } else {
            analyzer.push(b.samples, sonivitra_audio::CHANNELS as usize);
        }
        analyzer.update(frame.elapsed().as_secs_f32());
        frame = Instant::now();
        if last.elapsed() >= Duration::from_millis(250) {
            let bars: String = analyzer
                .levels()
                .iter()
                .map(|&v| LEVELS[(v * 8.0).round() as usize])
                .collect();
            println!("|{bars}|");
            last = Instant::now();
        }
    });
    if let Err(e) = res {
        eprintln!("ERRO na captura do PID {pid}: {e}");
        std::process::exit(1);
    }
}

/// Captura contínua trocando de processo: A → B → A.
fn run_switch(a: Option<&String>, b: Option<&String>) {
    use std::sync::Arc;
    use std::sync::atomic::{AtomicU64, Ordering};
    let (Some(a), Some(b)) = (
        a.and_then(|s| s.parse::<u32>().ok()),
        b.and_then(|s| s.parse::<u32>().ok()),
    ) else {
        eprintln!("uso: sonivitra-diag audio <pid> --switch <pid2>");
        std::process::exit(2);
    };
    let mut ok = true;
    for (phase, pid) in [a, b, a].into_iter().enumerate() {
        // Soma dos quadrados (f64 em bits) e contagem, atualizados pela thread de captura.
        let sum = Arc::new(AtomicU64::new(0));
        let count = Arc::new(AtomicU64::new(0));
        let (s2, c2) = (sum.clone(), count.clone());
        let t0 = Instant::now();
        let capture = sonivitra_audio::Capture::start(pid, move |block| {
            let add: f64 = block.samples.iter().map(|&x| (x as f64) * (x as f64)).sum();
            let prev = f64::from_bits(s2.load(Ordering::Relaxed));
            s2.store((prev + add).to_bits(), Ordering::Relaxed);
            c2.fetch_add(block.samples.len() as u64, Ordering::Relaxed);
        });
        let capture = match capture {
            Ok(c) => c,
            Err(e) => {
                println!("fase {}: PID {pid} falhou ao iniciar: {e}", phase + 1);
                ok = false;
                continue;
            }
        };
        let started = t0.elapsed();
        std::thread::sleep(Duration::from_secs(3));
        let running = capture.is_running();
        let t1 = Instant::now();
        let result = capture.stop();
        let stopped = t1.elapsed();
        let n = count.load(Ordering::Relaxed);
        let rms = if n > 0 {
            (f64::from_bits(sum.load(Ordering::Relaxed)) / n as f64).sqrt()
        } else {
            0.0
        };
        let db = if rms > 0.0 {
            20.0 * rms.log10()
        } else {
            -120.0
        };
        println!(
            "fase {}: PID {pid} · iniciou em {} ms · rodando = {} · {:.1} dBFS · parou em {} ms · {}",
            phase + 1,
            started.as_millis(),
            if running { "sim" } else { "não" },
            db,
            stopped.as_millis(),
            match &result {
                Ok(()) => "sem erro".to_string(),
                Err(e) => format!("erro: {e}"),
            }
        );
        ok &= running && result.is_ok() && stopped < Duration::from_millis(500);
    }
    println!(
        "
  Captura contínua (início, parada, troca)  {}",
        if ok { "APROVADO" } else { "REPROVADO" }
    );
}
