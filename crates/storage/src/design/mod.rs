//! Desenho de um widget: tamanho, fundo e posição e estilo de cada elemento
//! (capa, título, artista, espectro, botões). Os presets são desenhos prontos;
//! o editor avançado altera um desenho livremente.
//!
//! Coordenadas em DIP, a partir do canto superior esquerdo do widget.
//! Um arquivo de preset leva só aparência — nunca credenciais nem caminhos.

mod presets;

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
    /// As outras imagens ([`PartId::Picture2`] em diante); sem arquivo, a
    /// vaga está livre.
    #[serde(with = "more_pictures", skip_serializing_if = "no_pictures")]
    pub pictures: [Picture; MORE_PICTURES],
    /// Aleatório e repetir num elemento só, como eram antes de cada um ser
    /// o seu: só lido, para os arquivos antigos (vira `shuffle` e `repeat`).
    #[serde(skip_serializing)]
    pub extras: Extras,
    /// Botão de aleatório, à parte dos de reprodução.
    pub shuffle: Extras,
    /// Botão de repetir.
    pub repeat: Extras,
    /// Ícone do aplicativo que está tocando.
    pub app_icon: AppIcon,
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
    /// Opacidade do widget inteiro (fundo e conteúdo juntos), de
    /// [`OPACITY`]`.0` a 1. A do fundo, à parte, é [`Background::opacity`].
    /// Escolha do usuário: fica ao trocar de desenho.
    #[serde(default = "one", skip_serializing_if = "is_one")]
    pub opacity: f32,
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

/// Começo de [`Design::preset`] quando o desenho é um estilo salvo pelo
/// usuário; o resto é o nome dele.
pub const SAVED: &str = "saved:";

/// Limites de [`Design::text_scale`].
pub const TEXT_SCALE: (f32, f32) = (0.6, 1.6);

/// Limites de [`Design::opacity`]: abaixo disso o widget sumiria da tela.
pub const OPACITY: (f32, f32) = (0.1, 1.0);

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
    /// Formato: `rounded` (retângulo com `radius`), `pill`, `hexagon` ou
    /// `leaf`.
    #[serde(default = "rounded")]
    pub shape: String,
    /// Recuo do fundo em relação ao widget (esquerda, cima, direita, baixo),
    /// em DIP: o que fica de fora (a capa, por exemplo) sai do cartão.
    #[serde(default, skip_serializing_if = "no_inset")]
    pub inset: [f32; 4],
    /// Borda em volta do fundo, em DIP (0 = sem borda), a cor dela (vazia =
    /// a cor de destaque) e a opacidade.
    pub border_width: f32,
    pub border_color: String,
    pub border_opacity: f32,
    /// Sombra em volta do fundo, de 0 (sem sombra) a 1.
    pub shadow: f32,
}

/// Limites da borda (DIP) e da sombra.
pub const BORDER_WIDTH: (f32, f32) = (0.0, 8.0);
pub const SHADOW: (f32, f32) = (0.0, 1.0);

fn no_inset(v: &[f32; 4]) -> bool {
    v.iter().all(|&x| x == 0.0)
}

fn rounded() -> String {
    "rounded".into()
}

/// Espectro em volta da capa redonda: quantas barras (nos dois lados
/// juntos) e a altura máxima delas em relação ao raio da capa. Barras mais
/// altas deixam a capa menor: as duas dividem o mesmo lugar.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Ring {
    pub bars: u32,
    pub height: f32,
}

/// Limites do espectro em volta da capa.
pub const RING_BARS: (u32, u32) = (12, 120);
pub const RING_HEIGHT: (f32, f32) = (0.1, 0.6);

impl Default for Ring {
    fn default() -> Self {
        Self {
            bars: 64,
            height: 0.25,
        }
    }
}

impl Ring {
    pub fn is_default(&self) -> bool {
        *self == Self::default()
    }

