// Sonivitra Studio · v1
// Retângulos em DIP [x, y, largura, altura]. Uma constante por linha.
pub const SONIVITRA: u32 = 1;
pub const KIND: &str = "island";
pub const NAME: &str = "Órbita";
pub const SIZE: [f32; 2] = [232.0, 318.0];
pub const FONT: &str = "";

// Tema e controles
pub const UI_THEME: &str = "dark";
pub const UI_COLORS: &str = "brand";
pub const UI_BAR_ORDER: &str = "low-high";
pub const UI_CONTROLS: &str = "inline";

// Cores em #RRGGBB. Uma string vazia usa a paleta.
pub const COLOR_BACKGROUND: &str = "#171329";
pub const COLOR_TEXT: &str = "#FCF9FF";
pub const COLOR_TITLE: &str = "";
pub const COLOR_ARTIST: &str = "#C3B7D8";
pub const COLOR_LYRICS: &str = "";
pub const COLOR_HIGHLIGHT: &str = "";
pub const COLOR_SPECTRUM: &str = "#C59AFF";
pub const COLOR_BUTTONS: &str = "#E4CDFF";

// Fundo
pub const BG_OPACITY: f32 = 0.97;
pub const BG_RADIUS: f32 = 34.0;
pub const BG_BLUR: bool = false;
pub const BG_SHAPE: &str = "rounded";

// Capa
pub const COVER_VISIBLE: bool = true;
pub const COVER_RECT: [f32; 4] = [47.0, 36.0, 138.0, 138.0];
pub const COVER_SHAPE: &str = "circle";
pub const COVER_RADIUS: f32 = 8.0;
pub const COVER_GLOW: bool = false;
pub const COVER_SPIN: bool = true;
pub const COVER_RING: bool = true;

// Título
pub const TITLE_VISIBLE: bool = true;
pub const TITLE_RECT: [f32; 4] = [15.0, 198.0, 202.0, 28.0];
pub const TITLE_SIZE: f32 = 21.0;
pub const TITLE_ALIGN: &str = "center";
pub const TITLE_BOLD: bool = true;

// Artista
pub const ARTIST_VISIBLE: bool = true;
pub const ARTIST_RECT: [f32; 4] = [15.0, 225.0, 202.0, 19.0];
pub const ARTIST_SIZE: f32 = 13.0;
pub const ARTIST_ALIGN: &str = "center";
pub const ARTIST_BOLD: bool = false;

// Letra
pub const LYRICS_VISIBLE: bool = false;
pub const LYRICS_RECT: [f32; 4] = [0.0, 68.0, 232.0, 56.0];
pub const LYRICS_SIZE: f32 = 15.0;
pub const LYRICS_ALIGN: &str = "left";
pub const LYRICS_BOLD: bool = true;
pub const LYRICS_SINGLE: bool = false;

// Espectro
pub const SPECTRUM_VISIBLE: bool = false;
pub const SPECTRUM_RECT: [f32; 4] = [28.0, 135.0, 176.0, 42.0];
pub const SPECTRUM_STYLE: &str = "bars";
pub const SPECTRUM_BANDS: u32 = 32;
pub const SPECTRUM_GAP: f32 = 2.0;
pub const SPECTRUM_PEAKS: bool = false;
pub const SPECTRUM_SENSITIVITY: f32 = 1.15;

// Progresso
pub const PROGRESS_VISIBLE: bool = true;
pub const PROGRESS_RECT: [f32; 4] = [28.0, 252.0, 176.0, 8.0];
pub const PROGRESS_STYLE: &str = "gradient";
pub const PROGRESS_KNOB: bool = false;
pub const PROGRESS_TIMES: bool = false;

// Botões
pub const BUTTONS_STYLE: &str = "fluent";
pub const BUTTONS_SIZE: f32 = 100.0;
pub const PREVIOUS_VISIBLE: bool = true;
pub const PREVIOUS_RECT: [f32; 4] = [49.0, 268.0, 34.0, 34.0];
pub const PLAY_VISIBLE: bool = true;
pub const PLAY_RECT: [f32; 4] = [97.0, 266.0, 38.0, 38.0];
pub const NEXT_VISIBLE: bool = true;
pub const NEXT_RECT: [f32; 4] = [149.0, 268.0, 34.0, 34.0];

// Ilha recolhida
pub const ISLAND_MODE: &str = "bubble";
pub const ISLAND_ANIM: &str = "spring";
pub const ISLAND_POSITION: &str = "top";
pub const ISLAND_SCALE: f32 = 1.0;
pub const ISLAND_WIDTH: f32 = 1.0;
pub const ISLAND_ROUNDNESS: f32 = 1.0;
pub const ISLAND_COLOR: &str = "cover";
pub const ISLAND_COLLAPSED_OPACITY: f32 = 1.0;

// Linha e notch
pub const ISLAND_COVER: bool = true;
pub const ISLAND_SPECTRUM: bool = true;
pub const ISLAND_SPECTRUM_BARS: u32 = 5;
pub const ISLAND_SPECTRUM_STYLE: &str = "pill";
pub const ISLAND_SPECTRUM_COLOR: &str = "text";
pub const ISLAND_LINE_TEXT: bool = true;
pub const ISLAND_LINE_CENTER: bool = true;
pub const ISLAND_TEXT_COLOR: &str = "";
pub const ISLAND_HIGHLIGHT_COLOR: &str = "";
pub const ISLAND_SPIN: bool = true;

// Bolha
pub const ISLAND_BUBBLE_SIZE: f32 = 76.0;
pub const ISLAND_BUBBLE_RING: bool = true;
pub const ISLAND_BUBBLE_DOCK: &str = "island";
pub const ISLAND_BUBBLE_OPEN: &str = "center";

// Abertura e repouso em segundos
pub const ISLAND_OPEN: &str = "hover";
pub const ISLAND_OPEN_DELAY: f32 = 0.2;
pub const ISLAND_CLOSE_DELAY: f32 = 0.5;
pub const ISLAND_TRACK_SECONDS: f32 = 3.0;
pub const ISLAND_IDLE: &str = "shrink";
pub const ISLAND_IDLE_SECONDS: f32 = 8.0;
