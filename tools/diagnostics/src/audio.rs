//! `sonivitra-diag audio <pid> [segundos]` — nível do áudio de um processo.
//!
//! Mostra RMS e pico a cada 250 ms usando a captura por processo.
//! Validação: com dois players abertos e só um tocando, o outro deve ficar em silêncio.

use std::time::{Duration, Instant};

pub fn run(args: &[String]) {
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
