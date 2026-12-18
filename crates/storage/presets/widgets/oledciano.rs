// Sonivitra · v2 · OLED Ciano Laser
// Preto puro #000000 com ciano laser #00F5FF e azul elétrico #0088FF, espectro espelhado de 38 bandas e capa Gema.
// Retângulos em DIP [x, y, largura, altura]. Uma constante por linha.
pub const SONIVITRA: u32 = 2;
pub const KIND: &str = "widget";
pub const NAME: &str = "OLED Ciano Laser";
pub const SIZE: [f32; 2] = [436.0, 150.0];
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
pub const COLOR_ARTIST: &str = "#88D9E6";
pub const COLOR_LYRICS: &str = "#FFFFFF";
pub const COLOR_HIGHLIGHT: &str = "#00F5FF";
pub const COLOR_SPECTRUM: &str = "#00F5FF";
pub const COLOR_BUTTONS: &str = "#00F5FF";

// Fundo
pub const BG_OPACITY: f32 = 1.0;
pub const BG_RADIUS: f32 = 18.0;
pub const BG_BLUR: bool = false;
pub const BG_SHAPE: &str = "rounded";
pub const BG_BORDER_WIDTH: f32 = 1.0;
pub const BG_BORDER_COLOR: &str = "#00F5FF";
pub const BG_BORDER_OPACITY: f32 = 0.24;

// Capa
pub const COVER_VISIBLE: bool = true;
pub const COVER_RECT: [f32; 4] = [16.0, 19.0, 112.0, 112.0];
pub const COVER_SHAPE: &str = "rounded";
pub const COVER_RADIUS: f32 = 14.0;
pub const COVER_GLOW: bool = true;
pub const COVER_SPIN: bool = false;
pub const COVER_RING: bool = false;

// Título
pub const TITLE_VISIBLE: bool = true;
pub const TITLE_RECT: [f32; 4] = [144.0, 16.0, 146.0, 24.0];
pub const TITLE_SIZE: f32 = 18.0;
pub const TITLE_ALIGN: &str = "left";
pub const TITLE_BOLD: bool = true;

// Artista
pub const ARTIST_VISIBLE: bool = true;
pub const ARTIST_RECT: [f32; 4] = [144.0, 40.0, 146.0, 18.0];
pub const ARTIST_SIZE: f32 = 12.5;
pub const ARTIST_ALIGN: &str = "left";
pub const ARTIST_BOLD: bool = false;

// Letra
pub const LYRICS_VISIBLE: bool = false;
pub const LYRICS_RECT: [f32; 4] = [144.0, 64.0, 276.0, 34.0];
pub const LYRICS_SIZE: f32 = 17.5;
pub const LYRICS_ALIGN: &str = "left";
pub const LYRICS_BOLD: bool = true;
pub const LYRICS_SINGLE: bool = true;

// Espectro
pub const SPECTRUM_VISIBLE: bool = true;
pub const SPECTRUM_RECT: [f32; 4] = [144.0, 64.0, 276.0, 42.0];
pub const SPECTRUM_STYLE: &str = "reflection";
pub const SPECTRUM_BANDS: u32 = 38;
pub const SPECTRUM_GAP: f32 = 2.0;
pub const SPECTRUM_PEAKS: bool = false;
pub const SPECTRUM_SENSITIVITY: f32 = 1.3;

// Progresso
pub const PROGRESS_VISIBLE: bool = true;
pub const PROGRESS_RECT: [f32; 4] = [144.0, 112.0, 276.0, 22.0];
pub const PROGRESS_STYLE: &str = "gradient";
pub const PROGRESS_KNOB: bool = false;
pub const PROGRESS_TIMES: bool = false;

// Botões
pub const BUTTONS_STYLE: &str = "glass";
pub const BUTTONS_SIZE: f32 = 100.0;
pub const PREVIOUS_VISIBLE: bool = true;
pub const PREVIOUS_RECT: [f32; 4] = [298.0, 16.0, 38.0, 38.0];
pub const PLAY_VISIBLE: bool = true;
pub const PLAY_RECT: [f32; 4] = [338.0, 16.0, 40.0, 38.0];
pub const NEXT_VISIBLE: bool = true;
pub const NEXT_RECT: [f32; 4] = [380.0, 16.0, 38.0, 38.0];

// Efeitos: estilo, cores A e B e período em segundos
pub const FX_BUTTONS: &str = "facet";
pub const FX_BUTTONS_A: &str = "#00F5FF";
pub const FX_BUTTONS_B: &str = "#0088FF";
pub const FX_BUTTONS_PERIOD: f32 = 4.0;
pub const FX_PROGRESS: &str = "comet";
pub const FX_PROGRESS_A: &str = "#00F5FF";
pub const FX_PROGRESS_B: &str = "#0088FF";
pub const FX_PROGRESS_PERIOD: f32 = 4.0;
pub const FX_COVER: &str = "gem";
pub const FX_COVER_A: &str = "#00F5FF";
pub const FX_COVER_B: &str = "#0088FF";
pub const FX_COVER_PERIOD: f32 = 4.0;
