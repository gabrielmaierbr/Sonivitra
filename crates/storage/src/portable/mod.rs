//! Widgets, ilhas e componentes num arquivo `.rs` portátil.
//!
//! O arquivo é lido como **dados**: só declarações `pub const NOME: tipo =
//! literal;`, uma por linha, de uma lista fechada de campos ([`schema`]).
//! Nunca é compilado, executado nem carregado; funções, atributos, macros,
//! expressões, campos desconhecidos, repetidos ou ausentes e versões futuras
//! são recusados, com a linha do problema.
//!
//! - Versão 1: widget (`KIND = "widget"`) ou ilha (`"island"`).
//! - Versão 2: o mesmo com efeitos (`FX_*`), ou um componente sozinho
//!   (`KIND` = `buttons`, `progress`, `cover`, `motion` ou `lyrics`).
//! - Versão 3: o mesmo com aleatório, repetir, imagem (com os bytes em
//!   base64), camadas e giro; todos esses campos são opcionais.

pub(crate) mod base64;
pub mod catalog;
mod check;
mod convert;
mod error;
pub mod schema;
#[cfg(test)]
mod tests;
mod write;

use std::collections::BTreeMap;

pub use error::{ErrorKind, PortableError};
use schema::Ty;
pub use write::{export, write, write_with_pictures};

use crate::design::Design;
use crate::{Appearance, Island, WidgetLyrics};

/// Tamanho máximo do arquivo (cabe a imagem de [`PICTURE_MAX`] em base64).
pub const LIMIT: usize = 12 * 1024 * 1024;
/// Maior imagem levada dentro do arquivo; maiores ficam de fora.
pub const PICTURE_MAX: usize = 8 * 1024 * 1024;
/// Versão mais nova que este programa lê.
pub const VERSION: u32 = 3;

/// Valor de uma constante.
#[derive(Debug, Clone, PartialEq)]
pub enum Lit {
    Bool(bool),
    U32(u32),
    F32(f32),
    Str(String),
    Array(Vec<f32>),
}

/// As constantes lidas, com a linha de cada uma.
#[derive(Debug, Clone, Default)]
pub struct Fields(BTreeMap<&'static str, (usize, Lit)>);

impl Fields {
    pub fn has(&self, k: &str) -> bool {
        self.0.contains_key(k)
    }
    pub fn line(&self, k: &str) -> Option<usize> {
        self.0.get(k).map(|(l, _)| *l)
    }
    pub fn get(&self, k: &str) -> Option<&Lit> {
        self.0.get(k).map(|(_, v)| v)
    }
    pub fn text(&self, k: &str) -> &str {
        match self.get(k) {
            Some(Lit::Str(s)) => s,
            _ => "",
        }
    }
    pub fn flag(&self, k: &str) -> bool {
        matches!(self.get(k), Some(Lit::Bool(true)))
    }
    pub fn num(&self, k: &str) -> f32 {
        match self.get(k) {
            Some(Lit::U32(n)) => *n as f32,
            Some(Lit::F32(n)) => *n,
            _ => 0.0,
        }
    }
    pub fn array<const N: usize>(&self, k: &str) -> [f32; N] {
        let a = match self.get(k) {
            Some(Lit::Array(a)) => a.as_slice(),
            _ => &[],
        };
        std::array::from_fn(|i| a.get(i).copied().unwrap_or_default())
    }
    fn keys(&self) -> impl Iterator<Item = &'static str> + '_ {
        self.0.keys().copied()
    }
}

/// Categoria de um efeito.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum FxKind {
    Buttons,
    Progress,
    Cover,
    /// Movimento da ilha ao abrir e fechar (só em ilhas).
    Motion,
    Lyrics,
}

impl FxKind {
    pub const ALL: [Self; 5] = [
        Self::Buttons,
        Self::Progress,
        Self::Cover,
        Self::Motion,
        Self::Lyrics,
    ];

