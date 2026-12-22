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

/// Grupos da galeria, na ordem em que aparecem. Os essenciais são os
/// genéricos (cores da capa, sem tema fixo).
pub const GROUPS: [&str; 6] = ["generic", "os", "themes", "oled", "catppuccin", "creative"];

/// Chave, grupo e texto de cada estilo, na ordem da galeria. Um widget e
/// uma ilha de mesma chave combinam.
pub(crate) const WIDGETS: [(&str, &str, &str); 84] = [
    (
        "padrao",
        "generic",
        include_str!("../../presets/widgets/padrao.rs"),
    ),
    (
        "papeldeparede",
        "generic",
        include_str!("../../presets/widgets/papeldeparede.rs"),
    ),
    (
        "minimo",
        "generic",
        include_str!("../../presets/widgets/minimo.rs"),
    ),
    (
        "player",
        "generic",
        include_str!("../../presets/widgets/player.rs"),
    ),
    (
        "letras",
        "generic",
        include_str!("../../presets/widgets/letras.rs"),
    ),
    (
        "romanizacao",
        "generic",
        include_str!("../../presets/widgets/romanizacao.rs"),
    ),
    (
        "vinil",
        "generic",
        include_str!("../../presets/widgets/vinil.rs"),
    ),
    (
        "palco",
        "generic",
        include_str!("../../presets/widgets/palco.rs"),
    ),
    (
        "estudio",
        "generic",
        include_str!("../../presets/widgets/estudio.rs"),
    ),
    (
        "ambiente",
        "generic",
        include_str!("../../presets/widgets/ambiente.rs"),
    ),
    (
        "neon",
        "generic",
        include_str!("../../presets/widgets/neon.rs"),
    ),
    (
        "fluent11",
        "os",
        include_str!("../../presets/widgets/fluent-11.rs"),
    ),
    (
        "fluentacrilico",
        "os",
        include_str!("../../presets/widgets/fluentacrilico.rs"),
    ),
    (
        "fluentcompacto",
        "os",
        include_str!("../../presets/widgets/fluentcompacto.rs"),
    ),
    (
        "fluentonda",
        "os",
        include_str!("../../presets/widgets/fluentonda.rs"),
    ),
    (
        "fluentcapa",
        "os",
        include_str!("../../presets/widgets/fluentcapa.rs"),
    ),
    (
        "fluentletras",
        "os",
        include_str!("../../presets/widgets/fluentletras.rs"),
    ),
    (
        "fluentmica",
        "os",
        include_str!("../../presets/widgets/fluentmica.rs"),
    ),
    (
        "fluentvertical",
        "os",
        include_str!("../../presets/widgets/fluentvertical.rs"),
    ),
    (
        "metro",
        "os",
        include_str!("../../presets/widgets/metro.rs"),
    ),
    (
        "metrocapa",
        "os",
        include_str!("../../presets/widgets/metrocapa.rs"),
    ),
    (
        "metroclaro",
        "os",
        include_str!("../../presets/widgets/metroclaro.rs"),
    ),
    (
        "metroletras",
        "os",
        include_str!("../../presets/widgets/metroletras.rs"),
    ),
    (
        "metrotile",
        "os",
        include_str!("../../presets/widgets/metrotile.rs"),
    ),
    (
        "metrozune",
        "os",
        include_str!("../../presets/widgets/metrozune.rs"),
    ),
    (
        "material",
        "os",
        include_str!("../../presets/widgets/material-you.rs"),
    ),
    (
        "materialinvertido",
        "os",
        include_str!("../../presets/widgets/materialinvertido.rs"),
    ),
    (
        "materialcapa",
        "os",
        include_str!("../../presets/widgets/materialcapa.rs"),
    ),
    (
        "materialexpressivo",
        "os",
        include_str!("../../presets/widgets/materialexpressivo.rs"),
    ),
    (
        "materialmatcha",
        "os",
        include_str!("../../presets/widgets/materialmatcha.rs"),
    ),
    (
        "materialpessego",
        "os",
        include_str!("../../presets/widgets/materialpessego.rs"),
    ),
    ("aqua", "os", include_str!("../../presets/widgets/aqua.rs")),
    (
        "aquacurva",
        "os",
        include_str!("../../presets/widgets/aquacurva.rs"),
    ),
    (
        "aquacapa",
        "os",
        include_str!("../../presets/widgets/aquacapa.rs"),
    ),
    (
        "aqualiquid",
        "os",
        include_str!("../../presets/widgets/aqualiquid.rs"),
    ),
    (
        "aquasonoma",
        "os",
        include_str!("../../presets/widgets/aquasonoma.rs"),
    ),
    (
        "aquaios",
        "os",
        include_str!("../../presets/widgets/aquaios.rs"),
    ),
    (
        "aurora",
        "themes",
        include_str!("../../presets/widgets/aurora.rs"),
    ),
    (
        "verdenoite",
        "themes",
        include_str!("../../presets/widgets/verdenoite.rs"),
    ),
    (
        "nord",
        "themes",
        include_str!("../../presets/widgets/nord.rs"),
    ),
    (
        "dracula",
        "themes",
        include_str!("../../presets/widgets/dracula.rs"),
    ),
    (
        "catppuccin",
        "themes",
        include_str!("../../presets/widgets/catppuccin.rs"),
    ),
    (
        "gruvbox",
        "themes",
        include_str!("../../presets/widgets/gruvbox.rs"),
    ),
    (
        "tokyonight",
        "themes",
        include_str!("../../presets/widgets/tokyonight.rs"),
    ),
    (
        "cyberpunk",
        "themes",
        include_str!("../../presets/widgets/cyberpunk.rs"),
    ),
    (
        "aero",
        "themes",
        include_str!("../../presets/widgets/aero.rs"),
    ),
    (
        "pontos",
        "themes",
        include_str!("../../presets/widgets/pontos.rs"),
    ),
    (
        "papel",
        "themes",
        include_str!("../../presets/widgets/papel.rs"),
    ),
    (
        "solarized",
        "themes",
        include_str!("../../presets/widgets/solarized.rs"),
    ),
    (
        "synthwave",
        "themes",
        include_str!("../../presets/widgets/synthwave.rs"),
    ),
    (
        "everforest",
        "themes",
        include_str!("../../presets/widgets/everforest.rs"),
    ),
    (
        "rosepine",
        "themes",
        include_str!("../../presets/widgets/rosepine.rs"),
    ),
    (
        "led",
        "themes",
        include_str!("../../presets/widgets/led.rs"),
    ),
    (
        "cassete",
        "creative",
        include_str!("../../presets/widgets/cassete.rs"),
    ),
    (
        "prisma",
        "creative",
        include_str!("../../presets/widgets/prisma.rs"),
    ),
    (
        "totem",
        "creative",
        include_str!("../../presets/widgets/totem.rs"),
    ),
    (
        "bilhete",
        "creative",
        include_str!("../../presets/widgets/bilhete.rs"),
    ),
    (
        "botanico",
        "creative",
        include_str!("../../presets/widgets/botanico.rs"),
    ),
    (
        "estudiopro",
        "creative",
        include_str!("../../presets/widgets/estudiopro.rs"),
    ),
    (
        "ctpmacchiatosafira",
        "catppuccin",
        include_str!("../../presets/widgets/ctpmacchiatosafira.rs"),
    ),
    (
        "ctpmacchiatopessego",
        "catppuccin",
        include_str!("../../presets/widgets/ctpmacchiatopessego.rs"),
    ),
    (
        "ctpmacchiatomalva",
        "catppuccin",
        include_str!("../../presets/widgets/ctpmacchiatomalva.rs"),
    ),
    (
        "ctpmacchiatoamarelo",
        "catppuccin",
        include_str!("../../presets/widgets/ctpmacchiatoamarelo.rs"),
    ),
    (
        "ctpfrappelavanda",
        "catppuccin",
        include_str!("../../presets/widgets/ctpfrappelavanda.rs"),
    ),
    (
        "ctpfrappeflamingo",
        "catppuccin",
        include_str!("../../presets/widgets/ctpfrappeflamingo.rs"),
    ),
    (
        "ctpfrappeverde",
        "catppuccin",
        include_str!("../../presets/widgets/ctpfrappeverde.rs"),
    ),
    (
        "ctpfrappemalva",
        "catppuccin",
        include_str!("../../presets/widgets/ctpfrappemalva.rs"),
    ),
    (
        "ctplattemalva",
        "catppuccin",
        include_str!("../../presets/widgets/ctplattemalva.rs"),
    ),
    (
        "ctplattepessego",
        "catppuccin",
        include_str!("../../presets/widgets/ctplattepessego.rs"),
    ),
    (
        "ctplatteteal",
        "catppuccin",
        include_str!("../../presets/widgets/ctplatteteal.rs"),
    ),
    (
        "ctplatteazul",
        "catppuccin",
        include_str!("../../presets/widgets/ctplatteazul.rs"),
    ),
    (
        "ctpmocharosa",
        "catppuccin",
        include_str!("../../presets/widgets/ctpmocharosa.rs"),
    ),
    (
        "ctpmochaazul",
        "catppuccin",
        include_str!("../../presets/widgets/ctpmochaazul.rs"),
    ),
    (
        "ctpmochacereja",
        "catppuccin",
        include_str!("../../presets/widgets/ctpmochacereja.rs"),
    ),
    (
        "ctpmochalavanda",
        "catppuccin",
        include_str!("../../presets/widgets/ctpmochalavanda.rs"),
    ),
    (
        "oledminimallimpo",
        "oled",
        include_str!("../../presets/widgets/oledminimallimpo.rs"),
    ),
    (
        "oledminimalhover",
        "oled",
        include_str!("../../presets/widgets/oledminimalhover.rs"),
    ),
    (
        "oledminimalletras",
        "oled",
        include_str!("../../presets/widgets/oledminimalletras.rs"),
    ),
    (
        "oledmonocromo",
        "oled",
        include_str!("../../presets/widgets/oledmonocromo.rs"),
    ),
    (
        "oledciano",
        "oled",
        include_str!("../../presets/widgets/oledciano.rs"),
    ),
    (
        "oledrubi",
        "oled",
        include_str!("../../presets/widgets/oledrubi.rs"),
    ),
    (
        "oledesmeralda",
        "oled",
        include_str!("../../presets/widgets/oledesmeralda.rs"),
    ),
    (
        "oledvioleta",
        "oled",
        include_str!("../../presets/widgets/oledvioleta.rs"),
    ),
    (
        "oledouro",
        "oled",
        include_str!("../../presets/widgets/oledouro.rs"),
    ),
];

