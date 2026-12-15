//! Erros da leitura de um arquivo `.rs`, com a linha do problema.
//!
//! Cada erro tem um código estável ([`ErrorKind::code`]) e os valores que a
//! mensagem precisa ([`ErrorKind::args`]): a central monta o texto no idioma
//! do usuário. [`std::fmt::Display`] dá uma versão curta para o registro.

/// O que está errado no arquivo.
#[derive(Debug, Clone, PartialEq)]
pub enum ErrorKind {
    /// Passa de [`super::LIMIT`].
    TooLarge,
    /// Não é texto UTF-8.
    NotText,
    /// A linha não é `pub const CAMPO: tipo = valor;` nem comentário.
    Syntax,
    UnknownField(String),
    WrongType {
        field: String,
        expected: &'static str,
    },
    BadLiteral {
        field: String,
        expected: &'static str,
    },
    Repeated(String),
    Missing(String),
    /// O campo não cabe neste tipo de arquivo (ex.: `ISLAND_*` num widget).
    Incompatible {
        field: String,
        kind: String,
    },
    UnknownKind(String),
    /// `SONIVITRA` não condiz com o conteúdo (1 sem efeitos, 2 com).
    Version {
        expected: u32,
    },
    /// Feito por uma versão mais nova do programa.
    NewerVersion(u32),
    Name,
    /// Valor fora da lista aceita.
    Option {
        field: String,
        options: String,
    },
    Range {
        field: String,
        min: f32,
        max: f32,
    },
    Step {
        field: String,
        step: f32,
    },
    Color(String),
    /// Caixa fora do desenho ou menor que 8 × 8.
    Rect {
        field: String,
        width: f32,
        height: f32,
    },
    Size,
    /// Efeito que não se aplica a este tipo (movimento num widget, ou um
    /// componente com efeito de outra categoria).
    FxNotHere {
        fx: String,
        kind: String,
    },
}

impl ErrorKind {
    /// Código estável, para a tradução.
    pub fn code(&self) -> &'static str {
        match self {
            Self::TooLarge => "too_large",
            Self::NotText => "not_text",
            Self::Syntax => "syntax",
            Self::UnknownField(_) => "unknown_field",
            Self::WrongType { .. } => "wrong_type",
            Self::BadLiteral { .. } => "bad_literal",
            Self::Repeated(_) => "repeated",
            Self::Missing(_) => "missing",
            Self::Incompatible { .. } => "incompatible",
            Self::UnknownKind(_) => "unknown_kind",
            Self::Version { .. } => "version",
            Self::NewerVersion(_) => "newer_version",
            Self::Name => "name",
            Self::Option { .. } => "option",
            Self::Range { .. } => "range",
            Self::Step { .. } => "step",
            Self::Color(_) => "color",
            Self::Rect { .. } => "rect",
            Self::Size => "size",
            Self::FxNotHere { .. } => "fx_not_here",
        }
    }

    /// Valores para a mensagem, como pares `{nome}` → texto.
    pub fn args(&self) -> Vec<(&'static str, String)> {
        let num = |n: f32| {
            if n.fract() == 0.0 {
                format!("{n:.0}")
            } else {
                format!("{n}")
            }
        };
        match self {
            Self::UnknownField(f) | Self::Repeated(f) | Self::Missing(f) | Self::Color(f) => {
                vec![("field", f.clone())]
            }
            Self::WrongType { field, expected } | Self::BadLiteral { field, expected } => {
                vec![("field", field.clone()), ("type", (*expected).into())]
            }
            Self::Incompatible { field, kind } => {
                vec![("field", field.clone()), ("kind", kind.clone())]
            }
            Self::UnknownKind(k) => vec![("kind", k.clone())],
            Self::Version { expected } => vec![("version", expected.to_string())],
            Self::NewerVersion(v) => vec![("version", v.to_string())],
            Self::Option { field, options } => {
                vec![("field", field.clone()), ("options", options.clone())]
            }
            Self::Range { field, min, max } => vec![
                ("field", field.clone()),
                ("min", num(*min)),
                ("max", num(*max)),
            ],
            Self::Step { field, step } => vec![("field", field.clone()), ("step", num(*step))],
            Self::Rect {
                field,
                width,
                height,
            } => vec![
                ("field", field.clone()),
                ("width", num(*width)),
                ("height", num(*height)),
            ],
            Self::FxNotHere { fx, kind } => vec![("fx", fx.clone()), ("kind", kind.clone())],
            Self::TooLarge | Self::NotText | Self::Syntax | Self::Name | Self::Size => vec![],
        }
    }
}

/// Erro com a linha (quando o problema está numa linha).
#[derive(Debug, Clone, PartialEq)]
pub struct PortableError {
    pub line: Option<usize>,
    pub kind: ErrorKind,
}

impl PortableError {
    pub fn new(line: Option<usize>, kind: ErrorKind) -> Self {
        Self { line, kind }
    }
}

impl std::fmt::Display for PortableError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        if let Some(l) = self.line {
            write!(f, "linha {l}: ")?;
        }
        write!(f, "{}", self.kind.code())?;
        for (k, v) in self.kind.args() {
            write!(f, " {k}={v}")?;
        }
        Ok(())
    }
}

impl std::error::Error for PortableError {}
