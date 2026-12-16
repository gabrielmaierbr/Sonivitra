// Sonivitra Studio · v1
// Retângulos em DIP [x, y, largura, altura]. Uma constante por linha.
pub const SONIVITRA: u32 = 1;
pub const KIND: &str = "island";
pub const NAME: &str = "Pulso";
pub const SIZE: [f32; 2] = [392.0, 154.0];
pub const FONT: &str = "Consolas";

// Tema e controles
pub const UI_THEME: &str = "dark";
pub const UI_COLORS: &str = "brand";
pub const UI_BAR_ORDER: &str = "low-high";
pub const UI_CONTROLS: &str = "inline";

// Cores em #RRGGBB. Uma string vazia usa a paleta.
pub const COLOR_BACKGROUND: &str = "#0D1918";
pub const COLOR_TEXT: &str = "#E4FFEB";
pub const COLOR_TITLE: &str = "";
pub const COLOR_ARTIST: &str = "#9FBEAD";
pub const COLOR_LYRICS: &str = "";
pub const COLOR_HIGHLIGHT: &str = "";
pub const COLOR_SPECTRUM: &str = "#9CFB71";
pub const COLOR_BUTTONS: &str = "#C3FF90";

// Fundo
pub const BG_OPACITY: f32 = 0.97;
pub const BG_RADIUS: f32 = 16.0;
pub const BG_BLUR: bool = false;
pub const BG_SHAPE: &str = "rounded";

// Capa
pub const COVER_VISIBLE: bool = true;
pub const COVER_RECT: [f32; 4] = [18.0, 15.0, 48.0, 48.0];
pub const COVER_SHAPE: &str = "rounded";
pub const COVER_RADIUS: f32 = 6.0;
pub const COVER_GLOW: bool = false;
pub const COVER_SPIN: bool = false;
pub const COVER_RING: bool = false;

// Título
pub const TITLE_VISIBLE: bool = true;
pub const TITLE_RECT: [f32; 4] = [79.0, 16.0, 168.0, 23.0];
pub const TITLE_SIZE: f32 = 18.0;
pub const TITLE_ALIGN: &str = "left";
pub const TITLE_BOLD: bool = true;

// Artista
pub const ARTIST_VISIBLE: bool = true;
pub const ARTIST_RECT: [f32; 4] = [79.0, 40.0, 168.0, 19.0];
pub const ARTIST_SIZE: f32 = 12.0;
pub const ARTIST_ALIGN: &str = "left";
pub const ARTIST_BOLD: bool = false;

// Letra
pub const LYRICS_VISIBLE: bool = false;
pub const LYRICS_RECT: [f32; 4] = [12.0, 68.0, 336.0, 56.0];
pub const LYRICS_SIZE: f32 = 15.0;
pub const LYRICS_ALIGN: &str = "left";
pub const LYRICS_BOLD: bool = true;
pub const LYRICS_SINGLE: bool = false;

// Espectro
pub const SPECTRUM_VISIBLE: bool = true;
pub const SPECTRUM_RECT: [f32; 4] = [19.0, 73.0, 354.0, 49.0];
pub const SPECTRUM_STYLE: &str = "blocks";
pub const SPECTRUM_BANDS: u32 = 47;
pub const SPECTRUM_GAP: f32 = 2.0;
pub const SPECTRUM_PEAKS: bool = false;
pub const SPECTRUM_SENSITIVITY: f32 = 1.08;

// Progresso
pub const PROGRESS_VISIBLE: bool = true;
pub const PROGRESS_RECT: [f32; 4] = [19.0, 130.0, 354.0, 8.0];
pub const PROGRESS_STYLE: &str = "segments";
pub const PROGRESS_KNOB: bool = false;
pub const PROGRESS_TIMES: bool = false;

// Botões
pub const BUTTONS_STYLE: &str = "terminal";
pub const BUTTONS_SIZE: f32 = 100.0;
pub const PREVIOUS_VISIBLE: bool = true;
pub const PREVIOUS_RECT: [f32; 4] = [252.0, 21.0, 36.0, 36.0];
pub const PLAY_VISIBLE: bool = true;
pub const PLAY_RECT: [f32; 4] = [294.0, 20.0, 38.0, 38.0];
pub const NEXT_VISIBLE: bool = true;
pub const NEXT_RECT: [f32; 4] = [338.0, 21.0, 36.0, 36.0];

// Ilha recolhida
pub const ISLAND_MODE: &str = "notch";
pub const ISLAND_ANIM: &str = "curtain";
pub const ISLAND_POSITION: &str = "top";
pub const ISLAND_SCALE: f32 = 1.0;
pub const ISLAND_WIDTH: f32 = 1.22;
pub const ISLAND_ROUNDNESS: f32 = 0.67;
pub const ISLAND_COLOR: &str = "black";
pub const ISLAND_COLLAPSED_OPACITY: f32 = 1.0;

// Linha e notch
pub const ISLAND_COVER: bool = false;
pub const ISLAND_SPECTRUM: bool = true;
pub const ISLAND_SPECTRUM_BARS: u32 = 9;
pub const ISLAND_SPECTRUM_STYLE: &str = "blocks";
pub const ISLAND_SPECTRUM_COLOR: &str = "text";
pub const ISLAND_LINE_TEXT: bool = true;
pub const ISLAND_LINE_CENTER: bool = false;
pub const ISLAND_TEXT_COLOR: &str = "#C6FF80";
pub const ISLAND_HIGHLIGHT_COLOR: &str = "#FFFFFF";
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
