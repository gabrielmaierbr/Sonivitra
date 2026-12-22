//! Importar um estilo para um widget ou para a ilha.
//!
//! O arquivo é lido e conferido; se servir, o resultado aparece na prévia
//! da página ([`Pending`]) e só vale quando o usuário aplica. Se não servir,
//! o aviso diz por quê (e em que linha, no formato `.rs`).

use std::path::Path;

use sonivitra_render::Rect;
use sonivitra_storage::WidgetConfig;
use sonivitra_storage::portable::{self, Portable, PortableError};

use crate::i18n::Strings;
use crate::settings::ui::{Ui, id};
use crate::settings::{Model, PageCtx};

/// Arquivos maiores que isto não são estilos.
const LIMIT: u64 = portable::LIMIT as u64;

/// Onde o arquivo vai entrar.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Target {
    /// Desenho e cores de um widget.
    Widget,
    /// A ilha inteira: aberta e recolhida.
    Island,
}

/// Estilo lido, esperando o usuário aplicar ou descartar.
pub(crate) struct Pending {
    pub wid: u32,
    pub name: String,
    /// Como o widget fica se aplicar.
    pub config: WidgetConfig,
    /// Aviso ao aplicar.
    pub applied: String,
}

/// Mensagem de um erro do formato `.rs`, no idioma do usuário.
pub(crate) fn error_text(s: &Strings, e: &PortableError) -> String {
    let args = e.kind.args();
    let args: Vec<(&str, &str)> = args.iter().map(|(k, v)| (*k, v.as_str())).collect();
    let text = s.fmt(&format!("portable.{}", e.kind.code()), &args);
    match e.line {
        Some(line) => s.fmt(
            "portable.line",
            &[("line", &line.to_string()), ("error", &text)],
        ),
        None => text,
    }
}

/// A ilha de um estilo, mantendo o que o formato não leva (lugar da bolha,
/// linha em pé, clique atravessando, deslocamento, tela cheia e janela
/// maximizada). A distância da borda é a do estilo; sem ela, a de sempre.
pub(crate) fn merge_island(
    keep: &sonivitra_storage::Island,
    new: sonivitra_storage::Island,
) -> sonivitra_storage::Island {
    // Os estilos são feitos para uma borda: em pé na lateral, ela continua lá
    // (se o formato do estilo existe ali).
    let stays = keep.vertical() && new.mode == "line";
    let same = new.position == keep.position && new.slide == 0.0;
    let (position, slide) = if stays || same {
        (keep.position.clone(), keep.slide)
    } else {
        (new.position.clone(), new.slide)
    };
    sonivitra_storage::Island {
        position,
        slide,
        turn: keep.turn.clone(),
        bubble_center: keep.bubble_center,
        bubble_pos: keep.bubble_pos,
        // O que a linha mostra é escolha de quem usa, a não ser que o estilo
        // peça outra coisa.
        fit_text: keep.fit_text || new.fit_text,
        fit_width: if new.fit_text {
            new.fit_width
        } else {
            keep.fit_width
        },
        no_lyrics: if new.no_lyrics == sonivitra_storage::ISLAND_NO_LYRICS[0] {
            keep.no_lyrics.clone()
        } else {
            new.no_lyrics.clone()
        },
        app_icon: keep.app_icon || new.app_icon,
        app_icon_left: if new.app_icon {
            new.app_icon_left
        } else {
            keep.app_icon_left
        },
        app_icon_size: if new.app_icon {
            new.app_icon_size
        } else {
            keep.app_icon_size
        },
        // A imagem da linha é de quem usa; a do estilo entra se não há outra.
        pictures: if keep.pictures.is_empty() {
            new.pictures.clone()
        } else {
            keep.pictures.clone()
        },
        on_top: keep.on_top,
        click_through: keep.click_through,
        click_through_all: keep.click_through_all,
        fullscreen_mouse: keep.fullscreen_mouse,
        shift: keep.shift,
        hide_fullscreen: keep.hide_fullscreen,
        hide_maximized: keep.hide_maximized,
        ..new
    }
}

