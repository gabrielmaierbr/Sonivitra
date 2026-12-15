//! Aparência da linha recolhida da ilha, igual na ilha e na prévia da
//! central.

use sonivitra_render::Color;
use sonivitra_widgets::palette::Palette;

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
