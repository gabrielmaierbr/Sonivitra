//! Opções da ilha dinâmica (um widget que fica recolhido e abre).

use serde::{Deserialize, Serialize};

use crate::{Design, parse_hex, portable};

/// Ilha: um widget que fica recolhido (uma linha no topo da tela ou só a
/// capa) e abre ao passar o mouse.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Island {
    /// `line` (pílula no topo da tela, centralizada), `notch` (presa à borda
    /// de cima, como o recorte da câmera de um notebook) ou `bubble` (só a capa).
    pub mode: String,
    /// Como o widget aparece: um de [`ISLAND_ANIMS`].
    pub anim: String,
    /// Estilo pronto aplicado por último (um de [`ISLAND_STYLES`]); vazio
    /// depois de mudar algo à mão.
    #[serde(skip_serializing_if = "String::is_empty")]
    pub style: String,
    /// Bolha: diâmetro da capa, em DIP.
    pub bubble_size: f32,
    /// Bolha: centralizada na horizontal (só a altura vale).
    pub bubble_center: bool,
    /// Bolha: posição do canto superior esquerdo na área útil, em DIP.
    pub bubble_pos: [f32; 2],
    /// Bolha: anel de espectro em volta da capa.
    pub bubble_ring: bool,
    /// Bolha: `free` (solta, onde o usuário arrastar), `island` (no topo da
    /// tela, um pouco abaixo da borda) ou `notch` (presa à borda de cima).
    pub bubble_dock: String,
    /// Bolha: para onde o widget cresce a partir dela (um de
    /// [`BUBBLE_OPENS`]); presa à borda, `center` é o lado que sobra.
    pub bubble_open: String,
    /// Onde a linha, o notch ou a bolha presa fica na tela (um de
    /// [`ISLAND_POSITIONS`]).
    pub position: String,
    /// Sem música tocando: `keep` (como está), `shrink` (só a linha fina)
    /// ou `hide` (some).
    pub idle: String,
    /// Depois de quantos segundos sem música `idle` vale.
    pub idle_seconds: f32,
    /// Os cliques atravessam a ilha (o mouse ainda abre ela).
    pub click_through: bool,
    /// Como abre: `hover` (mouse em cima), `click`, `double_click` (clique
    /// duplo, também com a passagem de cliques), `always` (sempre aberta),
    /// `manual` (o mouse não abre: só a troca de música e o atalho) ou
    /// `never` (nada abre).
    pub open: String,
    /// Atraso para abrir com o mouse e para fechar depois que ele sai, em s.
    pub open_delay: f32,
    pub close_delay: f32,
    /// Abre sozinha ao trocar de faixa, por tantos segundos (0 = não abre).
    pub track_seconds: f32,
    /// Linha recolhida com a capa pequena à esquerda.
    #[serde(alias = "live")]
    pub cover: bool,
    /// Linha recolhida com o espectro pequeno à direita.
    pub spectrum: bool,
    /// A capa vai para a direita da linha (em vez da esquerda).
    pub cover_right: bool,
    /// Formato da capa na linha recolhida: um de [`ISLAND_COVER_SHAPES`].
    pub cover_shape: String,
    /// Espectro em volta da capa redonda da linha recolhida.
    pub cover_ring: bool,
    /// Como é o espectro em volta da capa, na linha e na bolha.
    #[serde(skip_serializing_if = "crate::design::Ring::is_default")]
    pub ring_look: crate::design::Ring,
    /// Tamanho da capa da linha: 1 = o normal para a altura dela.
    pub cover_size: f32,
    /// Linha recolhida com o ícone do aplicativo que está tocando, na ponta
    /// direita (ou na esquerda, com [`Self::app_icon_left`]). Do mesmo lado
    /// da capa, fica depois dela.
    #[serde(skip_serializing_if = "is_false")]
    pub app_icon: bool,
    #[serde(skip_serializing_if = "is_false")]
    pub app_icon_left: bool,
    /// Tamanho do ícone: 1 = o normal para a altura da linha.
    #[serde(skip_serializing_if = "is_one")]
    pub app_icon_size: f32,
    /// Imagens (ou GIFs) na linha recolhida.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub pictures: Vec<LinePicture>,
    /// O espectro vai para a esquerda da linha (em vez da direita).
    pub spectrum_left: bool,
    /// Esse espectro: quantas barras, o estilo (um de
    /// [`ISLAND_SPECTRUM_STYLES`]) e a cor (um de [`ISLAND_SPECTRUM_COLORS`]).
    pub spectrum_bars: u32,
    pub spectrum_style: String,
    pub spectrum_color: String,
    /// Espectro em toda a parte de baixo da linha, atrás do resto.
    #[serde(skip_serializing_if = "FloorSpectrum::is_default")]
    pub floor: FloorSpectrum,
    /// Sensibilidade ao som do espectro da recolhida, também em volta da
    /// capa e da bolha (1 = o normal).
    #[serde(skip_serializing_if = "is_one")]
    pub spectrum_sensitivity: f32,
    /// Arredondamento dos cantos (linha e widget aberto): 0 = cantos quase
    /// retos, 1 = o normal.
    pub roundness: f32,
    /// No meio da linha: a linha cantada (ou o nome da música, sem letra),
    /// rolando quando não cabe.
    pub line_text: bool,
    /// Texto do meio centralizado quando cabe.
    pub line_center: bool,
    /// Centralizado no meio exato da ilha, como se a capa e o espectro não
    /// existissem (sem passar por cima deles).
    pub line_middle: bool,
    /// Com a letra na linha: a largura acompanha o texto, até
    /// [`Self::fit_width`].
    #[serde(skip_serializing_if = "is_false")]
    pub fit_text: bool,
    /// Maior largura com [`Self::fit_text`], na mesma medida de
    /// [`Self::width`].
    #[serde(skip_serializing_if = "is_fit_width")]
    pub fit_width: f32,
    /// Com a letra na linha, o que ela mostra numa música sem letra com
    /// tempos: um de [`ISLAND_NO_LYRICS`].
    #[serde(skip_serializing_if = "is_name")]
    pub no_lyrics: String,
    /// Capa recolhida girando enquanto toca.
    pub spin: bool,
    /// Cor da ilha: `black` (preto puro), `cover` (da capa), `accent` (de
    /// destaque do Windows) ou `wallpaper` (do papel de parede).
    pub color: String,
    /// Tamanho da ilha (recolhida e aberta), de `ISLAND_SCALE.0` a
    /// `ISLAND_SCALE.1`; 1 = normal.
    pub scale: f32,
    /// Distância da linha (ou da bolha presa) até a borda da tela em que
    /// ela fica, em DIP, de `ISLAND_GAP.0` a `ISLAND_GAP.1`. O notch fica
    /// sempre encostado.
    pub gap: f32,
    /// Quanto ela anda ao longo da borda a partir do lugar escolhido, em
    /// DIP: para a direita em cima e embaixo, para baixo nos lados. Ao
    /// desenhar, não passa da área útil.
    #[serde(skip_serializing_if = "is_zero")]
    pub slide: f32,
    /// Linha em pé e o sentido da leitura (um de [`ISLAND_TURNS`]); o notch
    /// e a bolha ficam sempre como são.
    #[serde(skip_serializing_if = "is_flat")]
    pub turn: String,
    /// Largura da linha (ou do notch) recolhida, de `ISLAND_WIDTH.0` a
    /// `ISLAND_WIDTH.1`; 1 = normal. Diferente da escala, só estica.
    pub width: f32,
    /// Altura da linha (ou do notch) recolhida em DIP; 0 = a de sempre (que
    /// cresce sozinha para a romanização). Até `ISLAND_HEIGHT.1`.
    pub height: f32,
    /// Cores da linha recolhida (`#RRGGBB`; vazio = automática): a letra (e
    /// o nome da música) e o destaque por sílaba (no brilho, o halo).
    #[serde(skip_serializing_if = "String::is_empty")]
    pub text_color: String,
    #[serde(skip_serializing_if = "String::is_empty")]
    pub highlight_color: String,
    /// E o que ela mostra sem uma linha cantada: o nome da música (quando
    /// não há letra, ou pausada) e o que fica num trecho sem canto. Vazias, a
    /// cor do texto.
    #[serde(skip_serializing_if = "String::is_empty")]
    pub no_lyrics_color: String,
    #[serde(skip_serializing_if = "String::is_empty")]
    pub gap_color: String,
    /// A linha de uma letra sem tempo por palavra; vazia, a cor do texto.
    #[serde(skip_serializing_if = "String::is_empty")]
    pub plain_color: String,
    /// As cores do estilo pronto da recolhida, para as opções `style`: são
    /// dela, e trocar o tema da ilha aberta não mexe nelas.
    #[serde(skip_serializing_if = "LineColors::is_empty")]
    pub own: LineColors,
    /// Opacidade da ilha recolhida (aberta, ela fica inteira), de
    /// `ISLAND_OPACITY.0` a 1.
    pub collapsed_opacity: f32,
    /// Desloca a linha alguns pixels de tempos em tempos (telas OLED).
    pub shift: bool,
    /// Por cima de todas as janelas; desligado, ela fica atrás delas (e só
    /// passa para cima ao ser chamada).
    #[serde(default = "yes", skip_serializing_if = "is_true")]
    pub on_top: bool,
    /// Com a passagem de cliques, os botões também deixam passar.
    #[serde(skip_serializing_if = "is_false")]
    pub click_through_all: bool,
    /// Recebe o mouse também por cima de um jogo ou tela cheia.
    #[serde(skip_serializing_if = "is_false")]
    pub fullscreen_mouse: bool,
    /// Some com um jogo ou vídeo em tela cheia.
    pub hide_fullscreen: bool,
    /// Some enquanto a janela em primeiro plano no monitor dela está
    /// maximizada.
    pub hide_maximized: bool,
    /// Movimento dos componentes (efeito com cores), no lugar de `anim`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub motion: Option<crate::effects::Effect>,
}