/// Lê `path` para `current`; devolve o resultado ou a mensagem do erro.
pub(crate) fn read(
    s: &Strings,
    path: &Path,
    current: &WidgetConfig,
    target: Target,
) -> Result<Pending, String> {
    if std::fs::metadata(path).is_ok_and(|m| m.len() > LIMIT) {
        return Err(s.get("share.too_big").into());
    }
    let bytes = std::fs::read(path).map_err(|e| e.to_string())?;
    let text = String::from_utf8(bytes).map_err(|_| s.get("portable.not_text").to_string())?;
    let rs = path
        .extension()
        .is_some_and(|e| e.eq_ignore_ascii_case("rs"));
    let mut config = current.clone();
    let name = if rs {
        let file = portable::parse(&text).map_err(|e| error_text(s, &e))?;
        let name = file.name().to_string();
        match (file, target) {
            (Portable::Component { .. }, _) => return Err(s.get("import.component").into()),
            (Portable::Widget(_), Target::Island) => {
                return Err(s.get("import.not_island").into());
            }
            (Portable::Widget(w), Target::Widget) => {
                config.design = w.design;
                config.appearance = w.appearance;
                if let Some(o) = w.options {
                    o.apply(&mut config);
                }
                keep_pictures(&mut config, &w.pictures);
            }
            (Portable::Island(i), Target::Widget) => {
                config.design = i.design;
                config.appearance = i.appearance;
                if let Some(o) = i.options {
                    o.apply(&mut config);
                }
                keep_pictures(&mut config, &i.pictures);
            }
            (Portable::Island(i), Target::Island) => {
                config.design = i.design;
                config.appearance = i.appearance;
                // Com o comportamento no arquivo, a ilha vem inteira.
                config.island = if i.behavior {
                    i.island
                } else {
                    merge_island(&current.island, i.island)
                };
                if let Some(o) = i.options {
                    o.apply(&mut config);
                }
                config.island.keep_colors(&config.appearance.custom);
                keep_pictures(&mut config, &i.pictures);
            }
        }
        name
    } else if target == Target::Widget {
        let preset = sonivitra_storage::PresetFile::parse(&text).map_err(|e| match e {
            sonivitra_storage::Error::NewerVersion(_) => s.get("share.newer").to_string(),
            _ => s.get("share.invalid").to_string(),
        })?;
        config.design = preset.design;
        config.design.preset = "custom".into();
        config.appearance = preset.appearance;
        preset.name
    } else {
        let mut w = sonivitra_storage::layout::import_island(path).map_err(|e| match e {
            sonivitra_storage::Error::NewerVersion(_) => s.get("share.newer").to_string(),
            _ => s.get("island.share_invalid").to_string(),
        })?;
        // Continua sendo a mesma ilha (mesmo id), com o resto do arquivo.
        w.id = current.id;
        config = w;
        path.file_stem()
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_default()
    };
    let applied = match target {
        Target::Widget => s.fmt("share.imported", &[("name", &name)]),
        Target::Island => s.fmt("island.imported", &[("name", &name)]),
    };
    Ok(Pending {
        wid: current.id,
        name,
        config,
        applied,
    })
}

/// As imagens que vieram no arquivo vão para a pasta das imagens (nome pelo
/// conteúdo, então descartar o estilo não deixa lixo repetido).
fn keep_pictures(config: &mut WidgetConfig, pictures: &portable::Pictures) {
    for (key, file) in portable::picture_files(config, true) {
        let Some((_, bytes)) = pictures.iter().find(|(k, _)| *k == key) else {
            continue;
        };
        let ext = Path::new(file.as_str())
            .extension()
            .and_then(|e| e.to_str())
            .unwrap_or_default()
            .to_string();
        if let Ok(name) = sonivitra_storage::save_picture(bytes, &ext) {
            *file = name;
        }
    }
}

/// Bytes das imagens à mostra, para irem dentro do arquivo exportado, e se
/// alguma ficou de fora por não caber.
fn picture_bytes(config: &WidgetConfig, island: bool) -> (portable::Pictures, bool) {
    let mut config = config.clone();
    let (mut list, mut room, mut left) = (Vec::new(), portable::PICTURE_MAX as u64, false);
    for (key, file) in portable::picture_files(&mut config, island) {
        let path = sonivitra_storage::pictures_dir().join(file.as_str());
        let Ok(size) = std::fs::metadata(&path).map(|m| m.len()) else {
            continue;
        };
        if size > room {
            left = true;
        } else if let Ok(bytes) = std::fs::read(&path) {
            room -= size;
            list.push((key, bytes));
        }
    }
    (list, left)
}