pub(crate) const ISLANDS: [(&str, &str, &str); 68] = [
    (
        "iadaptativa",
        "generic",
        include_str!("../../presets/islands/iadaptativa.rs"),
    ),
    (
        "ipapeldeparede",
        "generic",
        include_str!("../../presets/islands/ipapeldeparede.rs"),
    ),
    (
        "iespectro",
        "generic",
        include_str!("../../presets/islands/iespectro.rs"),
    ),
    (
        "iletras",
        "generic",
        include_str!("../../presets/islands/iletras.rs"),
    ),
    (
        "ibolha",
        "generic",
        include_str!("../../presets/islands/ibolha.rs"),
    ),
    (
        "fluent11",
        "os",
        include_str!("../../presets/islands/fluent-11.rs"),
    ),
    (
        "metro",
        "os",
        include_str!("../../presets/islands/metro.rs"),
    ),
    (
        "material",
        "os",
        include_str!("../../presets/islands/material-you.rs"),
    ),
    ("aqua", "os", include_str!("../../presets/islands/aqua.rs")),
    (
        "icapsulaclassica",
        "os",
        include_str!("../../presets/islands/icapsulaclassica.rs"),
    ),
    (
        "iaquahover",
        "os",
        include_str!("../../presets/islands/iaquahover.rs"),
    ),
    (
        "iaquavidro",
        "os",
        include_str!("../../presets/islands/iaquavidro.rs"),
    ),
    (
        "ifluentcapa",
        "os",
        include_str!("../../presets/islands/ifluentcapa.rs"),
    ),
    (
        "ifluentclaro",
        "os",
        include_str!("../../presets/islands/ifluentclaro.rs"),
    ),
    (
        "ifluentdock",
        "os",
        include_str!("../../presets/islands/ifluentdock.rs"),
    ),
    (
        "imaterialletras",
        "os",
        include_str!("../../presets/islands/imaterialletras.rs"),
    ),
    (
        "imaterialclaro",
        "os",
        include_str!("../../presets/islands/imaterialclaro.rs"),
    ),
    (
        "imatcha",
        "os",
        include_str!("../../presets/islands/imatcha.rs"),
    ),
    (
        "imetrobarra",
        "os",
        include_str!("../../presets/islands/imetrobarra.rs"),
    ),
    (
        "imetroespectro",
        "os",
        include_str!("../../presets/islands/imetroespectro.rs"),
    ),
    (
        "izune",
        "os",
        include_str!("../../presets/islands/izune.rs"),
    ),
    (
        "iverdenoite",
        "themes",
        include_str!("../../presets/islands/iverdenoite.rs"),
    ),
    (
        "isynthwave",
        "themes",
        include_str!("../../presets/islands/isynthwave.rs"),
    ),
    (
        "irosepine",
        "themes",
        include_str!("../../presets/islands/irosepine.rs"),
    ),
    (
        "ieverforest",
        "themes",
        include_str!("../../presets/islands/ieverforest.rs"),
    ),
    (
        "ipontos",
        "themes",
        include_str!("../../presets/islands/ipontos.rs"),
    ),
    (
        "iled",
        "themes",
        include_str!("../../presets/islands/iled.rs"),
    ),
    (
        "ihorizonte",
        "themes",
        include_str!("../../presets/islands/ihorizonte.rs"),
    ),
    (
        "iorbita",
        "creative",
        include_str!("../../presets/islands/iorbita.rs"),
    ),
    (
        "ivinil",
        "creative",
        include_str!("../../presets/islands/ivinil.rs"),
    ),
    (
        "ieclipse",
        "creative",
        include_str!("../../presets/islands/ieclipse.rs"),
    ),
    (
        "ikaraoke",
        "creative",
        include_str!("../../presets/islands/ikaraoke.rs"),
    ),
    (
        "ilateral",
        "creative",
        include_str!("../../presets/islands/ilateral.rs"),
    ),
    (
        "iorigami",
        "creative",
        include_str!("../../presets/islands/iorigami.rs"),
    ),
    (
        "icapsula",
        "creative",
        include_str!("../../presets/islands/icapsula.rs"),
    ),
    (
        "igota",
        "creative",
        include_str!("../../presets/islands/igota.rs"),
    ),
    (
        "iesticar",
        "creative",
        include_str!("../../presets/islands/iesticar.rs"),
    ),
    (
        "ictpmacchiatoteal",
        "catppuccin",
        include_str!("../../presets/islands/ictpmacchiatoteal.rs"),
    ),
    (
        "ictpmacchiatosafira",
        "catppuccin",
        include_str!("../../presets/islands/ictpmacchiatosafira.rs"),
    ),
    (
        "ictpmacchiatopessego",
        "catppuccin",
        include_str!("../../presets/islands/ictpmacchiatopessego.rs"),
    ),
    (
        "ictpmacchiatomalva",
        "catppuccin",
        include_str!("../../presets/islands/ictpmacchiatomalva.rs"),
    ),
    (
        "ictpfrappeceu",
        "catppuccin",
        include_str!("../../presets/islands/ictpfrappeceu.rs"),
    ),
    (
        "ictpfrappelavanda",
        "catppuccin",
        include_str!("../../presets/islands/ictpfrappelavanda.rs"),
    ),
    (
        "ictpfrappeflamingo",
        "catppuccin",
        include_str!("../../presets/islands/ictpfrappeflamingo.rs"),
    ),
    (
        "ictpfrappeverde",
        "catppuccin",
        include_str!("../../presets/islands/ictpfrappeverde.rs"),
    ),
    (
        "ictplatterosa",
        "catppuccin",
        include_str!("../../presets/islands/ictplatterosa.rs"),
    ),
    (
        "ictplattemalva",
        "catppuccin",
        include_str!("../../presets/islands/ictplattemalva.rs"),
    ),
    (
        "ictplattepessego",
        "catppuccin",
        include_str!("../../presets/islands/ictplattepessego.rs"),
    ),
    (
        "ictplatteteal",
        "catppuccin",
        include_str!("../../presets/islands/ictplatteteal.rs"),
    ),
    (
        "ictpmochaeclipse",
        "catppuccin",
        include_str!("../../presets/islands/ictpmochaeclipse.rs"),
    ),
    (
        "ictpmocharosa",
        "catppuccin",
        include_str!("../../presets/islands/ictpmocharosa.rs"),
    ),
    (
        "ictpmochaazul",
        "catppuccin",
        include_str!("../../presets/islands/ictpmochaazul.rs"),
    ),
    (
        "ictpmochacereja",
        "catppuccin",
        include_str!("../../presets/islands/ictpmochacereja.rs"),
    ),
    (
        "ioledminpilula",
        "oled",
        include_str!("../../presets/islands/ioledminpilula.rs"),
    ),
    (
        "ioledminnotch",
        "oled",
        include_str!("../../presets/islands/ioledminnotch.rs"),
    ),
    (
        "ioledminletras",
        "oled",
        include_str!("../../presets/islands/ioledminletras.rs"),
    ),
    (
        "ioledcapsula",
        "oled",
        include_str!("../../presets/islands/ioledcapsula.rs"),
    ),
    (
        "ioledrubi",
        "oled",
        include_str!("../../presets/islands/ioledrubi.rs"),
    ),
    (
        "ioledbolha",
        "oled",
        include_str!("../../presets/islands/ioledbolha.rs"),
    ),
    (
        "ioledkaraoke",
        "oled",
        include_str!("../../presets/islands/ioledkaraoke.rs"),
    ),
    (
        "iolededitorial",
        "oled",
        include_str!("../../presets/islands/iolededitorial.rs"),
    ),
    (
        "ioledcinema",
        "oled",
        include_str!("../../presets/islands/ioledcinema.rs"),
    ),
    (
        "ioledpalco",
        "oled",
        include_str!("../../presets/islands/ioledpalco.rs"),
    ),
    (
        "ioledrubiltr",
        "oled",
        include_str!("../../presets/islands/ioledrubiltr.rs"),
    ),
    (
        "ioledsakura",
        "oled",
        include_str!("../../presets/islands/ioledsakura.rs"),
    ),
    (
        "ioledtokyo",
        "oled",
        include_str!("../../presets/islands/ioledtokyo.rs"),
    ),
    (
        "ioledesmeroman",
        "oled",
        include_str!("../../presets/islands/ioledesmeroman.rs"),
    ),
    (
        "ioledouroroman",
        "oled",
        include_str!("../../presets/islands/ioledouroroman.rs"),
    ),
];

