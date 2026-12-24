//! Confere o arquivo: campos que o tipo exige (e só eles), versão, efeitos,
//! listas de valores, faixas, cores e caixas.

use super::error::{ErrorKind, PortableError};
use super::schema::{BEHAVIOR, FIELDS, OPTIONS_OF_USE, later};
use super::{Fields, FxKind, VERSION};

/// Valores aceitos de cada campo de texto com lista fechada.
pub(super) const OPTIONS: &[(&str, &[&str])] = &[
    ("UI_THEME", &crate::THEMES),
    ("UI_CONTROLS", &["cover", "inline", "none", "hover"]),
    ("UI_COLORS", &["brand", "cover", "accent", "wallpaper"]),
    ("UI_BAR_ORDER", &["low-high", "high-low", "low-center"]),
    ("BG_SHAPE", &crate::design::Background::READ_SHAPES),
    ("COVER_SHAPE", &["rounded", "square", "circle"]),
    ("TITLE_ALIGN", &["left", "center", "right"]),
    ("ARTIST_ALIGN", &["left", "center", "right"]),
    ("LYRICS_ALIGN", &["left", "center", "right"]),
    ("SPECTRUM_STYLE", &crate::design::SPECTRUM_STYLES),
    ("PROGRESS_STYLE", &crate::design::PROGRESS_STYLES),
    ("BUTTONS_STYLE", &crate::design::BUTTON_STYLES),
    ("ISLAND_MODE", &crate::ISLAND_MODES),
    ("ISLAND_ANIM", &crate::ISLAND_ANIMS),
    ("ISLAND_POSITION", &crate::ISLAND_POSITIONS_READ),
    ("ISLAND_COLOR", &crate::ISLAND_COLORS),
    ("ISLAND_SPECTRUM_STYLE", &crate::ISLAND_SPECTRUM_STYLES),
    ("ISLAND_COVER_SHAPE", &crate::ISLAND_COVER_SHAPES),
    ("ISLAND_SPECTRUM_COLOR", &crate::ISLAND_SPECTRUM_COLORS),
    ("ISLAND_FLOOR_STYLE", &crate::design::SPECTRUM_STYLES),
    ("ISLAND_BUBBLE_DOCK", &crate::BUBBLE_DOCKS),
    ("ISLAND_BUBBLE_OPEN", &crate::BUBBLE_OPENS),
    ("ISLAND_OPEN", &crate::ISLAND_OPENS),
    ("ISLAND_IDLE", &crate::ISLAND_IDLES),
    ("ISLAND_TURN", &crate::ISLAND_TURNS),
    ("ISLAND_NO_LYRICS", &crate::ISLAND_NO_LYRICS),
    ("PICTURE_FIT", &["contain", "cover"]),
    ("PICTURE2_FIT", &["contain", "cover"]),
    ("PICTURE3_FIT", &["contain", "cover"]),
    ("PICTURE4_FIT", &["contain", "cover"]),
    ("PICTURE5_FIT", &["contain", "cover"]),
    ("PICTURE6_FIT", &["contain", "cover"]),
    ("ISLAND_PICTURE_SHAPE", &crate::ISLAND_COVER_SHAPES),
    ("ISLAND_PICTURE2_SHAPE", &crate::ISLAND_COVER_SHAPES),
    ("ISLAND_PICTURE3_SHAPE", &crate::ISLAND_COVER_SHAPES),
    ("LYRICS_WORDS", &crate::LYRICS_WORDS),
    ("LYRICS_GAPS", &crate::LYRICS_GAPS),
];

