//! Wallpaper Engine: o `config.json` dele, na pasta do programa, diz qual é o
//! papel de parede de cada monitor; ao lado de cada um há um `project.json` com
//! a imagem de prévia e a cor escolhida pelo autor (`schemecolor`).

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::time::SystemTime;

use serde_json::Value;

use super::{Found, Screen, json, plain};
use crate::appearance::Rgb;

type Cache = HashMap<PathBuf, (Option<SystemTime>, Option<Value>)>;

/// O arquivo pode ter megabytes: só é lido de novo quando muda.
static CONFIG: Mutex<Option<Cache>> = Mutex::new(None);

pub(super) fn read(dir: &Path, screens: &[Screen]) -> Option<Vec<Option<Found>>> {
    let path = dir.join("config.json");
    let when = std::fs::metadata(&path).and_then(|m| m.modified()).ok();
    let mut guard = CONFIG.lock().ok()?;
    let cache = guard.get_or_insert_default();
    if cache.get(&path).is_none_or(|(t, _)| *t != when) {
        cache.insert(path.clone(), (when, json(&path)));
    }
    let config = cache.get(&path)?.1.as_ref()?;
    let user = std::env::var("USERNAME").unwrap_or_default();
    Some(selected(config, &user, dir, screens))
}

/// O valor da chave `key`, sem diferenciar maiúsculas.
fn get<'a>(v: &'a Value, key: &str) -> Option<&'a Value> {
    v.as_object()?
        .iter()
        .find(|(k, _)| k.eq_ignore_ascii_case(key))
        .map(|(_, v)| v)
}

/// O primeiro objeto com a chave `key`, em qualquer profundidade (o lugar
/// dela muda entre as versões do programa).
fn find<'a>(v: &'a Value, key: &str) -> Option<&'a Value> {
    match v {
        Value::Object(map) => get(v, key).or_else(|| map.values().find_map(|v| find(v, key))),
        Value::Array(list) => list.iter().find_map(|v| find(v, key)),
        _ => None,
    }
}

/// O que cada monitor mostra, na ordem de `screens`.
fn selected(config: &Value, user: &str, dir: &Path, screens: &[Screen]) -> Vec<Option<Found>> {
    // Uma parte por usuário do Windows; sem a dele, a primeira que servir.
    let own = get(config, user).into_iter();
    let all = config.as_object().into_iter().flat_map(|m| m.values());
    let chosen = own.chain(all).find_map(|section| {
        let now = find(section, "selectedwallpapers")?.as_object()?;
        (!now.is_empty()).then_some((section, now))
    });
    let Some((section, now)) = chosen else {
        return vec![None; screens.len()];
    };
    let entries: Vec<(String, &Value)> = now.iter().map(|(k, v)| (plain(k), v)).collect();
    screens
        .iter()
        .enumerate()
        .map(|(i, s)| {
            // O nome do aparelho (de hoje) ou `Monitor0`, `Monitor1`… (de antes).
            // Um só para todos os monitores: esticado ou repetido.
            let by_path = plain(&s.path);
            let by_index = format!("monitor{i}");
            let entry = entries
                .iter()
                .find(|(k, _)| !by_path.is_empty() && *k == by_path)
                .or_else(|| entries.iter().find(|(k, _)| *k == by_index))
                .or_else(|| (entries.len() == 1).then(|| &entries[0]))?;
            let file = file_of(entry.1)?;
            Some(project(section, &entry.0, &file, dir))
        })
        .collect()
}

/// O arquivo principal da escolha de um monitor; numa lista de reprodução sem
/// o atual, o primeiro dela.
fn file_of(entry: &Value) -> Option<String> {
    let text = |v: &Value| {
        let s = v.as_str().or_else(|| get(v, "file")?.as_str())?;
        (!s.trim().is_empty()).then(|| s.to_string())
    };
    text(entry).or_else(|| {
        let items = get(get(entry, "playlist")?, "items")?.as_array()?;
        items.iter().find_map(text)
    })
}

/// A prévia e as cores do papel de parede cujo arquivo principal é `file`.
fn project(section: &Value, monitor: &str, file: &str, dir: &Path) -> Found {
    let main = PathBuf::from(file.replace('/', "\\"));
    let main = if main.is_absolute() {
        main
    } else {
        dir.join(main)
    };
    // O `project.json` fica na pasta dele ou um pouco acima.
    let home = main
        .ancestors()
        .take(4)
        .find(|d| d.join("project.json").is_file());
    let info = home.and_then(|d| json(&d.join("project.json")));
    let preview = home.and_then(|d| {
        let named = info
            .as_ref()
            .and_then(|i| get(i, "preview")?.as_str())
            .map(|n| d.join(n));
        let usual = ["preview.jpg", "preview.png", "preview.gif"].map(|n| d.join(n));
        named.into_iter().chain(usual).find(|p| p.is_file())
    });
    let declared = info
        .as_ref()
        .and_then(|i| find(i, "schemecolor"))
        .and_then(color);
    // Sem projeto, é um arquivo qualquer do usuário (um vídeo, uma imagem).
    let alone = (home.is_none() && main.is_file()).then_some(main);
    Found {
        file: preview.or(alone),
        chosen: changed(section, monitor, file),
        declared,
    }
}

