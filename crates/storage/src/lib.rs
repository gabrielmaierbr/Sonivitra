//! Configuração versionada dos widgets.
//!
//! Fica num arquivo TOML legível (`config.toml`), por padrão na pasta
//! `data` ao lado do executável — assim a distribuição em ZIP é portátil.
//! Nenhum segredo é gravado aqui.
//!
//! O campo `version` permite migrar arquivos antigos; um arquivo de uma versão
//! mais nova que a do programa não é sobrescrito.

use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

pub mod design;
pub mod effects;
pub mod layout;
pub mod portable;
pub use design::{Design, PartId, PresetFile};

/// Versão atual do formato do arquivo.
pub const VERSION: u32 = 1;

/// Número máximo de widgets salvos (ocultos também contam).
pub const MAX_WIDGETS: usize = usize::MAX;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Config {
    pub version: u32,
    /// Idioma da interface (`en`, `es`, `pt-BR`); ausente = o do Windows.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub language: Option<String>,
    /// Tema do aplicativo: um de [`APP_THEMES`]. `system` segue o Windows;
    /// o alto contraste do Windows vale sempre.
    #[serde(default = "default_theme", skip_serializing_if = "is_system_theme")]
    pub theme: String,
    /// Com um jogo ou vídeo em tela cheia, os widgets param de desenhar e de
    /// analisar o áudio (o player continua tocando): `monitor` (só os do
    /// monitor ocupado), `all` (todos) ou `off` (nunca).
    #[serde(default = "default_fullscreen")]
    pub fullscreen_pause: String,
    /// Ao arrastar um widget: encaixa numa grade e prende nas bordas da tela
    /// e dos outros widgets.
    #[serde(default = "yes")]
    pub snap: bool,
    /// Roda do mouse sobre um widget muda o volume do player (sobre a letra,
    /// continua rolando a letra).
    #[serde(default = "yes")]
    pub wheel_volume: bool,
    /// Velocidade das animações de quando ela era uma só para todos; hoje
    /// cada widget tem a sua ([`WidgetConfig::animation_speed`]). Só lida,
    /// para os arquivos antigos.
    #[serde(default = "one", skip_serializing)]
    pub animation_speed: f32,
    /// Teclas de atalho globais; todas começam vazias.
    #[serde(default, skip_serializing_if = "Hotkeys::is_empty")]
    pub hotkeys: Hotkeys,
    /// Letras sincronizadas pela internet. Desligadas até o usuário ligar,
    /// depois de ver o que é enviado.
    #[serde(default)]
    pub lyrics: LyricsConfig,
    /// Procura de versões novas no GitHub.
    #[serde(default)]
    pub updates: UpdatesConfig,
    #[serde(default, rename = "widget", skip_serializing_if = "Vec::is_empty")]
    pub widgets: Vec<WidgetConfig>,
    /// Estilos criados pelo usuário (desenho e cores), na lista abaixo dos
    /// presets. Ficam só neste arquivo.
    #[serde(default, rename = "style", skip_serializing_if = "Vec::is_empty")]
    pub styles: Vec<SavedStyle>,
}

/// Estilo salvo pelo usuário.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SavedStyle {
    pub name: String,
    pub design: Design,
    #[serde(default)]
    pub appearance: Appearance,
}

/// Quantos estilos próprios cabem na lista.
pub const MAX_STYLES: usize = 24;

impl Default for Config {
    /// Primeira execução: nenhum widget; a central abre para criar o primeiro.
    fn default() -> Self {
        Self {
            version: VERSION,
            language: None,
            theme: default_theme(),
            fullscreen_pause: default_fullscreen(),
            snap: true,
            wheel_volume: true,
            animation_speed: 1.0,
            hotkeys: Hotkeys::default(),
            lyrics: LyricsConfig::default(),
            updates: UpdatesConfig::default(),
            widgets: Vec::new(),
            styles: Vec::new(),
        }
    }
}

/// Teclas de atalho globais, como texto (`Ctrl+Alt+P`); vazio = sem atalho.
#[derive(Default, Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Hotkeys {
    pub play_pause: String,
    pub next: String,
    pub previous: String,
    /// Mostra os widgets por cima de tudo por alguns segundos (os que aceitam).
    pub peek: String,
    /// Abre a ilha por alguns segundos.
    pub island_peek: String,
    /// Liga e desliga a passagem de cliques de todos os widgets.
    pub click_through: String,
    /// Mostra e esconde todos os widgets.
    pub show_hide: String,
    /// Abre e fecha a ilha.
    pub island: String,
}

/// Limites do tempo do atalho "mostrar", em segundos.
pub const PEEK_LIMITS: (f32, f32) = (1.0, 30.0);

impl Hotkeys {
    /// Ações, na ordem da aba Atalhos.
    pub const ACTIONS: [&str; 8] = [
        "play_pause",
        "next",
        "previous",
        "peek",
        "island_peek",
        "island",
        "click_through",
        "show_hide",
    ];

    pub fn is_empty(&self) -> bool {
        *self == Self::default()
    }

    pub fn get(&self, action: &str) -> &str {
        match action {
            "play_pause" => &self.play_pause,
            "next" => &self.next,
            "previous" => &self.previous,
            "peek" => &self.peek,
            "island_peek" => &self.island_peek,
            "click_through" => &self.click_through,
            "show_hide" => &self.show_hide,
            "island" => &self.island,
            _ => "",
        }
    }

    pub fn set(&mut self, action: &str, value: String) {
        let slot = match action {
            "play_pause" => &mut self.play_pause,
            "next" => &mut self.next,
            "previous" => &mut self.previous,
            "peek" => &mut self.peek,
            "island_peek" => &mut self.island_peek,
            "click_through" => &mut self.click_through,
            "show_hide" => &mut self.show_hide,
            "island" => &mut self.island,
            _ => return,
        };
        *slot = value;
    }

