//! Escreve um widget ou uma ilha no formato `.rs`, com todos os campos na
//! ordem do esquema e comentários por seção (como os modelos).
//!
//! Valores que o formato não representa (caixa fora do desenho, número
//! fora da faixa, valor fora da lista) são ajustados para o mais próximo
//! aceito. O texto pronto é lido de volta antes de sair: o que se exporta
//! sempre se importa.

use toml::{Table, Value};

use super::check::{OPTIONS, RANGES, STEPS, is_hex_color};
use super::error::PortableError;
use super::schema::{BEHAVIOR, FIELDS, OPTIONS_OF_USE, Ty, later, rotate_key};
use super::{Fx, Options};
use crate::design::Design;
use crate::design::PartId;
use crate::{Appearance, Island};

/// Comentário antes do primeiro campo de cada seção.
const SECTIONS: &[(&str, &str)] = &[
    ("UI_THEME", "Tema e controles"),
    (
        "COLOR_BACKGROUND",
        "Cores em #RRGGBB. Uma string vazia usa a paleta.",
    ),
    ("BG_OPACITY", "Fundo"),
    ("COVER_VISIBLE", "Capa"),
    ("TITLE_VISIBLE", "Título"),
    ("ARTIST_VISIBLE", "Artista"),
    ("LYRICS_VISIBLE", "Letra"),
    ("SPECTRUM_VISIBLE", "Espectro"),
    ("PROGRESS_VISIBLE", "Progresso"),
    ("BUTTONS_STYLE", "Botões"),
    (
        "SHUFFLE_VISIBLE",
        "Aleatório, repetir, imagem, ícone do aplicativo, camadas (de baixo para cima) e giro em graus",
    ),
    ("ISLAND_MODE", "Ilha recolhida"),
    ("ISLAND_COVER", "Linha e notch"),
    ("ISLAND_BUBBLE_SIZE", "Bolha"),
    ("ISLAND_OPEN", "Abertura e repouso em segundos"),
];

/// Valor no caminho `a.b.c` da tabela.
fn at<'a>(root: &'a Table, path: &str) -> Option<&'a Value> {
    let mut parts = path.split('.');
    let mut v = root.get(parts.next()?)?;
    for p in parts {
        v = match v {
            Value::Array(a) => a.get(p.parse::<usize>().ok()?)?,
            v => v.as_table()?.get(p)?,
        };
    }
    Some(v)
}

fn as_f32(v: Option<&Value>) -> f32 {
    match v {
        Some(Value::Float(f)) => *f as f32,
        Some(Value::Integer(i)) => *i as f32,
        _ => 0.0,
    }
}

/// Decimal sem sinal, sempre com ponto (`3` vira `3.0`).
fn decimal(v: f32) -> String {
    let v = if v.is_finite() && v > 0.0 { v } else { 0.0 };
    let s = format!("{v}");
    if s.contains('.') { s } else { format!("{s}.0") }
}

/// Texto aceito numa string do formato (sem aspas, barras nem controles).
fn clean(s: &str, max: usize) -> String {
    s.chars()
        .filter(|c| !c.is_control() && *c != '"' && *c != '\\')
        .take(max)
        .collect()
}

/// Ajusta o número do campo `key` à faixa e ao passo do formato.
fn fit_number(key: &str, mut n: f32) -> f32 {
    if let Some(&(_, min, max)) = RANGES.iter().find(|(k, _, _)| *k == key) {
        n = n.clamp(min, max);
    }
    if let Some(&(_, step)) = STEPS.iter().find(|(k, _)| *k == key) {
        n = (n / step).round() * step;
        // 0.30000001 → 0.3: o passo tem no máximo uma casa.
        n = (n * 10.0).round() / 10.0;
    }
    n
}

/// Escreve o arquivo. `island` só para a ilha (os campos `ISLAND_*`). Os
/// efeitos vêm do desenho e de `effects` (o que não mora nele, como o
/// movimento da ilha); com efeitos, o arquivo é da versão 2.
///
/// Os campos opcionais mais novos (recuo, borda e sombra do fundo, lados e
/// centro da ilha) só são escritos quando usados: sem eles, o arquivo abre
/// também nas versões anteriores.
pub fn write(
    name: &str,
    design: &Design,
    appearance: &Appearance,
    island: Option<&Island>,
    effects: &[Fx],
) -> Result<String, PortableError> {
    write_with_pictures(name, design, appearance, island, effects, &[])
}