/// Imagem da linha recolhida.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct LinePicture {
    pub visible: bool,
    /// Nome na pasta das imagens.
    pub file: String,
    /// Na ponta esquerda (ou na direita); do mesmo lado da capa e do ícone,
    /// fica depois deles.
    pub left: bool,
    /// Tamanho: 1 = o normal para a altura da linha.
    pub size: f32,
    /// Um de [`ISLAND_COVER_SHAPES`].
    pub shape: String,
}

impl Default for LinePicture {
    fn default() -> Self {
        Self {
            visible: true,
            file: String::new(),
            left: false,
            size: 1.0,
            shape: "rounded".into(),
        }
    }
}

/// Espectro em toda a parte de baixo da linha recolhida.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct FloorSpectrum {
    /// Um de [`crate::design::SPECTRUM_STYLES`]; vazio = sem ele.
    pub style: String,
    /// Barras (ou pontos da curva), dentro de [`FLOOR_BANDS`].
    pub bands: u32,
    /// Altura em relação à da linha, dentro de [`FLOOR_HEIGHT`].
    pub height: f32,
}

/// Desenho com que o espectro de baixo começa.
pub const FLOOR_STYLE: &str = "curve";
pub const FLOOR_BANDS: (u32, u32) = (6, 64);
pub const FLOOR_HEIGHT: (f32, f32) = (0.2, 1.0);