/// Faixa de cada número.
pub(super) const RANGES: &[(&str, f32, f32)] = &[
    ("TITLE_SIZE", 8.0, 72.0),
    ("ARTIST_SIZE", 8.0, 72.0),
    ("LYRICS_SIZE", 8.0, 72.0),
    ("OPACITY", 0.1, 1.0),
    ("BG_OPACITY", 0.0, 1.0),
    ("UI_MARQUEE_SPEED", 0.0, 120.0),
    ("UI_MARQUEE_PAUSE", 0.0, 6.0),
    ("BG_RADIUS", 0.0, 64.0),
    ("COVER_RADIUS", 0.0, 200.0),
    ("BUTTONS_SIZE", 50.0, 200.0),
    ("COVER_RING_BARS", 12.0, 120.0),
    ("COVER_RING_HEIGHT", 0.1, 0.6),
    ("ISLAND_COVER_SIZE", 0.5, 1.4),
    ("ISLAND_APP_ICON_SIZE", 0.5, 1.4),
    ("ISLAND_RING_BARS", 12.0, 120.0),
    ("ISLAND_RING_HEIGHT", 0.1, 0.6),
    ("SPECTRUM_BANDS", 4.0, 128.0),
    ("SPECTRUM_GAP", 0.0, 16.0),
    ("SPECTRUM_SENSITIVITY", 0.25, 3.0),
    ("ISLAND_SCALE", 0.5, 2.0),
    ("ISLAND_WIDTH", 0.5, 3.0),
    ("ISLAND_HEIGHT", 0.0, 96.0),
    ("ISLAND_ROUNDNESS", 0.0, 1.0),
    ("ISLAND_COLLAPSED_OPACITY", 0.1, 1.0),
    ("ISLAND_SPECTRUM_BARS", 3.0, 12.0),
    ("ISLAND_SPECTRUM_SENSITIVITY", 0.25, 3.0),
    ("ISLAND_FLOOR_BANDS", 6.0, 64.0),
    ("ISLAND_FLOOR_HEIGHT", 0.2, 1.0),
    ("ISLAND_BUBBLE_SIZE", 32.0, 160.0),
    ("ISLAND_OPEN_DELAY", 0.0, 3.0),
    ("ISLAND_CLOSE_DELAY", 0.0, 3.0),
    ("ISLAND_TRACK_SECONDS", 0.0, 15.0),
    ("ISLAND_IDLE_SECONDS", 1.0, 60.0),
    ("PICTURE_RADIUS", 0.0, 200.0),
    ("PICTURE2_RADIUS", 0.0, 200.0),
    ("PICTURE3_RADIUS", 0.0, 200.0),
    ("PICTURE4_RADIUS", 0.0, 200.0),
    ("PICTURE5_RADIUS", 0.0, 200.0),
    ("PICTURE6_RADIUS", 0.0, 200.0),
    ("ISLAND_PICTURE_SIZE", 0.5, 1.4),
    ("ISLAND_PICTURE2_SIZE", 0.5, 1.4),
    ("ISLAND_PICTURE3_SIZE", 0.5, 1.4),
    ("LYRICS_BLUR_AMOUNT", 0.05, 1.0),
    (
        "ANIMATION_SPEED",
        crate::ANIMATION_SPEED.0,
        crate::ANIMATION_SPEED.1,
    ),
    (
        "ISLAND_FIT_WIDTH",
        crate::ISLAND_WIDTH.0,
        crate::ISLAND_WIDTH.1,
    ),
    ("ISLAND_GAP", crate::ISLAND_GAP.0, crate::ISLAND_GAP.1),
    ("ISLAND_SLIDE", crate::ISLAND_SLIDE.0, crate::ISLAND_SLIDE.1),
    ("ROTATE_COVER", 0.0, 360.0),
    ("ROTATE_TITLE", 0.0, 360.0),
    ("ROTATE_ARTIST", 0.0, 360.0),
    ("ROTATE_LYRICS", 0.0, 360.0),
    ("ROTATE_SPECTRUM", 0.0, 360.0),
    ("ROTATE_PICTURE", 0.0, 360.0),
    ("ROTATE_PICTURE2", 0.0, 360.0),
    ("ROTATE_PICTURE3", 0.0, 360.0),
    ("ROTATE_PICTURE4", 0.0, 360.0),
    ("ROTATE_PICTURE5", 0.0, 360.0),
    ("ROTATE_PICTURE6", 0.0, 360.0),
    ("ROTATE_PROGRESS", 0.0, 360.0),
    ("ROTATE_PREVIOUS", 0.0, 360.0),
    ("ROTATE_PLAY", 0.0, 360.0),
    ("ROTATE_NEXT", 0.0, 360.0),
    ("ROTATE_SHUFFLE", 0.0, 360.0),
    ("ROTATE_REPEAT", 0.0, 360.0),
    ("ROTATE_APP_ICON", 0.0, 360.0),
];

/// Números que andam em passos (como os controles da central).
pub(super) const STEPS: &[(&str, f32)] = &[
    ("ISLAND_BUBBLE_SIZE", 1.0),
    ("ISLAND_TRACK_SECONDS", 1.0),
    ("ISLAND_IDLE_SECONDS", 1.0),
    ("ISLAND_CLOSE_DELAY", 0.1),
    ("ISLAND_OPEN_DELAY", 0.1),
];

