//! Salvar e exportar guardam todas as opções.
//!
//! [`changed`] monta um widget com **cada** opção fora do padrão, campo a
//! campo, sem `..Default::default()`: uma opção nova não compila até entrar
//! aqui, e então estes testes cobram que ela vá em "Salvar", no widget
//! exportado e na cópia de segurança. O formato `.rs` leva menos, e o que
//! fica de fora está listado em [`NOT_IN_RS`].

use std::collections::BTreeMap;

use crate::design::*;
use crate::effects::{Effect, Effects};
use crate::portable::{self, Portable};
use crate::*;

fn fx(style: &str) -> Option<Effect> {
    Some(Effect {
        style: style.into(),
        a: "#112233".into(),
        b: "#445566".into(),
        period: 7.0,
    })
}

fn text(x: f32, size: f32, bold: bool) -> Text {
    Text {
        visible: false,
        rect: [x, 41.0, 120.0, 22.0],
        size,
        align: "right".into(),
        bold,
        locked: true,
        single: false,
    }
}

fn button(x: f32) -> ButtonPart {
    ButtonPart {
        visible: true,
        rect: [x, 81.0, 31.0, 33.0],
        locked: true,
    }
}

fn extra(x: f32) -> Extras {
    Extras {
        visible: true,
        rect: [x, 121.0, 35.0, 37.0],
        locked: true,
    }
}

fn design() -> Design {
    Design {
        preset: "custom".into(),
        size: [510.0, 210.0],
        background: Background {
            opacity: 0.45,
            radius: 21.0,
            // Desfoque, recuo, sombra e "além das bordas" não existem
            // juntos: o teste do desfoque fica à parte.
            blur: false,
            shape: "leaf".into(),
            inset: [3.0, 4.0, 5.0, 6.0],
            border_width: 3.0,
            border_color: "#ABCDEF".into(),
            border_opacity: 0.35,
            shadow: 0.55,
        },
        cover: Cover {
            visible: false,
            rect: [7.0, 9.0, 90.0, 91.0],
            shape: "circle".into(),
            radius: 13.0,
            glow: true,
            spin: true,
            ring: true,
            locked: true,
            ring_look: Ring {
                bars: 40,
                height: 0.45,
            },
        },
        title: text(11.0, 17.0, false),
        artist: text(12.0, 16.0, true),
        spectrum: Spectrum {
            visible: false,
            rect: [13.0, 100.0, 200.0, 45.0],
            style: "lollipop".into(),
            bands: 48,
            gap: 3.5,
            peaks: false,
            sensitivity: 1.75,
            locked: true,
        },
        controls: Part {
            rect: [301.0, 81.0, 111.0, 33.0],
            locked: true,
        },
        buttons: Buttons {
            style: "outline".into(),
            size: 130.0,
            previous: button(301.0),
            play: button(341.0),
            next: button(381.0),
        },
        lyrics: Text {
            visible: true,
            single: true,
            ..text(14.0, 18.0, false)
        },
        progress: Progress {
            visible: false,
            rect: [15.0, 190.0, 300.0, 9.0],
            locked: true,
            knob: true,
            times: true,
            style: "wavy".into(),
        },
        picture: Picture {
            visible: true,
            rect: [401.0, 16.0, 60.0, 61.0],
            file: "abc.gif".into(),
            fit: "cover".into(),
            radius: 8.0,
            locked: true,
        },
        pictures: std::array::from_fn(|i| Picture {
            visible: true,
            rect: [20.0 * i as f32, 30.0, 40.0, 41.0],
            file: format!("mais{i}.png"),
            fit: "cover".into(),
            radius: 3.0,
            locked: true,
        }),
        app_icon: AppIcon {
            visible: true,
            rect: [371.0, 17.0, 27.0, 28.0],
            locked: true,
        },
        // Só lido, de arquivos antigos.
        extras: Extras::default(),
        shuffle: extra(421.0),
        repeat: extra(461.0),
        overflow: true,
        font: "Georgia".into(),
        text_scale: 1.2,
        opacity: 0.65,
        effects: Effects {
            lyrics: fx("dew"),
            progress: fx("comet"),
            buttons: fx("keys"),
            cover: fx("vinyl"),
        },
        layers: {
            let mut l: Vec<String> = PartId::LAYERS.iter().map(|p| p.key().into()).collect();
            l.reverse();
            l
        },
        rotation: BTreeMap::from([("cover".to_string(), 12.0), ("title".to_string(), -8.0)]),
    }
}