    /// Valor de `KIND` de um componente desta categoria.
    pub fn name(self) -> &'static str {
        match self {
            Self::Buttons => "buttons",
            Self::Progress => "progress",
            Self::Cover => "cover",
            Self::Motion => "motion",
            Self::Lyrics => "lyrics",
        }
    }

    pub fn parse(name: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|k| k.name() == name)
    }

    /// Constantes do efeito: estilo, cor A, cor B e período.
    pub fn fields(self) -> [&'static str; 4] {
        match self {
            Self::Buttons => [
                "FX_BUTTONS",
                "FX_BUTTONS_A",
                "FX_BUTTONS_B",
                "FX_BUTTONS_PERIOD",
            ],
            Self::Progress => [
                "FX_PROGRESS",
                "FX_PROGRESS_A",
                "FX_PROGRESS_B",
                "FX_PROGRESS_PERIOD",
            ],
            Self::Cover => ["FX_COVER", "FX_COVER_A", "FX_COVER_B", "FX_COVER_PERIOD"],
            Self::Motion => [
                "FX_MOTION",
                "FX_MOTION_A",
                "FX_MOTION_B",
                "FX_MOTION_PERIOD",
            ],
            Self::Lyrics => [
                "FX_LYRICS",
                "FX_LYRICS_A",
                "FX_LYRICS_B",
                "FX_LYRICS_PERIOD",
            ],
        }
    }

    /// Estilos conhecidos da categoria.
    pub fn styles(self) -> &'static [&'static str] {
        match self {
            Self::Buttons => &[
                "satellite",
                "keys",
                "wing",
                "ribbon",
                "facet",
                "frost",
                "fluent11_buttons",
                "metro_buttons",
                "material_buttons",
                "aqua_buttons",
                "ctp_macchiato_buttons",
                "ctp_frappe_buttons",
                "ctp_latte_buttons",
                "ctp_mocha_buttons",
            ],
            Self::Progress => &[
                "comet",
                "terrain",
                "stars",
                "braid",
                "runway",
                "softwave",
                "fluent11_progress",
                "metro_progress",
                "material_progress",
                "aqua_progress",
                "ctp_macchiato_progress",
                "ctp_frappe_progress",
                "ctp_latte_progress",
                "ctp_mocha_progress",
            ],
            Self::Cover => &[
                "arch",
                "rosette",
                "gem",
                "drop",
                "ticket",
                "vinyl",
                "fluent11_cover",
                "metro_cover",
                "material_cover",
                "aqua_cover",
                "ctp_macchiato_cover",
                "ctp_frappe_cover",
                "ctp_latte_cover",
                "ctp_mocha_cover",
            ],
            Self::Motion => &[
                "fusion",
                "horizon",
                "shutter",
                "eclipse",
                "fold",
                "damped",
                "fluent11_motion",
                "metro_motion",
                "material_motion",
                "aqua_motion",
                "ctp_macchiato_motion",
                "ctp_frappe_motion",
                "ctp_latte_motion",
                "ctp_mocha_motion",
            ],
            Self::Lyrics => &[
                "wash",
                "dew",
                "echo",
                "focus",
                "spark",
                "glow",
                "fluent11_lyrics",
                "metro_lyrics",
                "material_lyrics",
                "aqua_lyrics",
                "ctp_macchiato_lyrics",
                "ctp_frappe_lyrics",
                "ctp_latte_lyrics",
                "ctp_mocha_lyrics",
            ],
        }
    }
}

/// Um efeito: estilo, duas cores (`#RRGGBB`) e o período da demonstração.
#[derive(Debug, Clone, PartialEq)]
pub struct Fx {
    pub kind: FxKind,
    pub style: String,
    pub colors: [String; 2],
    pub period: f32,
}

/// Letra e animações do widget, que não moram no desenho.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct Options {
    pub lyrics: WidgetLyrics,
    pub animation_speed: f32,
    pub romanize: bool,
}

impl Default for Options {
    fn default() -> Self {
        Self {
            // Widgets novos seguem o padrão da página Letra.
            lyrics: WidgetLyrics {
                standard: true,
                ..WidgetLyrics::default()
            },
            animation_speed: 1.0,
            romanize: true,
        }
    }
}

