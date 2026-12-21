// Sonivitra · v1 · Ilha Papel de Parede
// A ilha inteira na cor predominante do papel de parede, recolhida e aberta: fundo, letra, espectro e botões.
// Retângulos em DIP [x, y, largura, altura]. Uma constante por linha.
pub const SONIVITRA: u32 = 1;
pub const KIND: &str = "island";
pub const NAME: &str = "Ilha Papel de Parede";
pub const SIZE: [f32; 2] = [420.0, 164.0];
pub const FONT: &str = "";

// Tema e controles
pub const UI_THEME: &str = "dark";
pub const UI_COLORS: &str = "wallpaper";
pub const UI_BAR_ORDER: &str = "low-high";
pub const UI_CONTROLS: &str = "inline";

// Cores em #RRGGBB. Uma string vazia usa a paleta.
pub const COLOR_BACKGROUND: &str = "";
pub const COLOR_TEXT: &str = "";
pub const COLOR_TITLE: &str = "";
pub const COLOR_ARTIST: &str = "";
pub const COLOR_LYRICS: &str = "";
pub const COLOR_HIGHLIGHT: &str = "";
pub const COLOR_SPECTRUM: &str = "";
pub const COLOR_BUTTONS: &str = "";

// Fundo
pub const BG_OPACITY: f32 = 0.96;
pub const BG_RADIUS: f32 = 28.0;
pub const BG_BLUR: bool = true;
pub const BG_SHAPE: &str = "rounded";

// Capa
pub const COVER_VISIBLE: bool = true;
pub const COVER_RECT: [f32; 4] = [20.0, 20.0, 124.0, 124.0];
pub const COVER_SHAPE: &str = "rounded";
pub const COVER_RADIUS: f32 = 20.0;
pub const COVER_GLOW: bool = true;
pub const COVER_SPIN: bool = false;
pub const COVER_RING: bool = false;

// Título
pub const TITLE_VISIBLE: bool = true;
pub const TITLE_RECT: [f32; 4] = [164.0, 18.0, 236.0, 24.0];
pub const TITLE_SIZE: f32 = 17.5;
pub const TITLE_ALIGN: &str = "left";
pub const TITLE_BOLD: bool = true;

// Artista
pub const ARTIST_VISIBLE: bool = true;
pub const ARTIST_RECT: [f32; 4] = [164.0, 42.0, 236.0, 18.0];
pub const ARTIST_SIZE: f32 = 12.5;
pub const ARTIST_ALIGN: &str = "left";
pub const ARTIST_BOLD: bool = false;

// Letra
pub const LYRICS_VISIBLE: bool = true;
pub const LYRICS_RECT: [f32; 4] = [164.0, 62.0, 236.0, 26.0];
pub const LYRICS_SIZE: f32 = 15.5;
pub const LYRICS_ALIGN: &str = "left";
pub const LYRICS_BOLD: bool = true;
pub const LYRICS_SINGLE: bool = true;

// Espectro
pub const SPECTRUM_VISIBLE: bool = true;
pub const SPECTRUM_RECT: [f32; 4] = [292.0, 118.0, 108.0, 26.0];
pub const SPECTRUM_STYLE: &str = "bars";
pub const SPECTRUM_BANDS: u32 = 18;
pub const SPECTRUM_GAP: f32 = 2.5;
pub const SPECTRUM_PEAKS: bool = false;
pub const SPECTRUM_SENSITIVITY: f32 = 1.0;

// Progresso
pub const PROGRESS_VISIBLE: bool = true;
pub const PROGRESS_RECT: [f32; 4] = [164.0, 90.0, 236.0, 26.0];
pub const PROGRESS_STYLE: &str = "line";
pub const PROGRESS_KNOB: bool = true;
pub const PROGRESS_TIMES: bool = true;

// Botões
pub const BUTTONS_STYLE: &str = "fluent";
pub const BUTTONS_SIZE: f32 = 100.0;
pub const PREVIOUS_VISIBLE: bool = true;
pub const PREVIOUS_RECT: [f32; 4] = [160.0, 115.0, 34.0, 34.0];
pub const PLAY_VISIBLE: bool = true;
pub const PLAY_RECT: [f32; 4] = [198.0, 114.0, 36.0, 36.0];
pub const NEXT_VISIBLE: bool = true;
pub const NEXT_RECT: [f32; 4] = [238.0, 115.0, 34.0, 34.0];

// Ilha recolhida
pub const ISLAND_MODE: &str = "line";
pub const ISLAND_ANIM: &str = "spring";
pub const ISLAND_POSITION: &str = "top";
pub const ISLAND_SCALE: f32 = 1.0;
pub const ISLAND_WIDTH: f32 = 1.22;
pub const ISLAND_ROUNDNESS: f32 = 1.0;
pub const ISLAND_COLOR: &str = "wallpaper";
pub const ISLAND_COLLAPSED_OPACITY: f32 = 1.0;

// Linha e notch
pub const ISLAND_COVER: bool = true;
pub const ISLAND_SPECTRUM: bool = true;
pub const ISLAND_SPECTRUM_BARS: u32 = 6;
pub const ISLAND_SPECTRUM_STYLE: &str = "pill";
pub const ISLAND_SPECTRUM_COLOR: &str = "auto";
pub const ISLAND_LINE_TEXT: bool = true;
pub const ISLAND_LINE_CENTER: bool = true;
pub const ISLAND_TEXT_COLOR: &str = "";
pub const ISLAND_HIGHLIGHT_COLOR: &str = "";
pub const ISLAND_SPIN: bool = false;

// Bolha
pub const ISLAND_BUBBLE_SIZE: f32 = 64.0;
pub const ISLAND_BUBBLE_RING: bool = false;
pub const ISLAND_BUBBLE_DOCK: &str = "free";
pub const ISLAND_BUBBLE_OPEN: &str = "center";

// Abertura e repouso em segundos
pub const ISLAND_OPEN: &str = "hover";
pub const ISLAND_OPEN_DELAY: f32 = 0.2;
pub const ISLAND_CLOSE_DELAY: f32 = 0.5;
pub const ISLAND_TRACK_SECONDS: f32 = 3.0;
pub const ISLAND_IDLE: &str = "shrink";
pub const ISLAND_IDLE_SECONDS: f32 = 8.0;
