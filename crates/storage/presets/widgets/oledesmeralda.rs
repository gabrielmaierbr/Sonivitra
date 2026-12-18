// Sonivitra · v2 · OLED Esmeralda Matrix
// OLED Matrix técnico (#000000 + verde fósforo #00FF87 + Consolas): 44 bandas em blocos com picos, teclas e pista.
// Retângulos em DIP [x, y, largura, altura]. Uma constante por linha.
pub const SONIVITRA: u32 = 2;
pub const KIND: &str = "widget";
pub const NAME: &str = "OLED Esmeralda Matrix";
pub const SIZE: [f32; 2] = [454.0, 154.0];
pub const FONT: &str = "Consolas";

// Tema e controles
pub const UI_THEME: &str = "dark";
pub const UI_COLORS: &str = "brand";
pub const UI_BAR_ORDER: &str = "low-high";
pub const UI_CONTROLS: &str = "inline";

// Cores em #RRGGBB. Uma string vazia usa a paleta.
pub const COLOR_BACKGROUND: &str = "#000000";
pub const COLOR_TEXT: &str = "#00FF87";
pub const COLOR_TITLE: &str = "";
pub const COLOR_ARTIST: &str = "#7CE8B8";
pub const COLOR_LYRICS: &str = "#FFFFFF";
pub const COLOR_HIGHLIGHT: &str = "#00FF87";
pub const COLOR_SPECTRUM: &str = "#00FF87";
pub const COLOR_BUTTONS: &str = "#00FF87";

// Fundo
pub const BG_OPACITY: f32 = 1.0;
pub const BG_RADIUS: f32 = 8.0;
pub const BG_BLUR: bool = false;
pub const BG_SHAPE: &str = "rounded";
pub const BG_BORDER_WIDTH: f32 = 1.0;
pub const BG_BORDER_COLOR: &str = "#00FF87";
pub const BG_BORDER_OPACITY: f32 = 0.22;

// Capa
pub const COVER_VISIBLE: bool = true;
pub const COVER_RECT: [f32; 4] = [14.0, 14.0, 56.0, 56.0];
pub const COVER_SHAPE: &str = "square";
pub const COVER_RADIUS: f32 = 0.0;
pub const COVER_GLOW: bool = false;
pub const COVER_SPIN: bool = false;
pub const COVER_RING: bool = false;

// Título
pub const TITLE_VISIBLE: bool = true;
pub const TITLE_RECT: [f32; 4] = [82.0, 14.0, 208.0, 22.0];
pub const TITLE_SIZE: f32 = 16.5;
pub const TITLE_ALIGN: &str = "left";
pub const TITLE_BOLD: bool = true;

// Artista
pub const ARTIST_VISIBLE: bool = true;
pub const ARTIST_RECT: [f32; 4] = [82.0, 38.0, 208.0, 18.0];
pub const ARTIST_SIZE: f32 = 12.0;
pub const ARTIST_ALIGN: &str = "left";
pub const ARTIST_BOLD: bool = false;

// Letra
pub const LYRICS_VISIBLE: bool = false;
pub const LYRICS_RECT: [f32; 4] = [14.0, 78.0, 426.0, 36.0];
pub const LYRICS_SIZE: f32 = 17.5;
pub const LYRICS_ALIGN: &str = "left";
pub const LYRICS_BOLD: bool = true;
pub const LYRICS_SINGLE: bool = true;

// Espectro
pub const SPECTRUM_VISIBLE: bool = true;
pub const SPECTRUM_RECT: [f32; 4] = [14.0, 78.0, 426.0, 42.0];
pub const SPECTRUM_STYLE: &str = "led_matrix";
pub const SPECTRUM_BANDS: u32 = 44;
pub const SPECTRUM_GAP: f32 = 2.0;
pub const SPECTRUM_PEAKS: bool = true;
pub const SPECTRUM_SENSITIVITY: f32 = 1.0;

// Progresso
pub const PROGRESS_VISIBLE: bool = true;
pub const PROGRESS_RECT: [f32; 4] = [14.0, 126.0, 426.0, 16.0];
pub const PROGRESS_STYLE: &str = "segments";
pub const PROGRESS_KNOB: bool = false;
pub const PROGRESS_TIMES: bool = false;

// Botões
pub const BUTTONS_STYLE: &str = "terminal";
pub const BUTTONS_SIZE: f32 = 100.0;
pub const PREVIOUS_VISIBLE: bool = true;
pub const PREVIOUS_RECT: [f32; 4] = [302.0, 16.0, 44.0, 38.0];
pub const PLAY_VISIBLE: bool = true;
pub const PLAY_RECT: [f32; 4] = [348.0, 16.0, 46.0, 38.0];
pub const NEXT_VISIBLE: bool = true;
pub const NEXT_RECT: [f32; 4] = [396.0, 16.0, 44.0, 38.0];

// Efeitos: estilo, cores A e B e período em segundos
pub const FX_BUTTONS: &str = "keys";
pub const FX_BUTTONS_A: &str = "#00FF87";
pub const FX_BUTTONS_B: &str = "#00E5FF";
pub const FX_BUTTONS_PERIOD: f32 = 4.0;
pub const FX_PROGRESS: &str = "runway";
pub const FX_PROGRESS_A: &str = "#00FF87";
pub const FX_PROGRESS_B: &str = "#00E5FF";
pub const FX_PROGRESS_PERIOD: f32 = 4.0;
