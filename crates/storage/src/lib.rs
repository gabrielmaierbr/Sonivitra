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
pub mod home;
mod island;
pub mod layout;
mod obs;
pub mod portable;
pub use design::{Design, PartId, PresetFile};
pub use island::*;
pub use obs::*;

/// Versão atual do formato do arquivo.
pub const VERSION: u32 = 1;

/// Número máximo de widgets salvos (ocultos também contam).
pub const MAX_WIDGETS: usize = usize::MAX;
/// Número máximo de ilhas (uma por lugar da tela, num monitor).
pub const MAX_ISLANDS: usize = 8;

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
    /// Quanto cada dente da roda muda o volume, em % (ver [`VOLUME_STEP`]).
    #[serde(default = "default_volume_step")]
    pub volume_step: f32,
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
    /// O que não é música: tela sempre acesa e lembrete de água.
    #[serde(default, skip_serializing_if = "ExtrasConfig::is_default")]
    pub extras: ExtrasConfig,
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
    /// Todas as outras opções do widget de onde ele veio, menos o que diz
    /// qual widget é ([`SavedStyle::OWN`]). Vazio nos salvos antes de elas
    /// irem junto: esses só têm desenho e cores.
    #[serde(default, skip_serializing_if = "toml::Table::is_empty")]
    pub options: toml::Table,
}

impl SavedStyle {
    /// O que é do widget, não do estilo. O desenho e a aparência têm lugar
    /// próprio; todo o resto é salvo, inclusive o que ainda vier a existir.
    const OWN: [&str; 6] = ["id", "name", "hidden", "source", "design", "appearance"];
    /// Dentro de `placement`, onde ele está na tela.
    const OWN_PLACE: [&str; 3] = ["monitor", "anchor", "offset"];

    /// O estilo `name` com tudo o que está escolhido em `w`.
    pub fn of(name: &str, w: &WidgetConfig) -> Self {
        let mut w = w.clone();
        // Ausentes, estes valem o de sempre: gravados por inteiro.
        portable::Options::of(&w).apply(&mut w);
        let mut design = w.design.clone();
        design.preset = "custom".into();
        let mut options = toml::Table::try_from(&w).unwrap_or_default();
        for k in Self::OWN {
            options.remove(k);
        }
        if let Some(toml::Value::Table(p)) = options.get_mut("placement") {
            for k in Self::OWN_PLACE {
                p.remove(k);
            }
        }
        // O nome do estilo pronto muda ao aplicar; não é uma opção.
        if let Some(toml::Value::Table(i)) = options.get_mut("island") {
            i.remove("style");
        }
        Self {
            name: name.into(),
            design,
            appearance: w.appearance,
            options,
        }
    }

    /// Onde o widget salvo ficava (`desktop`, `taskbar`, `island` ou
    /// `obs`); vazio se o estilo só tem desenho e cores.
    pub fn surface(&self) -> &str {
        self.options
            .get("placement")
            .and_then(|p| p.get("surface"))
            .and_then(toml::Value::as_str)
            .unwrap_or("")
    }

    /// Aplica em `w`. No mesmo tipo de lugar, voltam todas as opções; em
    /// outro (um estilo de ilha num widget), o desenho, as cores, a letra e
    /// as animações, que existem nos dois.
    pub fn apply(&self, w: &mut WidgetConfig) {
        w.design = self.design.clone();
        w.appearance = self.appearance.clone();
        if let Ok(saved) = self.options.clone().try_into::<WidgetConfig>()
            && !self.options.is_empty()
        {
            if self.surface() == w.placement.surface {
                let mut all = saved;
                all.id = w.id;
                all.name = std::mem::take(&mut w.name);
                all.hidden = w.hidden;
                all.source = w.source.clone();
                all.design = w.design.clone();
                all.appearance = w.appearance.clone();
                all.placement.monitor = w.placement.monitor.clone();
                all.placement.anchor = w.placement.anchor.clone();
                all.placement.offset = w.placement.offset;
                *w = all;
            } else {
                portable::Options::of(&saved).apply(w);
            }
        }
        w.sanitize();
    }

    /// A ilha recolhida guardada no estilo, com as cores dela.
    fn collapsed(&self) -> Option<(Island, WidgetLyrics)> {
        if self.surface() != "island" {
            return None;
        }
        let saved: WidgetConfig = self.options.clone().try_into().ok()?;
        let lyrics = saved.lyrics();
        let mut island = saved.island;
        island.keep_colors(&self.appearance.custom);
        Some((island, lyrics))
    }

    /// Aplica só a ilha recolhida: o tema da aberta fica como está.
    pub fn apply_collapsed(&self, w: &mut WidgetConfig) {
        if let Some((island, lyrics)) = self.collapsed() {
            w.island = island;
            let l = w.lyrics_mut();
            l.line_word_sync = lyrics.line_word_sync;
            l.line_gaps = lyrics.line_gaps;
            w.sanitize();
        }
    }

    /// Aplica tudo menos a ilha recolhida (o tema da aberta).
    pub fn apply_open(&self, w: &mut WidgetConfig) {
        w.island.keep_colors(&w.appearance.custom);
        let (island, lyrics) = (w.island.clone(), w.lyrics());
        self.apply(w);
        w.island = island;
        let l = w.lyrics_mut();
        l.line_word_sync = lyrics.line_word_sync;
        l.line_gaps = lyrics.line_gaps;
    }

    /// A mesma ilha recolhida ([`Self::apply_collapsed`])?
    pub fn same_collapsed(&self, o: &Self) -> bool {
        self.collapsed()
            .zip(o.collapsed())
            .is_some_and(|((a, la), (b, lb))| {
                a == b && la.line_word_sync == lb.line_word_sync && la.line_gaps == lb.line_gaps
            })
    }

    /// O mesmo tema da aberta ([`Self::apply_open`])?
    pub fn same_open(&self, o: &Self) -> bool {
        let bare = |s: &Self| {
            let mut s = s.clone();
            s.options.remove("island");
            if let Some(toml::Value::Table(l)) = s.options.get_mut("lyrics") {
                l.remove("line_word_sync");
                l.remove("line_gaps");
            }
            s
        };
        bare(self).same(&bare(o))
    }