impl Options {
    pub fn of(w: &crate::WidgetConfig) -> Self {
        Self {
            lyrics: w.lyrics(),
            animation_speed: w.animation_speed(),
            romanize: w.romanize,
        }
    }

    pub fn apply(self, w: &mut crate::WidgetConfig) {
        w.lyrics = Some(self.lyrics);
        w.animation_speed = Some(self.animation_speed);
        w.romanize = self.romanize;
    }

    /// Nada mudado: o arquivo não precisa levar (os valores guardados de
    /// quem segue o padrão não contam).
    fn plain(&self) -> bool {
        let l = &self.lyrics;
        l.standard
            && l.line_word_sync.is_empty()
            && l.line_gaps.is_empty()
            && self.animation_speed == 1.0
            && self.romanize
    }
}

/// Bytes das imagens, pela constante de cada uma ([`schema::PICTURE_DATA`]).
pub type Pictures = Vec<(&'static str, Vec<u8>)>;

/// As imagens em uso em `w`: a constante dos bytes e o nome do arquivo (o
/// das da linha recolhida só com `island`). Escondida, a imagem não vai.
pub fn picture_files(
    w: &mut crate::WidgetConfig,
    island: bool,
) -> impl Iterator<Item = (&'static str, &mut String)> {
    let d = &mut w.design;
    let design = std::iter::once(&mut d.picture).chain(&mut d.pictures);
    let design = design.map(|p| (p.visible, &mut p.file));
    let line = w.island.pictures.iter_mut().take(crate::LINE_PICTURES);
    let line = line.map(move |p| (island && p.visible, &mut p.file));
    let (own, rest) = schema::PICTURE_DATA.split_at(1 + crate::design::MORE_PICTURES);
    let own = own.iter().zip(design);
    own.chain(rest.iter().zip(line))
        .filter(|(_, (visible, file))| *visible && !file.is_empty())
        .map(|(key, (_, file))| (*key, file))
}

/// Widget da área de trabalho.
#[derive(Debug, Clone, PartialEq)]
pub struct PortableWidget {
    pub name: String,
    pub design: Design,
    pub appearance: Appearance,
    /// Letra e animações, se o arquivo trouxe.
    pub options: Option<Options>,
    pub effects: Vec<Fx>,
    /// Bytes das imagens que o arquivo trouxe.
    pub pictures: Pictures,
}

/// Ilha: o widget aberto e a ilha recolhida.
#[derive(Debug, Clone, PartialEq)]
pub struct PortableIsland {
    pub name: String,
    pub design: Design,
    pub appearance: Appearance,
    pub island: Island,
    /// O arquivo trouxe também os campos de [`schema::BEHAVIOR`].
    pub behavior: bool,
    /// Letra e animações, se o arquivo trouxe.
    pub options: Option<Options>,
    pub effects: Vec<Fx>,
    /// Bytes das imagens que o arquivo trouxe.
    pub pictures: Pictures,
}

/// O que um arquivo `.rs` contém, já conferido e dentro dos limites.
#[derive(Debug, Clone, PartialEq)]
pub enum Portable {
    Widget(Box<PortableWidget>),
    Island(Box<PortableIsland>),
    /// Um efeito sozinho, para aplicar num widget ou numa ilha.
    Component {
        name: String,
        fx: Fx,
    },
}

impl Portable {
    pub fn name(&self) -> &str {
        match self {
            Self::Widget(w) => &w.name,
            Self::Island(i) => &i.name,
            Self::Component { name, .. } => name,
        }
    }
}

/// Lê um arquivo `.rs` (texto já carregado).
pub fn parse(text: &str) -> Result<Portable, PortableError> {
    let fields = read(text)?;
    check::check(&fields)?;
    convert::convert(&fields)
}

/// Lê as constantes, sem conferir os valores entre si.
pub fn read(text: &str) -> Result<Fields, PortableError> {
    if text.len() > LIMIT {
        return Err(PortableError::new(None, ErrorKind::TooLarge));
    }
    let mut map = BTreeMap::new();
    for (n, line) in text.trim_start_matches('\u{feff}').lines().enumerate() {
        let line_no = n + 1;
        let s = line.trim();
        // Comentários simples; os de documentação não (seriam atributos).
        if s.is_empty() || (s.starts_with("//") && !s.starts_with("///") && !s.starts_with("//!")) {
            continue;
        }
        let fail = |kind| PortableError::new(Some(line_no), kind);
        let (key, rest) = s
            .strip_prefix("pub const ")
            .and_then(|v| v.strip_suffix(';'))
            .and_then(|v| v.split_once(':'))
            .ok_or_else(|| fail(ErrorKind::Syntax))?;
        let key = key.trim();
        let (k, _, ty) =
            schema::field(key).ok_or_else(|| fail(ErrorKind::UnknownField(key.into())))?;
        let (decl, val) = rest
            .split_once('=')
            .ok_or_else(|| fail(ErrorKind::Syntax))?;
        if decl.trim() != ty.rust() {
            return Err(fail(ErrorKind::WrongType {
                field: k.into(),
                expected: ty.rust(),
            }));
        }
        let max = if schema::PICTURE_DATA.contains(&k) {
            PICTURE_MAX.div_ceil(3) * 4
        } else {
            256
        };
        let v = literal(val.trim(), ty, max).ok_or_else(|| {
            fail(ErrorKind::BadLiteral {
                field: k.into(),
                expected: ty.rust(),
            })
        })?;
        if map.insert(k, (line_no, v)).is_some() {
            return Err(fail(ErrorKind::Repeated(k.into())));
        }
    }
    Ok(Fields(map))
}

/// Decimal sem sinal, com dígitos dos dois lados do ponto.
fn decimal(s: &str) -> Option<f32> {
    let (whole, frac) = s.split_once('.')?;
    if whole.is_empty()
        || frac.is_empty()
        || !whole
            .bytes()
            .chain(frac.bytes())
            .all(|b| b.is_ascii_digit())
    {
        return None;
    }
    s.parse::<f32>().ok().filter(|n| n.is_finite())
}

fn literal(s: &str, ty: Ty, max: usize) -> Option<Lit> {
    match ty {
        Ty::Str => {
            let text = s.strip_prefix('"')?.strip_suffix('"')?;
            if text.len() > max || text.contains(['"', '\\']) || text.chars().any(char::is_control)
            {
                return None;
            }
            Some(Lit::Str(text.into()))
        }
        Ty::Bool => match s {
            "true" => Some(Lit::Bool(true)),
            "false" => Some(Lit::Bool(false)),
            _ => None,
        },
        Ty::U32 if !s.is_empty() && s.bytes().all(|b| b.is_ascii_digit()) => {
            Some(Lit::U32(s.parse().ok()?))
        }
        Ty::U32 => None,
        Ty::F32 => decimal(s).map(Lit::F32),
        Ty::Signed => match s.strip_prefix('-') {
            Some(n) => decimal(n).map(|n| Lit::F32(-n)),
            None => decimal(s).map(Lit::F32),
        },
        Ty::Pair | Ty::Rect => {
            let a = s
                .strip_prefix('[')?
                .strip_suffix(']')?
                .split(',')
                .map(|x| decimal(x.trim()))
                .collect::<Option<Vec<_>>>()?;
            let n = if ty == Ty::Pair { 2 } else { 4 };
            (a.len() == n).then_some(Lit::Array(a))
        }
    }
}

/// Os bytes parecem uma imagem que o programa abre (PNG, GIF, JPEG, BMP ou
/// WebP)?
pub fn is_image(b: &[u8]) -> bool {
    b.starts_with(&[0x89, b'P', b'N', b'G'])
        || b.starts_with(b"GIF8")
        || b.starts_with(&[0xFF, 0xD8, 0xFF])
        || b.starts_with(b"BM")
        || (b.len() > 12 && b.starts_with(b"RIFF") && &b[8..12] == b"WEBP")
}

/// A imagem do campo `key`, se for uma.
fn picture(f: &Fields, key: &str) -> Option<Vec<u8>> {
    base64::decode(f.text(key)).filter(|b| !b.is_empty() && is_image(b))
}