    pub fn sanitize(&mut self) {}
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct LyricsConfig {
    pub enabled: bool,
    /// Fonte das letras: `auto` (todas, na ordem automática) ou só uma:
    /// `betterlyrics`, `unison`, `lrclib`.
    pub source: String,
    /// Letras em outras escritas: `off`, `both` (original e romanização
    /// embaixo) ou `only` (só a romanização).
    pub romanization: String,
    /// Línguas romanizadas. Japonês e chinês só valem com o dicionário
    /// baixado.
    pub roman_japanese: bool,
    pub roman_chinese: bool,
    pub roman_korean: bool,
    pub roman_cyrillic: bool,
    /// Valores gerais de antes de cada widget ter as próprias opções de
    /// letra ([`WidgetLyrics`]): só servem para preencher os widgets de
    /// arquivos antigos.
    pub word_sync: String,
    /// Trechos sem canto: `note` (símbolo musical), `dots` (três pontos),
    /// `countdown` (barra até a próxima linha), `dim` (a letra esmaece),
    /// `hide` (a letra some) ou `off` (a letra fica como está).
    pub gaps: String,
    /// Desfoca as linhas anterior e seguinte à cantada.
    pub blur_neighbors: bool,
    /// Intensidade do desfoque, de 0 a 1.
    pub blur_amount: f32,
}

impl Default for LyricsConfig {
    fn default() -> Self {
        Self {
            enabled: false,
            source: "auto".into(),
            romanization: "off".into(),
            roman_japanese: true,
            roman_chinese: true,
            roman_korean: true,
            roman_cyrillic: true,
            word_sync: "on".into(),
            gaps: "note".into(),
            blur_neighbors: false,
            blur_amount: 0.5,
        }
    }
}

/// Trechos sem canto, na ordem das opções.
pub const LYRICS_GAPS: [&str; 6] = ["note", "dots", "countdown", "dim", "hide", "off"];

/// Letra de um widget (ou da ilha): como a linha cantada acende, o que fazer
/// nos trechos sem canto e o desfoque das vizinhas. O que vale para todos
/// (fonte das letras, romanização) fica em [`LyricsConfig`].
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct WidgetLyrics {
    /// Destaque por sílaba, só com os tempos que a letra traz: `off`, `on`
    /// (varredura), `fade`, `glow`, `marker` ou `underline`.
    pub word_sync: String,
    /// Trechos sem canto: um de [`LYRICS_GAPS`].
    pub gaps: String,
    /// Desfoca as linhas anterior e seguinte à cantada.
    pub blur_neighbors: bool,
    /// Intensidade do desfoque, de 0 a 1.
    pub blur_amount: f32,
    /// Ilha: destaque na linha recolhida; vazio = o mesmo da ilha aberta.
    #[serde(skip_serializing_if = "String::is_empty")]
    pub line_word_sync: String,
}

impl Default for WidgetLyrics {
    fn default() -> Self {
        Self::from_general(&LyricsConfig::default())
    }
}

impl WidgetLyrics {
    /// As opções gerais de antes (arquivos antigos).
    pub fn from_general(l: &LyricsConfig) -> Self {
        Self {
            word_sync: l.word_sync.clone(),
            gaps: l.gaps.clone(),
            blur_neighbors: l.blur_neighbors,
            blur_amount: l.blur_amount,
            line_word_sync: String::new(),
        }
    }

    /// Desfoque das vizinhas pronto para usar: 0 = desligado.
    pub fn blur(&self) -> f32 {
        if !self.blur_neighbors {
            0.0
        } else if self.blur_amount.is_finite() {
            self.blur_amount.clamp(0.05, 1.0)
        } else {
            0.5
        }
    }

    /// Destaque da linha recolhida da ilha.
    pub fn line_words(&self) -> &str {
        if self.line_word_sync.is_empty() {
            &self.word_sync
        } else {
            &self.line_word_sync
        }
    }

