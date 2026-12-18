//! Como a configuração se divide dentro da pasta de dados:
//!
//! - `config.toml`: o geral (idioma, letras, atualizações…);
//! - `hotkeys/hotkeys.toml`: as teclas de atalho;
//! - `widgets/widget-N.toml`: um arquivo por widget (área de trabalho e barra);
//! - `widgets/styles/NN.toml`: os estilos salvos pelo usuário;
//! - `dynamic_island/island.toml` (e `island-N.toml`): as ilhas;
//! - `obs/obs-N.toml`: as janelas para o OBS.
//!
//! Arquivos antigos, com tudo junto no `config.toml`, continuam sendo lidos;
//! ao gravar de novo, tudo vai para o lugar certo.

use std::path::{Path, PathBuf};

use serde::Serialize;
use serde::de::DeserializeOwned;

use crate::{Config, Error, Hotkeys, SavedStyle, VERSION, WidgetConfig};

pub const HOTKEYS_DIR: &str = "hotkeys";
pub const WIDGETS_DIR: &str = "widgets";
pub const STYLES_DIR: &str = "styles";
pub const ISLAND_DIR: &str = "dynamic_island";
pub const OBS_DIR: &str = "obs";
const HOTKEYS_FILE: &str = "hotkeys.toml";
const ISLAND_FILE: &str = "island.toml";

/// Pasta da ilha (onde exportar e importar sugere salvar).
pub fn island_dir(config: &Path) -> PathBuf {
    folder(config).join(ISLAND_DIR)
}

fn folder(config: &Path) -> &Path {
    config.parent().unwrap_or(Path::new("."))
}

fn to_text<T: Serialize>(value: &T) -> Result<String, Error> {
    toml::to_string_pretty(value).map_err(|e| Error::Parse(e.to_string()))
}

/// Grava de forma atômica (arquivo temporário + troca), criando a pasta.
fn write(path: &Path, text: &str) -> Result<(), Error> {
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir)?;
    }
    let mut tmp = path.as_os_str().to_owned();
    tmp.push(".tmp");
    std::fs::write(&tmp, text)?;
    std::fs::rename(&tmp, path)?;
    Ok(())
}

/// Apaga os `.toml` de `dir` que não estão em `keep` (widgets removidos).
fn prune(dir: &Path, keep: &[String]) {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return;
    };
    for e in entries.filter_map(Result::ok) {
        let name = e.file_name().to_string_lossy().into_owned();
        if name.ends_with(".toml") && !keep.contains(&name) && e.path().is_file() {
            let _ = std::fs::remove_file(e.path());
        }
    }
}

/// Lê um arquivo de parte; um arquivo estragado é ignorado (com aviso), para
/// não perder o resto.
fn read_part<T: DeserializeOwned>(path: &Path) -> Option<T> {
    let text = std::fs::read_to_string(path).ok()?;
    match toml::from_str(&text) {
        Ok(v) => Some(v),
        Err(e) => {
            eprintln!("ignorando {}: {e}", path.display());
            None
        }
    }
}

/// `.toml` de `dir`, em ordem de nome.
fn tomls(dir: &Path) -> Vec<PathBuf> {
    let mut files: Vec<PathBuf> = std::fs::read_dir(dir)
        .map(|it| {
            it.filter_map(Result::ok)
                .map(|e| e.path())
                .filter(|p| p.extension().is_some_and(|x| x == "toml") && p.is_file())
                .collect()
        })
        .unwrap_or_default();
    files.sort();
    files
}

/// Grava a configuração dividida em partes. As partes vão antes do geral:
/// se algo der errado no meio, o arquivo antigo ainda vale inteiro.
pub(crate) fn save(config: &Config, path: &Path) -> Result<(), Error> {
    let dir = folder(path);
    write(
        &dir.join(HOTKEYS_DIR).join(HOTKEYS_FILE),
        &to_text(&config.hotkeys)?,
    )?;
    let widgets = dir.join(WIDGETS_DIR);
    let mut keep = Vec::new();
    for w in config.widgets.iter().filter(|w| w.placement.is_widget()) {
        let name = format!("widget-{}.toml", w.id);
        write(&widgets.join(&name), &to_text(w)?)?;
        keep.push(name);
    }
    prune(&widgets, &keep);
    let styles = widgets.join(STYLES_DIR);
    let mut keep = Vec::new();
    for (i, s) in config.styles.iter().enumerate() {
        let name = format!("{:02}.toml", i + 1);
        write(&styles.join(&name), &to_text(s)?)?;
        keep.push(name);
    }
    prune(&styles, &keep);
    // Uma ilha por arquivo; a primeira continua no nome de sempre.
    let islands = dir.join(ISLAND_DIR);
    let mut keep = Vec::new();
    for (i, w) in config.islands().enumerate() {
        let name = if i == 0 {
            ISLAND_FILE.to_string()
        } else {
            format!("island-{}.toml", w.id)
        };
        write(&islands.join(&name), &to_text(w)?)?;
        keep.push(name);
    }
    prune(&islands, &keep);
    let obs = dir.join(OBS_DIR);
    let mut keep = Vec::new();
    for w in config.obs_windows() {
        let name = format!("obs-{}.toml", w.id);
        write(&obs.join(&name), &to_text(w)?)?;
        keep.push(name);
    }
    prune(&obs, &keep);
    let general = Config {
        hotkeys: Hotkeys::default(),
        widgets: Vec::new(),
        styles: Vec::new(),
        ..config.clone()
    };
    write(path, &to_text(&general)?)
}