/// Campos que vieram depois dos primeiros arquivos: podem faltar (ficam no
/// padrão).
const OPTIONAL: &[&str] = &[
    "OVERFLOW",
    "COVER_RING_BARS",
    "COVER_RING_HEIGHT",
    "ISLAND_COVER_SIZE",
    "ISLAND_APP_ICON",
    "ISLAND_APP_ICON_LEFT",
    "ISLAND_APP_ICON_SIZE",
    "ISLAND_RING_BARS",
    "ISLAND_RING_HEIGHT",
    "OPACITY",
    "COLOR_ROMAN",
    "COLOR_GAP",
    "COLOR_PLAIN",
    "ISLAND_PLAIN_COLOR",
    "COLOR_NO_LYRICS",
    "ISLAND_NO_LYRICS_COLOR",
    "ISLAND_GAP_COLOR",
    "ISLAND_HEIGHT",
    "UI_MARQUEE_SPEED",
    "UI_MARQUEE_PAUSE",
    "BG_INSET",
    "BG_BORDER_WIDTH",
    "BG_BORDER_COLOR",
    "BG_BORDER_OPACITY",
    "BG_SHADOW",
    "ISLAND_COVER_RIGHT",
    "ISLAND_FLOOR_STYLE",
    "ISLAND_FLOOR_BANDS",
    "ISLAND_FLOOR_HEIGHT",
    "ISLAND_SPECTRUM_LEFT",
    "ISLAND_LINE_MIDDLE",
    "ISLAND_FIT_TEXT",
    "ISLAND_FIT_WIDTH",
    "ISLAND_NO_LYRICS",
    "ISLAND_COVER_SHAPE",
    "ISLAND_COVER_RING",
    "ISLAND_SPECTRUM_SENSITIVITY",
    "ISLAND_SLIDE",
    "ISLAND_TURN",
    "ISLAND_BACK_COLOR",
    "ISLAND_INK_COLOR",
    "ISLAND_BARS_COLOR",
    "ISLAND_ON_TOP",
    "ISLAND_CLICK_THROUGH_ALL",
    "ISLAND_FULLSCREEN_MOUSE",
];

pub(super) fn is_hex_color(c: &str) -> bool {
    c.len() == 7 && c.starts_with('#') && c[1..].bytes().all(|b| b.is_ascii_hexdigit())
}

