//! Desenho de um widget: tamanho, fundo e posição e estilo de cada elemento
//! (capa, título, artista, espectro, botões). Os presets são desenhos prontos;
//! o editor avançado altera um desenho livremente.
//!
//! Coordenadas em DIP, a partir do canto superior esquerdo do widget.
//! Um arquivo de preset leva só aparência — nunca credenciais nem caminhos.

use serde::{Deserialize, Serialize};

/// Retângulo `[x, y, largura, altura]`.
pub type Rect = [f32; 4];

/// Tamanho mínimo e máximo do widget.
pub const MIN_SIZE: f32 = 24.0;
pub const MAX_SIZE: f32 = 800.0;
/// Menor elemento editável.
pub const MIN_PART: f32 = 8.0;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Design {
    /// Preset de origem (`fluent`, `minimal`, `spectrum`, `ambient`) ou
    /// `custom` depois de editado.
    pub preset: String,
    pub size: [f32; 2],
    pub background: Background,
    pub cover: Cover,
    pub title: Text,
    pub artist: Text,
    pub spectrum: Spectrum,
    /// Área ocupada pelos botões quando fixos (não sobre a capa): a união dos
    /// três de [`Buttons`], recalculada a cada ajuste.
    pub controls: Part,
    /// Botões de reprodução: estilo, tamanho e o lugar de cada um.
    #[serde(default)]
    pub buttons: Buttons,
    /// Letra sincronizada (só aparece com as letras ligadas em Geral).
    pub lyrics: Text,
    /// Barra de progresso da música.
    pub progress: Progress,
    /// Imagem ou GIF escolhido pelo usuário.
    pub picture: Picture,
    /// Aleatório e repetir num elemento só, como eram antes de cada um ser
    /// o seu: só lido, para os arquivos antigos (vira `shuffle` e `repeat`).
    #[serde(skip_serializing)]
    pub extras: Extras,
    /// Botão de aleatório, à parte dos de reprodução.
    pub shuffle: Extras,
    /// Botão de repetir.
    pub repeat: Extras,
    /// Efeitos (espectro, anel e brilho da capa) podem passar das bordas.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub overflow: bool,
    /// Família de fonte dos textos; vazio = a do Windows (Segoe UI Variable).
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub font: String,
    /// Tamanho dos textos (título, artista e letra) em relação ao desenho,
    /// de [`TEXT_SCALE`]`.0` a `.1`; 1 = como desenhado. Escolha do usuário,
    /// como a fonte: fica ao trocar de desenho.
    #[serde(default = "one", skip_serializing_if = "is_one")]
    pub text_scale: f32,
    /// Efeitos animados das partes (letra, progresso, botões, capa).
    #[serde(default, skip_serializing_if = "crate::effects::Effects::is_empty")]
    pub effects: crate::effects::Effects,
    /// Ordem das camadas, de baixo para cima (chaves de [`PartId::key`]);
    /// vazia = a ordem padrão ([`PartId::LAYERS`]). Use
    /// [`Design::layers`] para ler.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub layers: Vec<String>,
    /// Giro de cada elemento em graus (horário), pela chave dele; ausente = 0.
    #[serde(default, skip_serializing_if = "std::collections::BTreeMap::is_empty")]
    pub rotation: std::collections::BTreeMap<String, f32>,
}

/// Limites de [`Design::text_scale`].
pub const TEXT_SCALE: (f32, f32) = (0.6, 1.6);

fn one() -> f32 {
    1.0
}

fn is_one(v: &f32) -> bool {
    *v == 1.0
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Background {
    /// 0 = invisível, 1 = sólido.
    pub opacity: f32,
    pub radius: f32,
    /// Desfoca o que está atrás do widget (acrílico) em vez de cor sólida.
    pub blur: bool,
    /// Formato: `rounded` (retângulo com `radius`), `pill`, `squircle`,
    /// `hexagon` ou `leaf`.
    #[serde(default = "rounded")]
    pub shape: String,
    /// Recuo do fundo em relação ao widget (esquerda, cima, direita, baixo),
    /// em DIP: o que fica de fora (a capa, por exemplo) sai do cartão.
    #[serde(default, skip_serializing_if = "no_inset")]
    pub inset: [f32; 4],
}

fn no_inset(v: &[f32; 4]) -> bool {
    v.iter().all(|&x| x == 0.0)
}

fn rounded() -> String {
    "rounded".into()
}

/// Opções do texto no widget da barra.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct BarStyle {
    /// Título, artista e letra em DIP; 0 = automático.
    pub fonts: [f32; 3],
    /// Letra embaixo do título, no lugar do artista (senão, ao lado).
    pub below: bool,
    /// Letra ao lado alinhada à esquerda (senão, centrada).
    pub left: bool,
    /// Largura do título e do artista com a letra ao lado, em DIP; 0 =
    /// automática.
    pub info_w: f32,
    /// Capa redonda.
    pub round_cover: bool,
    /// Capa girando como um disco.
    pub spin_cover: bool,
    /// Anel de espectro em volta da capa redonda.
    pub cover_ring: bool,
    /// Tamanho da capa em % do espaço dela (0 = automático).
    pub cover_size: f32,
}