/// Estilo com que um widget novo nasce.
pub const NEW_WIDGET: &str = "padrao";
/// Estilo com que uma ilha nova nasce.
pub const NEW_ISLAND: &str = "iadaptativa";

/// `true` se `id` é a chave completa (`catalog:…`) de um estilo do catálogo.
pub fn is_key(id: &str) -> bool {
    id.strip_prefix(PREFIX).is_some_and(|k| {
        WIDGETS.iter().any(|(w, _, _)| *w == k) || ISLANDS.iter().any(|(i, _, _)| *i == k)
    })
}

/// Chave completa de `key`.
pub fn full_key(key: &str) -> String {
    format!("{PREFIX}{key}")
}

/// As cores da ilha `style`, se ela está com um estilo oficial sem mudança:
/// as de agora, que podem ter sido corrigidas depois de ele ser aplicado.
pub(crate) fn refresh_island(island: &mut crate::Island) {
    let found = island.style.strip_prefix(PREFIX).and_then(|k| {
        let (_, _, text) = ISLANDS.iter().find(|(i, _, _)| *i == k)?;
        super::parse(text).ok()
    });
    if let Some(Portable::Island(file)) = found {
        island.color = file.island.color;
        island.spectrum_color = file.island.spectrum_color;
        island.text_color = file.island.text_color;
        island.highlight_color = file.island.highlight_color;
        island.own = crate::LineColors::of(&file.appearance.custom);
    }
}

