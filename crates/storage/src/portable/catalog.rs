//! Estilos oficiais embutidos no executável, no mesmo formato `.rs` de um
//! arquivo importado (lidos pelo mesmo leitor, uma vez, no primeiro uso).
//!
//! Cada estilo tem uma chave estável (`catalog:orbita`), gravada em
//! `design.preset` (widget) ou `island.style` (ilha) para a galeria marcar
//! o estilo aplicado. As chaves não mudam com o nome mostrado.

use std::sync::OnceLock;

use super::{Portable, PortableIsland, PortableWidget};

/// Prefixo das chaves do catálogo.
pub const PREFIX: &str = "catalog:";

/// Chaves e textos, na ordem da galeria. Widgets e ilhas usam as mesmas
/// chaves (a ilha e o widget de mesmo nome combinam).
const FILES: [(&str, &str, &str); 7] = [
    (
        "orbita",
        include_str!("../../presets/widgets/orbita.rs"),
        include_str!("../../presets/islands/orbita.rs"),
    ),
    (
        "mare",
        include_str!("../../presets/widgets/mare.rs"),
        include_str!("../../presets/islands/mare.rs"),
    ),
    (
        "pulso",
        include_str!("../../presets/widgets/pulso.rs"),
        include_str!("../../presets/islands/pulso.rs"),
    ),
    (
        "fluent11",
        include_str!("../../presets/widgets/fluent-11.rs"),
        include_str!("../../presets/islands/fluent-11.rs"),
    ),
    (
        "metro",
        include_str!("../../presets/widgets/metro.rs"),
        include_str!("../../presets/islands/metro.rs"),
    ),
    (
        "material",
        include_str!("../../presets/widgets/material-you.rs"),
        include_str!("../../presets/islands/material-you.rs"),
    ),
    (
        "aqua",
        include_str!("../../presets/widgets/aqua.rs"),
        include_str!("../../presets/islands/aqua.rs"),
    ),
];

/// Chaves do catálogo (sem o prefixo), na ordem da galeria.
pub const KEYS: [&str; 7] = {
    let mut keys = [""; 7];
    let mut i = 0;
    while i < FILES.len() {
        keys[i] = FILES[i].0;
        i += 1;
    }
    keys
};

/// `true` se `id` é a chave completa (`catalog:…`) de um estilo do catálogo.
pub fn is_key(id: &str) -> bool {
    id.strip_prefix(PREFIX).is_some_and(|k| KEYS.contains(&k))
}

/// Chave completa de `key`.
pub fn full_key(key: &str) -> String {
    format!("{PREFIX}{key}")
}

/// Um estilo oficial.
pub struct Entry<T> {
    /// Chave sem o prefixo (ex.: `orbita`).
    pub key: &'static str,
    pub file: T,
}

struct Catalog {
    widgets: Vec<Entry<PortableWidget>>,
    islands: Vec<Entry<PortableIsland>>,
}

fn catalog() -> &'static Catalog {
    static CATALOG: OnceLock<Catalog> = OnceLock::new();
    CATALOG.get_or_init(|| {
        let mut widgets = Vec::new();
        let mut islands = Vec::new();
        for (key, widget, island) in FILES {
            // Os textos são conferidos pelos testes; um erro aqui só tira o
            // estilo da galeria.
            if let Ok(Portable::Widget(file)) = super::parse(widget) {
                widgets.push(Entry { key, file: *file });
            }
            if let Ok(Portable::Island(file)) = super::parse(island) {
                islands.push(Entry { key, file: *file });
            }
        }
        Catalog { widgets, islands }
    })
}

/// Widgets oficiais, na ordem da galeria.
pub fn widgets() -> &'static [Entry<PortableWidget>] {
    &catalog().widgets
}

/// Ilhas oficiais, na ordem da galeria.
pub fn islands() -> &'static [Entry<PortableIsland>] {
    &catalog().islands
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn catalogo_completo_e_valido() {
        let mut seen = std::collections::HashSet::new();
        for (key, widget, island) in FILES {
            assert!(seen.insert(key), "chave repetida: {key}");
            assert!(
                key.chars()
                    .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit()),
                "{key}"
            );
            assert!(
                matches!(super::super::parse(widget), Ok(Portable::Widget(_))),
                "{key}"
            );
            assert!(
                matches!(super::super::parse(island), Ok(Portable::Island(_))),
                "{key}"
            );
        }
        assert_eq!(widgets().len(), FILES.len());
        assert_eq!(islands().len(), FILES.len());
        assert!(is_key("catalog:orbita"));
        assert!(!is_key("orbita") && !is_key("catalog:outro"));
    }
}