impl Background {
    pub const SHAPES: [&str; 5] = ["rounded", "pill", "squircle", "hexagon", "leaf"];

    /// Formato além do retângulo arredondado de sempre?
    pub fn shaped(&self) -> bool {
        self.shape != "rounded"
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Cover {
    pub visible: bool,
    pub rect: Rect,
    /// `rounded`, `square` ou `circle`.
    pub shape: String,
    /// Raio dos cantos quando `rounded`.
    pub radius: f32,
    /// Brilho com a cor da capa em volta.
    pub glow: bool,
    /// Gira devagar enquanto a música toca (como um disco).
    pub spin: bool,
    /// Capa redonda: barras do espectro em círculo, em volta dela.
    pub ring: bool,
    pub locked: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Text {
    pub visible: bool,
    pub rect: Rect,
    pub size: f32,
    /// `left`, `center` ou `right`.
    pub align: String,
    pub bold: bool,
    pub locked: bool,
    /// Só na letra: mostra apenas a linha cantada, sem as vizinhas.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub single: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Spectrum {
    pub visible: bool,
    pub rect: Rect,
    /// `bars`, `mirrored` (espelhadas a partir do meio) ou `curve`.
    pub style: String,
    /// Quantas barras desenhar (a análise é reagrupada).
    pub bands: u32,
    pub gap: f32,
    pub peaks: bool,
    /// Ganho das barras: 1 = normal; maior deixa as ondas mais altas.
    pub sensitivity: f32,
    pub locked: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct Progress {
    pub visible: bool,
    /// Largura zero = ainda sem lugar (arquivo antigo): vai para o pé do widget.
    pub rect: Rect,
    pub locked: bool,
    /// Bolinha na ponta do trecho tocado.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub knob: bool,
    /// Tempo tocado e duração embaixo da barra.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub times: bool,
    /// Desenho da barra: vazio ou `line` (linha fina), `wavy` (onda no
    /// trecho tocado), `thick` (grossa, com um vão antes do resto),
    /// `segments`, `dots` ou `gradient`. Ver [`PROGRESS_STYLES`].
    #[serde(skip_serializing_if = "String::is_empty")]
    pub style: String,
}

/// Desenhos da barra de progresso.
pub const PROGRESS_STYLES: [&str; 6] = ["line", "wavy", "thick", "segments", "dots", "gradient"];

impl Progress {
    /// Oculta, no pé do widget, caso seja ligada no editor.
    pub fn below(size: [f32; 2]) -> Self {
        Self {
            visible: false,
            rect: [12.0, size[1] - 16.0, size[0] - 24.0, MIN_PART],
            locked: false,
            knob: false,
            times: false,
            style: String::new(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct Picture {
    pub visible: bool,
    /// Largura zero = ainda sem lugar: vai para o canto do widget.
    pub rect: Rect,
    /// Nome do arquivo copiado para a pasta de imagens (só o nome, sem
    /// caminho); vazio = nenhuma imagem escolhida.
    pub file: String,
    /// `contain` (inteira, sem cortar) ou `cover` (preenche, cortando).
    pub fit: String,
    /// Raio dos cantos.
    pub radius: f32,
    pub locked: bool,
}

impl Picture {
    /// Oculta, num quadrado no canto superior direito.
    pub fn corner(size: [f32; 2]) -> Self {
        let side = (size[0].min(size[1]) * 0.4).clamp(MIN_PART, 96.0);
        Self {
            visible: false,
            rect: [size[0] - side - 12.0, 12.0, side, side],
            file: String::new(),
            fit: "contain".into(),
            radius: 0.0,
            locked: false,
        }
    }
}

/// Um botão à parte dos de reprodução (aleatório ou repetir); também o
/// elemento antigo que juntava os dois.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct Extras {
    pub visible: bool,
    /// Largura zero = ainda sem lugar: vai para o canto do widget.
    pub rect: Rect,
    pub locked: bool,
}

impl Extras {
    /// Oculto, no canto superior direito.
    pub fn corner(size: [f32; 2]) -> Self {
        let w = 88.0_f32.min(size[0] - 24.0).max(MIN_PART * 2.0);
        Self {
            visible: false,
            rect: [
                size[0] - w - 12.0,
                12.0,
                w,
                36.0_f32.min(size[1] - 24.0).max(MIN_PART),
            ],
            locked: false,
        }
    }
}

/// Estilos dos botões de reprodução.
pub const BUTTON_STYLES: [&str; 6] = [
    "fluent", "glass", "outline", "minimal", "capsule", "terminal",
];
/// Tamanho dos botões em % do normal.
pub const BUTTON_SIZE: (f32, f32) = (50.0, 200.0);

/// Botões de reprodução: cada um é um elemento à parte no editor.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Buttons {
    /// Um de [`BUTTON_STYLES`].
    pub style: String,
    /// % do tamanho normal.
    pub size: f32,
    pub previous: ButtonPart,
    pub play: ButtonPart,
    pub next: ButtonPart,
}

impl Default for Buttons {
    fn default() -> Self {
        Self {
            style: "fluent".into(),
            size: 100.0,
            previous: ButtonPart::default(),
            play: ButtonPart::default(),
            next: ButtonPart::default(),
        }
    }
}

/// Um botão: lugar próprio e se aparece.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct ButtonPart {
    pub visible: bool,
    /// Largura zero = ainda sem lugar: um terço da área dos botões.
    pub rect: Rect,
    pub locked: bool,
}

impl Default for ButtonPart {
    fn default() -> Self {
        Self {
            visible: true,
            rect: [0.0; 4],
            locked: false,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Part {
    pub rect: Rect,
    pub locked: bool,
}

/// A ordem dada, sem repetidos, e depois os que faltam na ordem padrão.
fn complete(order: impl Iterator<Item = PartId>) -> Vec<PartId> {
    let mut out: Vec<PartId> = Vec::new();
    for p in order.chain(PartId::LAYERS) {
        if !out.contains(&p) {
            out.push(p);
        }
    }
    out
}

/// Elementos que o editor move e redimensiona.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum PartId {
    Cover,
    Title,
    Artist,
    Spectrum,
    Previous,
    Play,
    Next,
    Lyrics,
    Progress,
    Picture,
    Shuffle,
    Repeat,
}

impl PartId {
    /// Ordem padrão das camadas, de baixo para cima (a de antes de haver
    /// camadas: capa, textos, letra, espectro, imagem, progresso, botões).
    pub const LAYERS: [PartId; 12] = [
        Self::Cover,
        Self::Title,
        Self::Artist,
        Self::Lyrics,
        Self::Spectrum,
        Self::Picture,
        Self::Progress,
        Self::Previous,
        Self::Play,
        Self::Next,
        Self::Shuffle,
        Self::Repeat,
    ];

    /// Nome gravado no arquivo.
    pub fn key(self) -> &'static str {
        match self {
            Self::Cover => "cover",
            Self::Title => "title",
            Self::Artist => "artist",
            Self::Spectrum => "spectrum",
            Self::Previous => "previous",
            Self::Play => "play",
            Self::Next => "next",
            Self::Lyrics => "lyrics",
            Self::Progress => "progress",
            Self::Picture => "picture",
            Self::Shuffle => "shuffle",
            Self::Repeat => "repeat",
        }
    }

    pub fn from_key(key: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|p| p.key() == key)
    }

    pub const ALL: [PartId; 12] = [
        Self::Cover,
        Self::Title,
        Self::Artist,
        Self::Spectrum,
        Self::Previous,
        Self::Play,
        Self::Next,
        Self::Lyrics,
        Self::Progress,
        Self::Picture,
        Self::Shuffle,
        Self::Repeat,
    ];
}

/// Máximo de barras do espectro (é também o número de bandas analisadas).
pub const MAX_BANDS: u32 = 128;

pub const PRESETS: [&str; 11] = [
    "fluent", "minimal", "spectrum", "ambient", "vinyl", "lyrics", "neon", "card", "strip",
    "player", "roman",
];

impl Default for Design {
    fn default() -> Self {
        Self::fluent()
    }
}

impl Default for Background {
    fn default() -> Self {
        Self {
            opacity: 0.86,
            radius: 12.0,
            blur: false,
            shape: rounded(),
            inset: [0.0; 4],
        }
    }
}

impl Default for Cover {
    fn default() -> Self {
        Self {
            visible: true,
            rect: [12.0, 12.0, 112.0, 112.0],
            shape: "rounded".into(),
            radius: 8.0,
            glow: false,
            spin: false,
            ring: false,
            locked: false,
        }
    }
}

impl Default for Text {
    fn default() -> Self {
        Self {
            visible: true,
            rect: [0.0, 0.0, 100.0, 20.0],
            size: 14.0,
            align: "left".into(),
            bold: false,
            locked: false,
            single: false,
        }
    }
}

impl Default for Spectrum {
    fn default() -> Self {
        Self {
            visible: true,
            rect: [136.0, 70.0, 212.0, 54.0],
            style: "bars".into(),
            bands: 32,
            gap: 2.0,
            peaks: true,
            sensitivity: 1.0,
            locked: false,
        }
    }
}

impl Default for Part {
    fn default() -> Self {
        Self {
            rect: [228.0, 12.0, 120.0, 44.0],
            locked: false,
        }
    }
}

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
    /// `t` (título, artista ou letra) no tamanho mostrado, com
    /// [`Self::text_scale`].
    pub fn shown_text(&self, t: &Text) -> Text {
        Text {
            size: t.size * self.text_scale,
            ..t.clone()
        }
    }

    /// Põe a escala nos tamanhos (para arquivos que não a guardam).
    pub fn bake_text_scale(&mut self) {
        for t in [&mut self.title, &mut self.artist, &mut self.lyrics] {
            t.size *= self.text_scale;
        }
        self.text_scale = 1.0;
    }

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
                blur: true,
                shape: "pill".into(),
                inset: [0.0; 4],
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
            effects: Default::default(),
            progress: Progress::default(),
            picture: Picture::default(),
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
            effects: Default::default(),
            progress: Progress::default(),
            picture: Picture::default(),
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
            effects: Default::default(),
            progress: Progress::default(),
            picture: Picture::default(),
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
                blur: true,
                shape: "pill".into(),
                inset: [0.0; 4],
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
            effects: Default::default(),
            progress: Progress::default(),
            picture: Picture::default(),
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
            effects: Default::default(),
            progress: Progress::default(),
            picture: Picture::default(),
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
            effects: Default::default(),
            progress: Progress::below(size),
            picture: Picture::default(),
            extras: Extras::default(),
            shuffle: Extras::default(),
            repeat: Extras::default(),
            layers: Vec::new(),
            rotation: Default::default(),
            overflow: false,
        }
    }

    /// Desenho para a barra de tarefas: altura da barra, capa quadrada à
    /// esquerda, título e artista em duas linhas e um espectro pequeno à
    /// direita (dando lugar aos botões quando eles ficam fixos). Calculado a
    /// cada mudança de tamanho; não é editável.
    /// Desenho para a barra de tarefas: os itens de `items` (`cover`,
    /// `text`, `spectrum`, `controls`) lado a lado, nessa ordem; o texto fica
    /// com o que sobra. Com `lyrics`, a segunda linha mostra a linha cantada.
    /// Widget da barra de tarefas com os itens na ordem dada.
    pub fn taskbar(w: f32, h: f32, items: &[String], lyrics: bool, style: BarStyle) -> Self {
        let fonts = style.fonts;
        let w = w.max(MIN_PART * 4.0);
        let h = h.max(MIN_PART * 2.0);
        let has = |k: &str| items.iter().any(|i| i == k);
        let pad = (h * 0.1).clamp(2.0, 6.0);
        let gap = 8.0;
        let cover_w = h - 2.0 * pad;
        // Capa menor que o espaço dela: centrada nele.
        let cover_side = if style.cover_size > 0.0 {
            (cover_w * style.cover_size / 100.0).clamp(MIN_PART, cover_w)
        } else {
            cover_w
        };
        let controls_w = (h * 2.2).min(w * 0.4);
        let spectrum_w = (w * 0.22).clamp(36.0, 80.0);
        let width = |k: &str, spectrum: bool| match k {
            "cover" => cover_w,
            "controls" => controls_w,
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
        let spectrum = has("spectrum") && (!has("text") || w - 2.0 * pad - fixed(true) >= 110.0);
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
            style.info_w.min(text_w - 40.0).max(MIN_PART * 4.0)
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
        let mut d = Self {
            preset: "taskbar".into(),
            size: [w, h],
            background: Background {
                opacity: 0.86,
                radius: (h * 0.18).clamp(4.0, 8.0),
                blur: false,
                shape: rounded(),
                inset: [0.0; 4],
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
                bands: 12,
                gap: 2.0,
                peaks: false,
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
            effects: Default::default(),
            progress: Progress::default(),
            picture: Picture::default(),
            extras: Extras::default(),
            shuffle: Extras::default(),
            repeat: Extras::default(),
            layers: Vec::new(),
            rotation: Default::default(),
            overflow: false,
            buttons: Buttons::default(),
        };
        d.sanitize();
        // `sanitize` não conhece este nome: o desenho da barra não vira "custom".
        d.preset = "taskbar".into();
        d
    }

    /// Põe a barra de progresso (oculta) no pé do widget, se ainda não tem lugar.
    fn with_progress(mut self) -> Self {
        if self.progress.rect[2].is_nan() || self.progress.rect[2] <= 0.0 {
            self.progress = Progress::below(self.size);
        }
        if self.picture.rect[2].is_nan() || self.picture.rect[2] <= 0.0 {
            self.picture = Picture::corner(self.size);
        }
        self.place_extras();
        self.place_buttons();
        self
    }

    /// Aleatório e repetir no lugar padrão (ocultos, no canto), para quem
    /// monta um desenho sem eles.
    pub fn sanitize_extras(&mut self) {
        self.place_extras();
    }

    /// Aleatório e repetir ainda sem lugar: cada um numa metade do elemento
    /// antigo que os juntava (se o desenho tem um) ou do canto do widget.
    fn place_extras(&mut self) {
        let empty = |r: &Rect| r[2].is_nan() || r[2] <= 0.0;
        // O elemento antigo (só em arquivos de antes) manda: o lugar que o
        // padrão deu ao ler fica para trás.
        let legacy = !empty(&self.extras.rect);
        if legacy {
            self.shuffle.rect = [0.0; 4];
            self.repeat.rect = [0.0; 4];
        }
        if !empty(&self.shuffle.rect) && !empty(&self.repeat.rect) {
            return;
        }
        let old = if !legacy {
            Extras::corner(self.size)
        } else {
            self.extras.clone()
        };
        let [x, y, w, h] = old.rect;
        let half = w / 2.0;
        let part = |x: f32| Extras {
            visible: old.visible,
            rect: [x, y, half, h],
            locked: old.locked,
        };
        if empty(&self.shuffle.rect) {
            self.shuffle = part(x);
        }
        if empty(&self.repeat.rect) {
            self.repeat = part(x + half);
        }
        self.extras = Extras::default();
    }

    /// Botões ainda sem lugar ganham um terço da área dos botões; a área
    /// passa a ser a união dos visíveis.
    fn place_buttons(&mut self) {
        let [x, y, w, h] = self.controls.rect;
        let third = w / 3.0;
        let b = &mut self.buttons;
        for (i, part) in [&mut b.previous, &mut b.play, &mut b.next]
            .into_iter()
            .enumerate()
        {
            if part.rect[2].is_nan() || part.rect[2] <= 0.0 {
                part.rect = [x + third * i as f32, y, third, h];
            }
        }
        let shown: Vec<Rect> = [&b.previous, &b.play, &b.next]
            .into_iter()
            .filter(|p| p.visible)
            .map(|p| p.rect)
            .collect();
        if let Some(first) = shown.first() {
            let mut u = *first;
            for r in &shown[1..] {
                let (r0, b0) = (u[0] + u[2], u[1] + u[3]);
                u[0] = u[0].min(r[0]);
                u[1] = u[1].min(r[1]);
                u[2] = r0.max(r[0] + r[2]) - u[0];
                u[3] = b0.max(r[1] + r[3]) - u[1];
            }
            self.controls.rect = u;
        }
    }

    /// As camadas, de baixo para cima: as gravadas e, depois, as que faltam
    /// na ordem padrão.
    pub fn layers(&self) -> Vec<PartId> {
        complete(self.layers.iter().filter_map(|k| PartId::from_key(k)))
    }

    /// Grava a ordem das camadas (de baixo para cima); a padrão não vai
    /// para o arquivo.
    pub fn set_layers(&mut self, order: &[PartId]) {
        let full = complete(order.iter().copied());
        self.layers = if full == PartId::LAYERS {
            Vec::new()
        } else {
            full.iter().map(|p| p.key().to_string()).collect()
        };
    }

    /// Giro do elemento, em graus.
    pub fn rotation(&self, part: PartId) -> f32 {
        self.rotation.get(part.key()).copied().unwrap_or(0.0)
    }

    /// Gira o elemento (de -180 a 180; 0 tira do arquivo).
    pub fn set_rotation(&mut self, part: PartId, degrees: f32) {
        let d = if degrees.is_finite() {
            (degrees + 180.0).rem_euclid(360.0) - 180.0
        } else {
            0.0
        };
        let d = (d * 10.0).round() / 10.0;
        if d == 0.0 {
            self.rotation.remove(part.key());
        } else {
            self.rotation.insert(part.key().to_string(), d);
        }
    }

    pub fn rect(&self, part: PartId) -> Rect {
        match part {
            PartId::Cover => self.cover.rect,
            PartId::Title => self.title.rect,
            PartId::Artist => self.artist.rect,
            PartId::Spectrum => self.spectrum.rect,
            PartId::Previous => self.buttons.previous.rect,
            PartId::Play => self.buttons.play.rect,
            PartId::Next => self.buttons.next.rect,
            PartId::Lyrics => self.lyrics.rect,
            PartId::Progress => self.progress.rect,
            PartId::Picture => self.picture.rect,
            PartId::Shuffle => self.shuffle.rect,
            PartId::Repeat => self.repeat.rect,
        }
    }

    pub fn rect_mut(&mut self, part: PartId) -> &mut Rect {
        match part {
            PartId::Cover => &mut self.cover.rect,
            PartId::Title => &mut self.title.rect,
            PartId::Artist => &mut self.artist.rect,
            PartId::Spectrum => &mut self.spectrum.rect,
            PartId::Previous => &mut self.buttons.previous.rect,
            PartId::Play => &mut self.buttons.play.rect,
            PartId::Next => &mut self.buttons.next.rect,
            PartId::Lyrics => &mut self.lyrics.rect,
            PartId::Progress => &mut self.progress.rect,
            PartId::Picture => &mut self.picture.rect,
            PartId::Shuffle => &mut self.shuffle.rect,
            PartId::Repeat => &mut self.repeat.rect,
        }
    }

    pub fn visible(&self, part: PartId) -> bool {
        match part {
            PartId::Cover => self.cover.visible,
            PartId::Title => self.title.visible,
            PartId::Artist => self.artist.visible,
            PartId::Spectrum => self.spectrum.visible,
            PartId::Previous => self.buttons.previous.visible,
            PartId::Play => self.buttons.play.visible,
            PartId::Next => self.buttons.next.visible,
            PartId::Lyrics => self.lyrics.visible,
            PartId::Progress => self.progress.visible,
            PartId::Picture => self.picture.visible,
            PartId::Shuffle => self.shuffle.visible,
            PartId::Repeat => self.repeat.visible,
        }
    }

    pub fn set_visible(&mut self, part: PartId, on: bool) {
        match part {
            PartId::Cover => self.cover.visible = on,
            PartId::Title => self.title.visible = on,
            PartId::Artist => self.artist.visible = on,
            PartId::Spectrum => self.spectrum.visible = on,
            PartId::Previous => self.buttons.previous.visible = on,
            PartId::Play => self.buttons.play.visible = on,
            PartId::Next => self.buttons.next.visible = on,
            PartId::Lyrics => self.lyrics.visible = on,
            PartId::Progress => self.progress.visible = on,
            PartId::Picture => self.picture.visible = on,
            PartId::Shuffle => self.shuffle.visible = on,
            PartId::Repeat => self.repeat.visible = on,
        }
    }

    pub fn locked(&self, part: PartId) -> bool {
        match part {
            PartId::Cover => self.cover.locked,
            PartId::Title => self.title.locked,
            PartId::Artist => self.artist.locked,
            PartId::Spectrum => self.spectrum.locked,
            PartId::Previous => self.buttons.previous.locked,
            PartId::Play => self.buttons.play.locked,
            PartId::Next => self.buttons.next.locked,
            PartId::Lyrics => self.lyrics.locked,
            PartId::Progress => self.progress.locked,
            PartId::Picture => self.picture.locked,
            PartId::Shuffle => self.shuffle.locked,
            PartId::Repeat => self.repeat.locked,
        }
    }

    pub fn set_locked(&mut self, part: PartId, on: bool) {
        match part {
            PartId::Cover => self.cover.locked = on,
            PartId::Title => self.title.locked = on,
            PartId::Artist => self.artist.locked = on,
            PartId::Spectrum => self.spectrum.locked = on,
            PartId::Previous => self.buttons.previous.locked = on,
            PartId::Play => self.buttons.play.locked = on,
            PartId::Next => self.buttons.next.locked = on,
            PartId::Lyrics => self.lyrics.locked = on,
            PartId::Progress => self.progress.locked = on,
            PartId::Picture => self.picture.locked = on,
            PartId::Shuffle => self.shuffle.locked = on,
            PartId::Repeat => self.repeat.locked = on,
        }
    }

    /// Corrige valores fora do lugar (arquivo editado à mão, preset importado):
    /// tamanhos nos limites, elementos dentro do widget, nomes conhecidos.
    pub fn sanitize(&mut self) {
        self.place_extras();
        self.rotation
            .retain(|k, v| PartId::from_key(k).is_some() && v.is_finite() && *v != 0.0);
        self.layers.retain(|k| PartId::from_key(k).is_some());
        if !PROGRESS_STYLES.contains(&self.progress.style.as_str()) || self.progress.style == "line"
        {
            self.progress.style.clear();
        }
        let finite = |v: f32, d: f32| if v.is_finite() { v } else { d };
        for i in 0..2 {
            self.size[i] = finite(self.size[i], 200.0).clamp(MIN_SIZE, MAX_SIZE);
        }
        let [w, h] = self.size;
        // A elipse saiu da lista; a pílula é a mais parecida.
        if self.background.shape == "ellipse" {
            self.background.shape = "pill".into();
        }
        // O desfoque do Windows cobre a janela inteira, margem inclusive.
        if self.background.blur {
            self.overflow = false;
        }
        if !Background::SHAPES.contains(&self.background.shape.as_str()) {
            self.background.shape = rounded();
        }
        if self.progress.rect[2].is_nan() || self.progress.rect[2] <= 0.0 {
            let visible = self.progress.visible;
            self.progress = Progress {
                visible,
                ..Progress::below(self.size)
            };
        }
        if self.picture.rect[2].is_nan() || self.picture.rect[2] <= 0.0 {
            let keep = self.picture.clone();
            self.picture = Picture {
                visible: keep.visible,
                file: keep.file,
                ..Picture::corner(self.size)
            };
        }
        if !["contain", "cover"].contains(&self.picture.fit.as_str()) {
            self.picture.fit = "contain".into();
        }
        // Só o nome: nada de caminhos vindos de presets importados.
        if let Some(name) = std::path::Path::new(&self.picture.file).file_name() {
            self.picture.file = name.to_string_lossy().into_owned();
        } else {
            self.picture.file.clear();
        }
        self.picture.radius = finite(self.picture.radius, 0.0).clamp(0.0, 200.0);
        if !BUTTON_STYLES.contains(&self.buttons.style.as_str()) {
            self.buttons.style = "fluent".into();
        }
        self.buttons.size = finite(self.buttons.size, 100.0).clamp(BUTTON_SIZE.0, BUTTON_SIZE.1);
        self.place_buttons();
        for part in PartId::ALL {
            let r = self.rect_mut(part);
            for v in r.iter_mut() {
                *v = finite(*v, 0.0);
            }
            r[2] = r[2].clamp(MIN_PART, w);
            r[3] = r[3].clamp(MIN_PART, h);
            r[0] = r[0].clamp(0.0, w - r[2]);
            r[1] = r[1].clamp(0.0, h - r[3]);
        }
        self.place_buttons();
        // Recuo do fundo: no máximo um terço do widget de cada lado. O
        // desfoque do Windows cobre a janela toda, então não combina com ele.
        let [w, h] = self.size;
        let limits = [w / 3.0, h / 3.0, w / 3.0, h / 3.0];
        for (v, max) in self.background.inset.iter_mut().zip(limits) {
            *v = finite(*v, 0.0).clamp(0.0, max.max(0.0));
        }
        if !no_inset(&self.background.inset) {
            self.background.blur = false;
        }
        let b = &mut self.background;
        b.opacity = finite(b.opacity, 0.86).clamp(0.0, 1.0);
        b.radius = finite(b.radius, 12.0).clamp(0.0, 64.0);
        let c = &mut self.cover;
        if !["rounded", "square", "circle"].contains(&c.shape.as_str()) {
            c.shape = "rounded".into();
        }
        c.radius = finite(c.radius, 8.0).clamp(0.0, 200.0);
        for t in [&mut self.title, &mut self.artist, &mut self.lyrics] {
            t.size = finite(t.size, 14.0).clamp(8.0, 72.0);
            if !["left", "center", "right"].contains(&t.align.as_str()) {
                t.align = "left".into();
            }
        }
        let s = &mut self.spectrum;
        if ![
            "bars", "mirrored", "curve", "blocks", "dots", "wave", "line",
        ]
        .contains(&s.style.as_str())
        {
            s.style = "bars".into();
        }
        s.bands = s.bands.clamp(4, MAX_BANDS);
        s.sensitivity = if s.sensitivity.is_finite() {
            s.sensitivity.clamp(0.25, 3.0)
        } else {
            1.0
        };
        s.gap = finite(s.gap, 2.0).clamp(0.0, 16.0);
        self.effects.sanitize();
        self.text_scale = if self.text_scale.is_finite() {
            (self.text_scale * 20.0)
                .round()
                .clamp(TEXT_SCALE.0 * 20.0, TEXT_SCALE.1 * 20.0)
                / 20.0
        } else {
            1.0
        };
        if !PRESETS.contains(&self.preset.as_str())
            && !crate::portable::catalog::is_key(&self.preset)
        {
            self.preset = "custom".into();
        }
    }
}

/// Arquivo de preset para importar e exportar (`.sonivitra-preset`, em TOML).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PresetFile {
    /// Sempre `sonivitra-preset`: evita importar outro TOML por engano.
    pub format: String,
    pub version: u32,
    pub name: String,
    pub design: Design,
    #[serde(default)]
    pub appearance: crate::Appearance,
}

pub const PRESET_FORMAT: &str = "sonivitra-preset";

impl PresetFile {
    pub fn new(name: &str, design: &Design, appearance: &crate::Appearance) -> Self {
        Self {
            format: PRESET_FORMAT.into(),
            version: 1,
            name: name.into(),
            design: design.clone(),
            appearance: appearance.clone(),
        }
    }

    pub fn to_toml(&self) -> Result<String, crate::Error> {
        toml::to_string_pretty(self).map_err(|e| crate::Error::Parse(e.to_string()))
    }

    /// Lê e valida; os valores já saem corrigidos.
    pub fn parse(text: &str) -> Result<Self, crate::Error> {
        let mut p: PresetFile =
            toml::from_str(text).map_err(|e| crate::Error::Parse(e.to_string()))?;
        if p.format != PRESET_FORMAT {
            return Err(crate::Error::Parse("não é um preset do Sonivitra".into()));
        }
        if p.version > 1 {
            return Err(crate::Error::NewerVersion(p.version));
        }
        p.design.sanitize();
        p.appearance.sanitize();
        p.name = p
            .name
            .chars()
            .filter(|c| !c.is_control())
            .take(40)
            .collect();
        Ok(p)
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn imagem_guarda_so_o_nome() {
        let mut d = Design::default();
        d.picture.file = r"C:\Users\alguem\gif.gif".into();
        d.picture.fit = "estranho".into();
        d.sanitize();
        assert_eq!(d.picture.file, "gif.gif");
        assert_eq!(d.picture.fit, "contain");
        assert!(d.picture.rect[2] > 0.0);
    }

    use super::*;

    #[test]
    fn camadas_e_giro_vao_e_voltam() {
        let mut d = Design::fluent();
        assert_eq!(d.layers(), PartId::LAYERS);
        // Capa no topo: só a ordem nova vai para o arquivo.
        let mut order = d.layers();
        order.retain(|&p| p != PartId::Cover);
        order.push(PartId::Cover);
        d.set_layers(&order);
        assert_eq!(d.layers().last(), Some(&PartId::Cover));
        assert_eq!(d.layers.len(), PartId::LAYERS.len());
        d.set_layers(&PartId::LAYERS);
        assert!(d.layers.is_empty());
        // Giro: de -180 a 180, e 0 sai do arquivo.
        d.set_rotation(PartId::Title, 370.0);
        assert_eq!(d.rotation(PartId::Title), 10.0);
        d.set_rotation(PartId::Title, -190.0);
        assert_eq!(d.rotation(PartId::Title), 170.0);
        d.set_rotation(PartId::Title, 0.0);
        assert!(d.rotation.is_empty());
        // Chaves desconhecidas somem ao limpar.
        d.rotation.insert("x".into(), 5.0);
        d.layers = vec!["x".into(), "cover".into()];
        d.sanitize();
        assert!(d.rotation.is_empty());
        assert_eq!(d.layers, vec!["cover".to_string()]);
        assert_eq!(d.layers()[0], PartId::Cover);
    }

    #[test]
    fn presets_validos() {
        for name in PRESETS {
            let d = Design::preset(name).unwrap();
            let mut s = d.clone();
            s.sanitize();
            assert_eq!(d, s, "{name} já sai dentro dos limites");
        }
        assert!(Design::preset("outro").is_none());
    }

    #[test]
    fn corrige_valores_fora_do_lugar() {
        let mut d = Design::fluent();
        d.size = [5000.0, f32::NAN];
        d.cover.rect = [-50.0, 900.0, 2.0, 2000.0];
        d.cover.shape = "estrela".into();
        d.spectrum.bands = 1000;
        d.title.align = "?".into();
        d.preset = "x".into();
        d.sanitize();
        assert_eq!(d.size, [MAX_SIZE, 200.0]);
        let r = d.cover.rect;
        assert!(r[0] >= 0.0 && r[1] >= 0.0 && r[0] + r[2] <= 800.0 && r[1] + r[3] <= 200.0);
        assert_eq!(r[2], MIN_PART);
        assert_eq!(d.cover.shape, "rounded");
        assert_eq!(d.spectrum.bands, MAX_BANDS);
        assert_eq!(d.title.align, "left");
        assert_eq!(d.preset, "custom");
    }

    #[test]
    fn desenho_da_barra_cabe_na_barra() {
        let items = |list: &[&str]| list.iter().map(|s| s.to_string()).collect::<Vec<_>>();
        let all = items(&["cover", "text", "spectrum", "controls"]);
        for (w, h, list) in [
            (320.0, 48.0, items(&["cover", "text", "spectrum"])),
            (160.0, 32.0, all.clone()),
            (500.0, 48.0, all.clone()),
        ] {
            let d = Design::taskbar(w, h, &list, false, BarStyle::default());
            assert_eq!(d.size, [w, h]);
            for part in PartId::ALL {
                let r = d.rect(part);
                assert!(r[0] >= 0.0 && r[1] >= 0.0, "{part:?} em {w}x{h}");
                assert!(
                    r[0] + r[2] <= w + 0.01 && r[1] + r[3] <= h + 0.01,
                    "{part:?} em {w}x{h}"
                );
            }
            // Texto não passa por cima da capa.
            assert!(d.title.rect[0] >= d.cover.rect[0] + d.cover.rect[2]);
        }
        // Estreita: sem espectro.
        assert!(
            !Design::taskbar(
                200.0,
                48.0,
                &items(&["cover", "text", "spectrum"]),
                false,
                BarStyle::default()
            )
            .spectrum
            .visible
        );
        // Outra ordem: botões à esquerda, capa depois deles.
        let d = Design::taskbar(
            400.0,
            48.0,
            &items(&["controls", "cover", "text"]),
            true,
            BarStyle {
                below: true,
                ..BarStyle::default()
            },
        );
        assert!(d.controls.rect[0] < d.cover.rect[0]);
        assert!(d.title.rect[0] > d.cover.rect[0]);
        assert!(d.lyrics.visible && !d.artist.visible);
        // Sem a capa na lista, ela some.
        assert!(
            !Design::taskbar(400.0, 48.0, &items(&["text"]), false, BarStyle::default())
                .cover
                .visible
        );
    }

    #[test]
    fn preset_ida_e_volta() {
        let p = PresetFile::new("Meu", &Design::ambient(), &crate::Appearance::default());
        let text = p.to_toml().unwrap();
        assert_eq!(PresetFile::parse(&text).unwrap(), p);
        // Outro TOML qualquer não é aceito.
        assert!(
            PresetFile::parse("format = \"x\"\nversion = 1\nname = \"a\"\n[design]\n").is_err()
        );
    }
}
