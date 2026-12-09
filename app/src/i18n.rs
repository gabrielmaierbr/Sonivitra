//! Textos da interface em inglês, espanhol e português do Brasil.
//!
//! Os textos ficam em `app/i18n/<idioma>.toml`, com chaves fixas. Uma chave
//! ausente num idioma cai para o inglês. Valores variáveis entram por nome
//! (`{app}`), nunca por concatenação.

use std::collections::HashMap;

use windows::Win32::Globalization::GetUserDefaultUILanguage;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Lang {
    En,
    Es,
    PtBr,
}

impl Lang {
    pub const ALL: [Lang; 3] = [Lang::En, Lang::Es, Lang::PtBr];

    /// Código salvo na configuração.
    pub fn code(self) -> &'static str {
        match self {
            Self::En => "en",
            Self::Es => "es",
            Self::PtBr => "pt-BR",
        }
    }

    pub fn from_code(code: &str) -> Option<Self> {
        Self::ALL
            .into_iter()
            .find(|l| l.code().eq_ignore_ascii_case(code))
    }

    /// Nome no próprio idioma (não se traduz).
    pub fn native_name(self) -> &'static str {
        match self {
            Self::En => "English",
            Self::Es => "Español",
            Self::PtBr => "Português (Brasil)",
        }
    }

    /// Idioma de exibição do Windows: espanhol e português pelos próprios
    /// nomes (todo português vai para o do Brasil), o resto para o inglês.
    pub fn from_windows() -> Self {
        Self::from_primary_language(unsafe { GetUserDefaultUILanguage() } & 0x3FF)
    }

    fn from_primary_language(primary: u16) -> Self {
        match primary {
            0x0A => Self::Es,
            0x16 => Self::PtBr,
            _ => Self::En,
        }
    }

    /// Escolha salva, ou o idioma do Windows se não houver.
    pub fn resolve(saved: Option<&str>) -> Self {
        saved
            .and_then(Self::from_code)
            .unwrap_or_else(Self::from_windows)
    }

    fn source(self) -> &'static str {
        match self {
            Self::En => include_str!("../i18n/en.toml"),
            Self::Es => include_str!("../i18n/es.toml"),
            Self::PtBr => include_str!("../i18n/pt-BR.toml"),
        }
    }
}

fn parse(source: &str) -> HashMap<String, String> {
    toml::from_str(source).unwrap_or_default()
}

/// Textos de um idioma.
pub struct Strings {
    pub lang: Lang,
    map: HashMap<String, String>,
    fallback: HashMap<String, String>,
}

impl Strings {
    pub fn new(lang: Lang) -> Self {
        Self {
            lang,
            map: parse(lang.source()),
            fallback: parse(Lang::En.source()),
        }
    }

    /// Texto da chave (a própria chave, se faltar até em inglês).
    pub fn get<'a>(&'a self, key: &'a str) -> &'a str {
        self.map
            .get(key)
            .or_else(|| self.fallback.get(key))
            .map_or(key, String::as_str)
    }

    /// Texto com valores: `fmt("fps.value", &[("n", "60")])`.
    pub fn fmt(&self, key: &str, args: &[(&str, &str)]) -> String {
        let mut s = self.get(key).to_string();
        for (name, value) in args {
            s = s.replace(&format!("{{{name}}}"), value);
        }
        s
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn placeholders(s: &str) -> Vec<&str> {
        let mut out: Vec<&str> = s
            .split('{')
            .skip(1)
            .filter_map(|p| p.split_once('}').map(|(n, _)| n))
            .collect();
        out.sort();
        out
    }

    #[test]
    fn todos_os_idiomas_tem_as_mesmas_chaves_e_valores() {
        let en = parse(Lang::En.source());
        assert!(en.len() > 50);
        for lang in [Lang::Es, Lang::PtBr] {
            let other = parse(lang.source());
            for (key, text) in &en {
                let t = other
                    .get(key)
                    .unwrap_or_else(|| panic!("{} sem a chave {key}", lang.code()));
                assert_eq!(placeholders(text), placeholders(t), "{} {key}", lang.code());
            }
            for key in other.keys() {
                assert!(
                    en.contains_key(key),
                    "{} tem chave a mais: {key}",
                    lang.code()
                );
            }
        }
    }

    #[test]
    fn idioma_do_windows() {
        assert_eq!(Lang::from_primary_language(0x0A), Lang::Es);
        assert_eq!(Lang::from_primary_language(0x16), Lang::PtBr);
        assert_eq!(Lang::from_primary_language(0x09), Lang::En);
        assert_eq!(Lang::from_primary_language(0x07), Lang::En);
    }

    #[test]
    fn escolha_salva_prevalece() {
        assert_eq!(Lang::resolve(Some("es")), Lang::Es);
        assert_eq!(Lang::resolve(Some("pt-br")), Lang::PtBr);
    }

    #[test]
    fn preenche_valores() {
        let s = Strings::new(Lang::PtBr);
        assert_eq!(s.fmt("fps.value", &[("n", "60")]), "60 quadros por segundo");
        assert_eq!(s.get("chave.inexistente"), "chave.inexistente");
    }
}
