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
pub use design::{Design, PartId, PresetFile};

/// Versão atual do formato do arquivo.
pub const VERSION: u32 = 1;

/// Número máximo de widgets salvos (ocultos também contam).
pub const MAX_WIDGETS: usize = 4;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Config {
    pub version: u32,
    /// Idioma da interface (`en`, `es`, `pt-BR`); ausente = o do Windows.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub language: Option<String>,
    /// Com um jogo ou vídeo em tela cheia, os widgets param de desenhar e de
    /// analisar o áudio (o player continua tocando): `monitor` (só os do
    /// monitor ocupado), `all` (todos) ou `off` (nunca).
    #[serde(default = "default_fullscreen")]
    pub fullscreen_pause: String,
    /// Ao arrastar um widget: encaixa numa grade e prende nas bordas da tela
    /// e dos outros widgets.
    #[serde(default = "yes")]
    pub snap: bool,
    /// Letras sincronizadas pela internet. Desligadas até o usuário ligar,
    /// depois de ver o que é enviado.
    #[serde(default)]
    pub lyrics: LyricsConfig,
    /// Procura de versões novas no GitHub.
    #[serde(default)]
    pub updates: UpdatesConfig,
    #[serde(default, rename = "widget")]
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
            fullscreen_pause: default_fullscreen(),
            snap: true,
            lyrics: LyricsConfig::default(),
            updates: UpdatesConfig::default(),
            widgets: Vec::new(),
            styles: Vec::new(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct LyricsConfig {
    pub enabled: bool,
    /// Fonte das letras: `auto` (todas, na ordem automática) ou só uma:
    /// `betterlyrics`, `unison`, `lrclib`.
    pub source: String,
    /// Letras em coreano ou japonês (kana): `off`, `both` (original e
    /// romanização embaixo) ou `only` (só a romanização).
    pub romanization: String,
    /// Destaque por sílaba, só com os tempos que a letra traz: `on` ou
    /// `off`.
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
            word_sync: "on".into(),
            gaps: "note".into(),
            blur_neighbors: false,
            blur_amount: 0.5,
        }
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
}

impl Default for WidgetConfig {
    fn default() -> Self {
        Self::new(0, "Widget", "Spotify.exe")
    }
}

impl WidgetConfig {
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
            romanize: true,
        }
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
}

fn beside() -> String {
    "beside".into()
}

fn center() -> String {
    "center".into()
}

/// Tamanhos de fonte aceitos na barra (fora disso, automático).
pub const BAR_FONT: (f32, f32) = (8.0, 22.0);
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

    /// Opções do texto no widget da barra.
    pub fn bar_style(&self) -> design::BarStyle {
        design::BarStyle {
            fonts: self.taskbar_fonts,
            below: self.taskbar_lyrics_place == "below",
            left: self.taskbar_lyrics_align == "left",
            info_w: self.taskbar_info_width,
            round_cover: self.taskbar_round_cover,
            spin_cover: self.taskbar_spin_cover,
        }
    }

    /// Valores desconhecidos voltam ao padrão.
    pub fn sanitize(&mut self) {
        let d = Self::default();
        if !["desktop", "taskbar"].contains(&self.surface.as_str()) {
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
    /// Cor própria de cada elemento (`#RRGGBB`); vazio segue `colors`.
    #[serde(default)]
    pub custom: ElementColors,
}

/// Cores escolhidas pelo usuário, por elemento. Vazio = automática.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct ElementColors {
    pub background: String,
    pub title: String,
    pub artist: String,
    pub lyrics: String,
    pub spectrum: String,
    pub buttons: String,
}

impl ElementColors {
    pub const KEYS: [&str; 6] = [
        "background",
        "title",
        "artist",
        "lyrics",
        "spectrum",
        "buttons",
    ];

    pub fn get(&self, key: &str) -> &str {
        match key {
            "background" => &self.background,
            "title" => &self.title,
            "artist" => &self.artist,
            "lyrics" => &self.lyrics,
            "spectrum" => &self.spectrum,
            "buttons" => &self.buttons,
            _ => "",
        }
    }

    pub fn set(&mut self, key: &str, value: String) {
        let slot = match key {
            "background" => &mut self.background,
            "title" => &mut self.title,
            "artist" => &mut self.artist,
            "lyrics" => &mut self.lyrics,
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
    /// Lê o arquivo; se não existir, devolve a configuração inicial.
    pub fn load(path: &Path) -> Result<Self, Error> {
        let text = match std::fs::read_to_string(path) {
            Ok(t) => t,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(Self::default()),
            Err(e) => return Err(e.into()),
        };
        Self::parse(&text)
    }

    pub fn parse(text: &str) -> Result<Self, Error> {
        let mut config: Config = toml::from_str(text).map_err(|e| Error::Parse(e.to_string()))?;
        if config.version > VERSION {
            return Err(Error::NewerVersion(config.version));
        }
        config.migrate();
        config.widgets.truncate(MAX_WIDGETS);
        for w in &mut config.widgets {
            w.design.sanitize();
            w.appearance.sanitize();
            w.placement.sanitize();
            w.hide_idle = idle_seconds(w.hide_idle);
        }
        Ok(config)
    }

    /// Atualiza arquivos de versões anteriores para a atual.
    fn migrate(&mut self) {
        // Versão 1 é a primeira; migrações futuras entram aqui, uma por versão.
        self.version = VERSION;
    }

    /// Grava de forma atômica (arquivo temporário + troca), criando a pasta se preciso.
    pub fn save(&self, path: &Path) -> Result<(), Error> {
        if let Some(dir) = path.parent() {
            std::fs::create_dir_all(dir)?;
        }
        let text = toml::to_string_pretty(self).map_err(|e| Error::Parse(e.to_string()))?;
        let tmp = path.with_extension("toml.tmp");
        std::fs::write(&tmp, text)?;
        std::fs::rename(&tmp, path)?;
        Ok(())
    }

    /// Acrescenta um widget, respeitando o limite de vagas.
    pub fn add(&mut self, mut widget: WidgetConfig) -> Result<u32, Error> {
        if self.widgets.len() >= MAX_WIDGETS {
            return Err(Error::LimitReached);
        }
        widget.id = self.widgets.iter().map(|w| w.id).max().unwrap_or(0) + 1;
        let id = widget.id;
        self.widgets.push(widget);
        Ok(id)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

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
    fn limite_de_quatro_widgets() {
        let mut c = Config::default();
        for i in 0..4 {
            c.add(WidgetConfig::new(0, &format!("w{i}"), "Spotify.exe"))
                .unwrap();
        }
        assert!(matches!(
            c.add(WidgetConfig::new(0, "quinto", "x")),
            Err(Error::LimitReached)
        ));
        let ids: Vec<u32> = c.widgets.iter().map(|w| w.id).collect();
        assert_eq!(ids, vec![1, 2, 3, 4]);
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