    /// Valores dentro dos limites; as barras sempre em pares.
    pub fn sanitize(&mut self) {
        self.bars = self.bars.clamp(RING_BARS.0, RING_BARS.1) / 2 * 2;
        if !self.height.is_finite() {
            self.height = Self::default().height;
        }
        self.height = self.height.clamp(RING_HEIGHT.0, RING_HEIGHT.1);
    }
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
    /// Largura que a letra ao lado precisa, em DIP; com ela, o título e o
    /// artista cedem lugar quando não cabe tudo. 0 = não se sabe.
    pub lyric_w: f32,
    /// Barra de progresso fina no pé do widget.
    pub progress: bool,
    /// Capa redonda.
    pub round_cover: bool,
    /// Capa girando como um disco.
    pub spin_cover: bool,
    /// Anel de espectro em volta da capa redonda.
    pub cover_ring: bool,
    pub ring: Ring,
    /// Tamanho da capa em % do espaço dela (0 = automático).
    pub cover_size: f32,
    pub spectrum: BarLook,
}

/// O espectro do widget na barra.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct BarSpectrum {
    /// Um de [`SPECTRUM_STYLES`].
    pub style: String,
    pub bands: u32,
    pub peaks: bool,
    /// Vale também para o espectro em volta da capa.
    pub sensitivity: f32,
    /// Largura em DIP; 0 = automática, conforme a do widget.
    pub width: f32,
}

/// Barras no espectro da barra de tarefas: mais que isso não cabe.
pub const BAR_BANDS: (u32, u32) = (4, 48);
/// Largura manual do espectro na barra, em DIP.
pub const BAR_SPECTRUM: (f32, f32) = (36.0, 200.0);
/// Sensibilidade do espectro ao som (1 = o normal).
pub const SENSITIVITY: (f32, f32) = (0.25, 3.0);

/// Sensibilidade dentro dos limites.
pub fn sensitivity(v: f32) -> f32 {
    if v.is_finite() {
        v.clamp(SENSITIVITY.0, SENSITIVITY.1)
    } else {
        1.0
    }
}

impl Default for BarSpectrum {
    fn default() -> Self {
        Self {
            style: "bars".into(),
            bands: 12,
            peaks: false,
            sensitivity: 1.0,
            width: 0.0,
        }
    }
}

impl BarSpectrum {
    pub fn is_default(&self) -> bool {
        *self == Self::default()
    }

    pub fn sanitize(&mut self) {
        if !SPECTRUM_STYLES.contains(&self.style.as_str()) {
            self.style = Self::default().style;
        }
        self.bands = self.bands.clamp(BAR_BANDS.0, BAR_BANDS.1);
        self.sensitivity = sensitivity(self.sensitivity);
        self.width = if self.width.is_finite() && self.width > 0.0 {
            self.width.round().clamp(BAR_SPECTRUM.0, BAR_SPECTRUM.1)
        } else {
            0.0
        };
    }

    /// As opções no formato que [`BarStyle`] leva.
    pub fn look(&self) -> BarLook {
        BarLook {
            style: SPECTRUM_STYLES
                .into_iter()
                .find(|s| *s == self.style)
                .unwrap_or("bars"),
            bands: self.bands,
            peaks: self.peaks,
            sensitivity: self.sensitivity,
            width: self.width,
        }
    }
}

/// [`BarSpectrum`] que se copia.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct BarLook {
    pub style: &'static str,
    pub bands: u32,
    pub peaks: bool,
    pub sensitivity: f32,
    pub width: f32,
}

impl Default for BarLook {
    fn default() -> Self {
        BarSpectrum::default().look()
    }
}

