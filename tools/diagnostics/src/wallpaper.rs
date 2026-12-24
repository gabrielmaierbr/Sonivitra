//! Papel de parede de cada monitor: de onde a cor é tirada e qual ela é.

use std::path::PathBuf;

use sonivitra_platform::wallpaper::{self, Source};
use sonivitra_widgets::palette::Palette;

type Pixels = Vec<(u8, u8, u8)>;

fn pixels(source: &Source) -> Option<Pixels> {
    match source {
        Source::Image(p, _) => sonivitra_render::thumbnail_pixels(&std::fs::read(p).ok()?, 64).ok(),
        Source::Video(p, _) => wallpaper::thumbnail(p),
        Source::Window(h, area) => wallpaper::window_pixels(*h, *area),
        Source::Color(c) => Some(vec![*c]),
    }
}

fn hex(c: Option<(u8, u8, u8)>) -> String {
    c.map_or("cinza".into(), |(r, g, b)| {
        format!("#{r:02X}{g:02X}{b:02X}")
    })
}

pub fn run(args: &[String]) {
    // Imagens dadas: só a cor de cada uma (a de antes e a de agora).
    for file in args {
        let p = pixels(&Source::file(PathBuf::from(file))).unwrap_or_default();
        let (old, new) = (Palette::dominant_color(&p), Palette::wallpaper_color(&p));
        println!("{} {} {file}", hex(old), hex(new));
    }
    if !args.is_empty() {
        return;
    }
    for (h, r) in wallpaper::live_windows() {
        let color = match wallpaper::window_pixels(h, r) {
            Some(p) => hex(Palette::wallpaper_color(&p)),
            None => "não deu para ver".into(),
        };
        println!(
            "janela atrás dos ícones: {color} {},{} {}×{}",
            r.left,
            r.top,
            r.right - r.left,
            r.bottom - r.top
        );
    }
    let start = std::time::Instant::now();
    let found = wallpaper::read();
    println!("lido em {} ms", start.elapsed().as_millis());
    for w in found {
        println!(
            "{}{}",
            w.device,
            if w.primary { " (principal)" } else { "" }
        );
        for s in &w.sources {
            let start = std::time::Instant::now();
            let color = match pixels(s) {
                Some(p) => hex(Palette::wallpaper_color(&p)),
                None => "não deu para ver".into(),
            };
            println!("  {color:<16} {:>4} ms  {s:?}", start.elapsed().as_millis());
        }
        println!("  escolhida pelo usuário: {:?}", w.chosen);
        println!("  declarada pelo autor:   {:?}", w.declared);
    }
}
