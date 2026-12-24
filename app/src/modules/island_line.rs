//! Aparência da linha recolhida da ilha, igual na ilha e na prévia da
//! central.

use sonivitra_render::Color;
use sonivitra_widgets::palette::{Palette, Rgb};

/// O espectro da linha recolhida como a ilha pede (`accent` = cor de
/// destaque do Windows).
pub fn line_spectrum(
    c: &sonivitra_storage::Island,
    palette: &Palette,
    accent: Color,
) -> sonivitra_widgets::island::LineSpectrum {
    sonivitra_widgets::island::LineSpectrum {
        bars: c.spectrum_bars as usize,
        style: sonivitra_storage::ISLAND_SPECTRUM_STYLES
            .into_iter()
            .find(|s| *s == c.spectrum_style)
            .unwrap_or("pill"),
        color: match c.spectrum_color.as_str() {
            "text" => Some(palette.text),
            "accent" => Some(accent),
            _ => None,
        },
    }
}

/// Cores da linha recolhida: a "cor da ilha" (da faixa `track`, de destaque
/// do Windows, do papel de parede, do estilo ou preta) e as cores próprias da
/// linha. As do estilo são as que ela guardou ao aplicá-lo ou, sem elas,
/// `custom`, as escolhidas no widget; sem a que a ilha pede, valem as da
/// faixa.
pub fn line_palette(
    cfg: &sonivitra_storage::Island,
    track: Option<Palette>,
    accent: Rgb,
    wallpaper: Option<Rgb>,
    custom: &sonivitra_storage::ElementColors,
) -> Palette {
    let own = if cfg.own.is_empty() {
        sonivitra_storage::LineColors::of(custom)
    } else {
        cfg.own.clone()
    };
    let pick = |v: &str| sonivitra_storage::parse_hex(v).map(|(r, g, b)| Color::rgba(r, g, b, 1.0));
    let mut palette = match cfg.color.as_str() {
        "accent" => Palette::from_color(accent),
        "wallpaper" => Some(Palette::from_wallpaper(wallpaper)),
        _ => track,
    }
    .unwrap_or_else(Palette::brand);
    palette = match (cfg.color.as_str(), wallpaper) {
        ("accent", _) => palette.with_island_fill(accent),
        ("wallpaper", Some(w)) => palette.with_island_fill(w),
        ("black", _) => palette.with_island_black(true),
        _ => palette,
    };
    if cfg.color == "style"
        && let Some(c) = pick(&own.background)
    {
        palette.background = c;
        // Sem cor de texto escolhida, a que se lê sobre o fundo.
        let ink = pick(&own.text).unwrap_or_else(|| {
            if 0.2126 * c.r + 0.7152 * c.g + 0.0722 * c.b > 0.5 {
                Color::rgba(0x1B, 0x1B, 0x1F, 1.0)
            } else {
                Color::WHITE
            }
        });
        palette.text = ink;
        palette.secondary = ink.with_alpha(0.7);
        palette.lyrics = ink;
        palette.lyrics_dim = ink.with_alpha(0.6);
    }
    if cfg.spectrum_color == "style"
        && let Some(c) = pick(&own.spectrum)
    {
        // O anel em volta da capa também.
        palette.bar_low = c;
        palette.bar_high = c;
    }
    palette.background = palette.background.with_alpha(1.0);
    if let Some(c) = pick(&cfg.text_color) {
        palette.text = c;
        palette.secondary = c.with_alpha(0.7);
        palette.lyrics = c;
        palette.lyrics_dim = c.with_alpha(0.6);
    }
    if let Some(c) = pick(&cfg.highlight_color) {
        palette.highlight = Some(c);
    }
    // As do widget aberto não passam para a linha.
    palette.no_lyrics = pick(&cfg.no_lyrics_color);
    palette.gap = pick(&cfg.gap_color);
    palette.plain = pick(&cfg.plain_color);
    palette
}
