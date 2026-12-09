//! `sonivitra-diag taskbar` — posição, estado, itens e espaços livres da barra de tarefas.
//!
//! - `taskbar [--items]` descreve a barra
//! - `taskbar overlay [...]` widget sobreposto ao espaço livre (ver [`overlay`])
//! - `taskbar pair [...]` vários widgets dividindo a barra (ver [`pair`])

mod overlay;
mod pair;

use sonivitra_platform::monitor;
use sonivitra_platform::taskbar::{self, Taskbar};

pub fn run(args: &[String]) -> windows::core::Result<()> {
    if args.first().map(String::as_str) == Some("overlay") {
        return overlay::run(&args[1..]);
    }
    if args.first().map(String::as_str) == Some("pair") {
        return pair::run(&args[1..]);
    }
    let verbose = args.iter().any(|a| a == "--items");
    let bar = taskbar::primary()?;
    print_summary(&bar)?;
    let items = taskbar::items(&bar)?;
    if verbose {
        println!("\nitens ({}):", items.len());
        for i in &items {
            println!(
                "  x {:>5}..{:<5} y {:>4}..{:<4} {:<28} {:<36} {}",
                i.rect.left,
                i.rect.right,
                i.rect.top,
                i.rect.bottom,
                trunc(&i.class, 28),
                trunc(&i.automation_id, 36),
                trunc(&i.name, 60)
            );
        }
    }
    let m = monitor::by_device_or_primary(None);
    println!("\nespaços livres (margem de 4 DIP):");
    for g in taskbar::free_gaps(&bar, &items, m.px(4.0)) {
        println!(
            "  x {:>5}..{:<5} {:>5} px = {:>4.0} DIP",
            g.start,
            g.end,
            g.len(),
            g.len() as f32 / m.scale()
        );
    }
    Ok(())
}

pub fn print_summary(bar: &Taskbar) -> windows::core::Result<()> {
    let m = monitor::by_device_or_primary(None);
    let r = bar.rect;
    println!(
        "barra: {:?} · rect=({},{})-({},{}) · altura {} px = {:.0} DIP · ocultar automaticamente = {}",
        bar.edge,
        r.left,
        r.top,
        r.right,
        r.bottom,
        r.bottom - r.top,
        (r.bottom - r.top) as f32 / m.scale(),
        if bar.auto_hide { "sim" } else { "não" }
    );
    Ok(())
}

fn trunc(s: &str, n: usize) -> String {
    if s.chars().count() <= n {
        s.to_string()
    } else {
        s.chars().take(n - 1).collect::<String>() + "…"
    }
}