impl Default for FloorSpectrum {
    fn default() -> Self {
        Self {
            style: String::new(),
            bands: 16,
            height: 0.4,
        }
    }
}

impl FloorSpectrum {
    pub fn is_default(&self) -> bool {
        *self == Self::default()
    }

    fn sanitize(&mut self) {
        if !crate::design::SPECTRUM_STYLES.contains(&self.style.as_str()) {
            self.style.clear();
        }
        self.bands = self.bands.clamp(FLOOR_BANDS.0, FLOOR_BANDS.1);
        self.height = if self.height.is_finite() {
            self.height.clamp(FLOOR_HEIGHT.0, FLOOR_HEIGHT.1)
        } else {
            Self::default().height
        };
    }
}

/// Imagens que cabem na linha recolhida.
pub const LINE_PICTURES: usize = 3;

/// Cores do estilo da recolhida (`#RRGGBB`; vazia = a do widget aberto).
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct LineColors {
    #[serde(skip_serializing_if = "String::is_empty")]
    pub background: String,
    #[serde(skip_serializing_if = "String::is_empty")]
    pub text: String,
    #[serde(skip_serializing_if = "String::is_empty")]
    pub spectrum: String,
}

impl LineColors {
    pub fn is_empty(&self) -> bool {
        self.background.is_empty() && self.text.is_empty() && self.spectrum.is_empty()
    }

    pub fn of(c: &crate::ElementColors) -> Self {
        Self {
            background: c.background.clone(),
            text: c.text.clone(),
            spectrum: c.spectrum.clone(),
        }
    }
}

/// Como a ilha abre: com o mouse em cima, clique, clique duplo, sempre
/// aberta, só sozinha (ao trocar de música) e pelo atalho, ou nunca.
pub const ISLAND_OPENS: [&str; 6] = [
    "hover",
    "click",
    "double_click",
    "always",
    "manual",
    "never",
];