impl BarLook {
    /// Quantas barras cabem em `w` DIP e o vão entre elas: com muitas, o
    /// vão diminui, e as que não cabem ficam de fora.
    pub fn fit(&self, w: f32) -> (u32, f32) {
        // Estes desenhos não afinam mais que isto.
        let thin = match self.style {
            "neutral_pills" | "led_matrix" => 2.5,
            "reflection" => 2.0,
            _ => 1.5,
        };
        let most = |gap: f32| ((w + gap) / (thin + gap)).floor().max(BAR_BANDS.0 as f32) as u32;
        if self.bands <= most(2.0) {
            (self.bands, 2.0)
        } else {
            (self.bands.min(most(1.0)), 1.0)
        }
    }
}

impl Background {
    pub const SHAPES: [&str; 4] = ["rounded", "pill", "hexagon", "leaf"];
    /// Formatos aceitos ao ler um arquivo: os de [`Self::SHAPES`] e o
    /// `squircle` antigo, que vira `rounded` ao carregar.
    pub const READ_SHAPES: [&str; 5] = ["rounded", "pill", "hexagon", "leaf", "squircle"];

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
    /// Como são essas barras.
    #[serde(skip_serializing_if = "Ring::is_default")]
    pub ring_look: Ring,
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

/// Desenhos do espectro.
pub const SPECTRUM_STYLES: [&str; 17] = [
    "bars",
    "mirrored",
    "curve",
    "blocks",
    "dots",
    "wave",
    "line",
    "reflection",
    "dual_ribbon",
    "led_matrix",
    "constellation",
    "lollipop",
    "ridge_layers",
    "radial_arc",
    "neutral_pins",
    "neutral_horizon",
    "neutral_pills",
];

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

/// Imagens além da primeira.
pub const MORE_PICTURES: usize = 5;

fn no_pictures(p: &[Picture; MORE_PICTURES]) -> bool {
    p.iter().all(|p| p.file.is_empty())
}

/// As outras imagens no arquivo: uma lista até a última em uso.
mod more_pictures {
    use super::{MORE_PICTURES, Picture};
    use serde::{Deserialize, Deserializer, Serialize, Serializer};

    pub fn serialize<S: Serializer>(p: &[Picture; MORE_PICTURES], s: S) -> Result<S::Ok, S::Error> {
        let used = p.iter().rposition(|p| !p.file.is_empty());
        p[..used.map_or(0, |i| i + 1)].serialize(s)
    }

    pub fn deserialize<'de, D: Deserializer<'de>>(
        d: D,
    ) -> Result<[Picture; MORE_PICTURES], D::Error> {
        let mut list = Vec::<Picture>::deserialize(d)?.into_iter();
        Ok(std::array::from_fn(|_| list.next().unwrap_or_default()))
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

    /// Encaixe conhecido, só o nome do arquivo e cantos nos limites.
    fn sanitize(&mut self, size: [f32; 2]) {
        if self.rect[2].is_nan() || self.rect[2] <= 0.0 {
            let keep = std::mem::take(self);
            *self = Self {
                visible: keep.visible,
                file: keep.file,
                ..Self::corner(size)
            };
        }
        if !["contain", "cover"].contains(&self.fit.as_str()) {
            self.fit = "contain".into();
        }
        self.file = file_only(&self.file);
        self.radius = if self.radius.is_finite() {
            self.radius.clamp(0.0, 200.0)
        } else {
            0.0
        };
    }
}

/// Só o nome do arquivo: nada de caminhos vindos de estilos importados.
pub(crate) fn file_only(name: &str) -> String {
    std::path::Path::new(name)
        .file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_default()
}

/// O ícone do aplicativo que está tocando (o Spotify, o navegador…).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct AppIcon {
    pub visible: bool,
    /// Largura zero = ainda sem lugar: vai para o canto do widget.
    pub rect: Rect,
    pub locked: bool,
}

impl AppIcon {
    /// Oculto, pequeno, no canto superior direito.
    pub fn corner(size: [f32; 2]) -> Self {
        let side = (size[0].min(size[1]) * 0.18).clamp(16.0, 32.0);
        Self {
            visible: false,
            rect: [size[0] - side - 12.0, 12.0, side, side],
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
    AppIcon,
    Picture2,
    Picture3,
    Picture4,
    Picture5,
    Picture6,
}

impl PartId {
    /// Ordem padrão das camadas, de baixo para cima (a de antes de haver
    /// camadas: capa, textos, letra, espectro, imagem, progresso, botões).
    pub const LAYERS: [PartId; 13 + MORE_PICTURES] = [
        Self::Cover,
        Self::Title,
        Self::Artist,
        Self::Lyrics,
        Self::Spectrum,
        Self::Picture,
        Self::Picture2,
        Self::Picture3,
        Self::Picture4,
        Self::Picture5,
        Self::Picture6,
        Self::Progress,
        Self::Previous,
        Self::Play,
        Self::Next,
        Self::Shuffle,
        Self::Repeat,
        Self::AppIcon,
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
            Self::AppIcon => "app_icon",
            Self::Picture2 => "picture2",
            Self::Picture3 => "picture3",
            Self::Picture4 => "picture4",
            Self::Picture5 => "picture5",
            Self::Picture6 => "picture6",
        }
    }

    pub fn from_key(key: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|p| p.key() == key)
    }

