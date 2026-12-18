// Sonivitra · v2 · Fluent Onda e Base
// Fluent com botões centralizados na base, espectro em onda (wave) largo e capa circular girando.
// Retângulos em DIP [x, y, largura, altura]. Uma constante por linha.
pub const SONIVITRA: u32 = 2;
pub const KIND: &str = "widget";
pub const NAME: &str = "Fluent Onda e Base";
pub const SIZE: [f32; 2] = [404.0, 174.0];
pub const FONT: &str = "";

// Tema e controles
pub const UI_THEME: &str = "dark";
pub const UI_COLORS: &str = "brand";
pub const UI_BAR_ORDER: &str = "low-high";
pub const UI_CONTROLS: &str = "inline";

// Cores em #RRGGBB. Uma string vazia usa a paleta.
pub const COLOR_BACKGROUND: &str = "#1F242E";
pub const COLOR_TEXT: &str = "#FFFFFF";
pub const COLOR_TITLE: &str = "";
pub const COLOR_ARTIST: &str = "#B8C2D1";
pub const COLOR_LYRICS: &str = "#F3F2FF";
pub const COLOR_HIGHLIGHT: &str = "#70CCFF";
pub const COLOR_SPECTRUM: &str = "#60CDFF";
pub const COLOR_BUTTONS: &str = "#70CCFF";

// Fundo
pub const BG_OPACITY: f32 = 0.88;
pub const BG_RADIUS: f32 = 18.0;
pub const BG_BLUR: bool = true;
pub const BG_SHAPE: &str = "rounded";

// Capa
pub const COVER_VISIBLE: bool = true;
pub const COVER_RECT: [f32; 4] = [16.0, 16.0, 82.0, 82.0];
pub const COVER_SHAPE: &str = "circle";
pub const COVER_RADIUS: f32 = 12.0;
pub const COVER_GLOW: bool = true;
pub const COVER_SPIN: bool = true;
pub const COVER_RING: bool = false;

// Título
pub const TITLE_VISIBLE: bool = true;
pub const TITLE_RECT: [f32; 4] = [112.0, 18.0, 276.0, 24.0];
pub const TITLE_SIZE: f32 = 17.5;
pub const TITLE_ALIGN: &str = "left";
pub const TITLE_BOLD: bool = true;

// Artista
pub const ARTIST_VISIBLE: bool = true;
pub const ARTIST_RECT: [f32; 4] = [112.0, 42.0, 276.0, 18.0];
pub const ARTIST_SIZE: f32 = 12.5;
pub const ARTIST_ALIGN: &str = "left";
pub const ARTIST_BOLD: bool = false;

// Letra
pub const LYRICS_VISIBLE: bool = false;
pub const LYRICS_RECT: [f32; 4] = [134.0, 62.0, 270.0, 34.0];
pub const LYRICS_SIZE: f32 = 17.5;
pub const LYRICS_ALIGN: &str = "left";
pub const LYRICS_BOLD: bool = true;
pub const LYRICS_SINGLE: bool = true;

// Espectro
pub const SPECTRUM_VISIBLE: bool = true;
pub const SPECTRUM_RECT: [f32; 4] = [112.0, 66.0, 276.0, 32.0];
pub const SPECTRUM_STYLE: &str = "wave";
pub const SPECTRUM_BANDS: u32 = 36;
pub const SPECTRUM_GAP: f32 = 2.0;
pub const SPECTRUM_PEAKS: bool = false;
pub const SPECTRUM_SENSITIVITY: f32 = 1.0;

// Progresso
pub const PROGRESS_VISIBLE: bool = true;
pub const PROGRESS_RECT: [f32; 4] = [16.0, 108.0, 372.0, 14.0];
pub const PROGRESS_STYLE: &str = "gradient";
pub const PROGRESS_KNOB: bool = false;
pub const PROGRESS_TIMES: bool = false;

// Botões
pub const BUTTONS_STYLE: &str = "glass";
pub const BUTTONS_SIZE: f32 = 100.0;
pub const PREVIOUS_VISIBLE: bool = true;
pub const PREVIOUS_RECT: [f32; 4] = [130.0, 128.0, 44.0, 34.0];
pub const PLAY_VISIBLE: bool = true;
pub const PLAY_RECT: [f32; 4] = [180.0, 126.0, 44.0, 36.0];
pub const NEXT_VISIBLE: bool = true;
pub const NEXT_RECT: [f32; 4] = [230.0, 128.0, 44.0, 34.0];

// Efeitos: estilo, cores A e B e período em segundos
pub const FX_BUTTONS: &str = "frost";
pub const FX_BUTTONS_A: &str = "#70CCFF";
pub const FX_BUTTONS_B: &str = "#5776DB";
pub const FX_BUTTONS_PERIOD: f32 = 4.0;
pub const FX_PROGRESS: &str = "fluent11_progress";
pub const FX_PROGRESS_A: &str = "#70CCFF";
pub const FX_PROGRESS_B: &str = "#5776DB";
pub const FX_PROGRESS_PERIOD: f32 = 4.0;