pub(super) fn check(f: &Fields) -> Result<(), PortableError> {
    let at = |k: &str, kind: ErrorKind| PortableError::new(f.line(k), kind);

    // Tipo e versão primeiro: decidem quais campos o arquivo deve ter.
    for k in ["SONIVITRA", "KIND", "NAME"] {
        if !f.has(k) {
            return Err(PortableError::new(None, ErrorKind::Missing(k.into())));
        }
    }
    let version = f.num("SONIVITRA") as u32;
    if version > VERSION {
        return Err(at("SONIVITRA", ErrorKind::NewerVersion(version)));
    }
    let kind = f.text("KIND");
    let component = FxKind::parse(kind);
    let island = kind == "island";
    if component.is_none() && !matches!(kind, "widget" | "island") {
        return Err(at("KIND", ErrorKind::UnknownKind(kind.into())));
    }
    let name = f.text("NAME");
    if name.trim().is_empty() || name.chars().count() > 40 {
        return Err(at("NAME", ErrorKind::Name));
    }

    // Campos do tipo: todos presentes, nenhum de fora.
    for &(key, _, _) in FIELDS {
        if key.starts_with("FX_") {
            continue;
        }
        let need = matches!(key, "SONIVITRA" | "KIND" | "NAME")
            || (component.is_none() && (island || !key.starts_with("ISLAND_")));
        match (need, f.has(key)) {
            (false, true) => {
                return Err(at(
                    key,
                    ErrorKind::Incompatible {
                        field: key.into(),
                        kind: kind.into(),
                    },
                ));
            }
            (true, false)
                if !OPTIONAL.contains(&key)
                    && !later(key)
                    && !key.starts_with("ISLAND_PICTURE")
                    && !BEHAVIOR.contains(&key)
                    && !OPTIONS_OF_USE.contains(&key) =>
            {
                return Err(PortableError::new(None, ErrorKind::Missing(key.into())));
            }
            _ => {}
        }
    }

    // Efeitos: completos, da categoria certa e com valores conhecidos.
    let mut has_fx = false;
    for fx in FxKind::ALL {
        let keys = fx.fields();
        if !keys.iter().any(|k| f.has(k)) && component != Some(fx) {
            continue;
        }
        has_fx = true;
        let first = keys.iter().find(|k| f.has(k)).copied().unwrap_or("KIND");
        let wrong =
            component.is_some_and(|c| c != fx) || (kind == "widget" && fx == FxKind::Motion);
        if wrong {
            return Err(at(
                first,
                ErrorKind::FxNotHere {
                    fx: fx.name().into(),
                    kind: kind.into(),
                },
            ));
        }
        for k in keys {
            if !f.has(k) {
                return Err(PortableError::new(None, ErrorKind::Missing(k.into())));
            }
        }
        let [style, a, b, period] = keys;
        if !fx.styles().contains(&f.text(style)) {
            return Err(at(
                style,
                ErrorKind::Option {
                    field: style.into(),
                    options: fx.styles().join(", "),
                },
            ));
        }
        for k in [a, b] {
            if !is_hex_color(f.text(k)) {
                return Err(at(k, ErrorKind::Color(k.into())));
            }
        }
        if !(1.0..=30.0).contains(&f.num(period)) {
            return Err(at(
                period,
                ErrorKind::Range {
                    field: period.into(),
                    min: 1.0,
                    max: 30.0,
                },
            ));
        }
    }
    let expected = if f.keys().any(later) {
        3
    } else if has_fx {
        2
    } else {
        1
    };
    if version != expected {
        return Err(at("SONIVITRA", ErrorKind::Version { expected }));
    }
    if component.is_some() {
        return Ok(());
    }

    // Valores do widget e da ilha.
    for &(key, options) in OPTIONS {
        if f.has(key) && !options.contains(&f.text(key)) {
            return Err(at(
                key,
                ErrorKind::Option {
                    field: key.into(),
                    options: options.join(", "),
                },
            ));
        }
    }
    for &(key, min, max) in RANGES {
        if f.has(key) && !(min..=max).contains(&f.num(key)) {
            return Err(at(
                key,
                ErrorKind::Range {
                    field: key.into(),
                    min,
                    max,
                },
            ));
        }
    }
    for &(key, step) in STEPS {
        let n = f.num(key) / step;
        if f.has(key) && (n - n.round()).abs() > 1e-3 {
            return Err(at(
                key,
                ErrorKind::Step {
                    field: key.into(),
                    step,
                },
            ));
        }
    }
    // Letra da linha recolhida: vazio = igual à da ilha aberta.
    for (key, options) in [
        ("ISLAND_LINE_WORDS", crate::LYRICS_WORDS.as_slice()),
        ("ISLAND_LINE_GAPS", crate::LYRICS_GAPS.as_slice()),
    ] {
        if f.has(key) && !f.text(key).is_empty() && !options.contains(&f.text(key)) {
            return Err(at(
                key,
                ErrorKind::Option {
                    field: key.into(),
                    options: options.join(", "),
                },
            ));
        }
    }
    // Camadas: chaves dos elementos, sem repetir.
    if f.has("LAYERS") {
        let keys: Vec<&str> = f.text("LAYERS").split(',').map(str::trim).collect();
        let known = keys
            .iter()
            .all(|k| crate::design::PartId::from_key(k).is_some());
        let unique = keys.iter().enumerate().all(|(i, k)| !keys[..i].contains(k));
        if !known || !unique {
            let options: Vec<&str> = crate::design::PartId::LAYERS
                .iter()
                .map(|p| p.key())
                .collect();
            return Err(at(
                "LAYERS",
                ErrorKind::Option {
                    field: "LAYERS".into(),
                    options: options.join(", "),
                },
            ));
        }
    }
    for key in super::schema::PICTURE_DATA {
        if f.has(key) && super::picture(f, key).is_none() {
            return Err(at(
                key,
                ErrorKind::BadLiteral {
                    field: key.into(),
                    expected: "base64",
                },
            ));
        }
    }
    let [w, h] = f.array("SIZE");
    if !(24.0..=800.0).contains(&w) || !(24.0..=800.0).contains(&h) {
        return Err(at("SIZE", ErrorKind::Size));
    }
    for k in f.keys() {
        let color = k.starts_with("COLOR_")
            || matches!(
                k,
                "ISLAND_TEXT_COLOR"
                    | "ISLAND_NO_LYRICS_COLOR"
                    | "ISLAND_GAP_COLOR"
                    | "ISLAND_PLAIN_COLOR"
                    | "ISLAND_HIGHLIGHT_COLOR"
                    | "ISLAND_BACK_COLOR"
                    | "ISLAND_INK_COLOR"
                    | "ISLAND_BARS_COLOR"
            );
        if color && !f.text(k).is_empty() && !is_hex_color(f.text(k)) {
            return Err(at(k, ErrorKind::Color(k.into())));
        }
        if k.ends_with("_RECT") {
            let [x, y, rw, rh] = f.array(k);
            if rw < 8.0 || rh < 8.0 || x + rw > w || y + rh > h {
                return Err(at(
                    k,
                    ErrorKind::Rect {
                        field: k.into(),
                        width: w,
                        height: h,
                    },
                ));
            }
        }
    }
    Ok(())
}
