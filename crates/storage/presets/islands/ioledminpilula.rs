// Sonivitra · v1 · Ilha OLED Minimal Pílula
// Ilha OLED ultra-simples em preto puro #000000: pílula discreta sem espectro nem neon, abre num cartão limpo com controles na capa.
// Retângulos em DIP [x, y, largura, altura]. Uma constante por linha.
pub const SONIVITRA: u32 = 1;
pub const KIND: &str = "island";
pub const NAME: &str = "Ilha OLED Minimal Pílula";
pub const SIZE: [f32; 2] = [424.0, 130.0];
pub const FONT: &str = "";

// Tema e controles
pub const UI_THEME: &str = "dark";
pub const UI_COLORS: &str = "brand";
pub const UI_BAR_ORDER: &str = "low-high";
pub const UI_CONTROLS: &str = "cover";

// Cores em #RRGGBB. Uma string vazia usa a paleta.
pub const COLOR_BACKGROUND: &str = "#000000";
pub const COLOR_TEXT: &str = "#FFFFFF";
pub const COLOR_TITLE: &str = "";
pub const COLOR_ARTIST: &str = "#8E8E93";
pub const COLOR_LYRICS: &str = "#F2F2F7";
pub const COLOR_HIGHLIGHT: &str = "#FFFFFF";
pub const COLOR_ROMAN: &str = "#98989D";
pub const COLOR_SPECTRUM: &str = "#FFFFFF";
pub const COLOR_BUTTONS: &str = "#FFFFFF";

// Fundo
pub const BG_OPACITY: f32 = 1.0;
pub const BG_RADIUS: f32 = 20.0;
pub const BG_BLUR: bool = false;
pub const BG_SHAPE: &str = "rounded";
pub const BG_BORDER_WIDTH: f32 = 1.0;
pub const BG_BORDER_COLOR: &str = "#FFFFFF";
pub const BG_BORDER_OPACITY: f32 = 0.14;

// Capa
pub const COVER_VISIBLE: bool = true;
pub const COVER_RECT: [f32; 4] = [14.0, 14.0, 102.0, 102.0];
pub const COVER_SHAPE: &str = "rounded";
pub const COVER_RADIUS: f32 = 14.0;
pub const COVER_GLOW: bool = false;
pub const COVER_SPIN: bool = false;
pub const COVER_RING: bool = false;

// Título
pub const TITLE_VISIBLE: bool = true;
pub const TITLE_RECT: [f32; 4] = [130.0, 16.0, 280.0, 24.0];
pub const TITLE_SIZE: f32 = 17.5;
pub const TITLE_ALIGN: &str = "left";
pub const TITLE_BOLD: bool = true;

// Artista
pub const ARTIST_VISIBLE: bool = true;
pub const ARTIST_RECT: [f32; 4] = [130.0, 42.0, 280.0, 18.0];
pub const ARTIST_SIZE: f32 = 12.5;
pub const ARTIST_ALIGN: &str = "left";
pub const ARTIST_BOLD: bool = false;

// Letra
pub const LYRICS_VISIBLE: bool = true;
pub const LYRICS_RECT: [f32; 4] = [130.0, 64.0, 280.0, 22.0];
pub const LYRICS_SIZE: f32 = 14.5;
pub const LYRICS_ALIGN: &str = "left";
pub const LYRICS_BOLD: bool = true;
pub const LYRICS_SINGLE: bool = true;

// Espectro
pub const SPECTRUM_VISIBLE: bool = false;
pub const SPECTRUM_RECT: [f32; 4] = [130.0, 64.0, 280.0, 22.0];
pub const SPECTRUM_STYLE: &str = "bars";
pub const SPECTRUM_BANDS: u32 = 32;
pub const SPECTRUM_GAP: f32 = 2.0;
pub const SPECTRUM_PEAKS: bool = false;
pub const SPECTRUM_SENSITIVITY: f32 = 1.0;

// Progresso
pub const PROGRESS_VISIBLE: bool = true;
pub const PROGRESS_RECT: [f32; 4] = [130.0, 92.0, 280.0, 24.0];
pub const PROGRESS_STYLE: &str = "line";
pub const PROGRESS_KNOB: bool = false;
pub const PROGRESS_TIMES: bool = true;

// Botões
pub const BUTTONS_STYLE: &str = "minimal";
pub const BUTTONS_SIZE: f32 = 100.0;
pub const PREVIOUS_VISIBLE: bool = true;
pub const PREVIOUS_RECT: [f32; 4] = [18.0, 47.5, 30.0, 35.0];
pub const PLAY_VISIBLE: bool = true;
pub const PLAY_RECT: [f32; 4] = [50.0, 47.5, 30.0, 35.0];
pub const NEXT_VISIBLE: bool = true;
pub const NEXT_RECT: [f32; 4] = [82.0, 47.5, 30.0, 35.0];

// Ilha recolhida
pub const ISLAND_MODE: &str = "line";
pub const ISLAND_ANIM: &str = "spring";
pub const ISLAND_POSITION: &str = "top";
pub const ISLAND_SCALE: f32 = 1.0;
pub const ISLAND_WIDTH: f32 = 1.45;
pub const ISLAND_HEIGHT: f32 = 34.0;
pub const ISLAND_ROUNDNESS: f32 = 1.0;
pub const ISLAND_COLOR: &str = "black";
pub const ISLAND_COLLAPSED_OPACITY: f32 = 1.0;

// Linha e notch
pub const ISLAND_COVER: bool = true;
pub const ISLAND_SPECTRUM: bool = false;
pub const ISLAND_SPECTRUM_BARS: u32 = 5;
pub const ISLAND_SPECTRUM_STYLE: &str = "pill";
pub const ISLAND_SPECTRUM_COLOR: &str = "style";
pub const ISLAND_LINE_TEXT: bool = true;
pub const ISLAND_LINE_CENTER: bool = true;
pub const ISLAND_LINE_MIDDLE: bool = true;
pub const ISLAND_TEXT_COLOR: &str = "#FFFFFF";
pub const ISLAND_HIGHLIGHT_COLOR: &str = "#D1D5DB";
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
