//! Lively Wallpaper: `WallpaperLayout.json` diz a pasta do papel de parede de
//! cada monitor, e o `LivelyInfo.json` de cada uma, a miniatura dele.

use std::path::{Path, PathBuf};

use serde_json::Value;

use super::{Found, Screen, json, plain};

const LAYOUT: &str = "WallpaperLayout.json";
const APP: &str = "Lively Wallpaper";

pub(super) fn read(screens: &[Screen]) -> Option<Vec<Option<Found>>> {
    let local = PathBuf::from(std::env::var_os("LOCALAPPDATA")?);
    let layout = newest(layouts(&local))?;
    Some(selected(&json(&layout)?, screens))
}

/// O do instalador e o da Microsoft Store, que guarda os dados na pasta do
/// pacote.
fn layouts(local: &Path) -> Vec<PathBuf> {
    let packages = std::fs::read_dir(local.join("Packages"))
        .into_iter()
        .flatten()
        .flatten()
        .filter(|e| {
            let name = e.file_name().to_string_lossy().to_lowercase();
            name.contains("livelywallpaper")
        })
        .map(|e| e.path().join(r"LocalCache\Local").join(APP).join(LAYOUT));
    std::iter::once(local.join(APP).join(LAYOUT))
        .chain(packages)
        .filter(|p| p.is_file())
        .collect()
}

fn newest(files: Vec<PathBuf>) -> Option<PathBuf> {
    files
        .into_iter()
        .max_by_key(|p| std::fs::metadata(p).and_then(|m| m.modified()).ok())
}

fn selected(layout: &Value, screens: &[Screen]) -> Vec<Option<Found>> {
    let entries: Vec<&Value> = layout.as_array().into_iter().flatten().collect();
    let name = |e: &Value, key: &str| {
        let screen = e.get("LivelyScreen").or_else(|| e.get("Display"))?;
        Some(plain(screen.get(key)?.as_str()?))
    };
    screens
        .iter()
        .map(|s| {
            let (path, device) = (plain(&s.path), plain(&s.device));
            let entry = entries
                .iter()
                .find(|e| !path.is_empty() && name(e, "DeviceId").as_ref() == Some(&path))
                .or_else(|| {
                    entries
                        .iter()
                        .find(|e| name(e, "DeviceName").as_ref() == Some(&device))
                })
                // Um só para todos os monitores: esticado ou repetido.
                .or_else(|| (entries.len() == 1).then(|| &entries[0]))?;
            let dir = PathBuf::from(entry.get("LivelyInfoPath")?.as_str()?);
            Some(Found {
                file: picture(&dir),
                ..Default::default()
            })
        })
        .collect()
}

/// A miniatura do papel de parede ou, sem ela, o próprio arquivo dele.
fn picture(dir: &Path) -> Option<PathBuf> {
    let info = json(&dir.join("LivelyInfo.json"))?;
    ["Thumbnail", "Preview", "FileName"]
        .into_iter()
        .filter_map(|k| info.get(k)?.as_str())
        .filter(|n| !n.trim().is_empty())
        // Um caminho inteiro toma o lugar da pasta.
        .map(|n| dir.join(n))
        .find(|p| p.is_file())
}

#[cfg(test)]
mod tests {
    use super::super::screen;
    use super::*;

    #[test]
    fn miniatura_de_cada_monitor() {
        let t = std::env::temp_dir().join(format!("sonivitra-lively-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&t);
        for (d, info) in [
            (
                "a",
                r#"{"Thumbnail":"t.jpg","Preview":"p.gif","FileName":"x.html"}"#,
            ),
            ("b", r#"{"Thumbnail":"","FileName":"v.mp4"}"#),
        ] {
            std::fs::create_dir_all(t.join(d)).unwrap();
            std::fs::write(t.join(d).join("LivelyInfo.json"), info).unwrap();
        }
        std::fs::write(t.join(r"a\t.jpg"), "").unwrap();
        std::fs::write(t.join(r"b\v.mp4"), "").unwrap();
        let layout = serde_json::json!([
            { "LivelyScreen": { "DeviceId": r"\\?\DISPLAY#B", "DeviceName": r"\\.\DISPLAY9" },
              "LivelyInfoPath": t.join("b") },
            { "LivelyScreen": { "DeviceId": "", "DeviceName": r"\\.\DISPLAY1" },
              "LivelyInfoPath": t.join("a") },
        ]);
        let s = [
            screen(r"\\.\DISPLAY1", r"\\?\DISPLAY#A", true),
            screen(r"\\.\DISPLAY2", r"\\?\display#b", false),
            screen(r"\\.\DISPLAY3", "", false),
        ];
        let found = selected(&layout, &s);
        let file = |i: usize| found[i].clone().and_then(|f| f.file);
        assert_eq!(file(0), Some(t.join(r"a\t.jpg")));
        assert_eq!(file(1), Some(t.join(r"b\v.mp4")));
        assert_eq!(found[2], None);
        let _ = std::fs::remove_dir_all(&t);
    }
}