/// Um widget com todas as opções fora do padrão.
fn changed(surface: &str) -> WidgetConfig {
    let mut w = WidgetConfig {
        id: 0,
        name: "Tudo".into(),
        hidden: true,
        source: Source::Filtered {
            apps: vec!["a.exe".into(), "b.exe".into()],
        },
        placement: Placement {
            monitor: Some("M".into()),
            anchor: "left".into(),
            offset: [31.0, 32.0],
            locked: true,
            click_through: true,
            surface: surface.into(),
            taskbar_width: 420.0,
            taskbar_min: 210.0,
            taskbar_adaptive: true,
            taskbar_align: "start".into(),
            taskbar_side: "before".into(),
            taskbar_shift: -14.0,
            taskbar_items: vec!["text".into(), "app_icon".into(), "cover".into()],
            taskbar_lyrics: true,
            taskbar_fonts: [11.0, 12.0, 13.0],
            taskbar_lyrics_place: "below".into(),
            taskbar_lyrics_align: "left".into(),
            taskbar_lyrics_words: true,
            taskbar_marquee: true,
            taskbar_progress: true,
            taskbar_flyout: true,
            taskbar_open_player: false,
            taskbar_info_width: 120.0,
            taskbar_round_cover: true,
            taskbar_spin_cover: true,
            taskbar_cover_ring: true,
            taskbar_ring: Ring {
                bars: 24,
                height: 0.5,
            },
            taskbar_cover_size: 75.0,
            taskbar_spectrum: BarSpectrum {
                style: "lollipop".into(),
                bands: 8,
                peaks: true,
                sensitivity: 1.6,
                width: 120.0,
            },
            on_top: true,
            click_through_all: true,
            fullscreen_mouse: true,
            peek: false,
            hide_in: vec!["c.exe".into()],
            show_in: vec!["d.exe".into()],
            wheel_volume: Some(false),
            volume_step: Some(9.0),
        },
        appearance: Appearance {
            bar_order: "low-center".into(),
            controls: "inline".into(),
            colors: "accent".into(),
            theme: "light".into(),
            custom: ElementColors {
                background: "#010101".into(),
                text: "#020202".into(),
                title: "#030303".into(),
                artist: "#040404".into(),
                lyrics: "#050505".into(),
                highlight: "#060606".into(),
                roman: "#070707".into(),
                gap: "#070708".into(),
                plain: "#07070A".into(),
                no_lyrics: "#070709".into(),
                spectrum: "#080808".into(),
                buttons: "#090909".into(),
            },
            marquee_speed: 45.0,
            marquee_pause: 3.5,
        },
        design: design(),
        fps: 144,
        hide_idle: 12.5,
        romanize: false,
        peek_seconds: 9.0,
        lyrics: Some(WidgetLyrics {
            word_sync: "marker".into(),
            gaps: "pendulum".into(),
            blur_neighbors: true,
            blur_amount: 0.75,
            standard: true,
            line_word_sync: "fade".into(),
            line_gaps: "dots".into(),
        }),
        animation_speed: Some(1.75),
        island: Island {
            mode: "bubble".into(),
            anim: "curtain".into(),
            // Qual estilo pronto é: muda ao aplicar, não é uma opção.
            style: String::new(),
            bubble_size: 80.0,
            bubble_center: true,
            bubble_pos: [51.0, 52.0],
            bubble_ring: true,
            bubble_dock: "notch".into(),
            bubble_open: "left".into(),
            position: "bottom".into(),
            idle: "hide".into(),
            idle_seconds: 17.0,
            click_through: true,
            open: "manual".into(),
            open_delay: 1.1,
            close_delay: 1.2,
            track_seconds: 6.0,
            cover: false,
            spectrum: false,
            cover_right: true,
            cover_shape: "square".into(),
            cover_ring: true,
            ring_look: Ring {
                bars: 28,
                height: 0.55,
            },
            cover_size: 1.3,
            app_icon: true,
            app_icon_left: true,
            app_icon_size: 1.2,
            pictures: vec![LinePicture {
                visible: false,
                file: "linha.gif".into(),
                left: true,
                size: 1.3,
                shape: "circle".into(),
            }],
            spectrum_left: true,
            spectrum_bars: 9,
            spectrum_style: "dots".into(),
            spectrum_color: "text".into(),
            floor: FloorSpectrum {
                style: "blocks".into(),
                bands: 40,
                height: 0.35,
            },
            spectrum_sensitivity: 2.25,
            roundness: 0.4,
            line_text: false,
            line_center: true,
            line_middle: true,
            fit_text: true,
            fit_width: 2.5,
            no_lyrics: "none".into(),
            spin: true,
            color: "accent".into(),
            scale: 1.25,
            gap: 22.0,
            slide: -35.0,
            turn: "up".into(),
            width: 1.5,
            height: 44.0,
            text_color: "#0A0A0A".into(),
            highlight_color: "#0B0B0B".into(),
            no_lyrics_color: "#0B0B0C".into(),
            gap_color: "#0B0B0D".into(),
            plain_color: "#0B0B0E".into(),
            own: LineColors {
                background: "#0C0C0C".into(),
                text: "#0D0D0D".into(),
                spectrum: "#0E0E0E".into(),
            },
            on_top: false,
            click_through_all: true,
            fullscreen_mouse: true,
            collapsed_opacity: 0.6,
            shift: true,
            hide_fullscreen: false,
            hide_maximized: true,
            motion: fx("eclipse"),
        },
        obs: ObsWindow { scale: 3.0 },
    };
    w.sanitize();
    w
}