/// Junta as partes ao geral já lido (o que o geral já trouxer, de um arquivo
/// antigo com tudo junto, vale).
pub(crate) fn fill(config: &mut Config, path: &Path) {
    let dir = folder(path);
    if config.hotkeys.is_empty()
        && let Some(h) = read_part::<Hotkeys>(&dir.join(HOTKEYS_DIR).join(HOTKEYS_FILE))
    {
        config.hotkeys = h;
    }
    if config.widgets.is_empty() {
        let mut widgets: Vec<WidgetConfig> = tomls(&dir.join(WIDGETS_DIR))
            .iter()
            .filter_map(|p| read_part(p))
            .filter(|w: &WidgetConfig| w.placement.is_widget())
            .collect();
        widgets.sort_by_key(|w| w.id);
        // A primeira ilha (`island.toml`) vem antes das outras.
        let mut islands: Vec<(bool, u32, WidgetConfig)> = tomls(&dir.join(ISLAND_DIR))
            .iter()
            .filter_map(|p| {
                let later = p.file_name().is_none_or(|n| n != ISLAND_FILE);
                read_part::<WidgetConfig>(p).map(|w| (later, w.id, w))
            })
            .filter(|(_, _, w)| w.placement.on_island())
            .collect();
        islands.sort_by_key(|(later, id, _)| (*later, *id));
        widgets.extend(islands.into_iter().map(|(_, _, w)| w));
        let mut obs: Vec<WidgetConfig> = tomls(&dir.join(OBS_DIR))
            .iter()
            .filter_map(|p| read_part(p))
            .filter(|w: &WidgetConfig| w.placement.on_obs())
            .collect();
        obs.sort_by_key(|w| w.id);
        widgets.extend(obs);
        // Ids repetidos (arquivos copiados à mão): renumera.
        let mut seen = std::collections::HashSet::new();
        let mut next = widgets.iter().map(|w| w.id).max().unwrap_or(0) + 1;
        for w in &mut widgets {
            if !seen.insert(w.id) {
                w.id = next;
                next += 1;
            }
        }
        config.widgets = widgets;
    }
    if config.styles.is_empty() {
        config.styles = tomls(&dir.join(WIDGETS_DIR).join(STYLES_DIR))
            .iter()
            .filter_map(|p| read_part::<SavedStyle>(p))
            .collect();
    }
}

/// O arquivo geral ainda tem tudo junto (formato antigo).
pub fn is_single_file(path: &Path) -> bool {
    std::fs::read_to_string(path)
        .ok()
        .and_then(|t| t.parse::<toml::Table>().ok())
        .is_some_and(|t| {
            ["widget", "style", "hotkeys"]
                .iter()
                .any(|k| t.contains_key(*k))
        })
}

/// Ilha exportada: o widget inteiro, num arquivo próprio.
pub fn export_island(island: &WidgetConfig, path: &Path) -> Result<(), Error> {
    #[derive(Serialize)]
    struct File<'a> {
        version: u32,
        #[serde(flatten)]
        island: &'a WidgetConfig,
    }
    write(
        path,
        &to_text(&File {
            version: VERSION,
            island,
        })?,
    )
}

/// Lê uma ilha exportada (já conferida e com os valores dentro dos limites).
pub fn import_island(path: &Path) -> Result<WidgetConfig, Error> {
    let text = std::fs::read_to_string(path)?;
    let table: toml::Table = text
        .parse()
        .map_err(|e: toml::de::Error| Error::Parse(e.to_string()))?;
    if let Some(v) = table.get("version").and_then(|v| v.as_integer())
        && v > VERSION as i64
    {
        return Err(Error::NewerVersion(v as u32));
    }
    let mut w: WidgetConfig = toml::from_str(&text).map_err(|e| Error::Parse(e.to_string()))?;
    if !w.placement.on_island() {
        return Err(Error::Parse("não é uma ilha".into()));
    }
    w.sanitize();
    Ok(w)
}
