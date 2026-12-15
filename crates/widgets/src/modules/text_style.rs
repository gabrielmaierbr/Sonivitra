//! Estilos de texto do desenho: título e artista, romanização e letra.

use sonivitra_render::{Align, FontWeight, Graphics, TextStyle};
use sonivitra_storage::design;

/// Família escolhida no desenho ou, sem escolha, a do Windows.
pub fn family(font: &str, display: bool) -> &str {
    match font {
        "" if display => "Segoe UI Variable Display",
        "" => "Segoe UI Variable Text",
        f => f,
    }
}

/// Estilo do título ou do artista (`display` usa a família de títulos).
pub fn text_style(
    graphics: &Graphics,
    t: &design::Text,
    display: bool,
    font: &str,
) -> windows::core::Result<TextStyle> {
    let family = family(font, display);
    let weight = if t.bold {
        FontWeight::Semibold
    } else {
        FontWeight::Regular
    };
    let align = match t.align.as_str() {
        "center" => Align::Center,
        "right" => Align::Trailing,
        _ => Align::Leading,
    };
    graphics.text_style_with(family, weight, t.size, align, false)
}

/// Estilo da romanização: menor que o texto, sem negrito, com quebra de linha.
pub fn roman_style(
    graphics: &Graphics,
    t: &design::Text,
    font: &str,
) -> windows::core::Result<TextStyle> {
    let align = match t.align.as_str() {
        "center" => Align::Center,
        "right" => Align::Trailing,
        _ => Align::Leading,
    };
    graphics.text_style_with(
        family(font, false),
        FontWeight::Regular,
        (t.size * 0.72).max(8.0),
        align,
        true,
    )
}

/// Estilo da letra; `wrap` quebra versos longos em duas linhas.
pub fn lyrics_style(
    graphics: &Graphics,
    t: &design::Text,
    font: &str,
    wrap: bool,
) -> windows::core::Result<TextStyle> {
    let weight = if t.bold {
        FontWeight::Semibold
    } else {
        FontWeight::Regular
    };
    let align = match t.align.as_str() {
        "center" => Align::Center,
        "right" => Align::Trailing,
        _ => Align::Leading,
    };
    // Com quebra de linha: versos longos ocupam duas linhas em vez de cortar.
    // Na barra de tarefas cabe uma linha só, com reticências.
    graphics.text_style_with(family(font, true), weight, t.size, align, wrap)
}