/// Folhas de uma tabela: caminho e valor.
fn leaves(w: &WidgetConfig) -> BTreeMap<String, String> {
    fn walk(path: &str, v: &toml::Value, out: &mut BTreeMap<String, String>) {
        match v {
            toml::Value::Table(t) => {
                for (k, v) in t {
                    walk(&format!("{path}.{k}"), v, out);
                }
            }
            toml::Value::Array(a) if a.iter().any(toml::Value::is_table) => {
                for (i, v) in a.iter().enumerate() {
                    walk(&format!("{path}.{i}"), v, out);
                }
            }
            v => {
                out.insert(path.trim_start_matches('.').into(), v.to_string());
            }
        }
    }
    let mut out = BTreeMap::new();
    walk("", &toml::Value::try_from(w).unwrap(), &mut out);
    out
}

/// Caminhos em que os dois diferem.
fn differ(a: &WidgetConfig, b: &WidgetConfig) -> Vec<String> {
    let (a, b) = (leaves(a), leaves(b));
    let keys: std::collections::BTreeSet<&String> = a.keys().chain(b.keys()).collect();
    keys.into_iter()
        .filter(|k| a.get(*k) != b.get(*k))
        .cloned()
        .collect()
}

/// O widget de teste muda mesmo cada opção (ou o resto não provaria nada).
#[test]
fn todas_as_opcoes_estao_fora_do_padrao() {
    let plain = leaves(&WidgetConfig::default());
    let all = leaves(&changed("island"));
    let same: Vec<&String> = all
        .iter()
        .filter(|(k, v)| plain.get(*k) == Some(v))
        .map(|(k, _)| k)
        .collect();
    // `id`: escolhido ao entrar na lista. Os botões de
    // sempre já nascem à mostra.
    let expected = [
        "design.buttons.next.visible",
        "design.buttons.play.visible",
        "design.buttons.previous.visible",
        "id",
    ];
    assert_eq!(same, expected);
}

