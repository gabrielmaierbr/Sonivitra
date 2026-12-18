// Sonivitra · v1 · Notch Letras Limpo
// Notch genérico para acompanhar letras (3 linhas), cores da capa e controles que só aparecem no hover.
// Retângulos em DIP [x, y, largura, altura]. Uma constante por linha.
pub const SONIVITRA: u32 = 1;
pub const KIND: &str = "island";
pub const NAME: &str = "Notch Letras Limpo";
pub const SIZE: [f32; 2] = [460.0, 218.0];
pub const FONT: &str = "";

// Tema e controles
pub const UI_THEME: &str = "dark";
pub const UI_COLORS: &str = "cover";
pub const UI_BAR_ORDER: &str = "low-high";
pub const UI_CONTROLS: &str = "hover";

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
pub const BG_OPACITY: f32 = 0.94;
pub const BG_RADIUS: f32 = 26.0;
pub const BG_BLUR: bool = true;
pub const BG_SHAPE: &str = "rounded";

// Capa
pub const COVER_VISIBLE: bool = true;
pub const COVER_RECT: [f32; 4] = [16.0, 14.0, 52.0, 52.0];
pub const COVER_SHAPE: &str = "rounded";
pub const COVER_RADIUS: f32 = 12.0;
pub const COVER_GLOW: bool = false;
pub const COVER_SPIN: bool = false;
pub const COVER_RING: bool = false;

// Título
pub const TITLE_VISIBLE: bool = true;
pub const TITLE_RECT: [f32; 4] = [80.0, 16.0, 242.0, 24.0];
pub const TITLE_SIZE: f32 = 16.0;
pub const TITLE_ALIGN: &str = "left";
pub const TITLE_BOLD: bool = true;

// Artista
pub const ARTIST_VISIBLE: bool = true;
pub const ARTIST_RECT: [f32; 4] = [80.0, 40.0, 242.0, 18.0];
pub const ARTIST_SIZE: f32 = 12.5;
pub const ARTIST_ALIGN: &str = "left";
pub const ARTIST_BOLD: bool = false;

// Letra
pub const LYRICS_VISIBLE: bool = true;
pub const LYRICS_RECT: [f32; 4] = [16.0, 74.0, 428.0, 116.0];
pub const LYRICS_SIZE: f32 = 18.0;
pub const LYRICS_ALIGN: &str = "left";
pub const LYRICS_BOLD: bool = true;
pub const LYRICS_SINGLE: bool = false;

// Espectro
pub const SPECTRUM_VISIBLE: bool = false;
pub const SPECTRUM_RECT: [f32; 4] = [134.0, 62.0, 270.0, 34.0];
pub const SPECTRUM_STYLE: &str = "bars";
pub const SPECTRUM_BANDS: u32 = 32;
pub const SPECTRUM_GAP: f32 = 2.0;
pub const SPECTRUM_PEAKS: bool = false;
pub const SPECTRUM_SENSITIVITY: f32 = 1.0;

// Progresso
pub const PROGRESS_VISIBLE: bool = true;
pub const PROGRESS_RECT: [f32; 4] = [16.0, 198.0, 428.0, 10.0];
pub const PROGRESS_STYLE: &str = "line";
pub const PROGRESS_KNOB: bool = false;
pub const PROGRESS_TIMES: bool = false;

// Botões
pub const BUTTONS_STYLE: &str = "minimal";
pub const BUTTONS_SIZE: f32 = 100.0;
pub const PREVIOUS_VISIBLE: bool = true;
pub const PREVIOUS_RECT: [f32; 4] = [332.0, 18.0, 36.0, 38.0];
pub const PLAY_VISIBLE: bool = true;
pub const PLAY_RECT: [f32; 4] = [370.0, 18.0, 38.0, 38.0];
pub const NEXT_VISIBLE: bool = true;
pub const NEXT_RECT: [f32; 4] = [410.0, 18.0, 36.0, 38.0];

// Ilha recolhida
pub const ISLAND_MODE: &str = "notch";
pub const ISLAND_ANIM: &str = "slide";
pub const ISLAND_POSITION: &str = "top";
pub const ISLAND_SCALE: f32 = 1.0;
pub const ISLAND_WIDTH: f32 = 1.34;
pub const ISLAND_HEIGHT: f32 = 40.0;
pub const ISLAND_ROUNDNESS: f32 = 0.9;
pub const ISLAND_COLOR: &str = "black";
pub const ISLAND_COLLAPSED_OPACITY: f32 = 1.0;

// Linha e notch
pub const ISLAND_COVER: bool = true;
pub const ISLAND_SPECTRUM: bool = true;
pub const ISLAND_SPECTRUM_BARS: u32 = 5;
pub const ISLAND_SPECTRUM_STYLE: &str = "pill";
pub const ISLAND_SPECTRUM_COLOR: &str = "text";
pub const ISLAND_LINE_TEXT: bool = true;
pub const ISLAND_LINE_CENTER: bool = true;
pub const ISLAND_LINE_MIDDLE: bool = true;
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
