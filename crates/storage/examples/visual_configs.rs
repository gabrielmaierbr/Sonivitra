//! Gera as configurações usadas na verificação visual (`scripts/visual-check`):
//! todos os presets, os estilos de botão, espectro e progresso, cada efeito
//! de letra, os modos da ilha e a barra.
//!
//! `cargo run --release -p sonivitra-storage --example visual_configs -- <pasta>`

use std::path::Path;

use sonivitra_storage::design::{BUTTON_STYLES, PRESETS, PROGRESS_STYLES, SPECTRUM_STYLES};
use sonivitra_storage::{Config, Design, LYRICS_GAPS, Source, WidgetConfig};

/// Base de todos os cenários: sem procura de atualizações, letras ligadas.
fn base() -> Config {
    let mut c = Config::default();
    c.updates.check = "off".into();
    c.lyrics.enabled = true;
    c
}

/// Widget da área de trabalho, por cima das janelas, no ponto `at` (DIP).
fn desktop(id: u32, name: &str, design: Design, at: [f32; 2]) -> WidgetConfig {
    let mut w = WidgetConfig::new(id, name, "");
    w.source = Source::General;
    w.design = design;
    w.placement.anchor = "top-left".into();
    w.placement.offset = at;
    w.placement.on_top = true;
    w
}

fn island(mode: &str, open: bool, position: &str) -> WidgetConfig {
    let mut w = WidgetConfig::new(1, "Ilha", "");
    w.source = Source::General;
    w.placement.surface = "island".into();
    w.design = Design::island();
    w.appearance.controls = "inline".into();
    let i = &mut w.island;
    i.mode = mode.into();
    i.position = position.into();
    i.sanitize();
    i.open = if open { "always" } else { "hover" }.into();
    i.cover = true;
    i.spectrum = true;
    i.line_text = true;
    if mode == "bubble" {
        i.bubble_dock = "free".into();
        i.bubble_pos = if open { [700.0, 420.0] } else { [120.0, 700.0] };
    }
    w
}

fn save(dir: &Path, name: &str, c: &Config) {
    let path = dir.join(name).join("config.toml");
    c.save(&path).expect("gravar");
    println!("{}", path.display());
}

fn main() {
    let dir = std::env::args().nth(1).expect("pasta de saída");
    let dir = Path::new(&dir);

    // Presets: uma grade de 4 colunas.
    let mut c = base();
    for (i, name) in PRESETS.iter().enumerate() {
        let at = [40.0 + (i % 4) as f32 * 490.0, 90.0 + (i / 4) as f32 * 340.0];
        let w = desktop(0, name, Design::preset(name).unwrap_or_default(), at);
        c.add(w).expect("widget");
    }
    save(dir, "presets", &c);

    // Estilos de botão, espectro e barra de progresso: um widget por linha
    // das listas, oito por cenário.
    for (part, chunk) in SPECTRUM_STYLES.chunks(8).enumerate() {
        let mut c = base();
        for (j, sp) in chunk.iter().enumerate() {
            let i = part * 8 + j;
            let mut d = Design::preset("player").unwrap_or_default();
            d.buttons.style = BUTTON_STYLES[i % BUTTON_STYLES.len()].into();
            d.progress.style = PROGRESS_STYLES[i % PROGRESS_STYLES.len()].into();
            d.progress.visible = true;
            d.spectrum.style = sp.to_string();
            d.spectrum.visible = true;
            let at = [40.0 + (j % 2) as f32 * 720.0, 40.0 + (j / 2) as f32 * 250.0];
            let mut w = desktop(0, sp, d, at);
            w.appearance.controls = "inline".into();
            c.add(w).expect("widget");
        }
        let name = if part == 0 {
            "styles".to_string()
        } else {
            format!("styles-{}", part + 1)
        };
        save(dir, &name, &c);
    }

    // Trechos sem canto: um widget de letra por modo, oito por cenário
    // (aparecem com `--demo-at 32000`, depois da última linha).
    for (part, chunk) in LYRICS_GAPS.chunks(8).enumerate() {
        let mut c = base();
        for (j, mode) in chunk.iter().enumerate() {
            let at = [40.0 + (j % 4) as f32 * 470.0, 60.0 + (j / 4) as f32 * 360.0];
            let mut w = desktop(0, mode, Design::preset("lyrics").unwrap_or_default(), at);
            w.lyrics_mut().gaps = mode.to_string();
            c.add(w).expect("widget");
        }
        save(dir, &format!("gaps-{}", part + 1), &c);
    }

    // Efeitos de letra: um cenário por efeito (os nomes seguem os da
    // referência).
    for (i, fx) in ["off", "on", "fade", "glow", "marker", "underline"]
        .iter()
        .enumerate()
    {
        let mut c = base();
        let at = [
            40.0 + (i % 3) as f32 * 520.0,
            120.0 + (i / 3) as f32 * 330.0,
        ];
        let design = Design::preset("lyrics").unwrap_or_default();
        let mut w = desktop(0, fx, design, at);
        w.lyrics_mut().word_sync = fx.to_string();
        c.add(w).expect("widget");
        save(dir, &format!("lyrics-{fx}"), &c);
    }

    // Ilha: linha, notch e bolha, recolhida e aberta, cada uma num lugar.
    for (mode, open, position) in [
        ("line", false, "bottom_left"),
        ("line", true, "bottom"),
        ("notch", false, "bottom_right"),
        ("notch", true, "right"),
        ("bubble", false, "bottom"),
        ("bubble", true, "bottom"),
    ] {
        let mut c = base();
        let mut w = island(mode, open, position);
        w.lyrics_mut().word_sync = "glow".into();
        c.add(w).expect("ilha");
        let state = if open { "open" } else { "closed" };
        save(dir, &format!("island-{mode}-{state}"), &c);
    }

    // Central: dois widgets (sem ficar por cima dela) e a ilha.
    let mut c = base();
    for (i, name) in ["fluent", "lyrics"].iter().enumerate() {
        let mut w = desktop(
            0,
            name,
            Design::preset(name).unwrap_or_default(),
            [60.0, 60.0 + i as f32 * 300.0],
        );
        w.placement.on_top = false;
        w.hidden = true;
        c.add(w).expect("widget");
    }
    c.add(island("line", false, "bottom")).expect("ilha");
    save(dir, "settings", &c);

    // Barra de tarefas, com a letra.
    let mut c = base();
    let mut w = WidgetConfig::new(0, "Barra", "");
    w.source = Source::General;
    w.placement.surface = "taskbar".into();
    w.placement.taskbar_lyrics = true;
    c.add(w).expect("barra");
    save(dir, "taskbar", &c);
}
