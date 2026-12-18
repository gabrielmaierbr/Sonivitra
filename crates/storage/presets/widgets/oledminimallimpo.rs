// Sonivitra · v1 · OLED Minimal Limpo
// OLED minimalista absoluto (#000000 puro, zero efeitos neon, v1 leve): capa limpa, tipografia branca nítida, barra fina e controles mínimos.
// Retângulos em DIP [x, y, largura, altura]. Uma constante por linha.
pub const SONIVITRA: u32 = 1;
pub const KIND: &str = "widget";
pub const NAME: &str = "OLED Minimal Limpo";
pub const SIZE: [f32; 2] = [420.0, 126.0];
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
pub const COLOR_ARTIST: &str = "#8E8E93";
pub const COLOR_LYRICS: &str = "#E5E5EA";
pub const COLOR_HIGHLIGHT: &str = "#FFFFFF";
pub const COLOR_ROMAN: &str = "#8E8E93";
pub const COLOR_SPECTRUM: &str = "#FFFFFF";
pub const COLOR_BUTTONS: &str = "#FFFFFF";

// Fundo
pub const BG_OPACITY: f32 = 1.0;
pub const BG_RADIUS: f32 = 16.0;
pub const BG_BLUR: bool = false;
pub const BG_SHAPE: &str = "rounded";
pub const BG_BORDER_WIDTH: f32 = 1.0;
pub const BG_BORDER_COLOR: &str = "#FFFFFF";
pub const BG_BORDER_OPACITY: f32 = 0.14;

// Capa
pub const COVER_VISIBLE: bool = true;
pub const COVER_RECT: [f32; 4] = [14.0, 14.0, 98.0, 98.0];
pub const COVER_SHAPE: &str = "rounded";
pub const COVER_RADIUS: f32 = 10.0;
pub const COVER_GLOW: bool = false;
pub const COVER_SPIN: bool = false;
pub const COVER_RING: bool = false;

// Título
pub const TITLE_VISIBLE: bool = true;
pub const TITLE_RECT: [f32; 4] = [126.0, 18.0, 152.0, 24.0];
pub const TITLE_SIZE: f32 = 17.0;
pub const TITLE_ALIGN: &str = "left";
pub const TITLE_BOLD: bool = true;

// Artista
pub const ARTIST_VISIBLE: bool = true;
pub const ARTIST_RECT: [f32; 4] = [126.0, 44.0, 152.0, 18.0];
pub const ARTIST_SIZE: f32 = 12.5;
pub const ARTIST_ALIGN: &str = "left";
pub const ARTIST_BOLD: bool = false;

// Letra
pub const LYRICS_VISIBLE: bool = false;
pub const LYRICS_RECT: [f32; 4] = [126.0, 68.0, 280.0, 20.0];
pub const LYRICS_SIZE: f32 = 14.5;
pub const LYRICS_ALIGN: &str = "left";
pub const LYRICS_BOLD: bool = true;
pub const LYRICS_SINGLE: bool = true;

// Espectro
pub const SPECTRUM_VISIBLE: bool = false;
pub const SPECTRUM_RECT: [f32; 4] = [126.0, 68.0, 280.0, 20.0];
pub const SPECTRUM_STYLE: &str = "bars";
pub const SPECTRUM_BANDS: u32 = 32;
pub const SPECTRUM_GAP: f32 = 2.0;
pub const SPECTRUM_PEAKS: bool = false;
pub const SPECTRUM_SENSITIVITY: f32 = 1.0;

// Progresso
pub const PROGRESS_VISIBLE: bool = true;
pub const PROGRESS_RECT: [f32; 4] = [126.0, 84.0, 280.0, 26.0];
pub const PROGRESS_STYLE: &str = "line";
pub const PROGRESS_KNOB: bool = false;
pub const PROGRESS_TIMES: bool = true;

// Botões
pub const BUTTONS_STYLE: &str = "minimal";
pub const BUTTONS_SIZE: f32 = 100.0;
pub const PREVIOUS_VISIBLE: bool = true;
pub const PREVIOUS_RECT: [f32; 4] = [286.0, 18.0, 38.0, 38.0];
pub const PLAY_VISIBLE: bool = true;
pub const PLAY_RECT: [f32; 4] = [326.0, 18.0, 38.0, 38.0];
pub const NEXT_VISIBLE: bool = true;
pub const NEXT_RECT: [f32; 4] = [366.0, 18.0, 38.0, 38.0];