#[test]
fn widget_exportado_volta_igual() {
    for surface in ["desktop", "taskbar", "island"] {
        let w = changed(surface);
        let back = Config::read_widget(&Config::widget_text(&w).unwrap()).unwrap();
        assert_eq!(differ(&back, &w), [""; 0], "{surface}");
    }
    // Sem opções próprias de letra e de velocidade, vale o mesmo que valia.
    let w = WidgetConfig::new(0, "x", "");
    let back = Config::read_widget(&Config::widget_text(&w).unwrap()).unwrap();
    assert_eq!(back.lyrics(), w.lyrics());
    assert_eq!(back.animation_speed(), w.animation_speed());
}

#[test]
fn estilo_salvo_guarda_tudo_menos_o_que_e_do_widget() {
    for surface in ["desktop", "taskbar", "island"] {
        let w = changed(surface);
        let style = SavedStyle::of("Meu", &w);
        assert_eq!(style.surface(), surface);
        // Pelo arquivo, como fica gravado.
        let text = toml::to_string_pretty(&style).unwrap();
        let read: SavedStyle = toml::from_str(&text).unwrap();
        assert_eq!(read, style);
        let mut other = WidgetConfig::new(5, "Outro", "x.exe");
        other.placement.surface = surface.into();
        read.apply(&mut other);
        assert_eq!(
            differ(&other, &w),
            [
                "hidden",
                "id",
                "name",
                "placement.anchor",
                "placement.monitor",
                "placement.offset",
                "source.app",
                "source.apps",
                "source.mode",
            ],
            "{surface}"
        );
        assert!(read.same(&SavedStyle::of("", &other)));
        other.placement.volume_step = Some(3.0);
        assert!(!read.same(&SavedStyle::of("", &other)));
    }
}

#[test]
fn estilo_salvo_noutro_tipo_de_lugar() {
    let style = SavedStyle::of("Ilha", &changed("island"));
    let mut w = WidgetConfig::new(1, "Mesa", "x.exe");
    let before = w.clone();
    style.apply(&mut w);
    assert_eq!(w.design.size, style.design.size);
    assert_eq!(w.appearance, style.appearance);
    assert_eq!(w.lyrics().gaps, "pendulum");
    // O que é da ilha ou do lugar dela não vem.
    assert_eq!(w.placement, before.placement);
    assert_eq!(w.island, before.island);
    assert_eq!(w.fps, before.fps);
    // Um estilo salvo por uma versão anterior: só desenho e cores.
    let old = SavedStyle {
        options: Default::default(),
        ..style
    };
    let mut w = before.clone();
    old.apply(&mut w);
    assert_eq!(w.lyrics, before.lyrics);
    assert_eq!(w.design.size, old.design.size);
}

/// A recolhida e a aberta são escolhidas à parte: um estilo aplicado numa não
/// mexe na outra.
#[test]
fn estilo_salvo_so_da_recolhida_ou_so_da_aberta() {
    let saved = SavedStyle::of("Ilha", &changed("island"));
    let mut w = WidgetConfig::new(1, "Outra", "x.exe");
    w.placement.surface = "island".into();
    w.appearance.custom.background = "#123456".into();
    w.island.color = "style".into();
    let before = w.clone();
    saved.apply_collapsed(&mut w);
    assert_eq!(
        (&w.design, &w.appearance),
        (&before.design, &before.appearance)
    );
    assert_eq!(w.island, changed("island").island);
    assert!(saved.same_collapsed(&SavedStyle::of("", &w)));
    assert!(!saved.same_open(&SavedStyle::of("", &w)));
    let mut w = before.clone();
    saved.apply_open(&mut w);
    assert_eq!(w.design.size, saved.design.size);
    // A cor que vinha do tema de antes continua na recolhida.
    assert_eq!(w.island.own.background, "#123456");
    assert_eq!(w.island.width, before.island.width);
    assert!(saved.same_open(&SavedStyle::of("", &w)));
    assert!(!saved.same_collapsed(&SavedStyle::of("", &w)));
}

#[test]
fn estilo_salvo_continua_marcado_depois_de_gravar() {
    let mut d = Design::fluent();
    d.preset = "saved:Meu".into();
    d.sanitize();
    assert_eq!(d.preset, "saved:Meu");
}