/// Formatos da ilha recolhida.
pub const ISLAND_MODES: [&str; 3] = ["line", "notch", "bubble"];
/// Animações de abrir: mola (cresce a partir da linha), desdobrar (primeiro
/// a largura, depois a altura), cair, cortina, deslizar de cima, aproximar,
/// saltar, esmaecer e as que saem da ilha com o conteúdo crescendo junto
/// (surgir, esticar e gota).
pub const ISLAND_ANIMS: [&str; 12] = [
    "spring", "unfold", "drop", "curtain", "slide", "zoom", "pop", "fade", "emerge", "stretch",
    "bloom", "capsule",
];
/// Espectro da linha recolhida: barras, estilos e cores (`style` = a cor do
/// espectro escolhida no widget, que é a do estilo pronto).
pub const ISLAND_SPECTRUM_BARS: (u32, u32) = (3, 12);
pub const ISLAND_SPECTRUM_STYLES: [&str; 4] = ["pill", "rise", "dots", "blocks"];
pub const ISLAND_SPECTRUM_COLORS: [&str; 4] = ["auto", "style", "text", "accent"];
/// Formatos da capa na linha recolhida.
pub const ISLAND_COVER_SHAPES: [&str; 3] = ["circle", "rounded", "square"];
/// Limites da escala da ilha.
pub const ISLAND_SCALE: (f32, f32) = (0.5, 2.0);
/// Limites da largura da linha recolhida.
pub const ISLAND_WIDTH: (f32, f32) = (0.5, 3.0);
/// Capa da linha recolhida em relação ao tamanho normal.
pub const ISLAND_COVER_SIZE: (f32, f32) = (0.5, 1.4);
/// Altura escolhida da ilha recolhida, em DIP (0 = automática).
pub const ISLAND_HEIGHT: (f32, f32) = (0.0, 96.0);
/// Distância até a borda da tela (DIP).
pub const ISLAND_GAP: (f32, f32) = (0.0, 120.0);
/// Deslocamento ao longo da borda (DIP); o monitor limita mais.
pub const ISLAND_SLIDE: (f32, f32) = (-4000.0, 4000.0);
/// Linha deitada ou em pé, lida de cima para baixo ou de baixo para cima.
pub const ISLAND_TURNS: [&str; 3] = ["none", "down", "up"];
/// Música sem letra na linha: nome e artista, o símbolo dos trechos sem
/// canto ou nada.
pub const ISLAND_NO_LYRICS: [&str; 3] = ["name", "gap", "none"];
/// Limites da opacidade da ilha recolhida.
pub const ISLAND_OPACITY: (f32, f32) = (0.1, 1.0);
/// Cores da ilha (`style` = a cor de fundo escolhida no widget, que é a do
/// estilo pronto).
pub const ISLAND_COLORS: [&str; 5] = ["black", "style", "cover", "accent", "wallpaper"];
/// Lugares da ilha na tela: o meio de cada borda. Ao longo dela, vale o
/// deslocamento ([`Island::slide`]).
pub const ISLAND_POSITIONS: [&str; 4] = ["top", "bottom", "left", "right"];
/// Os lugares aceitos em arquivos: os cantos de antes viram a borda com a
/// ilha encostada na ponta (ver [`Island::sanitize`]).
pub const ISLAND_POSITIONS_READ: [&str; 8] = [
    "top",
    "bottom",
    "left",
    "right",
    "top_left",
    "top_right",
    "bottom_left",
    "bottom_right",
];
/// Onde uma ilha que chega procura vaga numa borda: no meio e nas pontas.
const LANES: [f32; 3] = [0.0, ISLAND_SLIDE.0, ISLAND_SLIDE.1];
/// Sem música: como fica, e depois de quanto tempo (s).
pub const ISLAND_IDLES: [&str; 3] = ["keep", "shrink", "hide"];
pub const ISLAND_IDLE_SECONDS: (f32, f32) = (1.0, 60.0);
/// Estilos prontos: formato, animação e desenho do widget aberto juntos.
pub const ISLAND_STYLES: [&str; 7] = [
    "island", "notch", "bubble", "mini", "lyrics", "spectrum", "roman",
];
/// Lugar da bolha e para onde ela abre.
pub const BUBBLE_DOCKS: [&str; 3] = ["free", "island", "notch"];
pub const BUBBLE_OPENS: [&str; 5] = ["center", "down", "up", "left", "right"];

/// Limites da ilha.
pub const BUBBLE_SIZE: (f32, f32) = (32.0, 160.0);
pub const ISLAND_DELAY: (f32, f32) = (0.0, 3.0);
pub const ISLAND_TRACK: (f32, f32) = (0.0, 15.0);

fn is_zero(v: &f32) -> bool {
    *v == 0.0
}

fn is_flat(v: &str) -> bool {
    v == "none"
}

fn is_false(v: &bool) -> bool {
    !*v
}

fn yes() -> bool {
    true
}

fn is_true(v: &bool) -> bool {
    *v
}

fn is_name(v: &str) -> bool {
    v == "name"
}

/// Maior largura da linha que acompanha o texto, sem escolher outra.
const FIT_WIDTH: f32 = 2.0;

fn is_fit_width(v: &f32) -> bool {
    *v == FIT_WIDTH
}

fn is_one(v: &f32) -> bool {
    *v == 1.0
}