/// A cor que o usuário mudou neste papel de parede (e neste monitor).
fn changed(section: &Value, monitor: &str, file: &str) -> Option<Rgb> {
    let all = find(section, "wproperties")?.as_object()?;
    let file = plain(file);
    let (_, own) = all.iter().find(|(k, _)| plain(k) == file)?;
    let here = own.as_object()?.iter().find(|(k, _)| plain(k) == monitor);
    find(here.map_or(own, |(_, v)| v), "schemecolor").and_then(color)
}

/// `"0.1 0.5 1"` (ou `{ "value": … }`) → cor. O preto é o valor de quem não
/// escolheu nada.
fn color(v: &Value) -> Option<Rgb> {
    let text = v.as_str().or_else(|| get(v, "value")?.as_str())?;
    let n: Vec<f32> = text
        .split_whitespace()
        .map(|p| p.parse().ok())
        .collect::<Option<_>>()?;
    let [r, g, b] = n.get(..3)?.try_into().ok()?;
    let byte = |v: f32| (v.clamp(0.0, 1.0) * 255.0).round() as u8;
    let c = (byte(r), byte(g), byte(b));
    (c != (0, 0, 0)).then_some(c)
}

#[cfg(test)]
mod tests {
    use super::super::screen;
    use super::*;

    const PATH: &str =
        r"\\?\DISPLAY#GSM5A90#5&1fc1427d&6&UID4352#{e6f07b5f-ee97-4a90-b076-33f57bf4eaa7}";

    struct Temp(PathBuf);

    impl Temp {
        fn new(name: &str) -> Self {
            let d =
                std::env::temp_dir().join(format!("sonivitra-we-{name}-{}", std::process::id()));
            let _ = std::fs::remove_dir_all(&d);
            std::fs::create_dir_all(&d).unwrap();
            Self(d)
        }

        fn write(&self, path: &str, text: &str) -> String {
            let p = self.0.join(path);
            std::fs::create_dir_all(p.parent().unwrap()).unwrap();
            std::fs::write(&p, text).unwrap();
            // Como o programa grava os caminhos.
            p.display().to_string().replace('\\', "/")
        }
    }

    impl Drop for Temp {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }

    #[test]
    fn cada_monitor_com_o_dele() {
        let t = Temp::new("dois");
        let a = t.write("431960/1/scene.pkg", "");
        let b = t.write("431960/2/video.mp4", "");
        for (n, c) in [("1", "0.2 0.4 1"), ("2", "0 0 0")] {
            t.write(
                &format!("431960/{n}/project.json"),
                &format!(
                    r#"{{"preview":"preview.gif","general":{{"properties":{{"schemecolor":{{"type":"color","value":"{c}"}}}}}}}}"#
                ),
            );
            t.write(&format!("431960/{n}/preview.gif"), "gif");
        }
        // O nome do aparelho vem com as barras para o outro lado.
        let config = serde_json::json!({ "gabi": {
            "general": { "language": "pt" },
            "wproperties": { b.clone(): { "Monitor1": { "schemecolor": "1 0.5 0" } } },
            "wallpaperconfig": { "selectedwallpapers": {
                PATH.replace('\\', "/"): { "file": a, "playlist": { "items": [] } },
                "Monitor1": { "file": b }
            } } }, "version": 1 });
        let screens = [
            screen(r"\\.\DISPLAY1", PATH, true),
            screen(r"\\.\DISPLAY2", "", false),
        ];
        let found = selected(&config, "Gabi", &t.0, &screens);
        let one = found[0].as_ref().unwrap();
        assert_eq!(one.file, Some(t.0.join(r"431960\1\preview.gif")));
        assert_eq!((one.declared, one.chosen), (Some((51, 102, 255)), None));
        let two = found[1].as_ref().unwrap();
        assert_eq!(two.file, Some(t.0.join(r"431960\2\preview.gif")));
        // Preto = não escolhida pelo autor; a do usuário vale.
        assert_eq!((two.declared, two.chosen), (None, Some((255, 128, 0))));
    }

    #[test]
    fn lista_arquivo_solto_e_nada_escolhido() {
        let t = Temp::new("lista");
        let v = t.write("videos/mar.mp4", "");
        let s = [screen(r"\\.\DISPLAY1", PATH, true)];
        // Um só, com outro nome: vale para o monitor que houver.
        for items in [
            serde_json::json!([v.clone()]),
            serde_json::json!([{ "file": v }]),
        ] {
            let config = serde_json::json!({ "outro": { "WallpaperConfig": {
                "SelectedWallpapers": { "Monitor7": { "file": "",
                    "playlist": { "items": items } } } } } });
            let found = selected(&config, "Gabi", &t.0, &s);
            let file = found[0].as_ref().unwrap().file.clone();
            assert_eq!(file, Some(t.0.join(r"videos\mar.mp4")));
        }
        let none = serde_json::json!({ "u": { "wallpaperconfig": {} }, "version": 1 });
        assert_eq!(selected(&none, "u", &t.0, &s), [None]);
        assert_eq!(selected(&Value::Null, "u", &t.0, &s), [None]);
    }
}