/// Como [`write`], levando os bytes das imagens (`pictures`) dentro do
/// arquivo, até somarem [`super::PICTURE_MAX`].
/// Com aleatório, repetir, imagem, camadas ou giro o arquivo é da versão 3.
pub fn write_with_pictures(
    name: &str,
    design: &Design,
    appearance: &Appearance,
    island: Option<&Island>,
    effects: &[Fx],
    pictures: &[(&'static str, Vec<u8>)],
) -> Result<String, PortableError> {
    write_all(name, design, appearance, island, effects, pictures, None)
}

/// Exporta o widget `w` (com a ilha, se `island`) com tudo o que o formato
/// leva, inclusive a letra, as animações e o comportamento da ilha.
///
/// Esses grupos só são escritos quando alguma opção deles foi mudada, e aí
/// inteiros: quem importa fica exatamente com eles.
pub fn export(
    w: &crate::WidgetConfig,
    island: bool,
    pictures: &[(&'static str, Vec<u8>)],
) -> Result<String, PortableError> {
    let options = Options::of(w);
    write_all(
        &w.name,
        &w.design,
        &w.appearance,
        island.then_some(&w.island),
        &[],
        pictures,
        Some(&options),
    )
}

/// O comportamento da ilha está todo no padrão?
fn plain_behavior(i: &Island) -> bool {
    let d = Island::default();
    i.gap == d.gap
        && i.slide == d.slide
        && i.turn == d.turn
        && i.shift == d.shift
        && i.click_through == d.click_through
        && i.bubble_center == d.bubble_center
        && i.bubble_pos == d.bubble_pos
        && i.hide_fullscreen == d.hide_fullscreen
        && i.hide_maximized == d.hide_maximized
        && i.on_top == d.on_top
        && i.click_through_all == d.click_through_all
        && i.fullscreen_mouse == d.fullscreen_mouse
}

fn write_all(
    name: &str,
    design: &Design,
    appearance: &Appearance,
    island: Option<&Island>,
    effects: &[Fx],
    pictures: &[(&'static str, Vec<u8>)],
    options: Option<&Options>,
) -> Result<String, PortableError> {
    let full = options.is_some();
    // Os efeitos do desenho, mais os de fora dele (movimento da ilha); um
    // por categoria, o de `effects` vale por cima.
    let mut all: Vec<Fx> = super::FxKind::ALL
        .into_iter()
        .filter_map(|kind| {
            design.effects.get(kind).map(|e| Fx {
                kind,
                style: e.style.clone(),
                colors: [e.a.clone(), e.b.clone()],
                period: e.period,
            })
        })
        .collect();
    // O movimento guardado na ilha.
    if let Some(m) = island.and_then(|i| i.motion.as_ref()) {
        all.push(Fx {
            kind: super::FxKind::Motion,
            style: m.style.clone(),
            colors: [m.a.clone(), m.b.clone()],
            period: m.period,
        });
    }
    for fx in effects {
        all.retain(|e| e.kind != fx.kind);
        all.push(fx.clone());
    }
    all.sort_by_key(|e| super::FxKind::ALL.iter().position(|k| *k == e.kind));
    let effects = all.as_slice();
    let mut room = super::PICTURE_MAX;
    let pictures: Vec<&(&str, Vec<u8>)> = pictures
        .iter()
        .filter(|(_, b)| {
            let fits = b.len() <= room && super::is_image(b);
            room -= if fits { b.len() } else { 0 };
            fits
        })
        .collect();
    let later_used = design.shuffle.visible
        || design.repeat.visible
        || design.picture.visible
        || design.app_icon.visible
        || PartId::PICTURES[1..].iter().any(|p| design.has(*p))
        || !design.layers.is_empty()
        || !design.rotation.is_empty();
    let version = if later_used {
        3
    } else if effects.is_empty() {
        1
    } else {
        2
    };
    // O formato não guarda a escala dos textos: vai nos tamanhos.
    let mut design = design.clone();
    design.bake_text_scale();
    let design = &design;
    let mut root = Table::new();
    let to_value = |v: Result<Value, toml::ser::Error>| v.unwrap_or(Value::Table(Table::new()));
    root.insert("design".into(), to_value(Value::try_from(design)));
    root.insert("appearance".into(), to_value(Value::try_from(appearance)));
    if let Some(i) = island {
        root.insert("island".into(), to_value(Value::try_from(i)));
    }
    let options = options.filter(|o| !o.plain());
    if let Some(o) = options {
        root.insert("options".into(), to_value(Value::try_from(o)));
    }
    // Só ao exportar a ilha de alguém; um estilo pronto não os leva.
    let behavior = full && island.is_some_and(|i| !plain_behavior(i));
    let size = design.size.map(|n| {
        if n.is_finite() {
            n.clamp(24.0, 800.0)
        } else {
            24.0
        }
    });
    let name = clean(name.trim(), 40);
    let name = if name.trim().is_empty() {
        "Sonivitra".to_string()
    } else {
        name
    };

    let mut out = String::from(
        "// Sonivitra\n// Retângulos em DIP [x, y, largura, altura]. Uma constante por linha.\n",
    );
    for &(key, path, ty) in FIELDS {
        if key.starts_with("FX_")
            || (key.starts_with("ISLAND_") && island.is_none())
            || (later(key) && !later_used)
        {
            continue;
        }
        // Opcionais no valor de sempre: ficam de fora.
        let bg = &design.background;
        let unused = match key {
            "OPACITY" => design.opacity >= 1.0,
            "OVERFLOW" => !design.overflow,
            _ if OPTIONS_OF_USE.contains(&key) => options.is_none(),
            _ if BEHAVIOR.contains(&key) => !behavior,
            "BG_INSET" => bg.inset == [0.0; 4],
            "BG_BORDER_WIDTH" | "BG_BORDER_COLOR" | "BG_BORDER_OPACITY" => bg.border_width <= 0.0,
            "BG_SHADOW" => bg.shadow <= 0.0,
            "UI_MARQUEE_SPEED" | "UI_MARQUEE_PAUSE" => {
                appearance.marquee_speed == 30.0 && appearance.marquee_pause == 2.0
            }
            "ISLAND_COVER_RIGHT" => !island.is_some_and(|i| i.cover_right),
            "ISLAND_COVER_SHAPE" => island.is_none_or(|i| i.cover_shape == "circle"),
            "ISLAND_COVER_RING" => !island.is_some_and(|i| i.cover_ring),
            "COVER_RING_BARS" | "COVER_RING_HEIGHT" => design.cover.ring_look.is_default(),
            "ISLAND_COVER_SIZE" => island.is_none_or(|i| i.cover_size == 1.0),
            // Escondido, ele não vai: os programas de antes leem o arquivo.
            "APP_ICON_VISIBLE" | "APP_ICON_RECT" => !design.app_icon.visible,
            "ISLAND_APP_ICON" | "ISLAND_APP_ICON_LEFT" | "ISLAND_APP_ICON_SIZE" => {
                !island.is_some_and(|i| i.app_icon)
            }
            _ if key.starts_with("PICTURE") && !key.starts_with("PICTURE_") => {
                let i = key[7..8].parse::<usize>().unwrap_or(2) - 1;
                design.picture_at(i).file.is_empty()
            }
            _ if key.starts_with("ISLAND_PICTURE") => {
                let i = key[14..15].parse::<usize>().unwrap_or(1) - 1;
                island.is_none_or(|x| x.pictures.get(i).is_none())
            }
            // Iguais às do widget aberto, ficam de fora.
            "ISLAND_BACK_COLOR" | "ISLAND_INK_COLOR" | "ISLAND_BARS_COLOR" => {
                island.is_none_or(|i| {
                    i.own.is_empty() || i.own == crate::LineColors::of(&appearance.custom)
                })
            }
            "COLOR_PLAIN" => appearance.custom.plain.is_empty(),
            "ISLAND_PLAIN_COLOR" => island.is_none_or(|i| i.plain_color.is_empty()),
            "COLOR_GAP" => appearance.custom.gap.is_empty(),
            "COLOR_NO_LYRICS" => appearance.custom.no_lyrics.is_empty(),
            "ISLAND_NO_LYRICS_COLOR" => island.is_none_or(|i| i.no_lyrics_color.is_empty()),
            "ISLAND_GAP_COLOR" => island.is_none_or(|i| i.gap_color.is_empty()),
            "ISLAND_ON_TOP" => !behavior || island.is_none_or(|i| i.on_top),
            "ISLAND_CLICK_THROUGH_ALL" => !behavior || !island.is_some_and(|i| i.click_through_all),
            "ISLAND_FULLSCREEN_MOUSE" => !behavior || !island.is_some_and(|i| i.fullscreen_mouse),
            "ISLAND_RING_BARS" | "ISLAND_RING_HEIGHT" => {
                island.is_none_or(|i| i.ring_look.is_default())
            }
            "ISLAND_SPECTRUM_SENSITIVITY" => island.is_none_or(|i| i.spectrum_sensitivity == 1.0),
            "ISLAND_FLOOR_STYLE" | "ISLAND_FLOOR_BANDS" | "ISLAND_FLOOR_HEIGHT" => {
                island.is_none_or(|i| i.floor.style.is_empty())
            }
            "ISLAND_SPECTRUM_LEFT" => !island.is_some_and(|i| i.spectrum_left),
            "ISLAND_LINE_MIDDLE" => !island.is_some_and(|i| i.line_middle),
            "ISLAND_FIT_TEXT" => !island.is_some_and(|i| i.fit_text),
            "ISLAND_FIT_WIDTH" => island.is_none_or(|i| i.fit_width == Island::default().fit_width),
            "ISLAND_NO_LYRICS" => island.is_none_or(|i| i.no_lyrics == "name"),
            "ISLAND_SLIDE" => island.is_none_or(|i| i.slide == 0.0),
            "ISLAND_TURN" => island.is_none_or(|i| i.turn == "none"),
            "ISLAND_HEIGHT" => !island.is_some_and(|i| i.height > 0.0),
            _ => false,
        };
        if unused {
            continue;
        }
        // Campos da versão 3 que não moram num caminho da configuração.
        let special = match key {
            // O recuo é [esquerda, cima, direita, baixo], não um retângulo.
            "BG_INSET" => Some(format!(
                "[{}]",
                bg.inset
                    .iter()
                    .enumerate()
                    .map(|(i, v)| {
                        let v = if v.is_finite() { *v } else { 0.0 };
                        decimal(v.clamp(0.0, size[i % 2]))
                    })
                    .collect::<Vec<_>>()
                    .join(", ")
            )),
            "LAYERS" if design.layers.is_empty() => continue,
            "LAYERS" => Some(format!(
                "\"{}\"",
                design
                    .layers()
                    .iter()
                    .filter(|p| design.has(**p))
                    .filter(|p| **p != PartId::AppIcon || design.app_icon.visible)
                    .map(|p| p.key())
                    .collect::<Vec<_>>()
                    .join(",")
            )),
            _ if key.ends_with("_DATA") => match pictures.iter().find(|(k, _)| *k == key) {
                Some((_, b)) => Some(format!("\"{}\"", super::base64::encode(b))),
                None => continue,
            },
            _ if key.starts_with("ROTATE_") => {
                let part = PartId::ALL
                    .into_iter()
                    .filter(|p| *p != PartId::AppIcon || design.app_icon.visible)
                    .find(|&p| rotate_key(p) == key);
                let deg = part.map_or(0.0, |p| design.rotation(p));
                if deg == 0.0 {
                    continue;
                }
                // Sem sinal no formato: de 0 a 360.
                let deg = ((deg.rem_euclid(360.0)) * 10.0).round() / 10.0;
                Some(decimal(deg.min(359.9)))
            }
            _ => None,
        };
        if let Some(literal) = special {
            if let Some((_, title)) = SECTIONS.iter().find(|(k, _)| *k == key) {
                out.push_str(&format!("\n// {title}\n"));
            }
            out.push_str(&format!("pub const {key}: {} = {literal};\n", ty.rust()));
            continue;
        }
        if let Some((_, title)) = SECTIONS.iter().find(|(k, _)| *k == key) {
            out.push_str(&format!("\n// {title}\n"));
        }
        let value = at(&root, path);
        let literal = match key {
            "SONIVITRA" => version.to_string(),
            "KIND" => format!("\"{}\"", if island.is_some() { "island" } else { "widget" }),
            "NAME" => format!("\"{name}\""),
            "SIZE" => format!("[{}, {}]", decimal(size[0]), decimal(size[1])),
            _ => match ty {
                Ty::Bool => value.and_then(Value::as_bool).unwrap_or(false).to_string(),
                Ty::U32 => (fit_number(key, as_f32(value)).round() as u32).to_string(),
                Ty::F32 => decimal(fit_number(key, as_f32(value))),
                Ty::Signed => {
                    let n = fit_number(key, as_f32(value));
                    let sign = if n < 0.0 { "-" } else { "" };
                    format!("{sign}{}", decimal(n.abs()))
                }
                Ty::Str => {
                    let mut s = clean(value.and_then(Value::as_str).unwrap_or(""), 256);
                    // O programa guarda o progresso em linha como vazio.
                    if key == "PROGRESS_STYLE" && s.is_empty() {
                        s = "line".into();
                    }
                    if let Some((_, options)) = OPTIONS.iter().find(|(k, _)| *k == key)
                        && !options.contains(&s.as_str())
                    {
                        s = options[0].to_string();
                    }
                    let color = key.starts_with("COLOR_") || key.ends_with("_COLOR");
                    if color && !options_has(key) && !s.is_empty() && !is_hex_color(&s) {
                        s.clear();
                    }
                    format!("\"{s}\"")
                }
                Ty::Pair => {
                    let a = value.and_then(Value::as_array);
                    let n = |i: usize| decimal(as_f32(a.and_then(|a| a.get(i))));
                    format!("[{}, {}]", n(0), n(1))
                }
                Ty::Rect => {
                    let a = value.and_then(Value::as_array);
                    let n = |i: usize| {
                        let v = as_f32(a.and_then(|a| a.get(i)));
                        if v.is_finite() { v } else { 0.0 }
                    };
                    // Ao menos 8 × 8, dentro do desenho.
                    let w = n(2).clamp(8.0, size[0]);
                    let h = n(3).clamp(8.0, size[1]);
                    let x = n(0).clamp(0.0, size[0] - w);
                    let y = n(1).clamp(0.0, size[1] - h);
                    format!(
                        "[{}, {}, {}, {}]",
                        decimal(x),
                        decimal(y),
                        decimal(w),
                        decimal(h)
                    )
                }
            },
        };
        out.push_str(&format!("pub const {key}: {} = {literal};\n", ty.rust()));
    }
    if !effects.is_empty() {
        out.push_str("\n// Efeitos: estilo, cores A e B e período em segundos\n");
    }
    for fx in effects {
        let [style, a, b, period] = fx.kind.fields();
        let color = |c: &str| {
            if is_hex_color(c) {
                c.to_string()
            } else {
                "#FFFFFF".into()
            }
        };
        out.push_str(&format!(
            "pub const {style}: &str = \"{}\";\n",
            clean(&fx.style, 64)
        ));
        out.push_str(&format!(
            "pub const {a}: &str = \"{}\";\n",
            color(&fx.colors[0])
        ));
        out.push_str(&format!(
            "pub const {b}: &str = \"{}\";\n",
            color(&fx.colors[1])
        ));
        out.push_str(&format!(
            "pub const {period}: f32 = {};\n",
            decimal(fx.period.clamp(1.0, 30.0))
        ));
    }
    // O que sai daqui tem de entrar de volta.
    super::parse(&out)?;
    Ok(out)
}

/// Campos `*_COLOR` que são uma escolha da lista (ex.: `ISLAND_COLOR`), não
/// uma cor `#RRGGBB`.
fn options_has(key: &str) -> bool {
    OPTIONS.iter().any(|(k, _)| *k == key)
}