/// O que o formato `.rs` não leva: ele é um estilo para compartilhar, não
/// uma cópia do widget (essa é o `.sonivitra-widget`).
const NOT_IN_RS: &[&str] = &[
    // Qual widget é, o que ele segue e onde fica.
    "hidden",
    "id",
    "name",
    "source.",
    "placement.",
    "obs.",
    // Uso, não aparência.
    "fps",
    "hide_idle",
    "peek_seconds",
    // Travas do editor.
    ".locked",
    // Vai multiplicada no tamanho dos textos.
    "design.text_scale",
    "design.title.size",
    "design.artist.size",
    "design.lyrics.size",
];

#[test]
fn formato_rs_leva_toda_a_aparencia() {
    let mut w = changed("island");
    let gif = vec![(
        "PICTURE_DATA",
        b"GIF89a\x01\x00\x01\x00\x00\x00\x00;".to_vec(),
    )];
    let check = |w: &WidgetConfig| {
        let text = portable::export(w, true, &gif).unwrap();
        let Portable::Island(i) = portable::parse(&text).unwrap() else {
            panic!("ilha");
        };
        assert!(i.behavior);
        let mut back = WidgetConfig {
            design: i.design,
            appearance: i.appearance,
            island: i.island,
            ..WidgetConfig::new(0, "", "")
        };
        i.options.unwrap().apply(&mut back);
        let lost: Vec<String> = differ(&back, w)
            .into_iter()
            .filter(|k| {
                !NOT_IN_RS.iter().any(|n| {
                    k == n
                        || (n.ends_with('.') && k.starts_with(n))
                        || (n.starts_with('.') && k.ends_with(n))
                })
            })
            .collect();
        assert_eq!(lost, [""; 0]);
    };
    check(&w);
    // O desfoque, sem o que não combina com ele.
    w.design.background.blur = true;
    w.design.background.shape = "rounded".into();
    w.design.background.inset = [0.0; 4];
    w.design.background.shadow = 0.0;
    w.design.overflow = false;
    w.sanitize();
    assert!(w.design.background.blur);
    check(&w);
}

/// Com tudo no padrão, o arquivo continua abrindo nas versões anteriores, e
/// quem importa mantém os dele.
#[test]
fn formato_rs_so_leva_o_que_mudou() {
    let mut w = WidgetConfig::new(0, "x", "");
    w.lyrics_mut().standard = true;
    let text = portable::export(&w, true, &[]).unwrap();
    for k in portable::schema::BEHAVIOR
        .iter()
        .chain(portable::schema::OPTIONS_OF_USE)
        .chain(&["OVERFLOW"])
    {
        assert!(!text.contains(&format!("const {k}:")), "{k}");
    }
    let Portable::Island(i) = portable::parse(&text).unwrap() else {
        panic!("ilha");
    };
    assert!(!i.behavior && i.options.is_none());
}

#[test]
fn imagens_vao_junto() {
    let dir = std::env::temp_dir().join(format!("sonivitra-imagens-{}", std::process::id()));
    set_config_path(&dir.join("config.toml"));
    let dir = pictures_dir();
    let gif = b"GIF89a\x01\x00\x01\x00\x00\x00\x00;";
    let name = save_picture(gif, "gif").unwrap();
    let mut w = WidgetConfig::new(0, "x", "");
    let other = save_picture(b"GIF89a\x02\x00\x01\x00\x00\x00\x00;", "gif").unwrap();
    w.design.picture.file = name.clone();
    w.design.pictures[2].file = other.clone();
    w.island.pictures = vec![LinePicture {
        file: other.clone(),
        ..Default::default()
    }];
    w.sanitize();
    let text = Config::widget_text(&w).unwrap();
    let mut c = Config::default();
    c.extras.water.picture = name.clone();
    c.add(w).unwrap();
    let backup = c.backup_text().unwrap();
    // Outro computador: a pasta vazia.
    let file = dir.join(&name);
    std::fs::remove_file(&file).unwrap();
    std::fs::remove_file(dir.join(&other)).unwrap();
    let back = Config::read_widget(&text).unwrap();
    assert_eq!(back.design.picture.file, name);
    assert_eq!(back.design.pictures[2].file, other);
    assert_eq!(back.island.pictures[0].file, other);
    std::fs::remove_file(dir.join(&other)).unwrap();
    assert_eq!(std::fs::read(&file).unwrap(), gif);
    std::fs::remove_file(&file).unwrap();
    assert_eq!(Config::restore(&backup).unwrap(), c);
    assert!(dir.join(&other).is_file());
    assert_eq!(std::fs::read(&file).unwrap(), gif);
    let _ = std::fs::remove_dir_all(dir.parent().unwrap());
}

