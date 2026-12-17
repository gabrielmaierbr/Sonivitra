// Sonivitra · v2 · Macchiato Amarelo Pílula
// Pílula compacta Macchiato (392×86) em Amarelo #EED49F e Verde #A6DA95, capa circular girando e onda suave.
// Retângulos em DIP [x, y, largura, altura]. Uma constante por linha.
pub const SONIVITRA: u32 = 2;
pub const KIND: &str = "widget";
pub const NAME: &str = "Macchiato Amarelo Pílula";
pub const SIZE: [f32; 2] = [392.0, 86.0];
pub const FONT: &str = "";

// Tema e controles
pub const UI_THEME: &str = "dark";
pub const UI_COLORS: &str = "brand";
pub const UI_BAR_ORDER: &str = "low-high";
pub const UI_CONTROLS: &str = "inline";

// Cores em #RRGGBB. Uma string vazia usa a paleta.
pub const COLOR_BACKGROUND: &str = "#24273A";
pub const COLOR_TEXT: &str = "#CAD3F5";
pub const COLOR_TITLE: &str = "";
pub const COLOR_ARTIST: &str = "#A5ADCB";
pub const COLOR_LYRICS: &str = "#CAD3F5";
pub const COLOR_HIGHLIGHT: &str = "#EED49F";
pub const COLOR_SPECTRUM: &str = "#A6DA95";
pub const COLOR_BUTTONS: &str = "#EED49F";

// Fundo
pub const BG_OPACITY: f32 = 0.94;
pub const BG_RADIUS: f32 = 43.0;
pub const BG_BLUR: bool = true;
pub const BG_SHAPE: &str = "pill";

// Capa
pub const COVER_VISIBLE: bool = true;
pub const COVER_RECT: [f32; 4] = [13.0, 13.0, 60.0, 60.0];
pub const COVER_SHAPE: &str = "circle";
pub const COVER_RADIUS: f32 = 12.0;
pub const COVER_GLOW: bool = false;
pub const COVER_SPIN: bool = true;
pub const COVER_RING: bool = false;

// Título
pub const TITLE_VISIBLE: bool = true;
pub const TITLE_RECT: [f32; 4] = [84.0, 14.0, 166.0, 22.0];
pub const TITLE_SIZE: f32 = 15.5;
pub const TITLE_ALIGN: &str = "left";
pub const TITLE_BOLD: bool = true;

// Artista
pub const ARTIST_VISIBLE: bool = true;
pub const ARTIST_RECT: [f32; 4] = [84.0, 36.0, 166.0, 17.0];
pub const ARTIST_SIZE: f32 = 12.0;
pub const ARTIST_ALIGN: &str = "left";
pub const ARTIST_BOLD: bool = false;

// Letra
pub const LYRICS_VISIBLE: bool = false;
pub const LYRICS_RECT: [f32; 4] = [84.0, 56.0, 166.0, 16.0];
pub const LYRICS_SIZE: f32 = 17.5;
pub const LYRICS_ALIGN: &str = "left";
pub const LYRICS_BOLD: bool = true;
pub const LYRICS_SINGLE: bool = true;

// Espectro
pub const SPECTRUM_VISIBLE: bool = false;
pub const SPECTRUM_RECT: [f32; 4] = [84.0, 56.0, 166.0, 16.0];
pub const SPECTRUM_STYLE: &str = "bars";
pub const SPECTRUM_BANDS: u32 = 32;
pub const SPECTRUM_GAP: f32 = 2.0;
pub const SPECTRUM_PEAKS: bool = false;
pub const SPECTRUM_SENSITIVITY: f32 = 1.0;

// Progresso
pub const PROGRESS_VISIBLE: bool = true;
pub const PROGRESS_RECT: [f32; 4] = [84.0, 58.0, 166.0, 14.0];
pub const PROGRESS_STYLE: &str = "wavy";
pub const PROGRESS_KNOB: bool = false;
pub const PROGRESS_TIMES: bool = false;

// Botões
pub const BUTTONS_STYLE: &str = "outline";
pub const BUTTONS_SIZE: f32 = 100.0;
pub const PREVIOUS_VISIBLE: bool = true;
pub const PREVIOUS_RECT: [f32; 4] = [260.0, 24.0, 36.0, 38.0];
pub const PLAY_VISIBLE: bool = true;
pub const PLAY_RECT: [f32; 4] = [298.0, 22.0, 42.0, 42.0];
pub const NEXT_VISIBLE: bool = true;
pub const NEXT_RECT: [f32; 4] = [342.0, 24.0, 36.0, 38.0];

// Efeitos: estilo, cores A e B e período em segundos
pub const FX_BUTTONS: &str = "ctp_macchiato_buttons";
pub const FX_BUTTONS_A: &str = "#EED49F";
pub const FX_BUTTONS_B: &str = "#A6DA95";
pub const FX_BUTTONS_PERIOD: f32 = 4.5;
pub const FX_PROGRESS: &str = "ctp_macchiato_progress";
pub const FX_PROGRESS_A: &str = "#EED49F";
pub const FX_PROGRESS_B: &str = "#A6DA95";
pub const FX_PROGRESS_PERIOD: f32 = 4.5;
