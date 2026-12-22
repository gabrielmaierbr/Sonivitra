//! Os desenhos prontos (presets) do widget, da ilha e da barra de tarefas.

use super::*;

/// Letra oculta, num lugar razoável caso seja ligada no editor.
fn no_lyrics(size: [f32; 2]) -> Text {
    Text {
        visible: false,
        ..text(
            [12.0, size[1] * 0.5, size[0] - 24.0, size[1] * 0.5 - 12.0],
            15.0,
            "left",
            true,
        )
    }
}

fn text(rect: Rect, size: f32, align: &str, bold: bool) -> Text {
    Text {
        visible: true,
        rect,
        size,
        align: align.into(),
        bold,
        locked: false,
        single: false,
    }
}

impl Design {
    /// Preset pelo nome; `None` se não existir.
    pub fn preset(name: &str) -> Option<Self> {
        match name {
            "fluent" => Some(Self::fluent()),
            "minimal" => Some(Self::minimal()),
            "spectrum" => Some(Self::spectrum_preset()),
            "ambient" => Some(Self::ambient()),
            "vinyl" => Some(Self::vinyl()),
            "lyrics" => Some(Self::lyrics_preset()),
            "neon" => Some(Self::neon()),
            "card" => Some(Self::card()),
            "strip" => Some(Self::strip()),
            "player" => Some(Self::player()),
            "roman" => Some(Self::roman_preset()),
            _ => None,
        }
    }

    /// Capa à esquerda, título e artista, espectro embaixo deles.
    pub fn fluent() -> Self {
        Self {
            preset: "fluent".into(),
            size: [360.0, 136.0],
            background: Background {
                opacity: 0.7,
                blur: true,
                ..Background::default()
            },
            cover: Cover::default(),
            title: text([136.0, 14.0, 212.0, 26.0], 18.0, "left", true),
            artist: text([136.0, 40.0, 212.0, 20.0], 14.0, "left", false),
            spectrum: Spectrum {
                rect: [136.0, 66.0, 212.0, 44.0],
                ..Spectrum::default()
            },
            controls: Part::default(),
            lyrics: no_lyrics([360.0, 136.0]),
            font: String::new(),
            text_scale: 1.0,
            opacity: 1.0,
            effects: Default::default(),
            progress: Progress {
                visible: true,
                rect: [136.0, 116.0, 212.0, MIN_PART],
                locked: false,
                knob: false,
                times: false,
                style: String::new(),
            },
            picture: Picture::default(),
            pictures: Default::default(),
            app_icon: AppIcon::default(),
            extras: Extras::default(),
            shuffle: Extras::default(),
            repeat: Extras::default(),
            layers: Vec::new(),
            rotation: Default::default(),
            overflow: false,
            buttons: Buttons::default(),
        }
        .with_progress()
    }

    /// Faixa compacta: capa pequena e texto, sem espectro.
    pub fn minimal() -> Self {
        Self {
            preset: "minimal".into(),
            size: [300.0, 72.0],
            background: Background {
                opacity: 0.6,
                radius: 10.0,
                blur: false,
                shape: "pill".into(),
                inset: [0.0; 4],
                ..Background::default()
            },
            cover: Cover {
                rect: [10.0, 10.0, 52.0, 52.0],
                shape: "circle".into(),
                spin: true,
                ..Cover::default()
            },
            title: text([72.0, 13.0, 216.0, 24.0], 16.0, "left", true),
            artist: text([72.0, 37.0, 216.0, 20.0], 13.0, "left", false),
            spectrum: Spectrum {
                visible: false,
                rect: [72.0, 40.0, 216.0, 22.0],
                ..Spectrum::default()
            },
            controls: Part {
                rect: [200.0, 16.0, 90.0, 40.0],
                locked: false,
            },
            lyrics: no_lyrics([300.0, 72.0]),
            font: String::new(),
            text_scale: 1.0,
            opacity: 1.0,
            effects: Default::default(),
            progress: Progress::default(),
            picture: Picture::default(),
            pictures: Default::default(),
            app_icon: AppIcon::default(),
            extras: Extras::default(),
            shuffle: Extras::default(),
            repeat: Extras::default(),
            layers: Vec::new(),
            rotation: Default::default(),
            overflow: false,
            buttons: Buttons::default(),
        }
        .with_progress()
    }

