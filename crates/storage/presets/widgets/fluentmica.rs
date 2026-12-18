// Sonivitra · v2 · Fluent Mica Claro
// Superfície Mica clara inspirada em Porcelana, acrílico suave e azul Windows 11.
// Retângulos em DIP [x, y, largura, altura]. Uma constante por linha.
pub const SONIVITRA: u32 = 2;
pub const KIND: &str = "widget";
pub const NAME: &str = "Fluent Mica Claro";
pub const SIZE: [f32; 2] = [428.0, 136.0];
pub const FONT: &str = "";

// Tema e controles
pub const UI_THEME: &str = "light";
pub const UI_COLORS: &str = "brand";
pub const UI_BAR_ORDER: &str = "low-high";
pub const UI_CONTROLS: &str = "inline";

// Cores em #RRGGBB. Uma string vazia usa a paleta.
pub const COLOR_BACKGROUND: &str = "#F4F6FB";
pub const COLOR_TEXT: &str = "#1A1D24";
pub const COLOR_TITLE: &str = "#141821";
pub const COLOR_ARTIST: &str = "#5A6375";
pub const COLOR_LYRICS: &str = "#283142";
pub const COLOR_HIGHLIGHT: &str = "#0067C0";
pub const COLOR_SPECTRUM: &str = "#0078D4";
pub const COLOR_BUTTONS: &str = "#0067C0";

// Fundo
pub const BG_OPACITY: f32 = 0.92;
pub const BG_RADIUS: f32 = 16.0;
pub const BG_BLUR: bool = true;
pub const BG_SHAPE: &str = "rounded";

// Capa
pub const COVER_VISIBLE: bool = true;
pub const COVER_RECT: [f32; 4] = [14.0, 14.0, 108.0, 108.0];
pub const COVER_SHAPE: &str = "rounded";
pub const COVER_RADIUS: f32 = 12.0;
pub const COVER_GLOW: bool = false;
pub const COVER_SPIN: bool = false;
pub const COVER_RING: bool = false;

// Título
pub const TITLE_VISIBLE: bool = true;
pub const TITLE_RECT: [f32; 4] = [136.0, 16.0, 148.0, 24.0];
pub const TITLE_SIZE: f32 = 17.0;
pub const TITLE_ALIGN: &str = "left";
pub const TITLE_BOLD: bool = true;

// Artista
pub const ARTIST_VISIBLE: bool = true;
pub const ARTIST_RECT: [f32; 4] = [136.0, 40.0, 148.0, 18.0];
pub const ARTIST_SIZE: f32 = 12.5;
pub const ARTIST_ALIGN: &str = "left";
pub const ARTIST_BOLD: bool = false;

// Letra
pub const LYRICS_VISIBLE: bool = true;
pub const LYRICS_RECT: [f32; 4] = [136.0, 62.0, 276.0, 34.0];
pub const LYRICS_SIZE: f32 = 18.0;
pub const LYRICS_ALIGN: &str = "left";
pub const LYRICS_BOLD: bool = true;
pub const LYRICS_SINGLE: bool = true;

// Espectro
pub const SPECTRUM_VISIBLE: bool = false;
pub const SPECTRUM_RECT: [f32; 4] = [134.0, 62.0, 270.0, 34.0];
pub const SPECTRUM_STYLE: &str = "bars";
pub const SPECTRUM_BANDS: u32 = 32;
pub const SPECTRUM_GAP: f32 = 2.0;
pub const SPECTRUM_PEAKS: bool = false;
pub const SPECTRUM_SENSITIVITY: f32 = 1.0;

// Progresso
pub const PROGRESS_VISIBLE: bool = true;
pub const PROGRESS_RECT: [f32; 4] = [136.0, 102.0, 276.0, 22.0];
pub const PROGRESS_STYLE: &str = "line";
pub const PROGRESS_KNOB: bool = false;
pub const PROGRESS_TIMES: bool = false;

// Botões
pub const BUTTONS_STYLE: &str = "fluent";
pub const BUTTONS_SIZE: f32 = 100.0;
pub const PREVIOUS_VISIBLE: bool = true;
pub const PREVIOUS_RECT: [f32; 4] = [292.0, 16.0, 38.0, 38.0];
pub const PLAY_VISIBLE: bool = true;
pub const PLAY_RECT: [f32; 4] = [332.0, 16.0, 38.0, 38.0];
pub const NEXT_VISIBLE: bool = true;
pub const NEXT_RECT: [f32; 4] = [372.0, 16.0, 38.0, 38.0];

// Efeitos: estilo, cores A e B e período em segundos
pub const FX_BUTTONS: &str = "fluent11_buttons";
pub const FX_BUTTONS_A: &str = "#0078D4";
pub const FX_BUTTONS_B: &str = "#3B9EFF";
pub const FX_BUTTONS_PERIOD: f32 = 4.0;
pub const FX_PROGRESS: &str = "fluent11_progress";
pub const FX_PROGRESS_A: &str = "#0078D4";
pub const FX_PROGRESS_B: &str = "#3B9EFF";
pub const FX_PROGRESS_PERIOD: f32 = 4.0;
pub const FX_COVER: &str = "fluent11_cover";
pub const FX_COVER_A: &str = "#0078D4";
pub const FX_COVER_B: &str = "#60CDFF";
pub const FX_COVER_PERIOD: f32 = 4.0;
pub const FX_LYRICS: &str = "fluent11_lyrics";
pub const FX_LYRICS_A: &str = "#0067C0";
pub const FX_LYRICS_B: &str = "#3B9EFF";
pub const FX_LYRICS_PERIOD: f32 = 4.0;