    fn sanitize(&mut self) {
        if !LYRICS_GAPS.contains(&self.gaps.as_str()) {
            self.gaps = "note".into();
        }
        if !self.blur_amount.is_finite() {
            self.blur_amount = 0.5;
        }
        self.blur_amount = self.blur_amount.clamp(0.05, 1.0);
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct UpdatesConfig {
    /// `ask` (perguntar na central), `on` (procurar 1× por dia) ou `off`.
    pub check: String,
    /// Última procura (segundos desde 1970, UTC).
    pub last_check: u64,
    /// Versão que o usuário mandou ignorar.
    pub skip: String,
}

impl Default for UpdatesConfig {
    fn default() -> Self {
        Self {
            check: "ask".into(),
            last_check: 0,
            skip: String::new(),
        }
    }
}

fn yes() -> bool {
    true
}

fn one() -> f32 {
    1.0
}

/// Limites da velocidade das animações.
pub const ANIMATION_SPEED: (f32, f32) = (0.25, 3.0);

/// Velocidade das animações dentro dos limites (1 se inválida).
fn speed(v: f32) -> f32 {
    if v.is_finite() {
        v.clamp(ANIMATION_SPEED.0, ANIMATION_SPEED.1)
    } else {
        1.0
    }
}

/// Temas do aplicativo, na ordem das opções.
pub const APP_THEMES: [&str; 3] = ["system", "light", "dark"];

fn default_theme() -> String {
    "system".into()
}

fn is_system_theme(theme: &String) -> bool {
    theme == "system"
}

fn default_fullscreen() -> String {
    "monitor".into()
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct WidgetConfig {
    /// Identificador estável (não muda ao renomear).
    pub id: u32,
    pub name: String,
    /// Oculto: não aparece, mas continua ocupando uma vaga.
    pub hidden: bool,
    pub source: Source,
    pub placement: Placement,
    pub appearance: Appearance,
    /// Tamanho e posição dos elementos (preset ou editado).
    pub design: Design,
    /// Quadros por segundo; 0 = frequência do monitor.
    pub fps: u32,
    /// Some depois de tantos segundos sem música tocando; 0 = nunca.
    pub hide_idle: f32,
    /// Aplica a romanização escolhida em Letras (senão, só o original).
    pub romanize: bool,
    /// Quanto tempo o atalho "mostrar" deixa este widget (ou a ilha) à
    /// vista, em segundos.
    pub peek_seconds: f32,
    /// Opções de letra deste widget. Ausente só em arquivos antigos (antes
    /// de cada widget ter as suas): ao ler, recebe as gerais de então. Use
    /// [`WidgetConfig::lyrics`] para ler.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub lyrics: Option<WidgetLyrics>,
    /// Velocidade das animações deste widget (ou da ilha): 1 = normal; ver
    /// [`ANIMATION_SPEED`]. Ausente só em arquivos de quando ela era uma só
    /// para todos: ao ler, recebe a de então. Use
    /// [`WidgetConfig::animation_speed`] para ler.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub animation_speed: Option<f32>,
    /// Ilha (só com `placement.surface = "island"`).
    #[serde(skip_serializing_if = "Island::is_default")]
    pub island: Island,
}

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
    /// Bolha solta: para onde o widget cresce (um de [`BUBBLE_OPENS`]).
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
    /// duplo, também com a passagem de cliques), `always` (sempre aberta) ou
    /// `manual` (o mouse não abre: só a troca de música e o atalho).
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
    /// Esse espectro: quantas barras, o estilo (um de
    /// [`ISLAND_SPECTRUM_STYLES`]) e a cor (um de [`ISLAND_SPECTRUM_COLORS`]).
    pub spectrum_bars: u32,
    pub spectrum_style: String,
    pub spectrum_color: String,
    /// Arredondamento dos cantos (linha e widget aberto): 0 = cantos quase
    /// retos, 1 = o normal.
    pub roundness: f32,
    /// No meio da linha: a linha cantada (ou o nome da música, sem letra),
    /// rolando quando não cabe.
    pub line_text: bool,
    /// Texto do meio centralizado quando cabe.
    pub line_center: bool,
    /// Capa recolhida girando enquanto toca.
    pub spin: bool,
    /// Cor da ilha: `black` (preto puro), `cover` (da capa), `accent` (de
    /// destaque do Windows) ou `wallpaper` (do papel de parede).
    pub color: String,
    /// Tamanho da ilha (recolhida e aberta), de `ISLAND_SCALE.0` a
    /// `ISLAND_SCALE.1`; 1 = normal.
    pub scale: f32,
    /// Largura da linha (ou do notch) recolhida, de `ISLAND_WIDTH.0` a
    /// `ISLAND_WIDTH.1`; 1 = normal. Diferente da escala, só estica.
    pub width: f32,
    /// Cores da linha recolhida (`#RRGGBB`; vazio = automática): a letra (e
    /// o nome da música) e o destaque por sílaba (no brilho, o halo).
    #[serde(skip_serializing_if = "String::is_empty")]
    pub text_color: String,
    #[serde(skip_serializing_if = "String::is_empty")]
    pub highlight_color: String,
    /// Opacidade da ilha recolhida (aberta, ela fica inteira), de
    /// `ISLAND_OPACITY.0` a 1.
    pub collapsed_opacity: f32,
    /// Desloca a linha alguns pixels de tempos em tempos (telas OLED).
    pub shift: bool,
    /// Some com um jogo ou vídeo em tela cheia.
    pub hide_fullscreen: bool,
    /// Some enquanto a janela em primeiro plano no monitor dela está
    /// maximizada.
    pub hide_maximized: bool,
    /// Movimento dos componentes (efeito com cores), no lugar de `anim`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub motion: Option<crate::effects::Effect>,
}

/// Como a ilha abre: com o mouse em cima, clique, clique duplo, sempre
/// aberta ou só sozinha (ao trocar de música) e pelo atalho.
pub const ISLAND_OPENS: [&str; 5] = ["hover", "click", "double_click", "always", "manual"];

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
/// Cores da ilha.
/// Espectro da linha recolhida: barras, estilos e cores.
pub const ISLAND_SPECTRUM_BARS: (u32, u32) = (3, 12);
pub const ISLAND_SPECTRUM_STYLES: [&str; 4] = ["pill", "rise", "dots", "blocks"];
pub const ISLAND_SPECTRUM_COLORS: [&str; 3] = ["auto", "text", "accent"];
/// Limites da escala da ilha.
pub const ISLAND_SCALE: (f32, f32) = (0.5, 2.0);
/// Limites da largura da linha recolhida.
pub const ISLAND_WIDTH: (f32, f32) = (0.5, 3.0);
/// Limites da opacidade da ilha recolhida.
pub const ISLAND_OPACITY: (f32, f32) = (0.1, 1.0);
pub const ISLAND_COLORS: [&str; 4] = ["black", "cover", "accent", "wallpaper"];
/// Lugares da ilha na tela.
pub const ISLAND_POSITIONS: [&str; 8] = [
    "top",
    "bottom",
    "left",
    "right",
    "top_left",
    "top_right",
    "bottom_left",
    "bottom_right",
];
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
            spin: false,
            color: "black".into(),
            collapsed_opacity: 1.0,
            scale: 1.0,
            width: 1.0,
            text_color: String::new(),
            highlight_color: String::new(),
            spectrum_bars: 5,
            spectrum_style: "pill".into(),
            spectrum_color: "auto".into(),
            roundness: 1.0,
            shift: false,
            hide_fullscreen: true,
            hide_maximized: false,
            motion: None,
        }
    }
}

impl Island {
    fn is_default(&self) -> bool {
        *self == Self::default()
    }

    pub fn bubble(&self) -> bool {
        self.mode == "bubble"
    }

    /// Presa à borda da tela (o notch ou a bolha presa nela). Nos lados
    /// (meio da esquerda ou da direita), o notch vira uma linha solta.
    pub fn notch(&self) -> bool {
        (self.mode == "notch" || (self.bubble() && self.bubble_dock == "notch"))
            && !matches!(self.position.as_str(), "left" | "right")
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
    /// linha (ou o notch) com a largura escolhida.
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
        (w * self.width, h)
    }