    /// O mesmo estilo, sem olhar o nome?
    pub fn same(&self, o: &Self) -> bool {
        let design = |d: &Design| Design {
            preset: String::new(),
            ..d.clone()
        };
        self.options == o.options
            && self.appearance == o.appearance
            && design(&self.design) == design(&o.design)
    }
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
            volume_step: default_volume_step(),
            animation_speed: 1.0,
            hotkeys: Hotkeys::default(),
            lyrics: LyricsConfig::default(),
            updates: UpdatesConfig::default(),
            extras: ExtrasConfig::default(),
            widgets: Vec::new(),
            styles: Vec::new(),
        }
    }
}

/// Opções da página Extras.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct ExtrasConfig {
    /// A tela não apaga e o computador não dorme enquanto o programa roda.
    pub caffeine: bool,
    pub water: WaterConfig,
}

/// Lembrete para beber água, por notificação do Windows ou num widget.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct WaterConfig {
    pub enabled: bool,
    /// Minutos entre os lembretes (ver [`WATER_MINUTES`]).
    pub minutes: u32,
    /// Imagem escolhida, na pasta das imagens; vazia = a do programa.
    pub picture: String,
    /// Título e mensagem da notificação; vazios = os do programa, no idioma
    /// dele.
    #[serde(skip_serializing_if = "String::is_empty")]
    pub title: String,
    #[serde(skip_serializing_if = "String::is_empty")]
    pub message: String,
    /// Widget (ou ilha) que mostra o lembrete; 0 = notificação do Windows.
    #[serde(skip_serializing_if = "is_no_widget")]
    pub widget: u32,
    /// Por quantos segundos ele fica no widget (ver [`WATER_SECONDS`]).
    #[serde(skip_serializing_if = "is_water_seconds")]
    pub seconds: u32,
}

fn is_no_widget(v: &u32) -> bool {
    *v == 0
}

fn is_water_seconds(v: &u32) -> bool {
    *v == WaterConfig::default().seconds
}

/// Segundos do lembrete num widget.
pub const WATER_SECONDS: (u32, u32) = (3, 60);

/// Letras no título e na mensagem do lembrete de água.
pub const WATER_TITLE_MAX: usize = 60;
pub const WATER_MESSAGE_MAX: usize = 160;

/// Limites do intervalo entre os lembretes de água, em minutos.
pub const WATER_MINUTES: (u32, u32) = (1, 480);

impl Default for WaterConfig {
    fn default() -> Self {
        Self {
            enabled: false,
            minutes: 60,
            picture: String::new(),
            title: String::new(),
            message: String::new(),
            widget: 0,
            seconds: 10,
        }
    }
}

impl ExtrasConfig {
    fn is_default(&self) -> bool {
        *self == Self::default()
    }

    fn sanitize(&mut self) {
        let w = &mut self.water;
        w.minutes = w.minutes.clamp(WATER_MINUTES.0, WATER_MINUTES.1);
        w.seconds = w.seconds.clamp(WATER_SECONDS.0, WATER_SECONDS.1);
        // Só um nome de arquivo da pasta das imagens, nunca um caminho.
        if w.picture.contains(['/', '\\', ':']) || w.picture.starts_with('.') {
            w.picture.clear();
        }
        for (text, max) in [
            (&mut w.title, WATER_TITLE_MAX),
            (&mut w.message, WATER_MESSAGE_MAX),
        ] {
            let clean: String = text.chars().filter(|c| !c.is_control()).take(max).collect();
            *text = clean.trim().to_string();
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
    /// Atraso manual da letra em ms: positivo atrasa, negativo adianta (ver
    /// [`LYRICS_OFFSET`]).
    pub offset_ms: i32,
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
            offset_ms: 0,
        }
    }
}

/// Destaques por sílaba, na ordem das opções.
pub const LYRICS_WORDS: [&str; 7] = ["off", "on", "fade", "glow", "marker", "underline", "only"];