    /// O espectro em destaque, espelhado; sem capa.
    pub fn spectrum_preset() -> Self {
        Self {
            preset: "spectrum".into(),
            size: [360.0, 128.0],
            background: Background::default(),
            cover: Cover {
                visible: false,
                ..Cover::default()
            },
            title: text([16.0, 12.0, 328.0, 24.0], 16.0, "left", true),
            artist: text([16.0, 34.0, 328.0, 18.0], 12.0, "left", false),
            spectrum: Spectrum {
                rect: [16.0, 58.0, 328.0, 58.0],
                style: "blocks".into(),
                bands: 32,
                peaks: false,
                ..Spectrum::default()
            },
            controls: Part {
                rect: [244.0, 8.0, 100.0, 40.0],
                locked: false,
            },
            lyrics: no_lyrics([360.0, 128.0]),
            font: String::new(),
            text_scale: 1.0,
            opacity: 1.0,
            effects: Default::default(),
            progress: Progress::default(),
            picture: Picture::default(),
            pictures: Default::default(),
            app_icon: AppIcon::default(),
            extras: Extras::default(),
            shuffle: Extras::default(),
            repeat: Extras::default(),
            layers: Vec::new(),
            rotation: Default::default(),
            overflow: false,
            buttons: Buttons::default(),
        }
        .with_progress()
    }

    /// Capa circular com brilho, texto centralizado e curva suave; fundo leve.
    pub fn ambient() -> Self {
        Self {
            preset: "ambient".into(),
            size: [260.0, 330.0],
            background: Background {
                opacity: 0.35,
                radius: 20.0,
                blur: true,
                shape: rounded(),
                inset: [0.0; 4],
                ..Background::default()
            },
            cover: Cover {
                rect: [40.0, 24.0, 180.0, 180.0],
                shape: "circle".into(),
                glow: true,
                spin: true,
                ring: true,
                ..Cover::default()
            },
            title: text([16.0, 216.0, 228.0, 26.0], 18.0, "center", true),
            artist: text([16.0, 242.0, 228.0, 20.0], 14.0, "center", false),
            spectrum: Spectrum {
                rect: [24.0, 272.0, 212.0, 40.0],
                style: "wave".into(),
                peaks: false,
                ..Spectrum::default()
            },
            controls: Part {
                rect: [80.0, 94.0, 100.0, 40.0],
                locked: false,
            },
            lyrics: no_lyrics([260.0, 330.0]),
            font: String::new(),
            text_scale: 1.0,
            opacity: 1.0,
            effects: Default::default(),
            progress: Progress::default(),
            picture: Picture::default(),
            pictures: Default::default(),
            app_icon: AppIcon::default(),
            extras: Extras::default(),
            shuffle: Extras::default(),
            repeat: Extras::default(),
            layers: Vec::new(),
            rotation: Default::default(),
            overflow: false,
            buttons: Buttons::default(),
        }
        .with_progress()
    }

    /// Disco: capa redonda girando à esquerda, texto ao lado e pontos
    /// pulsando embaixo.
    pub fn vinyl() -> Self {
        Self {
            preset: "vinyl".into(),
            size: [340.0, 120.0],
            background: Background {
                opacity: 0.5,
                radius: 16.0,
                blur: false,
                shape: "pill".into(),
                inset: [0.0; 4],
                ..Background::default()
            },
            cover: Cover {
                rect: [12.0, 12.0, 96.0, 96.0],
                shape: "circle".into(),
                spin: true,
                ring: true,
                ..Cover::default()
            },
            title: text([122.0, 18.0, 180.0, 24.0], 17.0, "left", true),
            artist: text([122.0, 42.0, 180.0, 20.0], 13.0, "left", false),
            spectrum: Spectrum {
                rect: [122.0, 70.0, 180.0, 32.0],
                style: "dots".into(),
                bands: 24,
                peaks: false,
                ..Spectrum::default()
            },
            controls: Part {
                rect: [12.0, 36.0, 96.0, 48.0],
                locked: false,
            },
            lyrics: no_lyrics([340.0, 120.0]),
            font: String::new(),
            text_scale: 1.0,
            opacity: 1.0,
            effects: Default::default(),
            progress: Progress::default(),
            picture: Picture::default(),
            pictures: Default::default(),
            app_icon: AppIcon::default(),
            extras: Extras::default(),
            shuffle: Extras::default(),
            repeat: Extras::default(),
            layers: Vec::new(),
            rotation: Default::default(),
            overflow: false,
            buttons: Buttons::default(),
        }
        .with_progress()
    }