    /// Linha ou notch mais alto, com capa, espectro ou texto dentro.
    pub fn tall(&self) -> bool {
        !self.bubble() && (self.cover || self.spectrum || self.line_text)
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
        if !ISLAND_POSITIONS.contains(&self.position.as_str()) {
            self.position = d.position.clone();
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
        if !ISLAND_SPECTRUM_STYLES.contains(&self.spectrum_style.as_str()) {
            self.spectrum_style = d.spectrum_style.clone();
        }
        if !ISLAND_SPECTRUM_COLORS.contains(&self.spectrum_color.as_str()) {
            self.spectrum_color = d.spectrum_color.clone();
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
        self.width = if self.width.is_finite() {
            self.width.clamp(ISLAND_WIDTH.0, ISLAND_WIDTH.1)
        } else {
            1.0
        };
        for c in [&mut self.text_color, &mut self.highlight_color] {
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

impl Default for WidgetConfig {
    fn default() -> Self {
        Self::new(0, "Widget", "Spotify.exe")
    }
}

impl WidgetConfig {
    /// Põe os valores dentro dos limites.
    pub fn sanitize(&mut self) {
        self.design.sanitize();
        self.appearance.sanitize();
        self.placement.sanitize();
        self.island.sanitize();
        if let Some(l) = &mut self.lyrics {
            l.sanitize();
        }
        self.hide_idle = idle_seconds(self.hide_idle);
        self.peek_seconds = if self.peek_seconds.is_finite() {
            self.peek_seconds
                .round()
                .clamp(PEEK_LIMITS.0, PEEK_LIMITS.1)
        } else {
            4.0
        };
    }

    pub fn new(id: u32, name: &str, app_id: &str) -> Self {
        Self {
            id,
            name: name.into(),
            hidden: false,
            source: Source::Fixed { app: app_id.into() },
            placement: Placement::default(),
            appearance: Appearance::default(),
            design: Design::default(),
            fps: 60,
            hide_idle: 0.0,
            peek_seconds: 4.0,
            romanize: true,
            lyrics: None,
            animation_speed: None,
            island: Island::default(),
        }
    }

    /// Velocidade das animações, dentro dos limites.
    pub fn animation_speed(&self) -> f32 {
        speed(self.animation_speed.unwrap_or(1.0))
    }

    /// Opções de letra deste widget.
    pub fn lyrics(&self) -> WidgetLyrics {
        self.lyrics.clone().unwrap_or_default()
    }

    /// Opções de letra para mudar (criadas com os valores iniciais se faltam).
    pub fn lyrics_mut(&mut self) -> &mut WidgetLyrics {
        self.lyrics.get_or_insert_with(WidgetLyrics::default)
    }
}

/// De onde o widget tira mídia e áudio.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "mode", rename_all = "kebab-case")]
pub enum Source {
    /// Só este aplicativo (ex.: `Spotify.exe`). Nunca é trocado por outro.
    Fixed { app: String },
    /// Qualquer um destes aplicativos, sem ordem de prioridade: fica no atual
    /// enquanto ele toca; se parar, passa ao que começou a tocar por último.
    Filtered { apps: Vec<String> },
    /// A sessão que o Windows indica como atual.
    General,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Placement {
    /// Monitor (ex.: `\\.\DISPLAY1`); ausente = principal.
    pub monitor: Option<String>,
    /// `top-left`, `top`, `top-right`, `left`, `center`, `right`,
    /// `bottom-left`, `bottom`, `bottom-right`.
    pub anchor: String,
    /// Distância da âncora, em DIP.
    pub offset: [f32; 2],
    /// Posição travada: o widget não pode ser arrastado.
    pub locked: bool,
    /// Cliques atravessam o widget até a área de trabalho (sem botões nem arraste).
    pub click_through: bool,
    /// Onde o widget fica: `desktop` ou `taskbar` (sobreposto a um espaço
    /// livre da barra de tarefas principal; não reserva espaço).
    pub surface: String,
    /// Na barra: largura pedida e mínima (abaixo dela o widget some), em DIP.
    pub taskbar_width: f32,
    pub taskbar_min: f32,
    /// Na barra: `start` (junto aos aplicativos), `center` ou `end` (junto à
    /// bandeja), dentro do espaço livre.
    pub taskbar_align: String,
    /// Na barra: os itens, da esquerda para a direita (`cover`, `text`,
    /// `spectrum`, `controls`). Os que faltam ficam escondidos.
    #[serde(default = "default_bar_items")]
    pub taskbar_items: Vec<String>,
    /// Na barra: a segunda linha mostra a linha cantada da letra (o artista
    /// volta quando não há letra).
    #[serde(default)]
    pub taskbar_lyrics: bool,
    /// Na barra: tamanho da fonte do título, do artista e da letra, em DIP
    /// (0 = automático, conforme a altura da barra).
    #[serde(default)]
    pub taskbar_fonts: [f32; 3],
    /// Na barra: letra `beside` (ao lado do título e do artista) ou `below`
    /// (embaixo do título, no lugar do artista).
    #[serde(default = "beside")]
    pub taskbar_lyrics_place: String,
    /// Na barra, letra ao lado: `center` ou `left`.
    #[serde(default = "center")]
    pub taskbar_lyrics_align: String,
    /// Na barra: a linha acende palavra a palavra.
    #[serde(default)]
    pub taskbar_lyrics_words: bool,
    /// Na barra: título e artista longos rolam para mostrar o resto.
    #[serde(default)]
    pub taskbar_marquee: bool,
    /// Na barra, letra ao lado: largura do título e do artista em DIP
    /// (0 = automática).
    #[serde(default)]
    pub taskbar_info_width: f32,
    /// Na barra: capa redonda.
    #[serde(default)]
    pub taskbar_round_cover: bool,
    /// Na barra: capa girando.
    #[serde(default)]
    pub taskbar_spin_cover: bool,
    /// Na barra: anel de espectro em volta da capa redonda.
    #[serde(default)]
    pub taskbar_cover_ring: bool,
    /// Na barra: tamanho da capa, em % da altura disponível (0 = automático).
    #[serde(default)]
    pub taskbar_cover_size: f32,
    /// Na área de trabalho: sempre por cima das outras janelas.
    #[serde(default)]
    pub on_top: bool,
    /// Aparece por cima de tudo com o atalho "mostrar".
    #[serde(default = "yes")]
    pub peek: bool,
    /// Some enquanto um destes aplicativos está em uso (executáveis em
    /// minúsculas, ex.: `chrome.exe`). Vale para a ilha e para o widget
    /// sempre por cima.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub hide_in: Vec<String>,
}

fn beside() -> String {
    "beside".into()
}

fn center() -> String {
    "center".into()
}

/// Tamanhos de fonte aceitos na barra (fora disso, automático).
pub const BAR_FONT: (f32, f32) = (8.0, 22.0);
/// Tamanho manual da capa na barra, em % da altura.
pub const BAR_COVER: (f32, f32) = (40.0, 100.0);
/// Largura manual do título e do artista na barra, em DIP.
pub const BAR_INFO: (f32, f32) = (60.0, 400.0);
/// Ocultar sem música: de 0,1 s a 1 min, com uma casa decimal.
pub const IDLE_LIMITS: (f32, f32) = (0.1, 60.0);

/// Tempo para ocultar aceito: 0 (nunca) ou dentro dos limites, arredondado
/// a 0,1 s.
pub fn idle_seconds(v: f32) -> f32 {
    if !v.is_finite() || v <= 0.0 {
        return 0.0;
    }
    ((v * 10.0).round() / 10.0).clamp(IDLE_LIMITS.0, IDLE_LIMITS.1)
}

/// Itens que podem ir na barra, na ordem padrão.
pub const BAR_ITEMS: [&str; 4] = ["cover", "text", "spectrum", "controls"];

fn default_bar_items() -> Vec<String> {
    BAR_ITEMS.iter().map(|s| s.to_string()).collect()
}

impl Placement {
    pub fn on_taskbar(&self) -> bool {
        self.surface == "taskbar"
    }

    pub fn on_island(&self) -> bool {
        self.surface == "island"
    }

    /// Opções do texto no widget da barra.
    pub fn bar_style(&self) -> design::BarStyle {
        design::BarStyle {
            fonts: self.taskbar_fonts,
            below: self.taskbar_lyrics_place == "below",
            left: self.taskbar_lyrics_align == "left",
            info_w: self.taskbar_info_width,
            round_cover: self.taskbar_round_cover,
            spin_cover: self.taskbar_spin_cover,
            cover_ring: self.taskbar_cover_ring && self.taskbar_round_cover,
            cover_size: self.taskbar_cover_size,
        }
    }

    /// Valores desconhecidos voltam ao padrão.
    pub fn sanitize(&mut self) {
        let d = Self::default();
        if !["desktop", "taskbar", "island"].contains(&self.surface.as_str()) {
            self.surface = d.surface;
        }
        if !["beside", "below"].contains(&self.taskbar_lyrics_place.as_str()) {
            self.taskbar_lyrics_place = beside();
        }
        if !["center", "left"].contains(&self.taskbar_lyrics_align.as_str()) {
            self.taskbar_lyrics_align = center();
        }
        if !["start", "center", "end"].contains(&self.taskbar_align.as_str()) {
            self.taskbar_align = d.taskbar_align.clone();
        }
        let mut seen = Vec::new();
        self.taskbar_items.retain(|k| {
            BAR_ITEMS.contains(&k.as_str()) && !seen.contains(k) && {
                seen.push(k.clone());
                true
            }
        });
        let ok = |v: f32, d: f32| if v.is_finite() { v } else { d };
        self.taskbar_width = ok(self.taskbar_width, d.taskbar_width).clamp(120.0, 800.0);
        self.taskbar_min = ok(self.taskbar_min, d.taskbar_min).clamp(80.0, self.taskbar_width);
        self.taskbar_info_width =
            if self.taskbar_info_width.is_finite() && self.taskbar_info_width > 0.0 {
                self.taskbar_info_width
                    .round()
                    .clamp(BAR_INFO.0, BAR_INFO.1)
            } else {
                0.0
            };
        self.taskbar_cover_size =
            if self.taskbar_cover_size.is_finite() && self.taskbar_cover_size > 0.0 {
                self.taskbar_cover_size
                    .round()
                    .clamp(BAR_COVER.0, BAR_COVER.1)
            } else {
                0.0
            };
        for f in &mut self.taskbar_fonts {
            *f = if f.is_finite() && *f > 0.0 {
                f.round().clamp(BAR_FONT.0, BAR_FONT.1)
            } else {
                0.0
            };
        }
    }
}

impl Default for Placement {
    fn default() -> Self {
        Self {
            monitor: None,
            anchor: "right".into(),
            offset: [48.0, 0.0],
            locked: false,
            click_through: false,
            surface: "desktop".into(),
            taskbar_width: 360.0,
            taskbar_min: 160.0,
            taskbar_align: "end".into(),
            taskbar_items: default_bar_items(),
            taskbar_lyrics: false,
            taskbar_fonts: [0.0; 3],
            taskbar_lyrics_place: beside(),
            taskbar_lyrics_align: center(),
            taskbar_lyrics_words: false,
            taskbar_marquee: false,
            taskbar_info_width: 0.0,
            taskbar_round_cover: false,
            taskbar_spin_cover: false,
            taskbar_cover_ring: false,
            taskbar_cover_size: 0.0,
            on_top: false,
            peek: true,
            hide_in: Vec::new(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Appearance {
    /// `low-high` (graves à esquerda) ou `high-low`.
    pub bar_order: String,
    /// Botões de reprodução: `cover` (sobre a capa, ao passar o mouse),
    /// `inline` (fixos, à direita do título) ou `none`.
    pub controls: String,
    /// Cores: `cover` (tiradas da capa do álbum), `accent` (destaque do
    /// Windows), `wallpaper` (do papel de parede) ou `brand` (da marca).
    pub colors: String,
    /// Claro ou escuro: `auto` (segue o Windows: o tema da barra de tarefas
    /// para os widgets na barra, o dos aplicativos para os outros), `dark`
    /// ou `light`.
    pub theme: String,
    /// Cor própria de cada elemento (`#RRGGBB`); vazio segue `colors`.
    #[serde(default)]
    pub custom: ElementColors,
}

/// Claro ou escuro (ver [`Appearance::theme`]).
pub const THEMES: [&str; 3] = ["auto", "dark", "light"];

/// Cores escolhidas pelo usuário, por elemento. Vazio = automática.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct ElementColors {
    pub background: String,
    /// Todo o texto de uma vez (título, artista, tempos, letra); as cores
    /// de cada um, se escolhidas, valem por cima desta.
    pub text: String,
    pub title: String,
    pub artist: String,
    pub lyrics: String,
    /// Destaque por sílaba: o trecho cantado (ou o halo do brilho).
    pub highlight: String,
    /// A linha romanizada (embaixo da original).
    #[serde(skip_serializing_if = "String::is_empty")]
    pub roman: String,
    pub spectrum: String,
    pub buttons: String,
}

impl ElementColors {
    pub const KEYS: [&str; 9] = [
        "background",
        "text",
        "title",
        "artist",
        "lyrics",
        "highlight",
        "roman",
        "spectrum",
        "buttons",
    ];

    pub fn get(&self, key: &str) -> &str {
        match key {
            "background" => &self.background,
            "text" => &self.text,
            "title" => &self.title,
            "artist" => &self.artist,
            "lyrics" => &self.lyrics,
            "highlight" => &self.highlight,
            "roman" => &self.roman,
            "spectrum" => &self.spectrum,
            "buttons" => &self.buttons,
            _ => "",
        }
    }

    pub fn set(&mut self, key: &str, value: String) {
        let slot = match key {
            "background" => &mut self.background,
            "text" => &mut self.text,
            "title" => &mut self.title,
            "artist" => &mut self.artist,
            "lyrics" => &mut self.lyrics,
            "highlight" => &mut self.highlight,
            "roman" => &mut self.roman,
            "spectrum" => &mut self.spectrum,
            "buttons" => &mut self.buttons,
            _ => return,
        };
        *slot = value;
    }
}

/// `#RRGGBB` (ou `RRGGBB`, `#RGB`) para componentes de 0 a 255.
pub fn parse_hex(s: &str) -> Option<(u8, u8, u8)> {
    let h = s.trim().trim_start_matches('#');
    let full: String = match h.len() {
        3 => h.chars().flat_map(|c| [c, c]).collect(),
        6 => h.to_string(),
        _ => return None,
    };
    let v = u32::from_str_radix(&full, 16).ok()?;
    Some(((v >> 16) as u8, (v >> 8) as u8, v as u8))
}

impl Appearance {
    /// Valores desconhecidos voltam ao padrão (preset importado).
    pub fn sanitize(&mut self) {
        let d = Self::default();
        if !["low-high", "high-low"].contains(&self.bar_order.as_str()) {
            self.bar_order = d.bar_order;
        }
        if !["cover", "hover", "inline", "none"].contains(&self.controls.as_str()) {
            self.controls = d.controls;
        }
        if !["cover", "accent", "wallpaper", "brand"].contains(&self.colors.as_str()) {
            self.colors = d.colors;
        }
        if !THEMES.contains(&self.theme.as_str()) {
            self.theme = d.theme;
        }
        for key in ElementColors::KEYS {
            let v = self.custom.get(key);
            if !v.is_empty() && parse_hex(v).is_none() {
                self.custom.set(key, String::new());
            }
        }
    }
}

impl Default for Appearance {
    fn default() -> Self {
        Self {
            bar_order: "low-high".into(),
            controls: "cover".into(),
            colors: "cover".into(),
            theme: "auto".into(),
            custom: ElementColors::default(),
        }
    }
}

#[derive(Debug)]
pub enum Error {
    Io(std::io::Error),
    Parse(String),
    /// O arquivo é de uma versão mais nova do programa.
    NewerVersion(u32),
    /// Já há [`MAX_WIDGETS`] widgets.
    LimitReached,
}

impl std::fmt::Display for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Io(e) => write!(f, "erro de arquivo: {e}"),
            Self::Parse(e) => write!(f, "configuração inválida: {e}"),
            Self::NewerVersion(v) => write!(
                f,
                "a configuração é da versão {v}, mais nova que a suportada ({VERSION})"
            ),
            Self::LimitReached => write!(f, "limite de {MAX_WIDGETS} widgets atingido"),
        }
    }
}

impl std::error::Error for Error {}

impl From<std::io::Error> for Error {
    fn from(e: std::io::Error) -> Self {
        Self::Io(e)
    }
}

/// Pasta dos dados do usuário, ao lado do executável.
pub const DATA_DIR: &str = "data";
/// Nome da pasta até a versão 1.0.0; renomeada para [`DATA_DIR`] ao abrir.
pub const OLD_DATA_DIR: &str = "dados";

/// Caminho padrão: `data\config.toml` ao lado do executável. Se só existir a
/// pasta antiga (`dados`), ela é renomeada; se não der, continua sendo usada.
pub fn default_path() -> PathBuf {
    let dir = std::env::current_exe()
        .ok()
        .and_then(|p| p.parent().map(Path::to_path_buf))
        .unwrap_or_else(|| PathBuf::from("."));
    data_dir(&dir).join("config.toml")
}

static PICTURES: std::sync::OnceLock<PathBuf> = std::sync::OnceLock::new();

/// Onde ficam as imagens escolhidas para os widgets: `images` ao lado do
/// arquivo de configuração. Chamado uma vez, no início.
pub fn set_config_path(config: &Path) {
    let dir = config.parent().unwrap_or(Path::new(".")).join("images");
    let _ = PICTURES.set(dir);
}

/// Pasta das imagens dos widgets.
pub fn pictures_dir() -> PathBuf {
    PICTURES
        .get()
        .cloned()
        .unwrap_or_else(|| default_path().with_file_name("images"))
}

/// Copia a imagem escolhida para a pasta de imagens e devolve o nome dado a
/// ela (o conteúdo decide o nome: a mesma imagem não é copiada duas vezes).
pub fn import_picture(source: &Path) -> std::io::Result<String> {
    let bytes = std::fs::read(source)?;
    // FNV-1a: só para dar nome, sem pretensão criptográfica.
    let mut hash: u64 = 0xcbf2_9ce4_8422_2325;
    for b in &bytes {
        hash ^= *b as u64;
        hash = hash.wrapping_mul(0x100_0000_01b3);
    }
    let ext = source
        .extension()
        .and_then(|e| e.to_str())
        .map(str::to_lowercase)
        .filter(|e| e.len() <= 5 && e.chars().all(|c| c.is_ascii_alphanumeric()))
        .unwrap_or_else(|| "img".into());
    let name = format!("{hash:016x}.{ext}");
    let dir = pictures_dir();
    std::fs::create_dir_all(&dir)?;
    let target = dir.join(&name);
    if !target.exists() {
        std::fs::write(&target, &bytes)?;
    }
    Ok(name)
}

/// Pasta de dados dentro de `dir`, migrando o nome antigo se preciso.
pub fn data_dir(dir: &Path) -> PathBuf {
    let new = dir.join(DATA_DIR);
    let old = dir.join(OLD_DATA_DIR);
    if !new.exists() && old.is_dir() && std::fs::rename(&old, &new).is_err() {
        return old;
    }
    new
}

impl Config {
    /// Widgets da área de trabalho e da barra (sem a ilha), que ocupam vagas.
    pub fn slots_used(&self) -> usize {
        self.widgets
            .iter()
            .filter(|w| !w.placement.on_island())
            .count()
    }

    /// A ilha, se existe.
    pub fn island(&self) -> Option<&WidgetConfig> {
        self.widgets.iter().find(|w| w.placement.on_island())
    }

    /// Lê o geral e as partes (ver [`layout`]); sem nada, devolve a
    /// configuração inicial.
    pub fn load(path: &Path) -> Result<Self, Error> {
        let mut config = match std::fs::read_to_string(path) {
            Ok(t) => Self::read(&t)?,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Self::default(),
            Err(e) => return Err(e.into()),
        };
        layout::fill(&mut config, path);
        config.finish()
    }

    /// Lê um arquivo com tudo junto.
    pub fn parse(text: &str) -> Result<Self, Error> {
        Self::read(text)?.finish()
    }

    fn read(text: &str) -> Result<Self, Error> {
        let config: Config = toml::from_str(text).map_err(|e| Error::Parse(e.to_string()))?;
        if config.version > VERSION {
            return Err(Error::NewerVersion(config.version));
        }
        Ok(config)
    }

    /// Migra e põe tudo dentro dos limites.
    fn finish(mut self) -> Result<Self, Error> {
        let config = &mut self;
        config.migrate();
        if !APP_THEMES.contains(&config.theme.as_str()) {
            config.theme = default_theme();
        }
        // Uma ilha só (widgets, quantos quiser).
        let (mut widgets, mut islands) = (0, 0);
        config.widgets.retain(|w| {
            let n = if w.placement.surface == "island" {
                &mut islands
            } else {
                &mut widgets
            };
            *n += 1;
            *n <= if w.placement.surface == "island" {
                1
            } else {
                MAX_WIDGETS
            }
        });
        config.hotkeys.sanitize();
        // Arquivos de antes das opções de letra por widget: cada um fica com
        // as gerais de então (a aparência não muda).
        let general = WidgetLyrics::from_general(&config.lyrics);
        for w in &mut config.widgets {
            if w.lyrics.is_none() {
                w.lyrics = Some(general.clone());
            }
            // E a velocidade das animações, que era uma só.
            let old_speed = speed(config.animation_speed);
            if w.animation_speed.is_none() && old_speed != 1.0 {
                w.animation_speed = Some(old_speed);
            }
            w.sanitize();
        }
        Ok(self)
    }

    /// Atualiza arquivos de versões anteriores para a atual.
    fn migrate(&mut self) {
        // Versão 1 é a primeira; migrações futuras entram aqui, uma por versão.
        self.version = VERSION;
    }

    /// Grava o geral e as partes, cada um de forma atômica (ver [`layout`]).
    pub fn save(&self, path: &Path) -> Result<(), Error> {
        layout::save(self, path)
    }

    /// Acrescenta um widget, respeitando o limite de vagas.
    pub fn add(&mut self, mut widget: WidgetConfig) -> Result<u32, Error> {
        let island = widget.placement.on_island();
        let same = self
            .widgets
            .iter()
            .filter(|w| w.placement.on_island() == island)
            .count();
        if same >= if island { 1 } else { MAX_WIDGETS } {
            return Err(Error::LimitReached);
        }
        widget.id = self.widgets.iter().map(|w| w.id).max().unwrap_or(0) + 1;
        if widget.lyrics.is_none() {
            widget.lyrics = Some(WidgetLyrics::default());
        }
        let id = widget.id;
        self.widgets.push(widget);
        Ok(id)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn letra_por_widget_vem_da_geral_em_arquivos_antigos() {
        let text = "version = 1\n[lyrics]\nword_sync = \"glow\"\ngaps = \"dim\"\n\
                    blur_neighbors = true\nblur_amount = 0.3\n\
                    [[widget]]\nid = 1\n\
                    [[widget]]\nid = 2\n[widget.lyrics]\nword_sync = \"off\"\ngaps = \"hide\"\n";
        let c = Config::parse(text).unwrap();
        let old = c.widgets[0].lyrics();
        assert_eq!(old.word_sync, "glow");
        assert_eq!(old.gaps, "dim");
        assert_eq!(old.blur(), 0.3);
        assert_eq!(old.line_words(), "glow");
        let own = c.widgets[1].lyrics();
        assert_eq!(own.word_sync, "off");
        assert_eq!(own.gaps, "hide");
        assert_eq!(own.blur(), 0.0);
        // Gravado e lido de novo, cada um continua com as suas.
        let again = Config::parse(&toml::to_string_pretty(&c).unwrap()).unwrap();
        assert_eq!(again.widgets, c.widgets);
    }

    #[test]
    fn velocidade_por_widget_vem_da_geral_em_arquivos_antigos() {
        let text = "version = 1\nanimation_speed = 2.0\n\
                    [[widget]]\nid = 1\n\
                    [[widget]]\nid = 2\nanimation_speed = 0.5\n";
        let c = Config::parse(text).unwrap();
        assert_eq!(c.widgets[0].animation_speed(), 2.0);
        assert_eq!(c.widgets[1].animation_speed(), 0.5);
        // A geral não é mais gravada; cada um continua com a sua.
        let saved = toml::to_string_pretty(&c).unwrap();
        let top: toml::Table = toml::from_str(&saved).unwrap();
        assert!(!top.contains_key("animation_speed"));
        let again = Config::parse(&saved).unwrap();
        assert_eq!(again.widgets, c.widgets);
    }

    #[test]
    fn aleatorio_e_repetir_saem_do_elemento_antigo() {
        let text = "version = 1\n[[widget]]\nid = 1\n\
                    [widget.design.extras]\nvisible = true\nrect = [100.0, 10.0, 80.0, 30.0]\n";
        let c = Config::parse(text).unwrap();
        let d = &c.widgets[0].design;
        assert!(d.shuffle.visible && d.repeat.visible);
        assert_eq!(d.shuffle.rect, [100.0, 10.0, 40.0, 30.0]);
        assert_eq!(d.repeat.rect, [140.0, 10.0, 40.0, 30.0]);
        // Gravado, o antigo some e cada um fica com o seu lugar.
        let again = Config::parse(&toml::to_string_pretty(&c).unwrap()).unwrap();
        assert_eq!(again.widgets[0].design.repeat, d.repeat);
    }

    #[test]
    fn tema_do_aplicativo() {
        let c = Config::parse("version = 1\ntheme = \"dark\"\n").unwrap();
        assert_eq!(c.theme, "dark");
        assert!(
            toml::to_string_pretty(&c)
                .unwrap()
                .contains("theme = \"dark\"")
        );
        assert_eq!(
            Config::parse("version = 1\ntheme = \"x\"\n").unwrap().theme,
            "system"
        );
        let plain = Config::parse("version = 1\n").unwrap();
        assert_eq!(plain.theme, "system");
        assert!(!toml::to_string_pretty(&plain).unwrap().contains("theme"));
    }

    #[test]
    fn letra_por_widget_fora_dos_limites() {
        let text = "version = 1\n[[widget]]\nid = 1\n[widget.lyrics]\ngaps = \"x\"\n\
                    blur_neighbors = true\nblur_amount = 7.0\nline_word_sync = \"marker\"\n";
        let l = Config::parse(text).unwrap().widgets[0].lyrics();
        assert_eq!(l.gaps, "note");
        assert_eq!(l.blur(), 1.0);
        assert_eq!(l.line_words(), "marker");
    }

    #[test]
    fn ocultar_sem_musica_em_decimos() {
        let text = "version = 1\n[[widget]]\nid = 1\nhide_idle = 5\n\
                    [[widget]]\nid = 2\nhide_idle = 1000\n\
                    [[widget]]\nid = 3\nhide_idle = 0.04\n\
                    [[widget]]\nid = 4\nhide_idle = 2.37\n";
        let c = Config::parse(text).expect("config");
        let v: Vec<f32> = c.widgets.iter().map(|w| w.hide_idle).collect();
        assert_eq!(v, vec![5.0, 60.0, 0.1, 2.4]);
        assert_eq!(idle_seconds(0.0), 0.0);
        assert_eq!(idle_seconds(f32::NAN), 0.0);
    }

    #[test]
    fn padrao_sem_widgets() {
        assert!(Config::default().widgets.is_empty());
    }

    #[test]
    fn grava_e_le_o_mesmo_conteudo() {
        let mut c = Config::default();
        c.add(WidgetConfig::new(0, "Spotify", "Spotify.exe"))
            .unwrap();
        c.add(WidgetConfig::new(0, "Navegador", "Chrome")).unwrap();
        c.widgets[1].appearance.bar_order = "high-low".into();
        let text = toml::to_string_pretty(&c).unwrap();
        assert_eq!(Config::parse(&text).unwrap(), c);
        assert!(text.contains("[[widget]]"));
    }

    #[test]
    fn widgets_sem_limite_e_uma_ilha() {
        let mut c = Config::default();
        for i in 0..6 {
            c.add(WidgetConfig::new(0, &format!("w{i}"), "Spotify.exe"))
                .unwrap();
        }
        let ids: Vec<u32> = c.widgets.iter().map(|w| w.id).collect();
        assert_eq!(ids, vec![1, 2, 3, 4, 5, 6]);
        let mut island = WidgetConfig::new(0, "ilha", "");
        island.placement.surface = "island".into();
        c.add(island.clone()).unwrap();
        assert!(matches!(c.add(island), Err(Error::LimitReached)));
    }

    #[test]
    fn campos_ausentes_usam_o_padrao() {
        let c = Config::parse(
            "version = 1\n[[widget]]\nid = 7\nname = \"Só fonte\"\n[widget.source]\nmode = \"fixed\"\napp = \"Chrome\"\n",
        )
        .unwrap();
        let w = &c.widgets[0];
        assert_eq!(w.id, 7);
        assert_eq!(w.fps, 60);
        assert_eq!(w.placement, Placement::default());
        assert_eq!(c.fullscreen_pause, "monitor");
        assert_eq!(c.language, None);
    }

    #[test]
    fn modos_de_fonte() {
        let c = Config::parse(
            "version = 1\n\
             [[widget]]\nid = 1\nname = \"a\"\n[widget.source]\nmode = \"filtered\"\napps = [\"Spotify.exe\", \"Chrome\"]\n\
             [[widget]]\nid = 2\nname = \"b\"\n[widget.source]\nmode = \"general\"\n",
        )
        .unwrap();
        assert_eq!(
            c.widgets[0].source,
            Source::Filtered {
                apps: vec!["Spotify.exe".into(), "Chrome".into()]
            }
        );
        assert_eq!(c.widgets[1].source, Source::General);
        assert_eq!(
            Config::parse(&toml::to_string_pretty(&c).unwrap()).unwrap(),
            c
        );
    }

    #[test]
    fn recusa_versao_mais_nova() {
        assert!(matches!(
            Config::parse("version = 99\n"),
            Err(Error::NewerVersion(99))
        ));
    }

    #[test]
    fn salva_de_forma_atomica() {
        let dir = std::env::temp_dir().join(format!("sonivitra-teste-{}", std::process::id()));
        let path = dir.join(DATA_DIR).join("config.toml");
        let c = Config::default();
        c.save(&path).unwrap();
        assert_eq!(Config::load(&path).unwrap(), c);
        assert!(!path.with_extension("toml.tmp").exists());
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn grava_em_partes_e_migra_o_arquivo_unico() {
        let dir = std::env::temp_dir().join(format!("sonivitra-partes-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let path = dir.join("config.toml");
        let mut c = Config::default();
        c.hotkeys.next = "Ctrl+Right".into();
        c.add(WidgetConfig::new(0, "a", "Spotify.exe")).unwrap();
        c.add(WidgetConfig::new(0, "b", "Chrome")).unwrap();
        let mut island = WidgetConfig::new(0, "ilha", "");
        island.placement.surface = "island".into();
        c.add(island).unwrap();
        c.styles.push(SavedStyle {
            name: "meu".into(),
            design: Design::default(),
            appearance: Appearance::default(),
        });
        // Formato antigo, tudo junto: lido igual e marcado para dividir.
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(&path, toml::to_string_pretty(&c).unwrap()).unwrap();
        assert!(layout::is_single_file(&path));
        assert_eq!(Config::load(&path).unwrap(), c);
        // Dividido: cada parte no seu lugar, e lido igual.
        c.save(&path).unwrap();
        assert!(!layout::is_single_file(&path));
        assert!(dir.join("hotkeys").join("hotkeys.toml").is_file());
        assert!(dir.join("widgets").join("widget-1.toml").is_file());
        assert!(dir.join("widgets").join("widget-2.toml").is_file());
        assert!(dir.join("widgets").join("styles").join("01.toml").is_file());
        assert!(dir.join("dynamic_island").join("island.toml").is_file());
        assert_eq!(Config::load(&path).unwrap(), c);
        // Widget removido: o arquivo dele some.
        c.widgets.remove(0);
        c.save(&path).unwrap();
        assert!(!dir.join("widgets").join("widget-1.toml").exists());
        assert_eq!(Config::load(&path).unwrap(), c);
        // Ilha exportada e importada de volta.
        let out = dir.join("minha.toml");
        layout::export_island(c.island().unwrap(), &out).unwrap();
        assert_eq!(&layout::import_island(&out).unwrap(), c.island().unwrap());
        assert!(layout::import_island(&dir.join("widgets").join("widget-2.toml")).is_err());
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn renomeia_a_pasta_antiga() {
        let dir = std::env::temp_dir().join(format!("sonivitra-pasta-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(dir.join(OLD_DATA_DIR)).unwrap();
        std::fs::write(dir.join(OLD_DATA_DIR).join("config.toml"), b"x").unwrap();
        assert_eq!(data_dir(&dir), dir.join(DATA_DIR));
        assert!(dir.join(DATA_DIR).join("config.toml").is_file());
        assert!(!dir.join(OLD_DATA_DIR).exists());
        let _ = std::fs::remove_dir_all(&dir);
    }
}