impl Default for Island {
    fn default() -> Self {
        Self {
            mode: "line".into(),
            anim: "spring".into(),
            style: String::new(),
            bubble_size: 64.0,
            bubble_center: false,
            bubble_pos: [24.0, 24.0],
            bubble_ring: false,
            bubble_dock: "free".into(),
            bubble_open: "center".into(),
            position: "top".into(),
            idle: "keep".into(),
            idle_seconds: 5.0,
            click_through: false,
            open: "hover".into(),
            open_delay: 0.3,
            close_delay: 0.6,
            track_seconds: 4.0,
            cover: true,
            spectrum: true,
            line_text: true,
            line_center: false,
            line_middle: false,
            fit_text: false,
            fit_width: FIT_WIDTH,
            no_lyrics: "name".into(),
            cover_right: false,
            cover_shape: "circle".into(),
            cover_ring: false,
            ring_look: Default::default(),
            cover_size: 1.0,
            app_icon: false,
            app_icon_left: false,
            app_icon_size: 1.0,
            pictures: Vec::new(),
            spectrum_left: false,
            spin: false,
            color: "black".into(),
            collapsed_opacity: 1.0,
            scale: 1.0,
            width: 1.0,
            height: 0.0,
            gap: 5.0,
            slide: 0.0,
            turn: "none".into(),
            text_color: String::new(),
            highlight_color: String::new(),
            no_lyrics_color: String::new(),
            gap_color: String::new(),
            plain_color: String::new(),
            own: LineColors::default(),
            on_top: true,
            click_through_all: false,
            fullscreen_mouse: false,
            spectrum_bars: 5,
            spectrum_style: "pill".into(),
            spectrum_color: "auto".into(),
            floor: FloorSpectrum::default(),
            spectrum_sensitivity: 1.0,
            roundness: 1.0,
            shift: false,
            hide_fullscreen: true,
            hide_maximized: false,
            motion: None,
        }
    }
}