    /// A letra em destaque: capa pequena, título e artista em cima, três
    /// linhas de letra embaixo e um espectro discreto no rodapé.
    pub fn lyrics_preset() -> Self {
        Self {
            preset: "lyrics".into(),
            size: [360.0, 236.0],
            background: Background {
                opacity: 0.6,
                blur: true,
                ..Background::default()
            },
            cover: Cover {
                rect: [12.0, 12.0, 56.0, 56.0],
                radius: 6.0,
                ..Cover::default()
            },
            title: text([78.0, 15.0, 270.0, 24.0], 16.0, "left", true),
            artist: text([78.0, 39.0, 270.0, 20.0], 13.0, "left", false),
            spectrum: Spectrum {
                rect: [12.0, 204.0, 336.0, 14.0],
                style: "line".into(),
                bands: 48,
                peaks: false,
                ..Spectrum::default()
            },
            // Canto superior direito, grandes o bastante para o clique.
            controls: Part {
                rect: [216.0, 12.0, 132.0, 48.0],
                locked: false,
            },
            lyrics: text([12.0, 80.0, 336.0, 124.0], 17.0, "left", true),
            font: String::new(),
            text_scale: 1.0,
            opacity: 1.0,
            effects: Default::default(),
            progress: Progress {
                visible: true,
                rect: [12.0, 222.0, 336.0, MIN_PART],
                locked: false,
                knob: false,
                times: false,
                style: String::new(),
            },
            picture: Picture::default(),
            pictures: Default::default(),
            app_icon: AppIcon::default(),
            extras: Extras::default(),
            shuffle: Extras::default(),
            repeat: Extras::default(),
            layers: Vec::new(),
            rotation: Default::default(),
            overflow: false,
            buttons: Buttons::default(),
        }
        .with_progress()
    }

    /// Fundo escuro e sólido, capa com brilho e espectro espelhado.
    pub fn neon() -> Self {
        Self {
            preset: "neon".into(),
            size: [360.0, 140.0],
            background: Background {
                opacity: 0.85,
                radius: 14.0,
                blur: false,
                shape: rounded(),
                inset: [0.0; 4],
                ..Background::default()
            },
            // Folga de 10 px em volta da capa para o brilho.
            cover: Cover {
                rect: [24.0, 24.0, 92.0, 92.0],
                radius: 12.0,
                glow: true,
                ..Cover::default()
            },
            title: text([140.0, 26.0, 200.0, 24.0], 17.0, "left", true),
            artist: text([140.0, 50.0, 200.0, 20.0], 13.0, "left", false),
            spectrum: Spectrum {
                rect: [140.0, 76.0, 200.0, 40.0],
                style: "mirrored".into(),
                bands: 40,
                gap: 3.0,
                sensitivity: 1.3,
                ..Spectrum::default()
            },
            controls: Part {
                rect: [240.0, 20.0, 100.0, 40.0],
                locked: false,
            },
            lyrics: no_lyrics([360.0, 140.0]),
            font: String::new(),
            text_scale: 1.0,
            opacity: 1.0,
            effects: Default::default(),
            progress: Progress::default(),
            picture: Picture::default(),
            pictures: Default::default(),
            app_icon: AppIcon::default(),
            extras: Extras::default(),
            shuffle: Extras::default(),
            repeat: Extras::default(),
            layers: Vec::new(),
            rotation: Default::default(),
            overflow: false,
            buttons: Buttons::default(),
        }
        .with_progress()
    }

    /// Cartão em pé: capa grande, texto centralizado, barra de progresso e
    /// curva suave embaixo.
    pub fn card() -> Self {
        Self {
            preset: "card".into(),
            size: [240.0, 316.0],
            background: Background {
                opacity: 0.55,
                radius: 16.0,
                blur: true,
                shape: rounded(),
                inset: [0.0; 4],
                ..Background::default()
            },
            cover: Cover {
                rect: [24.0, 20.0, 192.0, 192.0],
                radius: 14.0,
                ..Cover::default()
            },
            title: text([16.0, 222.0, 208.0, 24.0], 17.0, "center", true),
            artist: text([16.0, 246.0, 208.0, 18.0], 13.0, "center", false),
            spectrum: Spectrum {
                rect: [24.0, 272.0, 192.0, 18.0],
                style: "curve".into(),
                bands: 32,
                peaks: false,
                ..Spectrum::default()
            },
            controls: Part {
                rect: [70.0, 96.0, 100.0, 40.0],
                locked: false,
            },
            lyrics: no_lyrics([240.0, 316.0]),
            font: String::new(),
            text_scale: 1.0,
            opacity: 1.0,
            effects: Default::default(),
            progress: Progress {
                visible: true,
                rect: [24.0, 296.0, 192.0, MIN_PART],
                locked: false,
                knob: false,
                times: false,
                style: String::new(),
            },
            picture: Picture::default(),
            pictures: Default::default(),
            app_icon: AppIcon::default(),
            extras: Extras::default(),
            shuffle: Extras::default(),
            repeat: Extras::default(),
            layers: Vec::new(),
            rotation: Default::default(),
            overflow: false,
            buttons: Buttons::default(),
        }
        .with_progress()
    }