/// Trechos sem canto, na ordem das opções.
pub const LYRICS_GAPS: [&str; 16] = [
    "note",
    "dots",
    "countdown",
    "wave_dots",
    "mini_eq",
    "sonar_ring",
    "countdown_dots",
    "floating_notes",
    "pendulum",
    "harmonic_wave",
    "neutral_breathe",
    "neutral_countdown_pill",
    "neutral_tick",
    "dim",
    "hide",
    "off",
];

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
    /// Segue o padrão da página Letra (efeito por sílaba, trechos sem canto
    /// e desfoque); os valores acima ficam guardados para quando deixar de
    /// seguir. Ver [`Config::lyrics_of`].
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub standard: bool,
    /// Ilha: destaque na linha recolhida; vazio = o mesmo da ilha aberta.
    #[serde(skip_serializing_if = "String::is_empty")]
    pub line_word_sync: String,
    /// Ilha: trechos sem canto na linha recolhida (um de [`LYRICS_GAPS`]);
    /// vazio = os mesmos da ilha aberta.
    #[serde(skip_serializing_if = "String::is_empty")]
    pub line_gaps: String,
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
            standard: false,
            line_word_sync: String::new(),
            line_gaps: String::new(),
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

    /// Trechos sem canto da linha recolhida da ilha.
    pub fn line_gaps(&self) -> &str {
        if self.line_gaps.is_empty() {
            &self.gaps
        } else {
            &self.line_gaps
        }
    }

    fn sanitize(&mut self) {
        if !LYRICS_GAPS.contains(&self.gaps.as_str()) {
            self.gaps = "note".into();
        }
        if !self.line_gaps.is_empty() && !LYRICS_GAPS.contains(&self.line_gaps.as_str()) {
            self.line_gaps.clear();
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

/// Passo do volume pela roda (%), velocidade (DIP/s) e pausa (s) da
/// rolagem de texto longo, e atraso da letra (ms).
pub const VOLUME_STEP: (f32, f32) = (1.0, 20.0);
pub const MARQUEE_SPEED: (f32, f32) = (10.0, 120.0);
pub const MARQUEE_PAUSE: (f32, f32) = (0.0, 6.0);
pub const LYRICS_OFFSET: (i32, i32) = (-5000, 5000);

fn default_volume_step() -> f32 {
    5.0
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
    /// Janela para o OBS (só com `placement.surface = "obs"`).
    #[serde(skip_serializing_if = "ObsWindow::is_default")]
    pub obs: ObsWindow,
}

impl Default for WidgetConfig {
    fn default() -> Self {
        Self::new(0, "Widget", "Spotify.exe")
    }
}

impl WidgetConfig {
    /// O desenho como ele aparece: na ilha e na janela para o OBS não há o
    /// desfoque do Windows (nem os cantos de 8 px que vêm com ele), então
    /// ele sai.
    pub fn drawn_design(&self) -> Design {
        let mut d = self.design.clone();
        if !self.placement.is_widget() {
            d.background.blur = false;
        }
        d
    }

    /// Põe os valores dentro dos limites.
    pub fn sanitize(&mut self) {
        self.design.sanitize();
        self.appearance.sanitize();
        self.placement.sanitize();
        self.island.sanitize();
        self.obs.sanitize();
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
            obs: ObsWindow::default(),
        }
    }

    /// Velocidade e pausa do texto que não cabe. Na ilha que acompanha a
    /// letra, o desligado não vale: ela já mostra tudo, e só o que passa da
    /// maior largura rola.
    pub fn marquee(&self) -> (f32, f32) {
        let a = &self.appearance;
        if a.marquee_speed <= 0.0 && self.placement.on_island() && self.island.fits_text() {
            let normal = Appearance::default();
            return (normal.marquee_speed, normal.marquee_pause);
        }
        (a.marquee_speed, a.marquee_pause)
    }

    /// Os cliques atravessam o widget (ou a ilha): só os botões de
    /// reprodução respondem ao mouse.
    pub fn passes_clicks(&self) -> bool {
        if self.placement.on_island() {
            self.island.click_through
        } else {
            self.placement.surface == "desktop" && self.placement.click_through
        }
    }

    /// O ícone do aplicativo aparece em algum lugar deste widget?
    pub fn shows_app_icon(&self) -> bool {
        let bar = self.placement.on_taskbar()
            && self.placement.taskbar_items.iter().any(|i| i == "app_icon");
        let line = self.placement.on_island() && self.island.tall() && self.island.app_icon;
        bar || line || self.design.app_icon.visible
    }

    /// A letra aparece em algum lugar deste widget?
    pub fn shows_lyrics(&self) -> bool {
        if self.placement.on_taskbar() {
            let text = self.placement.taskbar_items.iter().any(|i| i == "text");
            return text && self.placement.taskbar_lyrics;
        }
        let line = self.placement.on_island() && self.island.tall() && self.island.line_text;
        line || self.design.lyrics.visible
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
    /// livre da barra de tarefas; não reserva espaço).
    pub surface: String,
    /// Na barra: largura pedida e mínima (abaixo dela o widget some), em DIP.
    pub taskbar_width: f32,
    pub taskbar_min: f32,
    /// Na barra: largura do tamanho do nome, do artista e da letra (a
    /// pedida fica guardada).
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub taskbar_adaptive: bool,
    /// Na barra: `start` (junto aos aplicativos), `center` ou `end` (junto à
    /// bandeja), dentro do espaço livre.
    pub taskbar_align: String,
    /// Na barra: qual espaço livre, `before` (antes dos aplicativos) ou
    /// `after` (entre eles e a bandeja); `auto` = o maior.
    #[serde(default = "auto", skip_serializing_if = "is_auto")]
    pub taskbar_side: String,
    /// Na barra: quanto ele anda a partir desse lugar, em DIP (para a direita
    /// é positivo); para nas pontas do espaço livre.
    #[serde(default, skip_serializing_if = "is_zero")]
    pub taskbar_shift: f32,
    /// Na barra: os itens, da esquerda para a direita (`cover`, `text`,
    /// `spectrum`, `controls`, `app_icon`). Os que faltam ficam escondidos.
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
    /// Na barra: progresso da música numa linha fina no pé, que aceita clique.
    #[serde(default)]
    pub taskbar_progress: bool,
    /// Na barra: um cartão maior abre com o mouse parado em cima.
    #[serde(default)]
    pub taskbar_flyout: bool,
    /// Na barra: clicar na capa ou no nome traz o player para a frente.
    #[serde(default = "yes")]
    pub taskbar_open_player: bool,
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
    #[serde(default, skip_serializing_if = "design::Ring::is_default")]
    pub taskbar_ring: design::Ring,
    /// Na barra: tamanho da capa, em % da altura disponível (0 = automático).
    #[serde(default)]
    pub taskbar_cover_size: f32,
    /// Na barra: desenho, barras, picos e sensibilidade do espectro.
    #[serde(default, skip_serializing_if = "design::BarSpectrum::is_default")]
    pub taskbar_spectrum: design::BarSpectrum,
    /// Na área de trabalho: sempre por cima das outras janelas.
    #[serde(default)]
    pub on_top: bool,
    /// Com a passagem de cliques, os botões também deixam passar.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub click_through_all: bool,
    /// Recebe o mouse também por cima de um jogo ou tela cheia.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub fullscreen_mouse: bool,
    /// Aparece por cima de tudo com o atalho "mostrar".
    #[serde(default = "yes")]
    pub peek: bool,
    /// Some enquanto um destes aplicativos está em uso (executáveis em
    /// minúsculas, ex.: `chrome.exe`). Vale para a ilha e para o widget
    /// sempre por cima.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub hide_in: Vec<String>,
    /// Fica à vista enquanto um destes aplicativos está em uso, mesmo com
    /// tela cheia, janela maximizada ou sem música; o widget passa para cima
    /// das janelas. Quem está aqui não vale em `hide_in`.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub show_in: Vec<String>,
    /// A roda do mouse sobre ele muda o volume; ausente = o geral de antes
    /// (preenchido ao ler, ver [`Placement::wheel_volume`]).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub wheel_volume: Option<bool>,
    /// Quanto cada dente da roda muda o volume, em % (ver [`VOLUME_STEP`]).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub volume_step: Option<f32>,
}

impl Placement {
    /// A roda do mouse muda o volume.
    pub fn wheel_volume(&self) -> bool {
        self.wheel_volume.unwrap_or(true)
    }

    /// Passo da roda no volume, em %, dentro de [`VOLUME_STEP`].
    pub fn volume_step(&self) -> f32 {
        self.volume_step
            .unwrap_or_else(default_volume_step)
            .clamp(VOLUME_STEP.0, VOLUME_STEP.1)
    }
}

fn auto() -> String {
    "auto".into()
}

fn is_auto(v: &str) -> bool {
    v == "auto"
}

fn is_zero(v: &f32) -> bool {
    *v == 0.0
}

/// Espaços livres da barra (ver [`Placement::taskbar_side`]).
pub const BAR_SIDES: [&str; 3] = ["auto", "before", "after"];
/// Quanto o widget da barra anda a partir do lugar escolhido, em DIP.
pub const BAR_SHIFT: (f32, f32) = (-4000.0, 4000.0);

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
/// Lugar do cartão flutuante da barra, criado pelo programa: nunca é salvo.
pub const FLYOUT: &str = "flyout";
/// Largura do widget na barra, em DIP.
pub const BAR_WIDTH: (f32, f32) = (120.0, 800.0);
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
pub const BAR_ITEMS: [&str; 5] = ["cover", "text", "spectrum", "controls", "app_icon"];

fn default_bar_items() -> Vec<String> {
    // O ícone do aplicativo começa escondido.
    BAR_ITEMS[..4].iter().map(|s| s.to_string()).collect()
}

impl Placement {
    pub fn on_taskbar(&self) -> bool {
        self.surface == "taskbar"
    }

    pub fn on_island(&self) -> bool {
        self.surface == "island"
    }

    /// Janela para o OBS: fora da tela, sem mouse.
    pub fn on_obs(&self) -> bool {
        self.surface == "obs"
    }

    /// Widget comum, na área de trabalho ou na barra (nem ilha, nem janela
    /// para o OBS).
    pub fn is_widget(&self) -> bool {
        !self.on_island() && !self.on_obs()
    }

    /// É o cartão flutuante de um widget da barra ([`FLYOUT`])?
    pub fn on_flyout(&self) -> bool {
        self.surface == FLYOUT
    }

    /// Opções do texto no widget da barra.
    pub fn bar_style(&self) -> design::BarStyle {
        design::BarStyle {
            fonts: self.taskbar_fonts,
            below: self.taskbar_lyrics_place == "below",
            left: self.taskbar_lyrics_align == "left",
            info_w: self.taskbar_info_width,
            lyric_w: 0.0,
            progress: self.taskbar_progress,
            round_cover: self.taskbar_round_cover,
            // Quadrada, os cantos sairiam da barra e cobririam o texto.
            spin_cover: self.taskbar_spin_cover && self.taskbar_round_cover,
            cover_ring: self.taskbar_cover_ring && self.taskbar_round_cover,
            ring: self.taskbar_ring,
            cover_size: self.taskbar_cover_size,
            spectrum: self.taskbar_spectrum.look(),
        }
    }

    /// Valores desconhecidos voltam ao padrão.
    pub fn sanitize(&mut self) {
        let d = Self::default();
        if !["desktop", "taskbar", "island", "obs"].contains(&self.surface.as_str()) {
            self.surface = d.surface;
        }
        if self.on_obs() {
            // Fora da tela, nada disto existe.
            self.click_through = false;
            self.on_top = false;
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
        if !BAR_SIDES.contains(&self.taskbar_side.as_str()) {
            self.taskbar_side = auto();
        }
        self.taskbar_shift = if self.taskbar_shift.is_finite() {
            self.taskbar_shift.round().clamp(BAR_SHIFT.0, BAR_SHIFT.1)
        } else {
            0.0
        };
        let mut seen = Vec::new();
        self.taskbar_items.retain(|k| {
            BAR_ITEMS.contains(&k.as_str()) && !seen.contains(k) && {
                seen.push(k.clone());
                true
            }
        });
        let ok = |v: f32, d: f32| if v.is_finite() { v } else { d };
        self.taskbar_width =
            ok(self.taskbar_width, d.taskbar_width).clamp(BAR_WIDTH.0, BAR_WIDTH.1);
        self.taskbar_min = ok(self.taskbar_min, d.taskbar_min).clamp(80.0, self.taskbar_width);
        self.taskbar_info_width =
            if self.taskbar_info_width.is_finite() && self.taskbar_info_width > 0.0 {
                self.taskbar_info_width
                    .round()
                    .clamp(BAR_INFO.0, BAR_INFO.1)
            } else {
                0.0
            };
        self.taskbar_ring.sanitize();
        self.taskbar_spectrum.sanitize();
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
            taskbar_adaptive: false,
            taskbar_align: "end".into(),
            taskbar_side: auto(),
            taskbar_shift: 0.0,
            taskbar_items: default_bar_items(),
            taskbar_lyrics: false,
            taskbar_fonts: [0.0; 3],
            taskbar_lyrics_place: beside(),
            taskbar_lyrics_align: center(),
            taskbar_lyrics_words: false,
            taskbar_marquee: false,
            taskbar_progress: false,
            taskbar_flyout: false,
            taskbar_open_player: true,
            taskbar_info_width: 0.0,
            taskbar_round_cover: false,
            taskbar_spin_cover: false,
            taskbar_cover_ring: false,
            taskbar_ring: design::Ring::default(),
            taskbar_cover_size: 0.0,
            taskbar_spectrum: design::BarSpectrum::default(),
            on_top: false,
            click_through_all: false,
            fullscreen_mouse: false,
            peek: true,
            hide_in: Vec::new(),
            show_in: Vec::new(),
            wheel_volume: Some(true),
            volume_step: Some(default_volume_step()),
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
    /// Título, artista ou linha que não cabem rolam: velocidade em DIP/s e
    /// pausa nas pontas em s (ver [`MARQUEE_SPEED`] e [`MARQUEE_PAUSE`]).
    /// Velocidade 0: não rola (reticências).
    pub marquee_speed: f32,
    pub marquee_pause: f32,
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
    /// A linha cantada de uma letra sem tempo por palavra: ela não tem o
    /// trecho aceso.
    #[serde(skip_serializing_if = "String::is_empty")]
    pub plain: String,
    /// A linha romanizada (embaixo da original).
    #[serde(skip_serializing_if = "String::is_empty")]
    pub roman: String,
    /// O que aparece num trecho sem canto (o símbolo, a barra…).
    #[serde(skip_serializing_if = "String::is_empty")]
    pub gap: String,
    /// O aviso de que a música não tem letra.
    #[serde(skip_serializing_if = "String::is_empty")]
    pub no_lyrics: String,
    pub spectrum: String,
    pub buttons: String,
}

impl ElementColors {
    pub const KEYS: [&str; 12] = [
        "background",
        "text",
        "title",
        "artist",
        "lyrics",
        "highlight",
        "plain",
        "roman",
        "gap",
        "no_lyrics",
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
            "plain" => &self.plain,
            "roman" => &self.roman,
            "gap" => &self.gap,
            "no_lyrics" => &self.no_lyrics,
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
            "plain" => &mut self.plain,
            "roman" => &mut self.roman,
            "gap" => &mut self.gap,
            "no_lyrics" => &mut self.no_lyrics,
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
        if !["low-high", "high-low", "low-center"].contains(&self.bar_order.as_str()) {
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
        let fit = |v: f32, (lo, hi): (f32, f32), d: f32| {
            if v.is_finite() { v.clamp(lo, hi) } else { d }
        };
        self.marquee_speed = if self.marquee_speed == 0.0 {
            0.0
        } else {
            fit(self.marquee_speed, MARQUEE_SPEED, d.marquee_speed)
        };
        self.marquee_pause = fit(self.marquee_pause, MARQUEE_PAUSE, d.marquee_pause);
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
            marquee_speed: 30.0,
            marquee_pause: 2.0,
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

/// Pasta dos dados ao lado do executável: a de antes de [`home`], e a da cópia
/// portátil.
pub const DATA_DIR: &str = "data";
/// Nome da pasta até a versão 1.0.0; renomeada para [`DATA_DIR`] ao abrir.
pub const OLD_DATA_DIR: &str = "dados";

/// Caminho padrão: `config.toml` na pasta dos dados do usuário ([`home`]).
pub fn default_path() -> PathBuf {
    home::dir().join("config.toml")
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

/// A imagem `name` da pasta das imagens em base64, para ir dentro de um
/// arquivo; `None` se não existe ou é grande demais.
/// Os arquivos das imagens de um desenho.
fn design_files(d: &Design) -> impl Iterator<Item = &str> {
    std::iter::once(&d.picture)
        .chain(&d.pictures)
        .map(|p| p.file.as_str())
}

/// Os arquivos das imagens de um widget: a do desenho, as outras dele e as
/// da linha recolhida.
fn widget_files(w: &mut WidgetConfig) -> Vec<&mut String> {
    let d = &mut w.design;
    std::iter::once(&mut d.picture.file)
        .chain(d.pictures.iter_mut().map(|p| &mut p.file))
        .chain(w.island.pictures.iter_mut().map(|p| &mut p.file))
        .collect()
}

fn picture_text(name: &str) -> Option<String> {
    let name = Path::new(name).file_name()?;
    let path = pictures_dir().join(name);
    let small = std::fs::metadata(&path)
        .is_ok_and(|m| m.is_file() && m.len() <= portable::PICTURE_MAX as u64);
    let bytes = small.then(|| std::fs::read(&path).ok()).flatten()?;
    Some(portable::base64::encode(&bytes))
}

/// Guarda a imagem que veio num arquivo (base64) e devolve o nome dela; o
/// que não é imagem é ignorado.
fn keep_picture(name: &str, data: &toml::Value) -> Option<String> {
    let bytes = portable::base64::decode(data.as_str()?)?;
    if bytes.len() > portable::PICTURE_MAX || !portable::is_image(&bytes) {
        return None;
    }
    let ext = Path::new(name).extension().and_then(|e| e.to_str());
    save_picture(&bytes, ext.unwrap_or_default()).ok()
}

/// Copia a imagem escolhida para a pasta de imagens e devolve o nome dado a
/// ela (o conteúdo decide o nome: a mesma imagem não é copiada duas vezes).
pub fn import_picture(source: &Path) -> std::io::Result<String> {
    let bytes = std::fs::read(source)?;
    let ext = source
        .extension()
        .and_then(|e| e.to_str())
        .unwrap_or_default();
    save_picture(&bytes, ext)
}

/// Guarda os bytes de uma imagem na pasta das imagens, com o nome tirado do
/// conteúdo (a mesma imagem não se repete) e a extensão `ext`; devolve o nome.
pub fn save_picture(bytes: &[u8], ext: &str) -> std::io::Result<String> {
    // FNV-1a: só para dar nome, sem pretensão criptográfica.
    let mut hash: u64 = 0xcbf2_9ce4_8422_2325;
    for b in bytes {
        hash ^= *b as u64;
        hash = hash.wrapping_mul(0x100_0000_01b3);
    }
    let ext = Some(ext.to_lowercase())
        .filter(|e| !e.is_empty() && e.len() <= 5 && e.chars().all(|c| c.is_ascii_alphanumeric()))
        .unwrap_or_else(|| "img".into());
    let name = format!("{hash:016x}.{ext}");
    let dir = pictures_dir();
    std::fs::create_dir_all(&dir)?;
    let target = dir.join(&name);
    if !target.exists() {
        std::fs::write(&target, bytes)?;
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

/// Quantos cabem, conforme o lugar (widgets, ilhas ou janelas para o OBS).
fn limit_of(placement: &Placement) -> usize {
    if placement.on_island() {
        MAX_ISLANDS
    } else if placement.on_obs() {
        MAX_OBS
    } else {
        MAX_WIDGETS
    }
}

impl Config {
    /// Widgets da área de trabalho e da barra (sem as ilhas e as janelas
    /// para o OBS), que ocupam vagas.
    pub fn slots_used(&self) -> usize {
        self.widgets
            .iter()
            .filter(|w| w.placement.is_widget())
            .count()
    }

    /// As janelas para o OBS, na ordem em que foram criadas.
    pub fn obs_windows(&self) -> impl Iterator<Item = &WidgetConfig> {
        self.widgets.iter().filter(|w| w.placement.on_obs())
    }

    /// A primeira ilha, se existe.
    pub fn island(&self) -> Option<&WidgetConfig> {
        self.widgets.iter().find(|w| w.placement.on_island())
    }

    /// As ilhas, na ordem em que foram criadas.
    pub fn islands(&self) -> impl Iterator<Item = &WidgetConfig> {
        self.widgets.iter().filter(|w| w.placement.on_island())
    }

    /// `true` se a ilha `island` (a de número `id`) ficaria em cima de outra
    /// no mesmo monitor. A bolha solta não ocupa lugar fixo.
    fn island_clashes(&self, id: u32, monitor: Option<&str>, island: &Island) -> bool {
        self.islands().any(|w| {
            w.id != id && w.placement.monitor.as_deref() == monitor && w.island.clashes(island)
        })
    }

    /// Primeira vaga livre para a ilha `island`, de número `id`, no monitor:
    /// a borda e o deslocamento. Com `edge`, só nessa borda.
    pub fn free_island_spot(
        &self,
        id: u32,
        monitor: Option<&str>,
        island: &Island,
        edge: Option<&str>,
    ) -> Option<(&'static str, f32)> {
        island
            .lanes()
            .filter(|(p, _)| edge.is_none_or(|e| e == *p))
            .find(|lane| {
                let mut moved = island.clone();
                moved.place(*lane);
                !self.island_clashes(id, monitor, &moved)
            })
    }

    /// Se a ilha `id` caiu em cima de outra (trocou de monitor ou de jeito,
    /// ou veio de um arquivo), ela vai para a primeira vaga livre.
    pub fn settle_island(&mut self, id: u32) {
        let Some(i) = self.widgets.iter().position(|w| w.id == id) else {
            return;
        };
        let w = &self.widgets[i];
        if !w.placement.on_island() || w.island.bubble_free() {
            return;
        }
        let monitor = w.placement.monitor.as_deref();
        let off_edge = w.island.needs_edge() && Island::on_side(&w.island.position);
        if (off_edge || self.island_clashes(id, monitor, &w.island))
            && let Some(spot) = self.free_island_spot(id, monitor, &w.island, None)
        {
            self.widgets[i].island.place(spot);
        }
    }

    /// Duas ilhas nunca ficam no mesmo lugar: a que chegou depois vai para
    /// a próxima vaga livre.
    pub fn spread_islands(&mut self) {
        for i in 0..self.widgets.len() {
            let w = &self.widgets[i];
            if !w.placement.on_island() || w.island.bubble_free() {
                continue;
            }
            let monitor = w.placement.monitor.as_deref();
            let taken = self.widgets[..i].iter().any(|o| {
                o.placement.on_island()
                    && o.placement.monitor.as_deref() == monitor
                    && o.island.clashes(&w.island)
            });
            if taken && let Some(spot) = self.free_island_spot(w.id, monitor, &w.island, None) {
                self.widgets[i].island.place(spot);
            }
        }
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
        // Ilhas, janelas para o OBS e widgets, até o limite de cada um.
        let (mut widgets, mut islands, mut obs) = (0, 0, 0);
        config.widgets.retain(|w| {
            let n = if w.placement.on_island() {
                &mut islands
            } else if w.placement.on_obs() {
                &mut obs
            } else {
                &mut widgets
            };
            *n += 1;
            *n <= limit_of(&w.placement)
        });
        config.hotkeys.sanitize();
        config.extras.sanitize();
        // Arquivos de antes das opções de letra por widget: cada um fica com
        // as gerais de então (a aparência não muda).
        let general = WidgetLyrics::from_general(&config.lyrics);
        for w in &mut config.widgets {
            if w.lyrics.is_none() {
                w.lyrics = Some(general.clone());
            }
            // A roda no volume era uma opção geral: cada um fica com ela.
            if w.placement.wheel_volume.is_none() {
                w.placement.wheel_volume = Some(config.wheel_volume);
            }
            if w.placement.volume_step.is_none() {
                w.placement.volume_step = Some(config.volume_step);
            }
            // E a velocidade das animações, que era uma só.
            let old_speed = speed(config.animation_speed);
            if w.animation_speed.is_none() && old_speed != 1.0 {
                w.animation_speed = Some(old_speed);
            }
            w.sanitize();
            portable::catalog::refresh_island(&mut w.island);
            if w.placement.on_island() {
                w.island.keep_colors(&w.appearance.custom);
            }
        }
        config.spread_islands();
        Ok(self)
    }

    /// Atualiza arquivos de versões anteriores para a atual.
    fn migrate(&mut self) {
        // Versão 1 é a primeira; migrações futuras entram aqui, uma por versão.
        self.version = VERSION;
    }

    /// Opções de letra que valem para o widget: as dele ou, se ele segue o
    /// padrão, as da página Letra (o destaque e os trechos da linha
    /// recolhida da ilha são sempre os dele).
    pub fn lyrics_of(&self, w: &WidgetConfig) -> WidgetLyrics {
        let mut l = w.lyrics();
        if l.standard {
            let g = WidgetLyrics::from_general(&self.lyrics);
            l.word_sync = g.word_sync;
            l.gaps = g.gaps;
            l.blur_neighbors = g.blur_neighbors;
            l.blur_amount = g.blur_amount;
        }
        l
    }

    /// Cópia de segurança: tudo (opções, widgets, ilhas, estilos salvos e
    /// atalhos) num arquivo só, que [`Config::parse`] lê de volta.
    pub fn backup_text(&self) -> Result<String, Error> {
        let mut table = toml::Table::try_from(self).map_err(|e| Error::Parse(e.to_string()))?;
        // Os estilos salvos guardam a ilha deles à parte.
        let saved: Vec<WidgetConfig> = self
            .styles
            .iter()
            .filter_map(|s| s.options.clone().try_into().ok())
            .collect();
        // As imagens em uso, pelo nome: em outro computador elas não existem.
        let designs = self.widgets.iter().map(|w| &w.design);
        let designs = designs.chain(self.styles.iter().map(|s| &s.design));
        let names = designs.flat_map(design_files);
        let lines = self.widgets.iter().flat_map(|w| &w.island.pictures);
        let lines = lines.chain(saved.iter().flat_map(|w| &w.island.pictures));
        let names =
            names
                .chain(lines.map(|p| p.file.as_str()))
                .chain([self.extras.water.picture.as_str()]);
        let pictures: toml::Table = names
            .filter_map(|n| Some((n.to_string(), picture_text(n)?.into())))
            .collect();
        if !pictures.is_empty() {
            table.insert("pictures".into(), pictures.into());
        }
        toml::to_string_pretty(&table).map_err(|e| Error::Parse(e.to_string()))
    }

    /// Lê uma cópia de segurança ([`Config::backup_text`]) e devolve as
    /// imagens dela à pasta das imagens.
    pub fn restore(text: &str) -> Result<Self, Error> {
        let config = Self::parse(text)?;
        let table: toml::Table = text
            .parse()
            .map_err(|e: toml::de::Error| Error::Parse(e.to_string()))?;
        if let Some(toml::Value::Table(pictures)) = table.get("pictures") {
            for (name, data) in pictures {
                keep_picture(name, data);
            }
        }
        Ok(config)
    }

    /// Grava o geral e as partes, cada um de forma atômica (ver [`layout`]).
    pub fn save(&self, path: &Path) -> Result<(), Error> {
        layout::save(self, path)
    }

    /// Um widget inteiro num arquivo (fonte, lugar, estilo, letra e
    /// comportamento), que [`Config::read_widget`] lê de volta.
    pub fn widget_text(w: &WidgetConfig) -> Result<String, Error> {
        let mut w = w.clone();
        // Ausentes, estes valeriam o padrão de quem importa.
        portable::Options::of(&w).apply(&mut w);
        let mut table = toml::Table::try_from(&w).map_err(|e| Error::Parse(e.to_string()))?;
        // A imagem do desenho vai junto: em outro computador ela não existe.
        if let Some(data) = picture_text(&w.design.picture.file) {
            table.insert("picture_data".into(), data.into());
        }
        // E as outras, pelo nome.
        let more: toml::Table = widget_files(&mut w)
            .into_iter()
            .skip(1)
            .filter_map(|n| Some((n.clone(), picture_text(n)?.into())))
            .collect();
        if !more.is_empty() {
            table.insert("pictures".into(), more.into());
        }
        toml::to_string_pretty(&table).map_err(|e| Error::Parse(e.to_string()))
    }

    /// Lê um widget gravado por [`Config::widget_text`], dentro dos limites;
    /// o id fica para [`Config::add`] escolher.
    pub fn read_widget(text: &str) -> Result<WidgetConfig, Error> {
        let table: toml::Table = text
            .parse()
            .map_err(|e: toml::de::Error| Error::Parse(e.to_string()))?;
        let data = table.get("picture_data").cloned();
        let more = table.get("pictures").cloned();
        let mut w: WidgetConfig = table
            .try_into()
            .map_err(|e: toml::de::Error| Error::Parse(e.to_string()))?;
        w.id = 0;
        w.sanitize();
        if let Some(name) = data.and_then(|d| keep_picture(&w.design.picture.file, &d)) {
            w.design.picture.file = name;
        }
        if let Some(toml::Value::Table(more)) = more {
            for file in widget_files(&mut w).into_iter().skip(1) {
                if let Some(name) = more.get(file.as_str()).and_then(|d| keep_picture(file, d)) {
                    *file = name;
                }
            }
        }
        Ok(w)
    }

    /// Acrescenta um widget, respeitando o limite de vagas.
    pub fn add(&mut self, mut widget: WidgetConfig) -> Result<u32, Error> {
        let island = widget.placement.on_island();
        let same = self
            .widgets
            .iter()
            .filter(|w| {
                w.placement.on_island() == island
                    && w.placement.on_obs() == widget.placement.on_obs()
            })
            .count();
        if same >= limit_of(&widget.placement) {
            return Err(Error::LimitReached);
        }
        // Uma ilha nova vai para um lugar livre da tela.
        if island && !widget.island.bubble_free() {
            let monitor = widget.placement.monitor.clone();
            let monitor = monitor.as_deref();
            match self.free_island_spot(u32::MAX, monitor, &widget.island, None) {
                Some(spot) if self.island_clashes(u32::MAX, monitor, &widget.island) => {
                    widget.island.place(spot);
                }
                None => return Err(Error::LimitReached),
                _ => {}
            }
        }
        widget.id = self.widgets.iter().map(|w| w.id).max().unwrap_or(0) + 1;
        if widget.lyrics.is_none() {
            // Novos seguem o padrão da página Letra.
            widget.lyrics = Some(WidgetLyrics {
                standard: true,
                ..WidgetLyrics::from_general(&self.lyrics)
            });
        }
        let id = widget.id;
        self.widgets.push(widget);
        Ok(id)
    }
}

#[cfg(test)]
mod keeps_all;

#[cfg(test)]
mod tests {
    /// Um estilo pronto já aplicado recebe as cores corrigidas; uma ilha
    /// personalizada fica como está.
    #[test]
    fn estilo_aplicado_recebe_as_cores_do_catalogo() {
        let read = |style: &str| {
            let text = format!(
                "version = 1\n[[widget]]\nid = 1\n[widget.placement]\nsurface = \"island\"\n\
                 [widget.island]\nstyle = \"{style}\"\ncolor = \"cover\"\nspectrum_color = \"text\"\n"
            );
            let c = Config::parse(&text).unwrap();
            let i = &c.widgets[0].island;
            (i.color.clone(), i.spectrum_color.clone())
        };
        assert_eq!(read("catalog:imatcha"), ("style".into(), "style".into()));
        assert_eq!(read(""), ("cover".into(), "text".into()));
    }

    #[test]
    fn trechos_sem_canto_novos_ficam() {
        for mode in super::LYRICS_GAPS {
            let mut l = super::WidgetLyrics {
                gaps: mode.into(),
                line_gaps: mode.into(),
                ..Default::default()
            };
            l.sanitize();
            assert_eq!((l.gaps.as_str(), l.line_gaps.as_str()), (mode, mode));
        }
    }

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
    fn widget_novo_segue_o_padrao_da_letra() {
        let mut c = Config::default();
        c.lyrics.gaps = "dim".into();
        let id = c.add(WidgetConfig::new(0, "Um", "Spotify.exe")).unwrap();
        let w = c.widgets.iter().find(|w| w.id == id).unwrap().clone();
        assert!(w.lyrics().standard);
        assert_eq!(c.lyrics_of(&w).gaps, "dim");
        // Mudando o padrão, ele acompanha.
        c.lyrics.gaps = "hide".into();
        assert_eq!(c.lyrics_of(&w).gaps, "hide");
        // Com opções próprias, fica com as dele.
        let mut own = w.clone();
        own.lyrics_mut().standard = false;
        own.lyrics_mut().gaps = "off".into();
        assert_eq!(c.lyrics_of(&own).gaps, "off");
        // Gravado e lido de novo, continua seguindo.
        let back = Config::parse(&c.backup_text().unwrap()).unwrap();
        assert!(back.widgets[0].lyrics().standard);
    }

    #[test]
    fn widget_exportado_volta_igual() {
        let mut w = WidgetConfig::new(7, "Meu", "Spotify.exe");
        w.placement.surface = "taskbar".into();
        w.placement.volume_step = Some(9.0);
        w.appearance.marquee_speed = 0.0;
        let back = Config::read_widget(&Config::widget_text(&w).unwrap()).unwrap();
        assert_eq!(back.id, 0);
        assert_eq!(back.name, "Meu");
        assert_eq!(back.placement.surface, "taskbar");
        assert_eq!(back.placement.volume_step(), 9.0);
        assert_eq!(back.appearance.marquee_speed, 0.0);
        let mut c = Config::default();
        assert!(c.add(back).is_ok());
    }

    #[test]
    fn roda_no_volume_geral_vira_de_cada_widget() {
        let mut c = Config::default();
        c.add(WidgetConfig::new(0, "Um", "Spotify.exe")).unwrap();
        c.widgets[0].placement.wheel_volume = None;
        c.widgets[0].placement.volume_step = None;
        c.wheel_volume = false;
        c.volume_step = 12.0;
        let back = Config::parse(&c.backup_text().unwrap()).unwrap();
        assert!(!back.widgets[0].placement.wheel_volume());
        assert_eq!(back.widgets[0].placement.volume_step(), 12.0);
    }

    #[test]
    fn texto_que_rola_desligado_fica_desligado() {
        let mut a = Appearance {
            marquee_speed: 0.0,
            ..Appearance::default()
        };
        a.sanitize();
        assert_eq!(a.marquee_speed, 0.0);
        a.marquee_speed = 3.0;
        a.sanitize();
        assert_eq!(a.marquee_speed, MARQUEE_SPEED.0);
    }

    #[test]
    fn copia_de_seguranca_volta_igual() {
        let mut c = Config::default();
        c.add(WidgetConfig::new(0, "Um", "Spotify.exe")).unwrap();
        let mut ilha = WidgetConfig::new(0, "Ilha", "");
        ilha.placement.surface = "island".into();
        c.add(ilha).unwrap();
        c.lyrics.offset_ms = -300;
        c.volume_step = 10.0;
        c.widgets[0].design.background.blur = false;
        c.widgets[0].design.background.shadow = 0.4;
        let back = Config::parse(&c.backup_text().unwrap()).unwrap();
        assert_eq!(back.widgets.len(), 2);
        assert_eq!(back.lyrics.offset_ms, -300);
        assert_eq!(back.volume_step, 10.0);
        assert_eq!(back.widgets[0].design.background.shadow, 0.4);
        assert!(back.widgets[1].placement.on_island());
    }

    #[test]
    fn widgets_sem_limite_e_ilhas_em_lugares_diferentes() {
        let mut c = Config::default();
        for i in 0..6 {
            c.add(WidgetConfig::new(0, &format!("w{i}"), "Spotify.exe"))
                .unwrap();
        }
        let ids: Vec<u32> = c.widgets.iter().map(|w| w.id).collect();
        assert_eq!(ids, vec![1, 2, 3, 4, 5, 6]);
        let mut island = WidgetConfig::new(0, "ilha", "");
        island.placement.surface = "island".into();
        // Uma por lugar da tela; cada nova vai para um lugar livre.
        for _ in 0..MAX_ISLANDS {
            c.add(island.clone()).unwrap();
        }
        let mut spots: Vec<String> = c
            .islands()
            .map(|w| format!("{} {}", w.island.position, w.island.slide))
            .collect();
        spots.sort();
        spots.dedup();
        assert_eq!(spots.len(), MAX_ISLANDS);
        assert!(matches!(c.add(island), Err(Error::LimitReached)));
    }

    #[test]
    fn ilhas_no_mesmo_lugar_se_separam_e_ficam_em_arquivos_proprios() {
        let mut c = Config::default();
        let mut island = WidgetConfig::new(0, "ilha", "");
        island.placement.surface = "island".into();
        let a = c.add(island.clone()).unwrap();
        let b = c.add(island).unwrap();
        // Forçada para o mesmo lugar, a segunda é que sai.
        c.widgets[1].island.position = "top".into();
        c.settle_island(b);
        assert_eq!(c.widgets[0].island.position, "top");
        assert_ne!(c.widgets[1].island.position, "top");
        let dir = std::env::temp_dir().join(format!("sonivitra-ilhas-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let path = dir.join("config.toml");
        c.save(&path).unwrap();
        assert!(dir.join("dynamic_island").join("island.toml").is_file());
        assert!(
            dir.join("dynamic_island")
                .join(format!("island-{b}.toml"))
                .is_file()
        );
        // Cantos de antes: a mesma borda, encostada na ponta; e cabem várias
        // ilhas numa borda.
        let mut i = Island {
            position: "bottom_right".into(),
            ..Island::default()
        };
        i.sanitize();
        assert_eq!((i.position.as_str(), i.slide), ("bottom", ISLAND_SLIDE.1));
        assert_eq!(i.at_sides(), (false, true));
        let top = c.widgets[0].island.clone();
        let free = |c: &Config| c.free_island_spot(u32::MAX, None, &top, Some("top"));
        assert_eq!(free(&c), Some(("top", ISLAND_SLIDE.0)));
        c.widgets[0].island.slide = 300.0;
        assert_eq!(free(&c), Some(("top", 0.0)));
        c.widgets[0].island.slide = 0.0;
        let back = Config::load(&path).unwrap();
        let ids: Vec<u32> = back.islands().map(|w| w.id).collect();
        assert_eq!(ids, vec![a, b]);
        // Removida a segunda, o arquivo dela vai embora.
        let mut c = back;
        c.widgets.retain(|w| w.id != b);
        c.save(&path).unwrap();
        assert!(
            !dir.join("dynamic_island")
                .join(format!("island-{b}.toml"))
                .exists()
        );
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn janela_do_obs_fica_a_parte() {
        let mut c = Config::default();
        let w = c.add(WidgetConfig::new(0, "a", "Spotify.exe")).unwrap();
        let mut obs = WidgetConfig::new(0, "live", "Spotify.exe");
        obs.placement.surface = "obs".into();
        obs.placement.click_through = true;
        obs.obs.scale = 99.0;
        obs.sanitize();
        assert_eq!(obs.obs.scale, OBS_SCALE.1);
        assert!(!obs.placement.click_through);
        obs.obs.scale = 1.5;
        let id = c.add(obs.clone()).unwrap();
        // Não conta como widget e não ocupa vaga dele.
        assert_eq!(c.slots_used(), 1);
        assert_eq!(c.obs_windows().count(), 1);
        let dir = std::env::temp_dir().join(format!("sonivitra-obs-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let path = dir.join("config.toml");
        c.save(&path).unwrap();
        let file = dir.join("obs").join(format!("obs-{id}.toml"));
        assert!(file.is_file());
        assert!(
            dir.join("widgets")
                .join(format!("widget-{w}.toml"))
                .is_file()
        );
        assert!(
            !dir.join("widgets")
                .join(format!("widget-{id}.toml"))
                .exists()
        );
        assert_eq!(Config::load(&path).unwrap(), c);
        // Também vai na cópia de segurança.
        assert_eq!(Config::parse(&c.backup_text().unwrap()).unwrap(), c);
        // Removida, o arquivo dela some.
        c.widgets.retain(|w| !w.placement.on_obs());
        c.save(&path).unwrap();
        assert!(!file.exists());
        let _ = std::fs::remove_dir_all(&dir);
        for _ in 0..MAX_OBS {
            c.add(obs.clone()).unwrap();
        }
        assert!(matches!(c.add(obs), Err(Error::LimitReached)));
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
            options: Default::default(),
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