/// Nome de arquivo a partir do nome do widget.
pub(crate) fn file_name(name: &str) -> String {
    name.chars()
        .map(|c| {
            if c.is_alphanumeric() || c == ' ' || c == '-' {
                c
            } else {
                '_'
            }
        })
        .collect()
}

/// Exporta o widget `index` (com a ilha, se `target` for a ilha) para
/// `path`; devolve o aviso a mostrar.
pub(crate) fn export(s: &Strings, path: &Path, config: &WidgetConfig, target: Target) -> String {
    let island = target == Target::Island;
    let (pictures, left) = picture_bytes(config, island);
    let text = portable::export(config, island, &pictures).map_err(|e| error_text(s, &e));
    match text.and_then(|t| std::fs::write(path, t).map_err(|e| e.to_string())) {
        Ok(()) => {
            let done = s.fmt("share.exported", &[("file", &path.display().to_string())]);
            if left {
                format!("{done} {}", s.get("share.pictures_left"))
            } else {
                done
            }
        }
        Err(e) => s.fmt("share.error", &[("error", &e)]),
    }
}

/// Estilo esperando para o widget `wid`, se houver.
pub(crate) fn pending_for<'a>(p: &'a PageCtx, wid: u32) -> Option<&'a Pending> {
    p.pending.as_ref().filter(|x| x.wid == wid)
}

/// Texto do cartão de compartilhar enquanto há um estilo esperando.
pub(crate) fn pending_notice(s: &Strings, pending: &Pending) -> String {
    s.fmt("import.preview", &[("name", &pending.name)])
}