    pub const ALL: [PartId; 13 + MORE_PICTURES] = [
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
        Self::AppIcon,
        Self::Picture2,
        Self::Picture3,
        Self::Picture4,
        Self::Picture5,
        Self::Picture6,
    ];

    /// Os elementos de imagem, na ordem.
    pub const PICTURES: [PartId; 1 + MORE_PICTURES] = [
        Self::Picture,
        Self::Picture2,
        Self::Picture3,
        Self::Picture4,
        Self::Picture5,
        Self::Picture6,
    ];

    /// Qual das imagens este elemento é (0 = a primeira).
    pub fn picture_index(self) -> Option<usize> {
        Self::PICTURES.into_iter().position(|p| p == self)
    }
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
            border_width: 0.0,
            border_color: String::new(),
            border_opacity: 0.6,
            shadow: 0.0,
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
            ring_look: Ring::default(),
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

impl Design {
    /// A capa é redonda (formato círculo ou o efeito Vinil): cabe o anel de
    /// espectro em volta.
    pub fn round_cover(&self) -> bool {
        self.cover.shape == "circle" || self.vinyl_cover()
    }

    /// Capa com o efeito Vinil, que gira sempre, sem depender de
    /// [`Cover::spin`].
    pub fn vinyl_cover(&self) -> bool {
        self.effects
            .cover
            .as_ref()
            .is_some_and(|e| e.style == "vinyl")
    }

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

