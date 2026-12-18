// Sonivitra · v2 · Fluent Vertical
// Cartão vertical Fluent com capa ampla, letra sincronizada e controles centralizados.
// Retângulos em DIP [x, y, largura, altura]. Uma constante por linha.
pub const SONIVITRA: u32 = 2;
pub const KIND: &str = "widget";
pub const NAME: &str = "Fluent Vertical";
pub const SIZE: [f32; 2] = [256.0, 356.0];
pub const FONT: &str = "";

// Tema e controles
pub const UI_THEME: &str = "dark";
pub const UI_COLORS: &str = "brand";
pub const UI_BAR_ORDER: &str = "low-high";
pub const UI_CONTROLS: &str = "inline";

// Cores em #RRGGBB. Uma string vazia usa a paleta.
pub const COLOR_BACKGROUND: &str = "#1E222B";
pub const COLOR_TEXT: &str = "#F9FBFF";
pub const COLOR_TITLE: &str = "";
pub const COLOR_ARTIST: &str = "#B3BDCC";
pub const COLOR_LYRICS: &str = "#EEF5FF";
pub const COLOR_HIGHLIGHT: &str = "#60CDFF";
pub const COLOR_SPECTRUM: &str = "#60CDFF";
pub const COLOR_BUTTONS: &str = "#60CDFF";

// Fundo
pub const BG_OPACITY: f32 = 0.9;
pub const BG_RADIUS: f32 = 20.0;
pub const BG_BLUR: bool = true;
pub const BG_SHAPE: &str = "rounded";

// Capa
pub const COVER_VISIBLE: bool = true;
pub const COVER_RECT: [f32; 4] = [28.0, 20.0, 200.0, 180.0];
pub const COVER_SHAPE: &str = "rounded";
pub const COVER_RADIUS: f32 = 14.0;
pub const COVER_GLOW: bool = false;
pub const COVER_SPIN: bool = false;
pub const COVER_RING: bool = false;

// Título
pub const TITLE_VISIBLE: bool = true;
pub const TITLE_RECT: [f32; 4] = [20.0, 210.0, 216.0, 24.0];
pub const TITLE_SIZE: f32 = 18.0;
pub const TITLE_ALIGN: &str = "center";
pub const TITLE_BOLD: bool = true;

// Artista
pub const ARTIST_VISIBLE: bool = true;
pub const ARTIST_RECT: [f32; 4] = [20.0, 234.0, 216.0, 18.0];
pub const ARTIST_SIZE: f32 = 13.0;
pub const ARTIST_ALIGN: &str = "center";
pub const ARTIST_BOLD: bool = false;

// Letra
pub const LYRICS_VISIBLE: bool = true;
pub const LYRICS_RECT: [f32; 4] = [18.0, 256.0, 220.0, 26.0];
pub const LYRICS_SIZE: f32 = 15.0;
pub const LYRICS_ALIGN: &str = "center";
pub const LYRICS_BOLD: bool = true;
pub const LYRICS_SINGLE: bool = true;

// Espectro
pub const SPECTRUM_VISIBLE: bool = false;
pub const SPECTRUM_RECT: [f32; 4] = [16.0, 62.0, 240.0, 34.0];
pub const SPECTRUM_STYLE: &str = "bars";
pub const SPECTRUM_BANDS: u32 = 32;
pub const SPECTRUM_GAP: f32 = 2.0;
pub const SPECTRUM_PEAKS: bool = false;
pub const SPECTRUM_SENSITIVITY: f32 = 1.0;

// Progresso
pub const PROGRESS_VISIBLE: bool = true;
pub const PROGRESS_RECT: [f32; 4] = [24.0, 286.0, 208.0, 16.0];
pub const PROGRESS_STYLE: &str = "line";
pub const PROGRESS_KNOB: bool = false;
pub const PROGRESS_TIMES: bool = false;

// Botões
pub const BUTTONS_STYLE: &str = "fluent";
pub const BUTTONS_SIZE: f32 = 100.0;
pub const PREVIOUS_VISIBLE: bool = true;
pub const PREVIOUS_RECT: [f32; 4] = [54.0, 306.0, 42.0, 40.0];
pub const PLAY_VISIBLE: bool = true;
pub const PLAY_RECT: [f32; 4] = [107.0, 304.0, 42.0, 42.0];
pub const NEXT_VISIBLE: bool = true;
pub const NEXT_RECT: [f32; 4] = [160.0, 306.0, 42.0, 40.0];

// Efeitos: estilo, cores A e B e período em segundos
pub const FX_BUTTONS: &str = "fluent11_buttons";
pub const FX_BUTTONS_A: &str = "#60CDFF";
pub const FX_BUTTONS_B: &str = "#4E74E6";
pub const FX_BUTTONS_PERIOD: f32 = 4.0;
pub const FX_PROGRESS: &str = "fluent11_progress";
pub const FX_PROGRESS_A: &str = "#60CDFF";
pub const FX_PROGRESS_B: &str = "#4E74E6";
pub const FX_PROGRESS_PERIOD: f32 = 4.0;
pub const FX_COVER: &str = "fluent11_cover";
pub const FX_COVER_A: &str = "#60CDFF";
pub const FX_COVER_B: &str = "#4E74E6";
pub const FX_COVER_PERIOD: f32 = 4.0;
pub const FX_LYRICS: &str = "fluent11_lyrics";
pub const FX_LYRICS_A: &str = "#60CDFF";
pub const FX_LYRICS_B: &str = "#4E74E6";
pub const FX_LYRICS_PERIOD: f32 = 4.0;
