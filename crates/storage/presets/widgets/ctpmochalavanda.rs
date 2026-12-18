// Sonivitra · v2 · Mocha Lavanda Acrílico
// Catppuccin Mocha (#1E1E2E) acrílico suave em Lavanda #B4BEFE e Teal #94E2D5 com capa Arco, Aquarela e Trança.
// Retângulos em DIP [x, y, largura, altura]. Uma constante por linha.
pub const SONIVITRA: u32 = 2;
pub const KIND: &str = "widget";
pub const NAME: &str = "Mocha Lavanda Acrílico";
pub const SIZE: [f32; 2] = [436.0, 148.0];
pub const FONT: &str = "";

// Tema e controles
pub const UI_THEME: &str = "dark";
pub const UI_COLORS: &str = "brand";
pub const UI_BAR_ORDER: &str = "low-high";
pub const UI_CONTROLS: &str = "inline";

// Cores em #RRGGBB. Uma string vazia usa a paleta.
pub const COLOR_BACKGROUND: &str = "#1E1E2E";
pub const COLOR_TEXT: &str = "#CDD6F4";
pub const COLOR_TITLE: &str = "";
pub const COLOR_ARTIST: &str = "#BAC2DE";
pub const COLOR_LYRICS: &str = "#F5E0DC";
pub const COLOR_HIGHLIGHT: &str = "#B4BEFE";
pub const COLOR_ROMAN: &str = "#94E2D5";
pub const COLOR_SPECTRUM: &str = "#94E2D5";
pub const COLOR_BUTTONS: &str = "#B4BEFE";

// Fundo
pub const BG_OPACITY: f32 = 0.9;
pub const BG_RADIUS: f32 = 22.0;
pub const BG_BLUR: bool = true;
pub const BG_SHAPE: &str = "rounded";

// Capa
pub const COVER_VISIBLE: bool = true;
pub const COVER_RECT: [f32; 4] = [16.0, 18.0, 112.0, 112.0];
pub const COVER_SHAPE: &str = "rounded";
pub const COVER_RADIUS: f32 = 18.0;
pub const COVER_GLOW: bool = true;
pub const COVER_SPIN: bool = false;
pub const COVER_RING: bool = false;

// Título
pub const TITLE_VISIBLE: bool = true;
pub const TITLE_RECT: [f32; 4] = [144.0, 18.0, 146.0, 24.0];
pub const TITLE_SIZE: f32 = 17.5;
pub const TITLE_ALIGN: &str = "left";
pub const TITLE_BOLD: bool = true;

// Artista
pub const ARTIST_VISIBLE: bool = true;
pub const ARTIST_RECT: [f32; 4] = [144.0, 42.0, 146.0, 18.0];
pub const ARTIST_SIZE: f32 = 12.5;
pub const ARTIST_ALIGN: &str = "left";
pub const ARTIST_BOLD: bool = false;

// Letra
pub const LYRICS_VISIBLE: bool = true;
pub const LYRICS_RECT: [f32; 4] = [144.0, 64.0, 276.0, 34.0];
pub const LYRICS_SIZE: f32 = 18.0;
pub const LYRICS_ALIGN: &str = "left";
pub const LYRICS_BOLD: bool = true;
pub const LYRICS_SINGLE: bool = true;

// Espectro
pub const SPECTRUM_VISIBLE: bool = false;
pub const SPECTRUM_RECT: [f32; 4] = [144.0, 64.0, 276.0, 34.0];
pub const SPECTRUM_STYLE: &str = "bars";
pub const SPECTRUM_BANDS: u32 = 32;
pub const SPECTRUM_GAP: f32 = 2.0;
pub const SPECTRUM_PEAKS: bool = false;
pub const SPECTRUM_SENSITIVITY: f32 = 1.0;

// Progresso
pub const PROGRESS_VISIBLE: bool = true;
pub const PROGRESS_RECT: [f32; 4] = [144.0, 106.0, 276.0, 24.0];
pub const PROGRESS_STYLE: &str = "wavy";
pub const PROGRESS_KNOB: bool = false;
pub const PROGRESS_TIMES: bool = false;

// Botões
pub const BUTTONS_STYLE: &str = "fluent";
pub const BUTTONS_SIZE: f32 = 100.0;
pub const PREVIOUS_VISIBLE: bool = true;
pub const PREVIOUS_RECT: [f32; 4] = [298.0, 18.0, 40.0, 40.0];
pub const PLAY_VISIBLE: bool = true;
pub const PLAY_RECT: [f32; 4] = [340.0, 18.0, 40.0, 40.0];
pub const NEXT_VISIBLE: bool = true;
pub const NEXT_RECT: [f32; 4] = [382.0, 18.0, 40.0, 40.0];

// Efeitos: estilo, cores A e B e período em segundos
pub const FX_BUTTONS: &str = "ctp_mocha_buttons";
pub const FX_BUTTONS_A: &str = "#B4BEFE";
pub const FX_BUTTONS_B: &str = "#94E2D5";
pub const FX_BUTTONS_PERIOD: f32 = 4.0;
pub const FX_PROGRESS: &str = "ctp_mocha_progress";
pub const FX_PROGRESS_A: &str = "#B4BEFE";
pub const FX_PROGRESS_B: &str = "#94E2D5";
pub const FX_PROGRESS_PERIOD: f32 = 4.0;
pub const FX_COVER: &str = "ctp_mocha_cover";
pub const FX_COVER_A: &str = "#B4BEFE";
pub const FX_COVER_B: &str = "#CBA6F7";
pub const FX_COVER_PERIOD: f32 = 4.0;
pub const FX_LYRICS: &str = "ctp_mocha_lyrics";
pub const FX_LYRICS_A: &str = "#B4BEFE";
pub const FX_LYRICS_B: &str = "#94E2D5";
pub const FX_LYRICS_PERIOD: f32 = 4.0;
