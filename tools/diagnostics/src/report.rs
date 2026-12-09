//! `sonivitra-diag report` — roda as verificações e grava um relatório em texto.
//!
//! Feito para validar outras versões do Windows: quem testa roda um comando e
//! envia o arquivo gerado (`sonivitra-relatorio-<build>.txt`, na pasta atual).
//!
//! Por padrão roda só verificações que não mudam nada de forma duradoura:
//! simulam `Win + D`, criam e removem uma área de trabalho virtual e abrem o
//! menu Iniciar por um instante. `--full` acrescenta reinício do Explorer, troca
//! temporária do papel de parede e abertura de três apps do Windows.
//!
//! Se o Spotify estiver aberto, mede o áudio dele por 5 s (deixe uma música tocando).

use std::io::Read;
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

use sonivitra_platform::{monitor, process};
use windows::Win32::System::Registry::{
    HKEY_LOCAL_MACHINE, RRF_RT_REG_DWORD, RRF_RT_REG_SZ, RegGetValueW,
};
use windows::core::{HSTRING, PCWSTR, w};

/// Cada etapa tem até este tempo para terminar.
const STEP_TIMEOUT: Duration = Duration::from_secs(120);

pub fn run(args: &[String]) -> windows::core::Result<()> {
    let full = args.iter().any(|a| a == "--full");
    let system = system_summary();
    let build = reg_string("CurrentBuild").unwrap_or_else(|| "desconhecido".into());
    let path = format!("sonivitra-relatorio-{build}.txt");

    let mut report = String::new();
    report.push_str("# Relatório do sonivitra-diag\n\n");
    report.push_str(&system);
    report.push_str(&format!(
        "\nmodo: {}\n",
        if full { "completo (--full)" } else { "padrão" }
    ));

    let mut steps: Vec<Vec<&str>> = vec![
        vec!["media"],
        vec!["taskbar", "--items"],
        vec![
            "taskbar",
            "overlay",
            "--check-visible",
            "--check-click",
            "--check-start",
        ],
        vec!["taskbar", "pair"],
        vec![
            "desktop",
            "owned",
            "--check-show-desktop",
            "--check-layering",
            "--check-virtual-desktop",
        ],
    ];
    if full {
        steps.push(vec![
            "taskbar",
            "overlay",
            "--check-crowd",
            "--check-explorer",
            "--check-autohide",
        ]);
        steps.push(vec![
            "desktop",
            "owned",
            "--check-explorer",
            "--check-wallpaper",
        ]);
    }
    let spotify = process::list_processes()
        .into_iter()
        .find(|p| p.exe.eq_ignore_ascii_case("Spotify.exe"))
        .map(|p| p.pid.to_string());
    if let Some(pid) = &spotify {
        steps.push(vec!["audio", pid.as_str(), "5"]);
    }

    let exe = std::env::current_exe()
        .map_err(|e| windows::core::Error::new(windows::core::HRESULT(-1), e.to_string()))?;
    let total = steps.len();
    for (i, step) in steps.iter().enumerate() {
        let line = step.join(" ");
        println!("[{}/{total}] {line}", i + 1);
        let (output, elapsed) = run_step(&exe, step);
        report.push_str(&format!(
            "\n## sonivitra-diag {line}  ({:.1} s)\n\n",
            elapsed.as_secs_f32()
        ));
        report.push_str(&output);
        if !output.ends_with('\n') {
            report.push('\n');
        }
    }
    if spotify.is_none() {
        report.push_str("\n(Spotify não estava aberto: captura de áudio não medida.)\n");
    }

    let failures = report.matches("REPROVADO").count();
    let passes = report.matches("APROVADO").count();
    report.push_str(&format!(
        "\n## Resumo\n\naprovado: {passes} · reprovado: {failures}\n"
    ));
    std::fs::write(&path, report.as_bytes())
        .map_err(|e| windows::core::Error::new(windows::core::HRESULT(-1), e.to_string()))?;
    println!("\naprovado: {passes} · reprovado: {failures}\nrelatório gravado em {path}");
    Ok(())
}

