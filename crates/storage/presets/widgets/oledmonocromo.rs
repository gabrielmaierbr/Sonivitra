// Sonivitra · v2 · OLED Monocromo Puro
// Preto absoluto #000000 com branco puro #FFFFFF e contraste editorial extremo — zero distrações em telas OLED.
// Retângulos em DIP [x, y, largura, altura]. Uma constante por linha.
pub const SONIVITRA: u32 = 2;
pub const KIND: &str = "widget";
pub const NAME: &str = "OLED Monocromo Puro";
pub const SIZE: [f32; 2] = [428.0, 140.0];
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
pub const COLOR_ARTIST: &str = "#9A9A9A";
pub const COLOR_LYRICS: &str = "#FFFFFF";
pub const COLOR_HIGHLIGHT: &str = "#FFFFFF";
pub const COLOR_SPECTRUM: &str = "#FFFFFF";
pub const COLOR_BUTTONS: &str = "#FFFFFF";

// Fundo
pub const BG_OPACITY: f32 = 1.0;
pub const BG_RADIUS: f32 = 18.0;
pub const BG_BLUR: bool = false;
pub const BG_SHAPE: &str = "rounded";
pub const BG_BORDER_WIDTH: f32 = 1.0;
pub const BG_BORDER_COLOR: &str = "#FFFFFF";
pub const BG_BORDER_OPACITY: f32 = 0.16;

// Capa
pub const COVER_VISIBLE: bool = true;
pub const COVER_RECT: [f32; 4] = [14.0, 14.0, 112.0, 112.0];
pub const COVER_SHAPE: &str = "rounded";
pub const COVER_RADIUS: f32 = 12.0;
pub const COVER_GLOW: bool = false;
pub const COVER_SPIN: bool = false;
pub const COVER_RING: bool = false;

// Título
pub const TITLE_VISIBLE: bool = true;
pub const TITLE_RECT: [f32; 4] = [142.0, 14.0, 146.0, 24.0];
pub const TITLE_SIZE: f32 = 17.5;
pub const TITLE_ALIGN: &str = "left";
pub const TITLE_BOLD: bool = true;

// Artista
pub const ARTIST_VISIBLE: bool = true;
pub const ARTIST_RECT: [f32; 4] = [142.0, 38.0, 146.0, 18.0];
pub const ARTIST_SIZE: f32 = 12.5;
pub const ARTIST_ALIGN: &str = "left";
pub const ARTIST_BOLD: bool = false;

// Letra
pub const LYRICS_VISIBLE: bool = true;
pub const LYRICS_RECT: [f32; 4] = [142.0, 62.0, 272.0, 32.0];
pub const LYRICS_SIZE: f32 = 17.5;
pub const LYRICS_ALIGN: &str = "left";
pub const LYRICS_BOLD: bool = true;
pub const LYRICS_SINGLE: bool = true;

// Espectro
pub const SPECTRUM_VISIBLE: bool = false;
pub const SPECTRUM_RECT: [f32; 4] = [142.0, 62.0, 272.0, 32.0];
pub const SPECTRUM_STYLE: &str = "bars";
pub const SPECTRUM_BANDS: u32 = 32;
pub const SPECTRUM_GAP: f32 = 2.0;
pub const SPECTRUM_PEAKS: bool = false;
pub const SPECTRUM_SENSITIVITY: f32 = 1.0;

// Progresso
pub const PROGRESS_VISIBLE: bool = true;
pub const PROGRESS_RECT: [f32; 4] = [142.0, 100.0, 272.0, 26.0];
pub const PROGRESS_STYLE: &str = "line";
pub const PROGRESS_KNOB: bool = true;
pub const PROGRESS_TIMES: bool = true;

// Botões
pub const BUTTONS_STYLE: &str = "fluent";
pub const BUTTONS_SIZE: f32 = 100.0;
pub const PREVIOUS_VISIBLE: bool = true;
pub const PREVIOUS_RECT: [f32; 4] = [296.0, 14.0, 38.0, 38.0];
pub const PLAY_VISIBLE: bool = true;
pub const PLAY_RECT: [f32; 4] = [336.0, 14.0, 38.0, 38.0];
pub const NEXT_VISIBLE: bool = true;
pub const NEXT_RECT: [f32; 4] = [376.0, 14.0, 38.0, 38.0];

// Efeitos: estilo, cores A e B e período em segundos
pub const FX_BUTTONS: &str = "fluent11_buttons";
pub const FX_BUTTONS_A: &str = "#FFFFFF";
pub const FX_BUTTONS_B: &str = "#B8B8B8";
pub const FX_BUTTONS_PERIOD: f32 = 4.0;
pub const FX_PROGRESS: &str = "fluent11_progress";
pub const FX_PROGRESS_A: &str = "#FFFFFF";
pub const FX_PROGRESS_B: &str = "#B8B8B8";
pub const FX_PROGRESS_PERIOD: f32 = 4.0;
pub const FX_LYRICS: &str = "fluent11_lyrics";
pub const FX_LYRICS_A: &str = "#FFFFFF";
pub const FX_LYRICS_B: &str = "#CFCFCF";
pub const FX_LYRICS_PERIOD: f32 = 4.0;
