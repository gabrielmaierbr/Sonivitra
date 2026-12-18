// Sonivitra · v2 · OLED Violeta Vertical
// Cartão vertical OLED (#000000) com ultravioleta #C77DFF e magenta #FF4DCD, capa Rosácea brilhante, Glow e Trança.
// Retângulos em DIP [x, y, largura, altura]. Uma constante por linha.
pub const SONIVITRA: u32 = 2;
pub const KIND: &str = "widget";
pub const NAME: &str = "OLED Violeta Vertical";
pub const SIZE: [f32; 2] = [262.0, 358.0];
pub const FONT: &str = "";

// Tema e controles
pub const UI_THEME: &str = "dark";
pub const UI_COLORS: &str = "brand";
pub const UI_BAR_ORDER: &str = "low-high";
pub const UI_CONTROLS: &str = "inline";

// Cores em #RRGGBB. Uma string vazia usa a paleta.
pub const COLOR_BACKGROUND: &str = "#000000";
pub const COLOR_TEXT: &str = "#FFFFFF";
pub const COLOR_TITLE: &str = "";
pub const COLOR_ARTIST: &str = "#B8A2CC";
pub const COLOR_LYRICS: &str = "#FFFFFF";
pub const COLOR_HIGHLIGHT: &str = "#C77DFF";
pub const COLOR_SPECTRUM: &str = "#FF4DCD";
pub const COLOR_BUTTONS: &str = "#C77DFF";

// Fundo
pub const BG_OPACITY: f32 = 1.0;
pub const BG_RADIUS: f32 = 24.0;
pub const BG_BLUR: bool = false;
pub const BG_SHAPE: &str = "rounded";
pub const BG_BORDER_WIDTH: f32 = 1.0;
pub const BG_BORDER_COLOR: &str = "#C77DFF";
pub const BG_BORDER_OPACITY: f32 = 0.24;

// Capa
pub const COVER_VISIBLE: bool = true;
pub const COVER_RECT: [f32; 4] = [41.0, 18.0, 180.0, 174.0];
pub const COVER_SHAPE: &str = "rounded";
pub const COVER_RADIUS: f32 = 36.0;
pub const COVER_GLOW: bool = true;
pub const COVER_SPIN: bool = false;
pub const COVER_RING: bool = false;

// Título
pub const TITLE_VISIBLE: bool = true;
pub const TITLE_RECT: [f32; 4] = [18.0, 202.0, 226.0, 24.0];
pub const TITLE_SIZE: f32 = 18.5;
pub const TITLE_ALIGN: &str = "center";
pub const TITLE_BOLD: bool = true;

// Artista
pub const ARTIST_VISIBLE: bool = true;
pub const ARTIST_RECT: [f32; 4] = [18.0, 226.0, 226.0, 18.0];
pub const ARTIST_SIZE: f32 = 13.0;
pub const ARTIST_ALIGN: &str = "center";
pub const ARTIST_BOLD: bool = false;

// Letra
pub const LYRICS_VISIBLE: bool = true;
pub const LYRICS_RECT: [f32; 4] = [16.0, 250.0, 230.0, 26.0];
pub const LYRICS_SIZE: f32 = 15.5;
pub const LYRICS_ALIGN: &str = "center";
pub const LYRICS_BOLD: bool = true;
pub const LYRICS_SINGLE: bool = true;

// Espectro
pub const SPECTRUM_VISIBLE: bool = false;
pub const SPECTRUM_RECT: [f32; 4] = [22.0, 250.0, 218.0, 24.0];
pub const SPECTRUM_STYLE: &str = "bars";
pub const SPECTRUM_BANDS: u32 = 32;
pub const SPECTRUM_GAP: f32 = 2.0;
pub const SPECTRUM_PEAKS: bool = false;
pub const SPECTRUM_SENSITIVITY: f32 = 1.0;

// Progresso
pub const PROGRESS_VISIBLE: bool = true;
pub const PROGRESS_RECT: [f32; 4] = [22.0, 282.0, 218.0, 18.0];
pub const PROGRESS_STYLE: &str = "wavy";
pub const PROGRESS_KNOB: bool = false;
pub const PROGRESS_TIMES: bool = false;

// Botões
pub const BUTTONS_STYLE: &str = "fluent";
pub const BUTTONS_SIZE: f32 = 100.0;
pub const PREVIOUS_VISIBLE: bool = true;
pub const PREVIOUS_RECT: [f32; 4] = [50.0, 306.0, 44.0, 38.0];
pub const PLAY_VISIBLE: bool = true;
pub const PLAY_RECT: [f32; 4] = [109.0, 304.0, 44.0, 40.0];
pub const NEXT_VISIBLE: bool = true;
pub const NEXT_RECT: [f32; 4] = [168.0, 306.0, 44.0, 38.0];

// Efeitos: estilo, cores A e B e período em segundos
pub const FX_BUTTONS: &str = "satellite";
pub const FX_BUTTONS_A: &str = "#C77DFF";
pub const FX_BUTTONS_B: &str = "#FF4DCD";
pub const FX_BUTTONS_PERIOD: f32 = 4.0;
pub const FX_PROGRESS: &str = "braid";
pub const FX_PROGRESS_A: &str = "#C77DFF";
pub const FX_PROGRESS_B: &str = "#00F5FF";
pub const FX_PROGRESS_PERIOD: f32 = 4.0;
pub const FX_COVER: &str = "rosette";
pub const FX_COVER_A: &str = "#C77DFF";
pub const FX_COVER_B: &str = "#FF4DCD";
pub const FX_COVER_PERIOD: f32 = 4.0;
pub const FX_LYRICS: &str = "glow";
pub const FX_LYRICS_A: &str = "#C77DFF";
pub const FX_LYRICS_B: &str = "#FF4DCD";
pub const FX_LYRICS_PERIOD: f32 = 4.0;