/// Botões "Aplicar" e "Descartar" no lugar de exportar e importar.
pub(crate) fn pending_buttons(
    ui: &mut Ui,
    p: &mut PageCtx,
    model: &mut Model,
    index: usize,
    y: f32,
    x: f32,
) {
    let s = model.strings;
    if ui.button(
        id("import.apply"),
        Rect::new(x, y, 120.0, 32.0),
        s.get("import.apply"),
        true,
    ) && let Some(pending) = p.pending.take()
    {
        if model.config.widgets[index].placement.on_obs() {
            // Só o estilo: o resto da janela pode ter mudado enquanto isso.
            let w = &mut model.config.widgets[index];
            portable::Options::of(&pending.config).apply(w);
            w.design = pending.config.design;
            w.appearance = pending.config.appearance;
        } else {
            model.config.widgets[index] = pending.config;
        }
        let id = model.config.widgets[index].id;
        model.config.settle_island(id);
        *p.notice = Some(pending.applied);
        p.changed();
    }
    if ui.button(
        id("import.discard"),
        Rect::new(x + 128.0, y, 120.0, 32.0),
        s.get("import.discard"),
        false,
    ) {
        *p.pending = None;
        *p.notice = None;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::i18n::Lang;

    /// Arquivo de teste numa pasta do processo; cada teste usa nomes
    /// próprios (eles rodam ao mesmo tempo).
    fn file(name: &str, text: &str) -> std::path::PathBuf {
        let dir = std::env::temp_dir().join(format!("sonivitra-import-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join(name);
        std::fs::write(&path, text).unwrap();
        path
    }

    const WIDGET: &str = include_str!("../../../crates/storage/fixtures/portable/mare-widget.rs");
    const ISLAND: &str = include_str!("../../../crates/storage/fixtures/portable/mare-island.rs");
    const COMPONENT: &str =
        include_str!("../../../crates/storage/presets/components/buttons/satellite.rs");

    #[test]
    fn estilo_pronto_mantem_a_ilha_em_pe() {
        let mut keep = sonivitra_storage::Island {
            position: "left".into(),
            turn: "up".into(),
            slide: 40.0,
            ..Default::default()
        };
        keep.gap = 0.0;
        let style = sonivitra_storage::Island::default();
        let now = merge_island(&keep, style.clone());
        assert!(now.vertical());
        assert_eq!(now.gap, 5.0);
        assert_eq!((now.position.as_str(), now.slide), ("left", 40.0));
        // Deitada, vale o lugar do estilo, sem o deslocamento do outro.
        keep.turn = "none".into();
        let now = merge_island(&keep, style.clone());
        assert_eq!((now.position.as_str(), now.slide), ("top", 0.0));
        // No mesmo lugar, o deslocamento fica.
        keep.position = "top".into();
        assert_eq!(merge_island(&keep, style.clone()).slide, 40.0);
        // A largura pela letra e a música sem letra também ficam.
        keep.fit_text = true;
        keep.no_lyrics = "none".into();
        let now = merge_island(&keep, style);
        assert!(now.fit_text && now.no_lyrics == "none");
    }

    #[test]
    fn importa_rs_e_guarda_o_que_o_arquivo_nao_leva() {
        let s = Strings::new(Lang::PtBr);
        let mut current = WidgetConfig::new(7, "Meu", "");
        current.island.bubble_pos = [0.3, 0.4];
        current.island.click_through = true;

        let w = read(&s, &file("w.rs", WIDGET), &current, Target::Widget).unwrap();
        assert_eq!(w.wid, 7);
        assert_eq!(w.config.name, "Meu");
        assert_eq!(w.config.design.size, [422.0, 116.0]);
        assert_eq!(w.config.island, current.island, "widget não mexe na ilha");

        let i = read(&s, &file("i.rs", ISLAND), &current, Target::Island).unwrap();
        assert_eq!(i.config.island.mode, "line");
        assert_eq!(i.config.island.bubble_pos, [0.3, 0.4]);
        assert!(i.config.island.click_through);
        // Uma ilha também serve de desenho para um widget.
        assert!(read(&s, &file("i.rs", ISLAND), &current, Target::Widget).is_ok());
    }

    #[test]
    fn na_janela_do_obs_entra_so_o_estilo() {
        let s = Strings::new(Lang::PtBr);
        let mut current = WidgetConfig::new(3, "Live", "Spotify.exe");
        current.placement.surface = "obs".into();
        current.obs.scale = 1.5;
        for (name, text) in [("obs-w.rs", WIDGET), ("obs-i.rs", ISLAND)] {
            let r = read(&s, &file(name, text), &current, Target::Widget).unwrap();
            assert_ne!(r.config.design, current.design);
            assert!(r.config.placement.on_obs());
            assert_eq!(r.config.obs, current.obs);
            assert_eq!(r.config.source, current.source);
            assert_eq!(r.config.name, "Live");
        }
    }

    #[test]
    fn recusa_com_mensagem() {
        let s = Strings::new(Lang::PtBr);
        let current = WidgetConfig::new(1, "x", "");
        let e = |name: &str, text: &str, t| read(&s, &file(name, text), &current, t).err().unwrap();
        assert_eq!(
            e("erro-c.rs", COMPONENT, Target::Widget),
            s.get("import.component")
        );
        assert_eq!(
            e("erro-w.rs", WIDGET, Target::Island),
            s.get("import.not_island")
        );
        let bad = WIDGET.replacen("BG_OPACITY: f32 = 1.0", "BG_OPACITY: f32 = 2.0", 1);
        assert_ne!(bad, WIDGET);
        let msg = e("erro-b.rs", &bad, Target::Widget);
        assert!(
            msg.starts_with("linha ") && msg.contains("BG_OPACITY"),
            "{msg}"
        );
        assert!(!msg.contains('{'), "{msg}");
    }

    #[test]
    fn exportar_e_importar_de_volta() {
        let s = Strings::new(Lang::PtBr);
        let mut current = WidgetConfig::new(3, "Ilha \"x\"", "");
        current.island.mode = "notch".into();
        current.island.open_delay = 0.3;
        current.appearance.custom.text = "#123456".into();
        for target in [Target::Widget, Target::Island] {
            let path = file("saida.rs", "");
            let notice = export(&s, &path, &current, target);
            assert!(notice.contains("saida.rs"), "{notice}");
            let back = read(&s, &path, &current, target).unwrap();
            assert_eq!(back.config.appearance, current.appearance);
            assert_eq!(back.config.island.mode, current.island.mode);
            assert_eq!(back.config.island.open_delay, 0.3);
        }
    }
}