    /// Põe a barra de progresso (oculta) no pé do widget, se ainda não tem lugar.
    fn with_progress(mut self) -> Self {
        if self.progress.rect[2].is_nan() || self.progress.rect[2] <= 0.0 {
            self.progress = Progress::below(self.size);
        }
        if self.picture.rect[2].is_nan() || self.picture.rect[2] <= 0.0 {
            self.picture = Picture::corner(self.size);
        }
        if self.app_icon == AppIcon::default() {
            self.app_icon = AppIcon::corner(self.size);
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
    /// na ordem padrão. Vagas de imagem livres ficam de fora.
    pub fn layers(&self) -> Vec<PartId> {
        let mut all = complete(self.layers.iter().filter_map(|k| PartId::from_key(k)));
        all.retain(|p| self.has(*p));
        all
    }

    /// Grava a ordem das camadas (de baixo para cima); a padrão não vai
    /// para o arquivo.
    pub fn set_layers(&mut self, order: &[PartId]) {
        let mut full = complete(order.iter().copied());
        full.retain(|p| self.has(*p));
        self.layers = if full
            .iter()
            .eq(PartId::LAYERS.iter().filter(|p| self.has(**p)))
        {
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

    /// A imagem `i` (0 = a primeira).
    pub fn picture_at(&self, i: usize) -> &Picture {
        match i {
            0 => &self.picture,
            i => &self.pictures[i - 1],
        }
    }

    pub fn picture_at_mut(&mut self, i: usize) -> &mut Picture {
        match i {
            0 => &mut self.picture,
            i => &mut self.pictures[i - 1],
        }
    }

    /// O elemento existe neste desenho? As imagens a mais só com um arquivo.
    pub fn has(&self, part: PartId) -> bool {
        match part.picture_index() {
            Some(i) if i > 0 => !self.pictures[i - 1].file.is_empty(),
            _ => true,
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
            PartId::AppIcon => self.app_icon.rect,
            PartId::Picture2 => self.pictures[0].rect,
            PartId::Picture3 => self.pictures[1].rect,
            PartId::Picture4 => self.pictures[2].rect,
            PartId::Picture5 => self.pictures[3].rect,
            PartId::Picture6 => self.pictures[4].rect,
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
            PartId::AppIcon => &mut self.app_icon.rect,
            PartId::Picture2 => &mut self.pictures[0].rect,
            PartId::Picture3 => &mut self.pictures[1].rect,
            PartId::Picture4 => &mut self.pictures[2].rect,
            PartId::Picture5 => &mut self.pictures[3].rect,
            PartId::Picture6 => &mut self.pictures[4].rect,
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
            PartId::AppIcon => self.app_icon.visible,
            PartId::Picture2 => self.pictures[0].visible,
            PartId::Picture3 => self.pictures[1].visible,
            PartId::Picture4 => self.pictures[2].visible,
            PartId::Picture5 => self.pictures[3].visible,
            PartId::Picture6 => self.pictures[4].visible,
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
            PartId::AppIcon => self.app_icon.visible = on,
            PartId::Picture2 => self.pictures[0].visible = on,
            PartId::Picture3 => self.pictures[1].visible = on,
            PartId::Picture4 => self.pictures[2].visible = on,
            PartId::Picture5 => self.pictures[3].visible = on,
            PartId::Picture6 => self.pictures[4].visible = on,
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
            PartId::AppIcon => self.app_icon.locked,
            PartId::Picture2 => self.pictures[0].locked,
            PartId::Picture3 => self.pictures[1].locked,
            PartId::Picture4 => self.pictures[2].locked,
            PartId::Picture5 => self.pictures[3].locked,
            PartId::Picture6 => self.pictures[4].locked,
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
            PartId::AppIcon => self.app_icon.locked = on,
            PartId::Picture2 => self.pictures[0].locked = on,
            PartId::Picture3 => self.pictures[1].locked = on,
            PartId::Picture4 => self.pictures[2].locked = on,
            PartId::Picture5 => self.pictures[3].locked = on,
            PartId::Picture6 => self.pictures[4].locked = on,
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
        let b = &mut self.background;
        b.border_width = finite(b.border_width, 0.0).clamp(BORDER_WIDTH.0, BORDER_WIDTH.1);
        b.border_opacity = finite(b.border_opacity, 0.6).clamp(0.0, 1.0);
        b.shadow = finite(b.shadow, 0.0).clamp(SHADOW.0, SHADOW.1);
        if crate::parse_hex(&b.border_color).is_none() {
            b.border_color.clear();
        }
        // A elipse saiu da lista; a pílula é a mais parecida.
        if self.background.shape == "ellipse" {
            self.background.shape = "pill".into();
        }
        // A superelipse esticada no cartão inteiro curvava os lados e
        // encolhia o conteúdo: vira o retângulo arredondado.
        if self.background.shape == "squircle" {
            self.background.shape = rounded();
        }
        // O desfoque do Windows cobre a janela inteira, margem inclusive.
        if self.background.blur {
            self.overflow = false;
            self.background.shadow = 0.0;
        }
        if !Background::SHAPES.contains(&self.background.shape.as_str()) {
            self.background.shape = rounded();
        }
        // Ele é retangular: noutro formato nunca aparecia.
        if self.background.shaped() {
            self.background.blur = false;
        }
        if self.progress.rect[2].is_nan() || self.progress.rect[2] <= 0.0 {
            let visible = self.progress.visible;
            self.progress = Progress {
                visible,
                ..Progress::below(self.size)
            };
        }
        self.picture.sanitize(self.size);
        for p in &mut self.pictures {
            p.file = file_only(&p.file);
            if p.file.is_empty() {
                *p = Picture::default();
            } else {
                p.sanitize(self.size);
            }
        }
        if self.app_icon.rect[2].is_nan() || self.app_icon.rect[2] <= 0.0 {
            self.app_icon = AppIcon {
                visible: self.app_icon.visible,
                locked: self.app_icon.locked,
                ..AppIcon::corner(self.size)
            };
        }
        if !BUTTON_STYLES.contains(&self.buttons.style.as_str()) {
            self.buttons.style = "fluent".into();
        }
        self.buttons.size = finite(self.buttons.size, 100.0).clamp(BUTTON_SIZE.0, BUTTON_SIZE.1);
        self.place_buttons();
        for part in PartId::ALL {
            if !self.has(part) {
                continue;
            }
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
        c.ring_look.sanitize();
        for t in [&mut self.title, &mut self.artist, &mut self.lyrics] {
            t.size = finite(t.size, 14.0).clamp(8.0, 72.0);
            if !["left", "center", "right"].contains(&t.align.as_str()) {
                t.align = "left".into();
            }
        }
        let s = &mut self.spectrum;
        if !SPECTRUM_STYLES.contains(&s.style.as_str()) {
            s.style = "bars".into();
        }
        s.bands = s.bands.clamp(4, MAX_BANDS);
        s.sensitivity = sensitivity(s.sensitivity);
        s.gap = finite(s.gap, 2.0).clamp(0.0, 16.0);
        self.effects.sanitize();
        self.opacity = finite(self.opacity, 1.0).clamp(OPACITY.0, OPACITY.1);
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
            && !self.preset.starts_with(SAVED)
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
    fn estilos_de_espectro_novos_ficam() {
        for style in super::SPECTRUM_STYLES {
            let mut d = Design::default();
            d.spectrum.style = style.into();
            d.sanitize();
            assert_eq!(d.spectrum.style, style);
        }
        let mut d = Design::default();
        d.spectrum.style = "inventado".into();
        d.sanitize();
        assert_eq!(d.spectrum.style, "bars");
    }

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
        let base: Vec<PartId> = PartId::LAYERS
            .into_iter()
            .filter(|p| p.picture_index().is_none_or(|i| i == 0))
            .collect();
        assert_eq!(d.layers(), base);
        // Capa no topo: só a ordem nova vai para o arquivo.
        let mut order = d.layers();
        order.retain(|&p| p != PartId::Cover);
        order.push(PartId::Cover);
        d.set_layers(&order);
        assert_eq!(d.layers().last(), Some(&PartId::Cover));
        assert_eq!(d.layers.len(), base.len());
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
    fn espectro_da_barra_cabe_no_lugar_dele() {
        for w in [36.0, 50.0, 80.0, 200.0] {
            for style in SPECTRUM_STYLES {
                for bands in [4, 12, 24, 48] {
                    let look = BarLook {
                        style,
                        bands,
                        ..BarLook::default()
                    };
                    let (n, gap) = look.fit(w);
                    let thin = match style {
                        "neutral_pills" | "led_matrix" => 2.5,
                        "reflection" => 2.0,
                        _ => 1.5,
                    };
                    assert!(n >= 4 && n <= bands);
                    assert!(n as f32 * (thin + gap) - gap <= w + 0.01, "{style} {w} {n}");
                }
            }
        }
        // Com a largura de sempre, as doze barras de sempre.
        assert_eq!(BarLook::default().fit(79.0), (12, 2.0));
        let style = BarStyle {
            spectrum: BarSpectrum {
                style: "dots".into(),
                peaks: true,
                sensitivity: 2.0,
                ..BarSpectrum::default()
            }
            .look(),
            ..BarStyle::default()
        };
        let items = ["cover", "text", "spectrum"].map(String::from);
        let s = Design::taskbar(360.0, 48.0, &items, false, style).spectrum;
        assert_eq!(
            (s.style.as_str(), s.peaks, s.sensitivity),
            ("dots", true, 2.0)
        );
    }

    #[test]
    fn largura_do_espectro_da_barra() {
        let items = ["cover", "text", "spectrum", "controls"].map(String::from);
        let at = |w: f32, width: f32| {
            let look = BarLook {
                width,
                ..BarLook::default()
            };
            let style = BarStyle {
                spectrum: look,
                ..BarStyle::default()
            };
            Design::taskbar(w, 48.0, &items, false, style)
        };
        assert_eq!(at(500.0, 0.0).spectrum.rect[2], 80.0);
        assert_eq!(at(500.0, 140.0).spectrum.rect[2], 140.0);
        // Sem espaço para tudo, ele cede o bastante para o texto ser lido.
        let d = at(360.0, 200.0);
        assert!(d.spectrum.visible && d.spectrum.rect[2] < 200.0);
        assert!(d.title.rect[2] >= 109.0, "{:?}", d.title.rect);
        // Na largura adaptativa, o widget cresce com ele.
        for width in [60.0, 200.0] {
            let w = Design::taskbar_fit(48.0, &items, 150.0, 0.0, false, width);
            let d = at(w, width);
            assert_eq!(d.spectrum.rect[2], width);
            assert!(d.title.rect[2] >= 149.5);
        }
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
    fn barra_adaptativa_cabe_o_texto() {
        let items = |l: &[&str]| l.iter().map(|s| s.to_string()).collect::<Vec<_>>();
        for list in [
            items(&["text"]),
            items(&["cover", "text", "spectrum"]),
            items(&["cover", "text", "spectrum", "controls"]),
        ] {
            for (info, lyric) in [(40.0, 0.0), (180.0, 0.0), (90.0, 260.0), (240.0, 150.0)] {
                for below in [false, true] {
                    let style = BarStyle {
                        below,
                        info_w: info,
                        lyric_w: lyric,
                        ..BarStyle::default()
                    };
                    let lyrics = lyric > 0.0;
                    let w = Design::taskbar_fit(48.0, &list, info, lyric, below, 0.0);
                    let d = Design::taskbar(w, 48.0, &list, lyrics, style);
                    assert!(
                        d.title.rect[2] >= info - 0.5,
                        "{list:?} {info} {lyric} {below}"
                    );
                    if lyrics {
                        assert!(d.lyrics.rect[2] >= lyric - 0.5, "{list:?} {info} {lyric}");
                    }
                    assert_eq!(d.spectrum.visible, list.iter().any(|i| i == "spectrum"));
                }
            }
        }
        // Sem espaço para tudo, o nome cede e a letra continua à vista.
        let style = BarStyle {
            info_w: 400.0,
            lyric_w: 400.0,
            ..BarStyle::default()
        };
        let d = Design::taskbar(400.0, 48.0, &items(&["text"]), true, style);
        assert!(d.title.rect[2] < 200.0 && d.lyrics.rect[2] > 180.0);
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

    #[test]
    fn squircle_vira_retangulo_arredondado() {
        let mut d = Design::ambient();
        d.background.shape = "squircle".into();
        d.background.radius = 24.0;
        d.sanitize();
        assert_eq!(d.background.shape, "rounded");
        assert_eq!(d.background.radius, 24.0);
        assert!(!Background::SHAPES.contains(&"squircle"));
    }
}