/// Um estilo oficial.
pub struct Entry<T> {
    /// Chave sem o prefixo (ex.: `padrao`).
    pub key: &'static str,
    /// Grupo na galeria (um de [`GROUPS`]).
    pub group: &'static str,
    pub file: T,
}

struct Catalog {
    widgets: Vec<Entry<PortableWidget>>,
    islands: Vec<Entry<PortableIsland>>,
}

fn catalog() -> &'static Catalog {
    static CATALOG: OnceLock<Catalog> = OnceLock::new();
    CATALOG.get_or_init(|| {
        // Os textos são conferidos pelos testes; um erro aqui só tira o
        // estilo da galeria.
        let widgets = WIDGETS
            .iter()
            .filter_map(|&(key, group, text)| match super::parse(text) {
                Ok(Portable::Widget(file)) => Some(Entry {
                    key,
                    group,
                    file: *file,
                }),
                _ => None,
            })
            .collect();
        let islands = ISLANDS
            .iter()
            .filter_map(|&(key, group, text)| match super::parse(text) {
                Ok(Portable::Island(file)) => Some(Entry {
                    key,
                    group,
                    file: *file,
                }),
                _ => None,
            })
            .collect();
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

    /// Um estilo com cores próprias as usa na ilha recolhida, e a letra se lê
    /// sobre o fundo dele. Os OLED são pretos por inteiro.
    #[test]
    fn ilhas_usam_as_cores_do_estilo() {
        let lum = |hex: &str| {
            let (r, g, b) = crate::parse_hex(hex).unwrap();
            let c = |v: u8| {
                let v = f64::from(v) / 255.0;
                if v <= 0.03928 {
                    v / 12.92
                } else {
                    ((v + 0.055) / 1.055).powf(2.4)
                }
            };
            0.2126 * c(r) + 0.7152 * c(g) + 0.0722 * c(b)
        };
        for e in islands() {
            let (i, c) = (&e.file.island, &e.file.appearance.custom);
            if c.background.is_empty() {
                continue;
            }
            let color = if e.group == "oled" { "black" } else { "style" };
            assert_eq!(i.color, color, "{}", e.key);
            assert_eq!(i.spectrum_color, "style", "{}", e.key);
            let (a, b) = (lum(&c.background), lum(&i.text_color));
            let ratio = (a.max(b) + 0.05) / (a.min(b) + 0.05);
            assert!(ratio >= 4.5, "{}: {ratio:.1}", e.key);
        }
        // Na área de trabalho, quem tem cores próprias tem todas.
        for e in widgets().iter().filter(|e| e.group != "generic") {
            let c = &e.file.appearance.custom;
            for k in [
                "background",
                "text",
                "artist",
                "lyrics",
                "highlight",
                "spectrum",
                "buttons",
            ] {
                assert!(!c.get(k).is_empty(), "{}: {k}", e.key);
            }
        }
    }

    #[test]
    fn catalogo_completo_e_valido() {
        for (list, island) in [(&WIDGETS[..], false), (&ISLANDS[..], true)] {
            let mut seen = std::collections::HashSet::new();
            for &(key, group, text) in list {
                assert!(seen.insert(key), "chave repetida: {key}");
                assert!(GROUPS.contains(&group), "{key}: grupo {group}");
                assert!(
                    key.chars()
                        .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit()),
                    "{key}"
                );
                match super::super::parse(text) {
                    Ok(Portable::Island(_)) if island => {}
                    Ok(Portable::Widget(_)) if !island => {}
                    Ok(_) => panic!("{key}: tipo errado"),
                    Err(e) => panic!("{key}: {e:?}"),
                }
            }
        }
        assert_eq!(widgets().len(), WIDGETS.len());
        assert_eq!(islands().len(), ISLANDS.len());
        assert!(is_key("catalog:padrao") && is_key("catalog:iadaptativa"));
        assert!(
            widgets()
                .iter()
                .any(|e| e.key == NEW_WIDGET && e.group == "generic")
        );
        assert!(
            islands()
                .iter()
                .any(|e| e.key == NEW_ISLAND && e.group == "generic")
        );
        assert!(!is_key("padrao") && !is_key("catalog:outro"));
    }
}
