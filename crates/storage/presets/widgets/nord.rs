// Sonivitra · v2 · Nord Gelo
// Paleta ártica Nord (#2E3440 / #88C0D0) com barras suaves e acabamento limpo.
// Retângulos em DIP [x, y, largura, altura]. Uma constante por linha.
pub const SONIVITRA: u32 = 2;
pub const KIND: &str = "widget";
pub const NAME: &str = "Nord Gelo";
pub const SIZE: [f32; 2] = [412.0, 134.0];
pub const FONT: &str = "";

// Tema e controles
pub const UI_THEME: &str = "dark";
pub const UI_COLORS: &str = "brand";
pub const UI_BAR_ORDER: &str = "low-high";
pub const UI_CONTROLS: &str = "inline";

// Cores em #RRGGBB. Uma string vazia usa a paleta.
pub const COLOR_BACKGROUND: &str = "#2E3440";
pub const COLOR_TEXT: &str = "#ECEFF4";
pub const COLOR_TITLE: &str = "";
pub const COLOR_ARTIST: &str = "#D8DEE9";
pub const COLOR_LYRICS: &str = "#E5E9F0";
pub const COLOR_HIGHLIGHT: &str = "#88C0D0";
pub const COLOR_SPECTRUM: &str = "#88C0D0";
pub const COLOR_BUTTONS: &str = "#81A1C1";

// Fundo
pub const BG_OPACITY: f32 = 0.96;
pub const BG_RADIUS: f32 = 14.0;
pub const BG_BLUR: bool = false;
pub const BG_SHAPE: &str = "rounded";

// Capa
pub const COVER_VISIBLE: bool = true;
pub const COVER_RECT: [f32; 4] = [14.0, 15.0, 104.0, 104.0];
pub const COVER_SHAPE: &str = "rounded";
pub const COVER_RADIUS: f32 = 10.0;
pub const COVER_GLOW: bool = false;
pub const COVER_SPIN: bool = false;
pub const COVER_RING: bool = false;

// Título
pub const TITLE_VISIBLE: bool = true;
pub const TITLE_RECT: [f32; 4] = [132.0, 15.0, 144.0, 24.0];
pub const TITLE_SIZE: f32 = 16.5;
pub const TITLE_ALIGN: &str = "left";
pub const TITLE_BOLD: bool = true;

// Artista
pub const ARTIST_VISIBLE: bool = true;
pub const ARTIST_RECT: [f32; 4] = [132.0, 39.0, 144.0, 18.0];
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
pub const SPECTRUM_RECT: [f32; 4] = [132.0, 62.0, 264.0, 36.0];
pub const SPECTRUM_STYLE: &str = "bars";
pub const SPECTRUM_BANDS: u32 = 30;
pub const SPECTRUM_GAP: f32 = 2.5;
pub const SPECTRUM_PEAKS: bool = false;
pub const SPECTRUM_SENSITIVITY: f32 = 1.0;

// Progresso
pub const PROGRESS_VISIBLE: bool = true;
pub const PROGRESS_RECT: [f32; 4] = [132.0, 104.0, 264.0, 18.0];
pub const PROGRESS_STYLE: &str = "line";
pub const PROGRESS_KNOB: bool = false;
pub const PROGRESS_TIMES: bool = false;

// Botões
pub const BUTTONS_STYLE: &str = "outline";
pub const BUTTONS_SIZE: f32 = 100.0;
pub const PREVIOUS_VISIBLE: bool = true;
pub const PREVIOUS_RECT: [f32; 4] = [282.0, 16.0, 36.0, 36.0];
pub const PLAY_VISIBLE: bool = true;
pub const PLAY_RECT: [f32; 4] = [320.0, 16.0, 38.0, 36.0];
pub const NEXT_VISIBLE: bool = true;
pub const NEXT_RECT: [f32; 4] = [360.0, 16.0, 36.0, 36.0];

// Efeitos: estilo, cores A e B e período em segundos
pub const FX_BUTTONS: &str = "ribbon";
pub const FX_BUTTONS_A: &str = "#88C0D0";
pub const FX_BUTTONS_B: &str = "#5E81AC";
pub const FX_BUTTONS_PERIOD: f32 = 4.0;
pub const FX_PROGRESS: &str = "terrain";
pub const FX_PROGRESS_A: &str = "#88C0D0";
pub const FX_PROGRESS_B: &str = "#81A1C1";
pub const FX_PROGRESS_PERIOD: f32 = 4.0;