impl Island {
    /// O formato da capa da linha, como texto fixo.
    pub fn cover_shape_static(&self) -> &'static str {
        ISLAND_COVER_SHAPES
            .iter()
            .copied()
            .find(|s| *s == self.cover_shape)
            .unwrap_or("circle")
    }

    /// Guarda as cores do estilo na própria recolhida (`custom` = as que o
    /// widget aberto tem agora), se ela usa e ainda não tem as dela.
    pub fn keep_colors(&mut self, custom: &crate::ElementColors) {
        if self.own.is_empty() && (self.color == "style" || self.spectrum_color == "style") {
            self.own = LineColors::of(custom);
        }
    }

    /// Nada abre a ilha: nem o mouse, nem a música nova, nem o atalho.
    pub fn never_opens(&self) -> bool {
        self.open == "never"
    }

    /// O espectro ocupa a parte de baixo da linha.
    pub fn floors(&self) -> bool {
        !self.bubble() && !self.floor.style.is_empty()
    }

    /// A linha mostra um espectro, na ponta ou embaixo.
    pub fn line_spectrum(&self) -> bool {
        !self.bubble() && (self.spectrum || self.floors())
    }

    /// As imagens da linha à mostra.
    pub fn shown_pictures(&self) -> impl Iterator<Item = &LinePicture> {
        let line = !self.bubble();
        self.pictures
            .iter()
            .filter(move |p| line && p.visible && !p.file.is_empty())
    }

    pub(crate) fn is_default(&self) -> bool {
        *self == Self::default()
    }

    pub fn bubble(&self) -> bool {
        self.mode == "bubble"
    }

    /// Presa à borda da tela (o notch ou a bolha presa nela). Nos lados
    /// (meio da esquerda ou da direita), o notch vira uma linha solta.
    pub fn notch(&self) -> bool {
        (self.mode == "notch" || (self.bubble() && self.bubble_dock == "notch"))
            && !Self::on_side(&self.position)
    }

    /// O meio da esquerda ou da direita da tela.
    pub fn on_side(position: &str) -> bool {
        matches!(position, "left" | "right")
    }

    /// Em pé: só a linha.
    pub fn vertical(&self) -> bool {
        self.mode == "line" && self.turn != "none"
    }

    /// A largura acompanha o texto da linha.
    pub fn fits_text(&self) -> bool {
        self.fit_text && self.line_text && !self.bubble()
    }

    /// Para onde a bolha pode abrir no lugar em que está: presa em cima ou
    /// embaixo não há espaço para fora da tela, e grudada como o notch só
    /// dá para escolher os lados.
    pub fn bubble_ways(&self) -> Vec<&'static str> {
        let blocked: &[&str] = if self.bubble_free() {
            &[]
        } else if self.notch() {
            &["down", "up"]
        } else if self.position.starts_with("top") {
            &["up"]
        } else if self.position.starts_with("bottom") {
            &["down"]
        } else {
            &[]
        };
        BUBBLE_OPENS
            .into_iter()
            .filter(|v| !blocked.contains(v))
            .collect()
    }

    /// Para onde ela abre de verdade: a direção escolhida, se vale no lugar
    /// em que está.
    pub fn bubble_way(&self) -> &'static str {
        self.bubble_ways()
            .into_iter()
            .find(|v| *v == self.bubble_open)
            .unwrap_or("center")
    }

    /// Giro do conteúdo da linha, em graus (0 = deitada).
    pub fn turn_degrees(&self) -> f32 {
        match (self.vertical(), self.turn.as_str()) {
            (true, "up") => -90.0,
            (true, _) => 90.0,
            _ => 0.0,
        }
    }

    /// Vai para outro lugar da tela, sem o deslocamento do anterior.
    pub fn move_to(&mut self, position: &str) {
        if self.position != position {
            self.position = position.into();
            self.slide = 0.0;
        }
    }

    /// Vai para `position`, na vaga `slide` dela.
    pub fn place(&mut self, (position, slide): (&str, f32)) {
        self.position = position.into();
        self.slide = slide;
    }

    /// Encostada no começo (esquerda ou em cima) e no fim da borda: no
    /// limite do deslocamento, ela fica na ponta em qualquer monitor e
    /// tamanho.
    pub fn at_ends(&self) -> (bool, bool) {
        (self.slide <= ISLAND_SLIDE.0, self.slide >= ISLAND_SLIDE.1)
    }

    /// Presa no lado esquerdo e no direito da tela.
    pub fn at_sides(&self) -> (bool, bool) {
        if Self::on_side(&self.position) {
            (self.position == "left", self.position == "right")
        } else {
            self.at_ends()
        }
    }

    /// Presa em cima e embaixo.
    pub fn at_top_bottom(&self) -> (bool, bool) {
        if Self::on_side(&self.position) {
            self.at_ends()
        } else {
            (self.position == "top", self.position == "bottom")
        }
    }

    /// Comprimento ao longo da borda em que está, com a escala.
    fn along(&self) -> f32 {
        let (w, h) = self.collapsed_size();
        let side = Self::on_side(&self.position);
        self.scale * if side == self.vertical() { w } else { h }
    }

    /// Esta e `other`, no mesmo monitor, ficariam uma em cima da outra.
    pub(crate) fn clashes(&self, other: &Self) -> bool {
        let apart = (self.slide * self.scale - other.slide * other.scale).abs();
        !self.bubble_free()
            && !other.bubble_free()
            && self.position == other.position
            && apart < (self.along() + other.along()) / 4.0
    }

    /// As vagas em que esta ilha pode procurar lugar: o meio das bordas
    /// antes das pontas.
    pub(crate) fn lanes(&self) -> impl Iterator<Item = (&'static str, f32)> {
        let edge = self.needs_edge();
        LANES
            .into_iter()
            .flat_map(|slide| ISLAND_POSITIONS.into_iter().map(move |p| (p, slide)))
            .filter(move |(p, _)| !edge || !Self::on_side(p))
    }

    /// Presa à borda de cima ou de baixo: não tem forma para os lados.
    pub fn needs_edge(&self) -> bool {
        self.mode == "notch" || (self.bubble() && self.bubble_dock == "notch")
    }

    /// A capa recolhida gira: na bolha ou na linha com a capa redonda
    /// (quadrada, os cantos sairiam da linha).
    pub fn spins(&self) -> bool {
        self.spin && (self.bubble() || (self.cover && self.cover_shape == "circle"))
    }

    /// Encolher sem música muda alguma coisa? A linha já fina e a ilha
    /// sempre aberta ficam iguais.
    pub fn can_shrink(&self) -> bool {
        self.open != "always" && (self.bubble() || self.tall() || self.height > 0.0)
    }

    /// Fica embaixo na tela (o widget abre para cima).
    pub fn at_bottom(&self) -> bool {
        self.position.starts_with("bottom")
    }

    /// Botões de reprodução do estilo pronto: `cover` (sobre a capa, ao
    /// passar o mouse) ou `inline` (fixos).
    pub fn style_controls(name: &str) -> &'static str {
        match name {
            "bubble" | "spectrum" | "roman" => "cover",
            _ => "inline",
        }
    }

    /// Bolha solta: o usuário arrasta e escolhe o lugar.
    pub fn bubble_free(&self) -> bool {
        self.bubble() && self.bubble_dock == "free"
    }

    /// Tamanho da ilha recolhida em DIP, antes da escala: a bolha, ou a
    /// linha (ou o notch) com a largura escolhida. Em pé, a largura é o
    /// comprimento dela na tela e a altura, a espessura. Acompanhando o
    /// texto, é a maior largura.
    pub fn collapsed_size(&self) -> (f32, f32) {
        if self.bubble() {
            return (self.bubble_size, self.bubble_size);
        }
        let (w, h) = match (self.notch(), self.tall()) {
            (true, true) if self.line_text => (250.0, 30.0),
            (false, true) if self.line_text => (240.0, 30.0),
            (true, true) => (220.0, 30.0),
            (true, false) => (170.0, 10.0),
            (false, true) => (210.0, 30.0),
            (false, false) => (150.0, 7.0),
        };
        let h = if self.height > h { self.height } else { h };
        let width = if self.fits_text() {
            self.fit_width
        } else {
            self.width
        };
        (w * width, h)
    }

    /// Linha ou notch mais alto, com capa, espectro ou texto dentro.
    pub fn tall(&self) -> bool {
        !self.bubble()
            && (self.cover
                || self.spectrum
                || self.app_icon
                || self.floors()
                || self.line_text
                || self.shown_pictures().next().is_some())
    }

    /// Aplica um estilo pronto: muda formato, animação e a capa e espectro da
    /// linha; devolve o desenho do widget aberto.
    pub fn apply_style(&mut self, name: &str) -> Option<Design> {
        let (mode, anim, live, design) = match name {
            "island" => ("line", "spring", true, Design::island()),
            "notch" => ("notch", "unfold", true, Design::island_notch()),
            "bubble" => ("bubble", "zoom", true, Design::island()),
            "mini" => ("line", "fade", false, Design::island_mini()),
            "lyrics" => ("notch", "slide", true, Design::island_lyrics()),
            "spectrum" => ("line", "spring", true, Design::island_spectrum()),
            "roman" => ("line", "spring", true, Design::island_roman()),
            _ => return None,
        };
        self.mode = mode.into();
        self.anim = anim.into();
        self.motion = None;
        // Letra e romanização: capa girando e a linha cantada no meio (a
        // linha cresce para a romanização quando há), sem espectro.
        let roman = name == "roman";
        self.cover = live;
        self.spectrum = live && !roman;
        self.line_text = live;
        self.line_center = roman;
        self.spin = roman;
        let mut design = design;
        if Self::style_controls(name) == "cover" {
            design.controls_on_cover();
        }
        self.style = name.into();
        Some(design)
    }

    pub fn sanitize(&mut self) {
        let d = Self::default();
        if !ISLAND_MODES.contains(&self.mode.as_str()) {
            self.mode = d.mode;
        }
        if !ISLAND_ANIMS.contains(&self.anim.as_str()) {
            self.anim = d.anim;
        }
        self.motion = self
            .motion
            .take()
            .and_then(|m| m.sanitize(crate::portable::FxKind::Motion));
        if !self.style.is_empty()
            && !ISLAND_STYLES.contains(&self.style.as_str())
            && !portable::catalog::is_key(&self.style)
        {
            self.style.clear();
        }
        if !ISLAND_OPENS.contains(&self.open.as_str()) {
            self.open = d.open;
        }
        if let Some((edge, end)) = self.position.split_once('_') {
            // Canto de antes: a ponta da borda.
            let slide = match end {
                "left" => ISLAND_SLIDE.0,
                _ => ISLAND_SLIDE.1,
            };
            self.position = edge.to_string();
            self.slide = slide;
        }
        if !ISLAND_POSITIONS.contains(&self.position.as_str()) {
            self.position = d.position.clone();
        }
        // Nos lados não há notch: já era mostrada como linha ou bolha solta
        // da borda.
        if self.needs_edge() && Self::on_side(&self.position) {
            if self.bubble() {
                self.bubble_dock = "island".into();
            } else {
                self.mode = "line".into();
            }
        }
        if !ISLAND_IDLES.contains(&self.idle.as_str()) {
            self.idle = d.idle.clone();
        }
        if !ISLAND_COLORS.contains(&self.color.as_str()) {
            self.color = d.color.clone();
        }
        self.spectrum_bars = self
            .spectrum_bars
            .clamp(ISLAND_SPECTRUM_BARS.0, ISLAND_SPECTRUM_BARS.1);
        if !ISLAND_COVER_SHAPES.contains(&self.cover_shape.as_str()) {
            self.cover_shape = d.cover_shape.clone();
        }
        if !ISLAND_SPECTRUM_STYLES.contains(&self.spectrum_style.as_str()) {
            self.spectrum_style = d.spectrum_style.clone();
        }
        if !ISLAND_SPECTRUM_COLORS.contains(&self.spectrum_color.as_str()) {
            self.spectrum_color = d.spectrum_color.clone();
        }
        self.gap = if self.gap.is_finite() {
            self.gap.clamp(ISLAND_GAP.0, ISLAND_GAP.1)
        } else {
            d.gap
        };
        self.slide = if self.slide.is_finite() {
            self.slide.round().clamp(ISLAND_SLIDE.0, ISLAND_SLIDE.1)
        } else {
            0.0
        };
        if !ISLAND_TURNS.contains(&self.turn.as_str()) {
            self.turn = d.turn.clone();
        }
        self.ring_look.sanitize();
        self.floor.sanitize();
        self.spectrum_sensitivity = crate::design::sensitivity(self.spectrum_sensitivity);
        self.cover_size = if self.cover_size.is_finite() {
            self.cover_size
                .clamp(ISLAND_COVER_SIZE.0, ISLAND_COVER_SIZE.1)
        } else {
            1.0
        };
        self.app_icon_size = if self.app_icon_size.is_finite() {
            self.app_icon_size
                .clamp(ISLAND_COVER_SIZE.0, ISLAND_COVER_SIZE.1)
        } else {
            1.0
        };
        for p in &mut self.pictures {
            p.file = crate::design::file_only(&p.file);
            p.size = if p.size.is_finite() {
                p.size.clamp(ISLAND_COVER_SIZE.0, ISLAND_COVER_SIZE.1)
            } else {
                1.0
            };
            if !ISLAND_COVER_SHAPES.contains(&p.shape.as_str()) {
                p.shape = "rounded".into();
            }
        }
        self.pictures.retain(|p| !p.file.is_empty());
        self.pictures.truncate(LINE_PICTURES);
        let own = &mut self.own;
        for c in [&mut own.background, &mut own.text, &mut own.spectrum] {
            if parse_hex(c).is_none() {
                c.clear();
            }
        }
        self.roundness = if self.roundness.is_finite() {
            self.roundness.clamp(0.0, 1.0)
        } else {
            1.0
        };
        self.scale = if self.scale.is_finite() {
            self.scale.clamp(ISLAND_SCALE.0, ISLAND_SCALE.1)
        } else {
            1.0
        };
        self.height = if self.height.is_finite() {
            self.height.clamp(ISLAND_HEIGHT.0, ISLAND_HEIGHT.1)
        } else {
            0.0
        };
        self.fit_width = if self.fit_width.is_finite() {
            self.fit_width.clamp(ISLAND_WIDTH.0, ISLAND_WIDTH.1)
        } else {
            FIT_WIDTH
        };
        if !ISLAND_NO_LYRICS.contains(&self.no_lyrics.as_str()) {
            self.no_lyrics = d.no_lyrics.clone();
        }
        self.width = if self.width.is_finite() {
            self.width.clamp(ISLAND_WIDTH.0, ISLAND_WIDTH.1)
        } else {
            1.0
        };
        for c in [
            &mut self.text_color,
            &mut self.highlight_color,
            &mut self.no_lyrics_color,
            &mut self.gap_color,
            &mut self.plain_color,
        ] {
            if parse_hex(c).is_none() {
                c.clear();
            }
        }
        self.collapsed_opacity = if self.collapsed_opacity.is_finite() {
            self.collapsed_opacity
                .clamp(ISLAND_OPACITY.0, ISLAND_OPACITY.1)
        } else {
            1.0
        };
        self.idle_seconds = if self.idle_seconds.is_finite() {
            self.idle_seconds
                .round()
                .clamp(ISLAND_IDLE_SECONDS.0, ISLAND_IDLE_SECONDS.1)
        } else {
            d.idle_seconds
        };
        if !BUBBLE_DOCKS.contains(&self.bubble_dock.as_str()) {
            self.bubble_dock = d.bubble_dock.clone();
        }
        if !BUBBLE_OPENS.contains(&self.bubble_open.as_str()) {
            self.bubble_open = d.bubble_open.clone();
        }
        let fit = |v: f32, d: f32, (lo, hi): (f32, f32), step: f32| {
            if v.is_finite() {
                ((v / step).round() * step).clamp(lo, hi)
            } else {
                d
            }
        };
        self.bubble_size = fit(self.bubble_size, d.bubble_size, BUBBLE_SIZE, 1.0);
        self.open_delay = fit(self.open_delay, d.open_delay, ISLAND_DELAY, 0.1);
        self.close_delay = fit(self.close_delay, d.close_delay, ISLAND_DELAY, 0.1);
        self.track_seconds = fit(self.track_seconds, d.track_seconds, ISLAND_TRACK, 1.0);
        for v in &mut self.bubble_pos {
            *v = if v.is_finite() {
                v.round().max(0.0)
            } else {
                24.0
            };
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn altura_escolhida_da_linha_recolhida() {
        let mut i = Island {
            line_text: true,
            ..Island::default()
        };
        let auto = i.collapsed_size().1;
        i.height = 46.0;
        assert_eq!(i.collapsed_size().1, 46.0);
        // Menor que a de sempre: fica a de sempre.
        i.height = 10.0;
        assert_eq!(i.collapsed_size().1, auto);
        i.height = f32::NAN;
        i.sanitize();
        assert_eq!(i.height, 0.0);
        i.height = 500.0;
        i.sanitize();
        assert_eq!(i.height, ISLAND_HEIGHT.1);
    }
}