/// Roda `sonivitra-diag <args>` como processo filho e devolve a saída combinada.
fn run_step(exe: &std::path::Path, args: &[&str]) -> (String, Duration) {
    let t0 = Instant::now();
    let child = Command::new(exe)
        .args(args)
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn();
    let mut child = match child {
        Ok(c) => c,
        Err(e) => return (format!("não foi possível executar: {e}\n"), t0.elapsed()),
    };
    let mut stdout = child.stdout.take();
    let mut stderr = child.stderr.take();
    let out_reader = std::thread::spawn(move || {
        let mut s = String::new();
        if let Some(o) = stdout.as_mut() {
            let _ = o.read_to_string(&mut s);
        }
        s
    });
    let err_reader = std::thread::spawn(move || {
        let mut s = String::new();
        if let Some(e) = stderr.as_mut() {
            let _ = e.read_to_string(&mut s);
        }
        s
    });
    let mut timed_out = false;
    loop {
        if let Ok(Some(_)) = child.try_wait() {
            break;
        }
        if t0.elapsed() > STEP_TIMEOUT {
            let _ = child.kill();
            let _ = child.wait();
            timed_out = true;
            break;
        }
        std::thread::sleep(Duration::from_millis(100));
    }
    let mut text = out_reader.join().unwrap_or_default();
    let err = err_reader.join().unwrap_or_default();
    if !err.is_empty() {
        text.push_str("\n[stderr]\n");
        text.push_str(&err);
    }
    if timed_out {
        text.push_str(&format!(
            "\nTEMPO ESGOTADO ({} s) — etapa interrompida\n",
            STEP_TIMEOUT.as_secs()
        ));
    }
    (text, t0.elapsed())
}

fn system_summary() -> String {
    let name = reg_string("ProductName").unwrap_or_default();
    let display = reg_string("DisplayVersion").unwrap_or_default();
    let build = reg_string("CurrentBuild").unwrap_or_default();
    let ubr = reg_dword("UBR").map(|u| u.to_string()).unwrap_or_default();
    let arch = std::env::var("PROCESSOR_ARCHITEW6432")
        .or_else(|_| std::env::var("PROCESSOR_ARCHITECTURE"))
        .unwrap_or_default();
    let mut s = format!(
        "sistema: {name} {display} (build {build}.{ubr})\narquitetura: {arch} · binário: {}\nversão do diag: {}\n",
        std::env::consts::ARCH,
        env!("CARGO_PKG_VERSION"),
    );
    // O registro ainda diz "Windows 10" no nome do produto do Windows 11; o build decide.
    if build.parse::<u32>().is_ok_and(|b| b >= 22000) {
        s.push_str("(build ≥ 22000: Windows 11)\n");
    }
    for m in monitor::all() {
        s.push_str(&format!(
            "monitor {}: {}×{} px · {} DPI ({:.0}%){}\n",
            m.device,
            m.bounds.right - m.bounds.left,
            m.bounds.bottom - m.bounds.top,
            m.dpi,
            m.scale() * 100.0,
            if m.primary { " · principal" } else { "" }
        ));
    }
    s
}

const VERSION_KEY: PCWSTR = w!("SOFTWARE\\Microsoft\\Windows NT\\CurrentVersion");

fn reg_string(value: &str) -> Option<String> {
    let name = HSTRING::from(value);
    let mut buf = [0u16; 256];
    let mut size = (buf.len() * 2) as u32;
    let ok = unsafe {
        RegGetValueW(
            HKEY_LOCAL_MACHINE,
            VERSION_KEY,
            &name,
            RRF_RT_REG_SZ,
            None,
            Some(buf.as_mut_ptr().cast()),
            Some(&mut size),
        )
    };
    if ok.is_err() {
        return None;
    }
    let len = (size as usize / 2).saturating_sub(1);
    Some(String::from_utf16_lossy(&buf[..len]))
}

fn reg_dword(value: &str) -> Option<u32> {
    let name = HSTRING::from(value);
    let mut v = 0u32;
    let mut size = 4u32;
    let ok = unsafe {
        RegGetValueW(
            HKEY_LOCAL_MACHINE,
            VERSION_KEY,
            &name,
            RRF_RT_REG_DWORD,
            None,
            Some((&mut v as *mut u32).cast()),
            Some(&mut size),
        )
    };
    ok.is_ok().then_some(v)
}
