use super::*;
use crate::WidgetConfig;
use crate::design::PresetFile;

/// Os estilos embutidos (chave e texto).
fn models(
    list: &[(&'static str, &'static str, &'static str)],
) -> Vec<(&'static str, &'static str)> {
    list.iter().map(|&(key, _, text)| (key, text)).collect()
}

fn widgets() -> Vec<(&'static str, &'static str)> {
    models(&super::catalog::WIDGETS)
}

fn islands() -> Vec<(&'static str, &'static str)> {
    models(&super::catalog::ISLANDS)
}

/// Órbita (o primeiro modelo do Studio): os testes do contrato mexem em
/// linhas dele.
fn orbita(kind: &str) -> String {
    fixture(&format!("orbita-{kind}.rs"))
}

fn components() -> Vec<(FxKind, String, String)> {
    let root = concat!(env!("CARGO_MANIFEST_DIR"), "/presets/components");
    let mut out = Vec::new();
    for kind in FxKind::ALL {
        let dir = std::path::Path::new(root).join(kind.name());
        for entry in std::fs::read_dir(&dir).unwrap() {
            let path = entry.unwrap().path();
            let stem = path.file_stem().unwrap().to_string_lossy().into_owned();
            out.push((kind, stem, std::fs::read_to_string(&path).unwrap()));
        }
    }
    out
}

fn fixture(name: &str) -> String {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/fixtures/portable/");
    std::fs::read_to_string(format!("{path}{name}")).unwrap()
}

fn error(text: &str) -> PortableError {
    parse(text).expect_err("devia recusar")
}

#[test]
fn le_todos_os_modelos() {
    for (name, text) in widgets() {
        let Portable::Widget(w) = parse(text).unwrap() else {
            panic!("{name}: devia ser widget")
        };
        assert!(w.effects.is_empty() || !text.contains("SONIVITRA: u32 = 1"));
        assert_eq!(w.design.preset, "custom", "{name}");
    }
    for (name, text) in islands() {
        assert!(
            matches!(parse(text).unwrap(), Portable::Island(_)),
            "{name}: devia ser ilha"
        );
    }
    let comps = components();
    assert_eq!(comps.len(), 50);
    for (kind, stem, text) in comps {
        match parse(&text).unwrap() {
            Portable::Component { fx, .. } => {
                assert_eq!(fx.kind, kind, "{stem}");
                assert_eq!(fx.style, stem);
            }
            other => panic!("{stem}: {other:?}"),
        }
    }
    for name in ["aurora.rs", "nectar.rs"] {
        let Portable::Island(i) = parse(&fixture(name)).unwrap() else {
            panic!("{name}: devia ser ilha")
        };
        assert!(!i.effects.is_empty(), "{name} tem efeitos (versão 2)");
    }
}

/// Os valores dos modelos já cabem nos limites do programa: corrigir de
/// novo não muda nada.
#[test]
fn modelos_ja_dentro_dos_limites() {
    for (name, text) in widgets().into_iter().chain(islands()) {
        let (design, appearance) = match parse(text).unwrap() {
            Portable::Widget(w) => (w.design, w.appearance),
            Portable::Island(i) => {
                let mut again = i.island.clone();
                again.sanitize();
                assert_eq!(again, i.island, "{name}: ilha");
                (i.design, i.appearance)
            }
            Portable::Component { .. } => unreachable!(),
        };
        let mut d = design.clone();
        d.sanitize();
        assert_eq!(d, design, "{name}: desenho");
        let mut a = appearance.clone();
        a.sanitize();
        assert_eq!(a, appearance, "{name}: aparência");
    }
}

/// O desenho só com o que o formato portátil leva: imagem e extras (que
/// ele não transporta) no canto, ocultos.
fn portable_part(d: &crate::design::Design) -> crate::design::Design {
    let mut d = d.clone();
    d.picture = crate::design::Picture::corner(d.size);
    d.app_icon = crate::design::AppIcon::corner(d.size);
    d.extras = crate::design::Extras::default();
    d.shuffle = crate::design::Extras::default();
    d.repeat = crate::design::Extras::default();
    d.sanitize_extras();
    d
}

/// O mesmo estilo nos formatos anteriores (exportados pelo Studio) chega à
/// mesma configuração.
#[test]
fn igual_aos_formatos_anteriores() {
    for name in ["orbita", "mare", "pulso"] {
        let text = fixture(&format!("{name}-widget.rs"));
        let Portable::Widget(w) = parse(&text).unwrap() else {
            unreachable!()
        };
        let old = PresetFile::parse(&fixture(&format!("{name}.sonivitra-preset"))).unwrap();
        assert_eq!(w.name, old.name, "{name}");
        assert_eq!(w.design, portable_part(&old.design), "{name}: desenho");
        assert_eq!(w.appearance, old.appearance, "{name}: aparência");

        let text = fixture(&format!("{name}-island.rs"));
        let Portable::Island(i) = parse(&text).unwrap() else {
            unreachable!()
        };
        let mut old: WidgetConfig = toml::from_str(&fixture(&format!("{name}.toml"))).unwrap();
        old.sanitize();
        assert_eq!(
            i.design,
            portable_part(&old.design),
            "{name}: desenho da ilha"
        );
        assert_eq!(i.appearance, old.appearance, "{name}: aparência da ilha");
        assert_eq!(i.island, old.island, "{name}: ilha recolhida");
    }
}

#[test]
fn recusa_codigo_e_campos_de_fora() {
    let src = orbita("widget");
    let src = src.trim_end();
    let lines = src.lines().count();
    for extra in [
        "fn main() {}",
        "use std::fs;",
        "#[path=\"outro.rs\"]",
        "include!(\"teste.rs\");",
        "/// documentação vira atributo",
        "pub const TOKEN: &str = \"Y\";",
    ] {
        let e = error(&format!("{src}\n{extra}"));
        assert_eq!(e.line, Some(lines + 1), "{extra}");
    }
    assert_eq!(
        error(&format!("{src}\npub const NAME: &str = \"X\";")).kind,
        ErrorKind::Repeated("NAME".into())
    );
    assert!(matches!(
        error(&format!("{src}\npub const ISLAND_SPIN: bool = true;")).kind,
        ErrorKind::Incompatible { .. }
    ));
    assert!(matches!(
        error(&src.replace("\"Órbita\"", "env!(\"EXEMPLO\")")).kind,
        ErrorKind::BadLiteral { .. }
    ));
    assert_eq!(error(&" ".repeat(LIMIT + 1)).kind, ErrorKind::TooLarge);
}

#[test]
fn recusa_valores_fora_do_contrato() {
    let src = orbita("island");
    let src = src.as_str();
    for (a, b) in [
        ("[232.0, 318.0]", "[12.0, 318.0]"),
        ("SONIVITRA: u32 = 1;", "SONIVITRA: u32 = 2;"),
        ("SONIVITRA: u32 = 1;", "SONIVITRA: u32 = 9;"),
        ("[f32; 4] = [", "[f32; 3] = ["),
        (
            "ISLAND_ANIM: &str = \"spring\"",
            "ISLAND_ANIM: &str = \"nova\"",
        ),
        ("BG_OPACITY: f32 = ", "BG_OPACITY: f32 = -"),
        (
            "ISLAND_OPEN_DELAY: f32 = 0.2;",
            "ISLAND_OPEN_DELAY: f32 = 0.25;",
        ),
    ] {
        let changed = src.replacen(a, b, 1);
        assert_ne!(changed, src, "{a} não está no modelo");
        assert!(parse(&changed).is_err(), "{a} -> {b}");
    }
    assert_eq!(
        error(&src.replacen("SONIVITRA: u32 = 1;", "SONIVITRA: u32 = 9;", 1)).kind,
        ErrorKind::NewerVersion(9)
    );
    // Um campo faltando diz qual.
    let without: String = src
        .lines()
        .filter(|l| !l.contains("COVER_GLOW"))
        .collect::<Vec<_>>()
        .join("\n");
    assert_eq!(
        error(&without).kind,
        ErrorKind::Missing("COVER_GLOW".into())
    );
}

#[test]
fn efeitos_so_onde_cabem() {
    let comps = components();
    let motion = &comps
        .iter()
        .find(|(k, _, _)| *k == FxKind::Motion)
        .unwrap()
        .2;
    // Movimento é só da ilha: num widget, recusa.
    let fx_lines: String = motion
        .lines()
        .filter(|l| l.contains("FX_MOTION"))
        .collect::<Vec<_>>()
        .join("\n");
    let widget = orbita("widget").replacen("SONIVITRA: u32 = 1;", "SONIVITRA: u32 = 2;", 1);
    assert!(matches!(
        error(&format!("{widget}\n{fx_lines}")).kind,
        ErrorKind::FxNotHere { .. }
    ));
    let island = orbita("island").replacen("SONIVITRA: u32 = 1;", "SONIVITRA: u32 = 2;", 1);
    let Portable::Island(i) = parse(&format!("{island}\n{fx_lines}")).unwrap() else {
        unreachable!()
    };
    assert_eq!(i.effects.len(), 1);
    // O movimento fica guardado na ilha e volta ao exportar.
    let motion = i.island.motion.clone().expect("movimento na ilha");
    let text = write(&i.name, &i.design, &i.appearance, Some(&i.island), &[]).unwrap();
    let Portable::Island(back) = parse(&text).unwrap() else {
        unreachable!()
    };
    assert_eq!(back.island.motion, Some(motion));
    // Com efeito, a versão precisa ser 2.
    assert_eq!(
        error(&format!("{}\n{fx_lines}", orbita("island"))).kind,
        ErrorKind::Version { expected: 2 }
    );
    // Componente com efeito de outra categoria.
    let buttons = &comps
        .iter()
        .find(|(k, _, _)| *k == FxKind::Buttons)
        .unwrap()
        .2;
    assert!(parse(&format!("{buttons}\n{fx_lines}")).is_err());
    // Estilo, cor e período do efeito.
    for (a, b) in [("satellite", "outro"), ("#BBA2FF", "falso"), ("4.0", "0.0")] {
        let changed = comps
            .iter()
            .find(|(_, s, _)| s == "satellite")
            .unwrap()
            .2
            .replacen(a, b, 1);
        assert!(parse(&changed).is_err(), "{a} -> {b}");
    }
}

#[test]
fn aceita_bom_e_crlf() {
    let s = orbita("widget").replace("\r\n", "\n").replace('\n', "\r\n");
    assert_eq!(parse(&format!("\u{feff}{s}")).unwrap().name(), "Órbita");
}

/// Ler, escrever e ler de novo dá o mesmo resultado.
#[test]
fn escrever_e_ler_de_volta() {
    for (name, text) in widgets().into_iter().chain(islands()) {
        let first = parse(text).unwrap();
        let again = match &first {
            Portable::Widget(w) => write(&w.name, &w.design, &w.appearance, None, &w.effects),
            Portable::Island(i) => write(
                &i.name,
                &i.design,
                &i.appearance,
                Some(&i.island),
                &i.effects,
            ),
            Portable::Component { .. } => unreachable!(),
        }
        .unwrap_or_else(|e| panic!("{name}: {e}"));
        assert_eq!(diff(&parse(&again).unwrap(), &first), "", "{name}");
    }
}

/// Os desenhos prontos do programa também saem válidos e voltam iguais.
#[test]
fn desenhos_do_programa_exportam() {
    for preset in crate::design::PRESETS {
        let mut design = Design::preset(preset).unwrap();
        design.sanitize();
        let appearance = crate::Appearance::default();
        let island = crate::Island::default();
        for isl in [None, Some(&island)] {
            let text = write(preset, &design, &appearance, isl, &[])
                .unwrap_or_else(|e| panic!("{preset}: {e}"));
            let (d, a) = match parse(&text).unwrap() {
                Portable::Widget(w) => (w.design, w.appearance),
                Portable::Island(i) => {
                    let mut expect = island.clone();
                    expect.style.clear();
                    assert_eq!(i.island, expect, "{preset}: ilha");
                    (i.design, i.appearance)
                }
                Portable::Component { .. } => unreachable!(),
            };
            let mut expect = portable_part(&design);
            expect.preset = "custom".into();
            expect.controls = d.controls.clone();
            assert_eq!(diff(&d, &expect), "", "{preset}: desenho");
            assert_eq!(a, appearance, "{preset}: aparência");
        }
    }
}

#[test]
fn escrever_ajusta_o_que_nao_cabe() {
    let mut design = Design::preset("player").unwrap();
    design.cover.rect = [-5.0, 2.0, 9000.0, 3.0];
    let mut appearance = crate::Appearance::default();
    appearance.custom.text = "vermelho".into();
    let text = write("Nome \"com\" aspas\\", &design, &appearance, None, &[]).unwrap();
    assert!(text.contains("pub const NAME: &str = \"Nome com aspas\";"));
    assert!(text.contains("pub const COLOR_TEXT: &str = \"\";"));
    let Portable::Widget(w) = parse(&text).unwrap() else {
        unreachable!()
    };
    let [x, y, cw, ch] = w.design.cover.rect;
    assert!(x >= 0.0 && y >= 0.0 && cw >= 8.0 && ch >= 8.0);
    assert!(x + cw <= w.design.size[0] && y + ch <= w.design.size[1]);
}

/// Linhas diferentes no `Debug` dos dois valores (vazio se iguais).
fn diff<T: std::fmt::Debug>(a: &T, b: &T) -> String {
    let (a, b) = (format!("{a:#?}"), format!("{b:#?}"));
    a.lines()
        .zip(b.lines())
        .enumerate()
        .filter(|(_, (x, y))| x != y)
        .map(|(i, (x, y))| format!("{i}: {} != {}\n", x.trim(), y.trim()))
        .collect()
}

/// O formato não guarda a escala dos textos: ela vai nos tamanhos.
#[test]
fn escala_do_texto_vai_nos_tamanhos() {
    let mut design = Design::preset("fluent").unwrap();
    design.text_scale = 1.5;
    let text = write("x", &design, &crate::Appearance::default(), None, &[]).unwrap();
    let Portable::Widget(w) = parse(&text).unwrap() else {
        unreachable!()
    };
    assert_eq!(w.design.text_scale, 1.0);
    assert_eq!(w.design.title.size, design.title.size * 1.5);
    assert_eq!(w.design.lyrics.size, design.lyrics.size * 1.5);
}

/// A opacidade do widget inteiro só vai no arquivo quando foi mudada, e
/// volta igual; a do fundo não muda com ela.
#[test]
fn opacidade_do_widget_vai_e_volta() {
    let mut design = Design::preset("fluent").unwrap();
    let file = |d: &Design| write("x", d, &crate::Appearance::default(), None, &[]).unwrap();
    assert!(!file(&design).contains("const OPACITY"));
    design.opacity = 0.4;
    let Portable::Widget(w) = parse(&file(&design)).unwrap() else {
        unreachable!()
    };
    assert_eq!(w.design.opacity, 0.4);
    assert_eq!(w.design.background.opacity, design.background.opacity);
    design.opacity = 0.0;
    design.sanitize();
    assert_eq!(design.opacity, crate::design::OPACITY.0);
}

#[test]
fn versao_3_leva_camadas_giro_extras_e_imagem() {
    use crate::design::PartId;
    let mut design = Design::fluent();
    // Sem nada da versão 3, o arquivo continua da 1 (programas antigos leem).
    let plain = write("x", &design, &crate::Appearance::default(), None, &[]).unwrap();
    assert!(plain.contains("SONIVITRA: u32 = 1;"), "{plain}");
    assert!(!plain.contains("ROTATE_") && !plain.contains("SHUFFLE_"));

    design.set_rotation(PartId::Cover, -10.0);
    design.set_rotation(PartId::Title, 15.5);
    let mut order = design.layers();
    order.retain(|&p| p != PartId::Cover);
    order.push(PartId::Cover);
    design.set_layers(&order);
    design.shuffle.visible = true;
    // Escondido, o ícone do aplicativo não aparece no arquivo: a versão
    // anterior do programa ainda o lê.
    let hidden = write("x", &design, &crate::Appearance::default(), None, &[]).unwrap();
    assert!(!hidden.contains("APP_ICON") && !hidden.contains("app_icon"));
    design.app_icon.visible = true;
    design.app_icon.rect = [30.0, 6.0, 22.0, 24.0];
    design.set_rotation(PartId::AppIcon, 20.0);
    design.picture.visible = true;
    design.picture.file = "abc.gif".into();
    design.picture.fit = "cover".into();
    // Uma vaga no meio continua livre.
    design.pictures[1] = crate::design::Picture {
        visible: true,
        file: "outra.png".into(),
        radius: 4.0,
        ..Default::default()
    };
    design.sanitize();
    design.set_rotation(PartId::Picture3, 45.0);
    let gif = b"GIF89a\x01\x00\x01\x00\x00\x00\x00;".to_vec();
    let text = super::write_with_pictures(
        "Girado",
        &design,
        &crate::Appearance::default(),
        None,
        &[],
        &[
            ("PICTURE_DATA", gif.clone()),
            ("PICTURE3_DATA", gif.clone()),
        ],
    )
    .unwrap();
    assert!(text.contains("SONIVITRA: u32 = 3;"), "{text}");
    assert!(text.contains("ROTATE_COVER: f32 = 350.0;"), "{text}");
    let Portable::Widget(w) = parse(&text).unwrap() else {
        panic!("widget");
    };
    assert_eq!(w.design.rotation(PartId::Cover), -10.0);
    assert_eq!(w.design.rotation(PartId::Title), 15.5);
    // A imagem nova entra por cima.
    assert_eq!(w.design.layers(), design.layers());
    assert_eq!(w.design.layers().last(), Some(&PartId::Picture3));
    assert!(w.design.shuffle.visible && !w.design.repeat.visible);
    assert_eq!(w.design.shuffle.rect, design.shuffle.rect);
    assert_eq!(w.design.app_icon, design.app_icon);
    assert_eq!(w.design.rotation(PartId::AppIcon), 20.0);
    assert!(w.design.picture.visible);
    assert_eq!(w.design.picture.rect, design.picture.rect);
    assert_eq!(w.design.picture.fit, "cover");
    assert_eq!(w.design.picture.file, "abc.gif");
    assert_eq!(w.design.pictures, design.pictures);
    assert_eq!(w.design.rotation(PartId::Picture3), 45.0);
    let keys: Vec<&str> = w.pictures.iter().map(|(k, _)| *k).collect();
    assert_eq!(keys, ["PICTURE_DATA", "PICTURE3_DATA"]);
    assert_eq!(w.pictures[0].1, gif);

    // Imagem que não é imagem: recusada com a linha.
    let bad = text.replacen(
        &super::base64::encode(&gif),
        &super::base64::encode(b"nada"),
        1,
    );
    assert!(parse(&bad).is_err());
    // Camada desconhecida ou repetida: recusada.
    let bad = text.replacen("cover\"", "cover,cover\"", 1);
    assert!(parse(&bad).is_err());
    // Versão errada para os campos: recusada.
    assert!(parse(&text.replacen("u32 = 3;", "u32 = 2;", 1)).is_err());
}