/// Escolhas que não funcionam juntas não ficam ligadas à toa.
#[test]
fn combinacoes_sem_efeito() {
    let mut w = WidgetConfig::new(0, "x", "");
    w.placement.surface = "island".into();
    // Capa quadrada não gira (os cantos sairiam da linha); a bolha, sim.
    w.island.spin = true;
    w.island.cover_shape = "rounded".into();
    assert!(!w.island.spins());
    w.island.cover_shape = "circle".into();
    assert!(w.island.spins());
    w.island.cover = false;
    assert!(!w.island.spins());
    w.island.mode = "bubble".into();
    assert!(w.island.spins());
    // O notch não existe no meio dos lados da tela.
    w.island.mode = "notch".into();
    w.island.position = "left".into();
    assert!(w.island.needs_edge());
    let mut c = Config::default();
    let id = c.add(w.clone()).unwrap();
    c.widgets[0].island.mode = "notch".into();
    c.widgets[0].island.position = "right".into();
    c.settle_island(id);
    assert!(!Island::on_side(&c.widgets[0].island.position));
    assert_eq!(c.widgets[0].island.mode, "notch");
    // Em pé só a linha, em qualquer lugar; mudando de lugar, o deslocamento
    // era do anterior.
    let mut i = Island {
        turn: "up".into(),
        slide: 80.0,
        ..Island::default()
    };
    assert!(i.vertical());
    i.move_to("top");
    assert_eq!(i.slide, 80.0);
    i.move_to("right");
    assert!(i.vertical() && i.slide == 0.0);
    assert_eq!(i.turn_degrees(), -90.0);
    i.mode = "bubble".into();
    assert_eq!(i.turn_degrees(), 0.0);
    // A largura pela letra precisa da letra na linha, e tem a própria medida.
    let mut i = Island {
        fit_text: true,
        fit_width: 3.0,
        width: 0.5,
        ..Island::default()
    };
    assert!(i.fits_text() && i.collapsed_size().0 == 720.0);
    i.line_text = false;
    assert!(!i.fits_text() && i.collapsed_size().0 < 120.0);
    i.mode = "notch".into();
    i.line_text = true;
    assert!(i.fits_text());
    // A bolha só abre para onde há tela; o lado que não vale fica guardado.
    i.mode = "bubble".into();
    i.bubble_open = "up".into();
    assert!(!i.fits_text() && i.bubble_way() == "up");
    i.bubble_dock = "island".into();
    assert_eq!(i.bubble_way(), "center");
    i.position = "bottom".into();
    assert_eq!(i.bubble_way(), "up");
    i.bubble_dock = "notch".into();
    assert_eq!(i.bubble_ways(), ["center", "left", "right"]);
    // Passagem de cliques: cada lugar tem a sua.
    w.placement.click_through = true;
    assert!(!w.passes_clicks());
    w.island.click_through = true;
    assert!(w.passes_clicks());
    // O desfoque é retangular.
    w.design.background.blur = true;
    w.design.background.shape = "leaf".into();
    w.sanitize();
    assert!(!w.design.background.blur);
    // A letra na barra acompanha o nome.
    w.placement.surface = "taskbar".into();
    w.placement.taskbar_lyrics = true;
    assert!(w.shows_lyrics());
    w.placement.taskbar_items = vec!["cover".into()];
    assert!(!w.shows_lyrics());
}