    /// Faixa larga e baixa: capa, título e artista com a linha cantada
    /// embaixo e a barra de progresso no pé.
    pub fn strip() -> Self {
        Self {
            preset: "strip".into(),
            size: [420.0, 104.0],
            background: Background {
                opacity: 0.7,
                blur: true,
                ..Background::default()
            },
            cover: Cover {
                rect: [12.0, 12.0, 80.0, 80.0],
                radius: 8.0,
                ..Cover::default()
            },
            title: text([104.0, 10.0, 200.0, 22.0], 15.0, "left", true),
            artist: text([104.0, 32.0, 200.0, 18.0], 12.0, "left", false),
            spectrum: Spectrum {
                rect: [312.0, 14.0, 96.0, 32.0],
                style: "bars".into(),
                bands: 16,
                peaks: false,
                ..Spectrum::default()
            },
            controls: Part {
                rect: [312.0, 8.0, 96.0, 40.0],
                locked: false,
            },
            lyrics: Text {
                single: true,
                ..text([104.0, 54.0, 304.0, 26.0], 16.0, "left", true)
            },
            font: String::new(),
            text_scale: 1.0,
            opacity: 1.0,
            effects: Default::default(),
            progress: Progress {
                visible: true,
                rect: [104.0, 88.0, 304.0, MIN_PART],
                locked: false,
                knob: false,
                times: false,
                style: String::new(),
            },
            picture: Picture::default(),
            pictures: Default::default(),
            app_icon: AppIcon::default(),
            extras: Extras::default(),
            shuffle: Extras::default(),
            repeat: Extras::default(),
            layers: Vec::new(),
            rotation: Default::default(),
            overflow: false,
            buttons: Buttons::default(),
        }
        .with_progress()
    }

    /// Player: capa redonda grande saindo do cartão pela esquerda; no
    /// cartão, nome e artista, os botões e a barra de progresso com bolinha,
    /// tempo e duração.
    pub fn player() -> Self {
        let size = [520.0, 170.0];
        Self {
            preset: "player".into(),
            size,
            background: Background {
                opacity: 0.9,
                radius: 18.0,
                blur: false,
                shape: rounded(),
                // O cartão começa no meio da capa e é mais baixo que ela.
                inset: [80.0, 26.0, 0.0, 26.0],
                ..Background::default()
            },
            cover: Cover {
                rect: [2.0, 2.0, 166.0, 166.0],
                shape: "circle".into(),
                ..Cover::default()
            },
            title: text([186.0, 40.0, 164.0, 30.0], 22.0, "left", true),
            artist: text([186.0, 70.0, 164.0, 22.0], 16.0, "left", false),
            spectrum: Spectrum {
                visible: false,
                rect: [186.0, 100.0, 316.0, 20.0],
                ..Spectrum::default()
            },
            controls: Part {
                rect: [360.0, 38.0, 140.0, 46.0],
                locked: false,
            },
            lyrics: no_lyrics(size),
            font: String::new(),
            text_scale: 1.0,
            opacity: 1.0,
            effects: Default::default(),
            progress: Progress {
                visible: true,
                rect: [186.0, 98.0, 320.0, 38.0],
                locked: false,
                knob: true,
                times: true,
                style: String::new(),
            },
            picture: Picture::default(),
            pictures: Default::default(),
            app_icon: AppIcon::default(),
            extras: Extras::default(),
            shuffle: Extras::default(),
            repeat: Extras::default(),
            layers: Vec::new(),
            rotation: Default::default(),
            overflow: false,
            buttons: Buttons::default(),
        }
        .with_progress()
    }

    /// Ilha aberta: cartão escuro com cantos bem redondos; capa à esquerda,
    /// nome, artista e a linha cantada, botões e a barra de progresso com
    /// tempos.
    pub fn island() -> Self {
        let size = [400.0, 140.0];
        Self {
            lyrics: Text {
                single: true,
                ..text([126.0, 64.0, 258.0, 22.0], 14.0, "left", true)
            },
            progress: Progress {
                visible: true,
                rect: [126.0, 92.0, 258.0, 34.0],
                locked: false,
                knob: true,
                times: true,
                style: String::new(),
            },
            ..Self::island_base(size, [14.0, 22.0, 96.0, 96.0], 22.0)
        }
        .with_progress()
    }

    /// Ilha aberta com a letra e a romanização: como `island`, um pouco mais
    /// alta, com lugar para a linha cantada e a romanização embaixo dela.
    /// O widget aberto da ilha "Letra e romanização", como widget comum:
    /// capa grande, título, artista, a linha cantada (com a romanização
    /// embaixo) e o progresso com os tempos.
    pub fn roman_preset() -> Self {
        let mut d = Self::island_roman();
        d.preset = "roman".into();
        d.background = Background {
            opacity: 0.7,
            blur: true,
            radius: 24.0,
            ..d.background
        };
        d
    }

