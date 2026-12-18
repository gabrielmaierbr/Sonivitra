// Sonivitra · v2 · Frappé Malva 3 Linhas
// Frappé em Malva #CA9EE6 e Rosa #F4B8E4 com botões na capa no hover (cover) e 3 linhas de letra em Aquarela.
// Retângulos em DIP [x, y, largura, altura]. Uma constante por linha.
pub const SONIVITRA: u32 = 2;
pub const KIND: &str = "widget";
pub const NAME: &str = "Frappé Malva 3 Linhas";
pub const SIZE: [f32; 2] = [432.0, 232.0];
pub const FONT: &str = "";

// Tema e controles
pub const UI_THEME: &str = "dark";
pub const UI_COLORS: &str = "brand";
pub const UI_BAR_ORDER: &str = "low-high";
pub const UI_CONTROLS: &str = "cover";

// Cores em #RRGGBB. Uma string vazia usa a paleta.
pub const COLOR_BACKGROUND: &str = "#303446";
pub const COLOR_TEXT: &str = "#C6D0F5";
pub const COLOR_TITLE: &str = "";
pub const COLOR_ARTIST: &str = "#B5BFE2";
pub const COLOR_LYRICS: &str = "#F2D5CF";
pub const COLOR_HIGHLIGHT: &str = "#CA9EE6";
pub const COLOR_ROMAN: &str = "#99D1DB";
pub const COLOR_SPECTRUM: &str = "#F4B8E4";
pub const COLOR_BUTTONS: &str = "#CA9EE6";

// Fundo
pub const BG_OPACITY: f32 = 0.96;
pub const BG_RADIUS: f32 = 20.0;
pub const BG_BLUR: bool = true;
pub const BG_SHAPE: &str = "rounded";

// Capa
pub const COVER_VISIBLE: bool = true;
pub const COVER_RECT: [f32; 4] = [16.0, 16.0, 116.0, 116.0];
pub const COVER_SHAPE: &str = "rounded";
pub const COVER_RADIUS: f32 = 24.0;
pub const COVER_GLOW: bool = false;
pub const COVER_SPIN: bool = false;
pub const COVER_RING: bool = false;

// Título
pub const TITLE_VISIBLE: bool = true;
pub const TITLE_RECT: [f32; 4] = [148.0, 16.0, 268.0, 24.0];
pub const TITLE_SIZE: f32 = 18.0;
pub const TITLE_ALIGN: &str = "left";
pub const TITLE_BOLD: bool = true;

// Artista
pub const ARTIST_VISIBLE: bool = true;
pub const ARTIST_RECT: [f32; 4] = [148.0, 40.0, 268.0, 18.0];
pub const ARTIST_SIZE: f32 = 12.5;
pub const ARTIST_ALIGN: &str = "left";
pub const ARTIST_BOLD: bool = false;

// Letra
pub const LYRICS_VISIBLE: bool = true;
pub const LYRICS_RECT: [f32; 4] = [148.0, 64.0, 268.0, 116.0];
pub const LYRICS_SIZE: f32 = 16.5;
pub const LYRICS_ALIGN: &str = "left";
pub const LYRICS_BOLD: bool = true;
pub const LYRICS_SINGLE: bool = false;

// Espectro
pub const SPECTRUM_VISIBLE: bool = false;
pub const SPECTRUM_RECT: [f32; 4] = [148.0, 64.0, 268.0, 36.0];
pub const SPECTRUM_STYLE: &str = "bars";
pub const SPECTRUM_BANDS: u32 = 32;
pub const SPECTRUM_GAP: f32 = 2.0;
pub const SPECTRUM_PEAKS: bool = false;
pub const SPECTRUM_SENSITIVITY: f32 = 1.0;

// Progresso
pub const PROGRESS_VISIBLE: bool = true;
pub const PROGRESS_RECT: [f32; 4] = [16.0, 188.0, 400.0, 28.0];
pub const PROGRESS_STYLE: &str = "wavy";
pub const PROGRESS_KNOB: bool = false;
pub const PROGRESS_TIMES: bool = true;

// Botões
pub const BUTTONS_STYLE: &str = "capsule";
pub const BUTTONS_SIZE: f32 = 100.0;
pub const PREVIOUS_VISIBLE: bool = true;
pub const PREVIOUS_RECT: [f32; 4] = [22.0, 56.0, 34.0, 36.0];
pub const PLAY_VISIBLE: bool = true;
pub const PLAY_RECT: [f32; 4] = [57.0, 56.0, 34.0, 36.0];
pub const NEXT_VISIBLE: bool = true;
pub const NEXT_RECT: [f32; 4] = [92.0, 56.0, 34.0, 36.0];

// Efeitos: estilo, cores A e B e período em segundos
pub const FX_BUTTONS: &str = "ctp_frappe_buttons";
pub const FX_BUTTONS_A: &str = "#CA9EE6";
pub const FX_BUTTONS_B: &str = "#F4B8E4";
pub const FX_BUTTONS_PERIOD: f32 = 4.0;
pub const FX_PROGRESS: &str = "ctp_frappe_progress";
pub const FX_PROGRESS_A: &str = "#CA9EE6";
pub const FX_PROGRESS_B: &str = "#81C8BE";
pub const FX_PROGRESS_PERIOD: f32 = 4.0;
pub const FX_COVER: &str = "ctp_frappe_cover";
pub const FX_COVER_A: &str = "#CA9EE6";
pub const FX_COVER_B: &str = "#F4B8E4";
pub const FX_COVER_PERIOD: f32 = 4.0;
pub const FX_LYRICS: &str = "ctp_frappe_lyrics";
pub const FX_LYRICS_A: &str = "#CA9EE6";
pub const FX_LYRICS_B: &str = "#F4B8E4";
pub const FX_LYRICS_PERIOD: f32 = 4.0;
