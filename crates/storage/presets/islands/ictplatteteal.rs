// Sonivitra · v2 · Bolha Latte Teal
// Bolha clara Latte em Teal #179299 + Safira #209FB5 com disco giratório, anel e abertura Mola Amortecida.
// Retângulos em DIP [x, y, largura, altura]. Uma constante por linha.
pub const SONIVITRA: u32 = 2;
pub const KIND: &str = "island";
pub const NAME: &str = "Bolha Latte Teal";
pub const SIZE: [f32; 2] = [258.0, 338.0];
pub const FONT: &str = "";

// Tema e controles
pub const UI_THEME: &str = "light";
pub const UI_COLORS: &str = "brand";
pub const UI_BAR_ORDER: &str = "low-high";
pub const UI_CONTROLS: &str = "inline";

// Cores em #RRGGBB. Uma string vazia usa a paleta.
pub const COLOR_BACKGROUND: &str = "#E6E9EF";
pub const COLOR_TEXT: &str = "#4C4F69";
pub const COLOR_TITLE: &str = "";
pub const COLOR_ARTIST: &str = "#6C6F85";
pub const COLOR_LYRICS: &str = "#4C4F69";
pub const COLOR_HIGHLIGHT: &str = "#179299";
pub const COLOR_SPECTRUM: &str = "#209FB5";
pub const COLOR_BUTTONS: &str = "#179299";

// Fundo
pub const BG_OPACITY: f32 = 0.97;
pub const BG_RADIUS: f32 = 30.0;
pub const BG_BLUR: bool = false;
pub const BG_SHAPE: &str = "rounded";

// Capa
pub const COVER_VISIBLE: bool = true;
pub const COVER_RECT: [f32; 4] = [55.0, 24.0, 148.0, 148.0];
pub const COVER_SHAPE: &str = "circle";
pub const COVER_RADIUS: f32 = 12.0;
pub const COVER_GLOW: bool = false;
pub const COVER_SPIN: bool = true;
pub const COVER_RING: bool = true;

// Título
pub const TITLE_VISIBLE: bool = true;
pub const TITLE_RECT: [f32; 4] = [18.0, 190.0, 222.0, 26.0];
pub const TITLE_SIZE: f32 = 18.5;
pub const TITLE_ALIGN: &str = "center";
pub const TITLE_BOLD: bool = true;

// Artista
pub const ARTIST_VISIBLE: bool = true;
pub const ARTIST_RECT: [f32; 4] = [18.0, 216.0, 222.0, 18.0];
pub const ARTIST_SIZE: f32 = 13.0;
pub const ARTIST_ALIGN: &str = "center";
pub const ARTIST_BOLD: bool = false;

// Letra
pub const LYRICS_VISIBLE: bool = false;
pub const LYRICS_RECT: [f32; 4] = [20.0, 242.0, 218.0, 20.0];
pub const LYRICS_SIZE: f32 = 17.5;
pub const LYRICS_ALIGN: &str = "left";
pub const LYRICS_BOLD: bool = true;
pub const LYRICS_SINGLE: bool = true;

// Espectro
pub const SPECTRUM_VISIBLE: bool = false;
pub const SPECTRUM_RECT: [f32; 4] = [20.0, 242.0, 218.0, 20.0];
pub const SPECTRUM_STYLE: &str = "bars";
pub const SPECTRUM_BANDS: u32 = 32;
pub const SPECTRUM_GAP: f32 = 2.0;
pub const SPECTRUM_PEAKS: bool = false;
pub const SPECTRUM_SENSITIVITY: f32 = 1.0;

// Progresso
pub const PROGRESS_VISIBLE: bool = true;
pub const PROGRESS_RECT: [f32; 4] = [24.0, 244.0, 210.0, 26.0];
pub const PROGRESS_STYLE: &str = "line";
pub const PROGRESS_KNOB: bool = true;
pub const PROGRESS_TIMES: bool = true;

// Botões
pub const BUTTONS_STYLE: &str = "glass";
pub const BUTTONS_SIZE: f32 = 100.0;
pub const PREVIOUS_VISIBLE: bool = true;
pub const PREVIOUS_RECT: [f32; 4] = [50.0, 278.0, 44.0, 42.0];
pub const PLAY_VISIBLE: bool = true;
pub const PLAY_RECT: [f32; 4] = [107.0, 276.0, 44.0, 44.0];
pub const NEXT_VISIBLE: bool = true;
pub const NEXT_RECT: [f32; 4] = [164.0, 278.0, 44.0, 42.0];

// Ilha recolhida
pub const ISLAND_MODE: &str = "bubble";
pub const ISLAND_ANIM: &str = "pop";
pub const ISLAND_POSITION: &str = "top_right";
pub const ISLAND_SCALE: f32 = 1.0;
pub const ISLAND_WIDTH: f32 = 1.0;
pub const ISLAND_ROUNDNESS: f32 = 1.0;
pub const ISLAND_COLOR: &str = "style";
pub const ISLAND_COLLAPSED_OPACITY: f32 = 0.96;

// Linha e notch
pub const ISLAND_COVER: bool = true;
pub const ISLAND_SPECTRUM: bool = false;
pub const ISLAND_SPECTRUM_BARS: u32 = 6;
pub const ISLAND_SPECTRUM_STYLE: &str = "pill";
pub const ISLAND_SPECTRUM_COLOR: &str = "style";
pub const ISLAND_LINE_TEXT: bool = true;
pub const ISLAND_LINE_CENTER: bool = true;
pub const ISLAND_TEXT_COLOR: &str = "#4C4F69";
pub const ISLAND_HIGHLIGHT_COLOR: &str = "#179299";
pub const ISLAND_SPIN: bool = true;

// Bolha
pub const ISLAND_BUBBLE_SIZE: f32 = 66.0;
pub const ISLAND_BUBBLE_RING: bool = true;
pub const ISLAND_BUBBLE_DOCK: &str = "free";
pub const ISLAND_BUBBLE_OPEN: &str = "center";

// Abertura e repouso em segundos
pub const ISLAND_OPEN: &str = "hover";
pub const ISLAND_OPEN_DELAY: f32 = 0.2;
pub const ISLAND_CLOSE_DELAY: f32 = 0.5;
pub const ISLAND_TRACK_SECONDS: f32 = 3.0;
pub const ISLAND_IDLE: &str = "shrink";
pub const ISLAND_IDLE_SECONDS: f32 = 8.0;

// Efeitos: estilo, cores A e B e período em segundos
pub const FX_BUTTONS: &str = "ctp_latte_buttons";
pub const FX_BUTTONS_A: &str = "#179299";
pub const FX_BUTTONS_B: &str = "#209FB5";
pub const FX_BUTTONS_PERIOD: f32 = 4.0;
pub const FX_PROGRESS: &str = "ctp_latte_progress";
pub const FX_PROGRESS_A: &str = "#179299";
pub const FX_PROGRESS_B: &str = "#209FB5";
pub const FX_PROGRESS_PERIOD: f32 = 4.0;
pub const FX_COVER: &str = "ctp_latte_cover";
pub const FX_COVER_A: &str = "#179299";
pub const FX_COVER_B: &str = "#04A5E5";
pub const FX_COVER_PERIOD: f32 = 4.0;
pub const FX_MOTION: &str = "ctp_latte_motion";
pub const FX_MOTION_A: &str = "#179299";
pub const FX_MOTION_B: &str = "#209FB5";
pub const FX_MOTION_PERIOD: f32 = 4.0;