    pub fn island_roman() -> Self {
        let size = [400.0, 156.0];
        Self {
            lyrics: Text {
                single: true,
                ..text([126.0, 66.0, 258.0, 36.0], 14.0, "left", true)
            },
            progress: Progress {
                visible: true,
                rect: [126.0, 106.0, 258.0, 34.0],
                locked: false,
                knob: true,
                times: true,
                style: String::new(),
            },
            ..Self::island_base(size, [14.0, 30.0, 96.0, 96.0], 22.0)
        }
        .with_progress()
    }

    /// Notch: largo e baixo, preso à borda de cima (os cantos de cima ficam
    /// retos); capa pequena, nome, artista, botões e progresso fino.
    pub fn island_notch() -> Self {
        let size = [520.0, 92.0];
        let mut d = Self::island_base(size, [16.0, 14.0, 64.0, 64.0], 14.0);
        d.background.radius = 26.0;
        d.title = text([94.0, 16.0, 270.0, 24.0], 16.0, "left", true);
        d.artist = text([94.0, 40.0, 270.0, 20.0], 13.0, "left", false);
        d.controls.rect = [380.0, 12.0, 126.0, 40.0];
        d.progress = Progress {
            visible: true,
            rect: [94.0, 64.0, 412.0, 14.0],
            locked: false,
            knob: true,
            times: false,
            style: String::new(),
        };
        d.with_progress()
    }

    /// Botões sobre a capa (ao passar o mouse): o título e o artista ficam
    /// com o espaço dos botões fixos.
    pub fn controls_on_cover(&mut self) {
        let c = self.controls.rect;
        for t in [&mut self.title, &mut self.artist] {
            if t.rect[1] < c[1] + c[3] && t.rect[1] + t.rect[3] > c[1] && c[0] > t.rect[0] {
                t.rect[2] = (c[0] + c[2] - t.rect[0]).max(t.rect[2]);
            }
        }
    }

    /// Mínima: uma faixa pequena com capa redonda, nome, artista e botões.
    pub fn island_mini() -> Self {
        let size = [310.0, 64.0];
        let mut d = Self::island_base(size, [10.0, 10.0, 44.0, 44.0], 22.0);
        d.cover.shape = "circle".into();
        d.title = text([64.0, 12.0, 146.0, 22.0], 14.0, "left", true);
        d.artist = text([64.0, 33.0, 146.0, 18.0], 12.0, "left", false);
        d.controls.rect = [214.0, 12.0, 86.0, 40.0];
        d.progress = Progress::below(size);
        d.with_progress()
    }

    /// Letras: capa pequena e botões em cima; embaixo, a letra em destaque.
    pub fn island_lyrics() -> Self {
        let size = [460.0, 156.0];
        let mut d = Self::island_base(size, [16.0, 14.0, 52.0, 52.0], 12.0);
        d.background.radius = 28.0;
        d.title = text([80.0, 16.0, 250.0, 24.0], 15.0, "left", true);
        d.artist = text([80.0, 40.0, 250.0, 20.0], 12.0, "left", false);
        d.controls.rect = [340.0, 18.0, 104.0, 40.0];
        d.lyrics = text([16.0, 76.0, 428.0, 60.0], 18.0, "left", true);
        d.progress = Progress {
            visible: true,
            rect: [16.0, 140.0, 428.0, 8.0],
            locked: false,
            knob: false,
            times: false,
            style: String::new(),
        };
        d.with_progress()
    }

    /// Espectro: capa, nome e botões; o espectro grande ocupa o resto.
    pub fn island_spectrum() -> Self {
        let size = [420.0, 132.0];
        let mut d = Self::island_base(size, [16.0, 18.0, 96.0, 96.0], 20.0);
        d.title = text([126.0, 18.0, 180.0, 26.0], 17.0, "left", true);
        d.artist = text([126.0, 44.0, 180.0, 20.0], 13.0, "left", false);
        d.controls.rect = [310.0, 18.0, 96.0, 40.0];
        d.spectrum = Spectrum {
            visible: true,
            rect: [126.0, 72.0, 280.0, 42.0],
            bands: 28,
            peaks: false,
            ..Spectrum::default()
        };
        d.progress = Progress::below(size);
        d.with_progress()
    }

    /// Base dos desenhos da ilha: fundo cheio e redondo, capa arredondada,
    /// nome, artista e botões (cada desenho ajusta o resto).
    fn island_base(size: [f32; 2], cover: Rect, cover_radius: f32) -> Self {
        Self {
            preset: "custom".into(),
            size,
            background: Background {
                opacity: 1.0,
                radius: 32.0,
                blur: false,
                shape: rounded(),
                inset: [0.0; 4],
                ..Background::default()
            },
            cover: Cover {
                rect: cover,
                radius: cover_radius,
                ..Cover::default()
            },
            title: text([126.0, 18.0, 166.0, 28.0], 18.0, "left", true),
            artist: text([126.0, 44.0, 166.0, 22.0], 14.0, "left", false),
            spectrum: Spectrum {
                visible: false,
                rect: [126.0, 80.0, 260.0, 20.0],
                ..Spectrum::default()
            },
            controls: Part {
                rect: [292.0, 16.0, 96.0, 42.0],
                locked: false,
            },
            buttons: Buttons::default(),
            lyrics: no_lyrics(size),
            font: String::new(),
            text_scale: 1.0,
            opacity: 1.0,
            effects: Default::default(),
            progress: Progress::below(size),
            picture: Picture::default(),
            pictures: Default::default(),
            app_icon: AppIcon::default(),
            extras: Extras::default(),
            shuffle: Extras::default(),
            repeat: Extras::default(),
            layers: Vec::new(),
            rotation: Default::default(),
            overflow: false,
        }
    }

    /// Cartão flutuante do widget da barra: capa, nome, espectro, botões e
    /// progresso com os tempos. Não é editável.
    pub fn flyout() -> Self {
        let size = [380.0, 160.0];
        let (x, right) = (124.0, 364.0);
        let button = |cx: f32, side: f32| [cx - side / 2.0, 92.0 - side / 2.0, side, side];
        let mut d = Self {
            size,
            cover: Cover {
                visible: true,
                rect: [16.0, 16.0, 96.0, 96.0],
                radius: 8.0,
                ..Cover::default()
            },
            title: text([x, 14.0, right - x, 24.0], 16.0, "left", true),
            artist: text([x, 38.0, right - x, 20.0], 13.0, "left", false),
            progress: Progress {
                visible: true,
                rect: [16.0, 121.0, size[0] - 32.0, 28.0],
                times: true,
                ..Progress::default()
            },
            ..Self::default()
        };
        d.background.opacity = 0.97;
        d.background.radius = 12.0;
        d.background.blur = false;
        d.background.border_width = 1.0;
        d.background.border_opacity = 0.3;
        d.spectrum.visible = false;
        d.lyrics.visible = false;
        d.picture.visible = false;
        let mid = (x + right) / 2.0;
        d.buttons.previous.rect = button(mid - 46.0, 32.0);
        d.buttons.play.rect = button(mid, 40.0);
        d.buttons.next.rect = button(mid + 46.0, 32.0);
        d.shuffle = Extras {
            visible: true,
            rect: button(mid - 92.0, 30.0),
            locked: false,
        };
        d.repeat = Extras {
            visible: true,
            rect: button(mid + 92.0, 30.0),
            locked: false,
        };
        d.sanitize();
        d.preset = "flyout".into();
        d
    }

    /// Largura que a barra de altura `h` precisa para o título e o artista
    /// (`info`) e a letra (`lyric`, 0 = sem letra) aparecerem inteiros, com
    /// os `items`, a letra ao lado ou embaixo (`below`) e o espectro com a
    /// largura escolhida (`spectrum`, 0 = automática).
    pub fn taskbar_fit(
        h: f32,
        items: &[String],
        info: f32,
        lyric: f32,
        below: bool,
        spectrum: f32,
    ) -> f32 {
        let h = h.max(MIN_PART * 2.0);
        let has = |k: &str| items.iter().any(|i| i == k);
        let text = if !has("text") {
            0.0
        } else if lyric <= 0.0 {
            info
        } else if below {
            info.max(lyric)
        } else {
            info.max(MIN_PART * 4.0) + BAR_GAP + lyric.max(40.0)
        };
        // Com menos que isto, o espectro sairia.
        let text = if has("text") && has("spectrum") {
            text.max(BAR_TEXT_MIN)
        } else {
            text
        };
        // O espectro e os botões crescem com a largura, até um limite: a
        // conta se acerta em poucas voltas.
        let mut w = 800.0f32;
        for _ in 0..24 {
            let rest: f32 = items
                .iter()
                .map(|k| match k.as_str() {
                    "cover" => h - 2.0 * bar_pad(h) + BAR_GAP,
                    "controls" => bar_controls(w, h) + BAR_GAP,
                    "app_icon" => bar_icon(h) + BAR_GAP,
                    "spectrum" => bar_spectrum(w, spectrum) + BAR_GAP,
                    _ => 0.0,
                })
                .sum();
            w = 2.0 * bar_pad(h) + rest + text;
        }
        w.ceil()
    }

    /// Desenho para a barra de tarefas: os itens de `items` (`cover`,
    /// `text`, `spectrum`, `controls`, `app_icon`) lado a lado, nessa ordem; o
    /// texto fica com o que sobra. Com `lyrics`, a letra vai ao lado do título e do
    /// artista ou embaixo do título. Calculado a cada mudança de tamanho; não
    /// é editável.
    pub fn taskbar(w: f32, h: f32, items: &[String], lyrics: bool, style: BarStyle) -> Self {
        let fonts = style.fonts;
        let w = w.max(MIN_PART * 4.0);
        let h = h.max(MIN_PART * 2.0);
        let has = |k: &str| items.iter().any(|i| i == k);
        let pad = bar_pad(h);
        let gap = BAR_GAP;
        let cover_w = h - 2.0 * pad;
        // Capa menor que o espaço dela: centrada nele.
        let cover_side = if style.cover_size > 0.0 {
            (cover_w * style.cover_size / 100.0).clamp(MIN_PART, cover_w)
        } else {
            cover_w
        };
        let controls_w = bar_controls(w, h);
        let icon_w = bar_icon(h);
        let mut spectrum_w = bar_spectrum(w, style.spectrum.width);
        if style.spectrum.width > 0.0 {
            // A largura escolhida cede lugar ao texto e aos outros itens.
            let rest: f32 = items
                .iter()
                .map(|k| match k.as_str() {
                    "cover" => cover_w + gap,
                    "controls" => controls_w + gap,
                    "app_icon" => icon_w + gap,
                    "spectrum" => gap,
                    "text" => BAR_TEXT_MIN,
                    _ => 0.0,
                })
                .sum();
            let room = (w - 2.0 * pad - rest).max(BAR_SPECTRUM.0);
            spectrum_w = spectrum_w.min(room);
        }
        let width = |k: &str, spectrum: bool| match k {
            "cover" => cover_w,
            "controls" => controls_w,
            "app_icon" => icon_w,
            "spectrum" if spectrum => spectrum_w,
            _ => 0.0,
        };
        let fixed = |spectrum: bool| -> f32 {
            items
                .iter()
                .filter(|k| width(k, spectrum) > 0.0)
                .map(|k| width(k, spectrum) + gap)
                .sum()
        };
        // O espectro só entra se sobrar lugar para o texto ser lido.
        let spectrum =
            has("spectrum") && (!has("text") || w - 2.0 * pad - fixed(true) >= BAR_TEXT_MIN - 0.5);
        let text_w = (w - 2.0 * pad - fixed(spectrum)).max(MIN_PART);
        let mut x = pad;
        let mut place = std::collections::HashMap::new();
        for k in items {
            let kw = if k == "text" {
                text_w
            } else {
                width(k, spectrum)
            };
            if kw <= 0.0 || place.contains_key(k.as_str()) {
                continue;
            }
            place.insert(k.as_str(), x.min(w - kw).max(0.0));
            x += kw + gap;
        }
        let at = |k: &str| place.get(k).copied();
        let text_x = at("text").unwrap_or(pad);
        let title_size = if fonts[0] > 0.0 {
            fonts[0]
        } else {
            (h * 0.3).clamp(10.0, 15.0)
        };
        let artist_size = if fonts[1] > 0.0 {
            fonts[1]
        } else {
            (h * 0.25).clamp(9.0, 13.0)
        };
        // Letra ao lado: título e artista ficam à esquerda e a letra ocupa o
        // resto, centrada na altura. Letra embaixo: no lugar do artista. É a
        // escolha do usuário, não depende da largura.
        let split = lyrics && !style.below;
        let info_w = if split && style.info_w > 0.0 {
            // Sabendo o que a letra precisa, o nome fica com o resto, e com
            // quase metade se não couber tudo.
            let most = if style.lyric_w > 0.0 {
                (text_w - gap - style.lyric_w).max(text_w * 0.45)
            } else {
                text_w - 40.0
            };
            style.info_w.min(most).max(MIN_PART * 4.0)
        } else if split {
            (text_w * 0.38).clamp(96.0, 170.0)
        } else {
            text_w
        };
        let second = [text_x, h * 0.5, info_w, artist_size * 1.4];
        let lyric_size = if fonts[2] > 0.0 {
            fonts[2]
        } else {
            (h * 0.28).clamp(10.0, 14.0)
        };
        let lyric_rect = if split {
            let x = text_x + info_w + gap;
            let lh = lyric_size * 1.5;
            [x, (h - lh) / 2.0, (text_w - info_w - gap).max(MIN_PART), lh]
        } else {
            second
        };
        let (bands, bands_gap) = style.spectrum.fit(spectrum_w.max(MIN_PART));
        let mut d = Self {
            preset: "taskbar".into(),
            size: [w, h],
            background: Background {
                opacity: 0.86,
                radius: (h * 0.18).clamp(4.0, 8.0),
                blur: false,
                shape: rounded(),
                inset: [0.0; 4],
                ..Background::default()
            },
            cover: Cover {
                visible: at("cover").is_some(),
                rect: [
                    at("cover").unwrap_or(pad) + (cover_w - cover_side) / 2.0,
                    pad + (cover_w - cover_side) / 2.0,
                    cover_side,
                    cover_side,
                ],
                radius: 4.0,
                ring: style.cover_ring && style.round_cover,
                ring_look: style.ring,
                shape: if style.round_cover {
                    "circle"
                } else {
                    "rounded"
                }
                .into(),
                spin: style.spin_cover,
                ..Cover::default()
            },
            title: Text {
                visible: at("text").is_some(),
                ..text(
                    [text_x, h * 0.5 - title_size * 1.3, info_w, title_size * 1.4],
                    title_size,
                    "left",
                    true,
                )
            },
            artist: Text {
                visible: at("text").is_some() && (!lyrics || split),
                ..text(second, artist_size, "left", false)
            },
            spectrum: Spectrum {
                visible: at("spectrum").is_some(),
                rect: [
                    at("spectrum").unwrap_or(pad),
                    h * 0.22,
                    spectrum_w.max(MIN_PART),
                    h * 0.56,
                ],
                style: style.spectrum.style.into(),
                bands,
                gap: bands_gap,
                peaks: style.spectrum.peaks,
                sensitivity: style.spectrum.sensitivity,
                ..Spectrum::default()
            },
            controls: Part {
                rect: [
                    at("controls")
                        .unwrap_or(w - pad - controls_w)
                        .min(w - controls_w.max(MIN_PART)),
                    0.0,
                    controls_w.max(MIN_PART),
                    h,
                ],
                locked: false,
            },
            lyrics: Text {
                visible: at("text").is_some() && lyrics,
                ..if split {
                    // No espaço entre o artista e o próximo item.
                    let align = if style.left { "left" } else { "center" };
                    text(lyric_rect, lyric_size, align, false)
                } else {
                    let r = [
                        lyric_rect[0],
                        lyric_rect[1],
                        lyric_rect[2],
                        lyric_size * 1.4,
                    ];
                    text(r, lyric_size, "left", false)
                }
            },
            font: String::new(),
            text_scale: 1.0,
            opacity: 1.0,
            effects: Default::default(),
            progress: Progress::default(),
            picture: Picture::default(),
            pictures: Default::default(),
            app_icon: AppIcon {
                visible: at("app_icon").is_some(),
                rect: [
                    at("app_icon").unwrap_or(pad),
                    (h - icon_w) / 2.0,
                    icon_w,
                    icon_w,
                ],
                locked: false,
            },
            extras: Extras::default(),
            shuffle: Extras::default(),
            repeat: Extras::default(),
            layers: Vec::new(),
            rotation: Default::default(),
            overflow: false,
            buttons: Buttons::default(),
        };
        d.sanitize();
        if style.progress {
            // No vão entre a capa e a borda de baixo (depois do `sanitize`,
            // que não aceita nada tão fino).
            d.progress.visible = true;
            // Começa junto com o primeiro item.
            let x = match items.first().map(String::as_str) {
                Some("cover") => d.cover.rect[0],
                _ => pad,
            };
            d.progress.rect = [x, h - 4.0, (w - 8.0 - x).max(MIN_PART), 3.0];
        }
        // `sanitize` não conhece este nome: o desenho da barra não vira "custom".
        d.preset = "taskbar".into();
        d
    }
}

/// Entre os itens do widget da barra.
const BAR_GAP: f32 = 8.0;
/// Menos que isto para o texto, e o espectro dá lugar a ele.
const BAR_TEXT_MIN: f32 = 110.0;

fn bar_pad(h: f32) -> f32 {
    (h * 0.1).clamp(2.0, 6.0)
}

/// Lado do ícone do aplicativo: como os ícones da barra.
fn bar_icon(h: f32) -> f32 {
    (h * 0.5).clamp(MIN_PART, 32.0)
}

fn bar_controls(w: f32, h: f32) -> f32 {
    (h * 2.2).min(w * 0.4)
}

/// Largura do espectro num widget de largura `w`; `chosen` 0 = automática.
fn bar_spectrum(w: f32, chosen: f32) -> f32 {
    if chosen > 0.0 {
        chosen
    } else {
        (w * 0.22).clamp(36.0, 80.0)
    }
}
