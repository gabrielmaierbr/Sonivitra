// Sonivitra · v1 · Letras 3 Linhas
// Releitura do Letras: 3 linhas amplas com ótima respiração, espectro discreto em linha e progresso no rodapé.
// Retângulos em DIP [x, y, largura, altura]. Uma constante por linha.
pub const SONIVITRA: u32 = 1;
pub const KIND: &str = "widget";
pub const NAME: &str = "Letras 3 Linhas";
pub const SIZE: [f32; 2] = [392.0, 248.0];
pub const FONT: &str = "";

// Tema e controles
pub const UI_THEME: &str = "auto";
pub const UI_COLORS: &str = "cover";
pub const UI_BAR_ORDER: &str = "low-high";
pub const UI_CONTROLS: &str = "inline";

// Cores em #RRGGBB. Uma string vazia usa a paleta.
pub const COLOR_BACKGROUND: &str = "";
pub const COLOR_TEXT: &str = "";
pub const COLOR_TITLE: &str = "";
pub const COLOR_ARTIST: &str = "";
pub const COLOR_LYRICS: &str = "";
pub const COLOR_HIGHLIGHT: &str = "";
pub const COLOR_SPECTRUM: &str = "";
pub const COLOR_BUTTONS: &str = "";

// Fundo
pub const BG_OPACITY: f32 = 0.76;
pub const BG_RADIUS: f32 = 18.0;
pub const BG_BLUR: bool = true;
pub const BG_SHAPE: &str = "rounded";

// Capa
pub const COVER_VISIBLE: bool = true;
pub const COVER_RECT: [f32; 4] = [14.0, 14.0, 56.0, 56.0];
pub const COVER_SHAPE: &str = "rounded";
pub const COVER_RADIUS: f32 = 10.0;
pub const COVER_GLOW: bool = false;
pub const COVER_SPIN: bool = false;
pub const COVER_RING: bool = false;

// Título
pub const TITLE_VISIBLE: bool = true;
pub const TITLE_RECT: [f32; 4] = [82.0, 16.0, 174.0, 24.0];
pub const TITLE_SIZE: f32 = 16.5;
pub const TITLE_ALIGN: &str = "left";
pub const TITLE_BOLD: bool = true;

// Artista
pub const ARTIST_VISIBLE: bool = true;
pub const ARTIST_RECT: [f32; 4] = [82.0, 40.0, 174.0, 18.0];
pub const ARTIST_SIZE: f32 = 12.5;
pub const ARTIST_ALIGN: &str = "left";
pub const ARTIST_BOLD: bool = false;

// Letra
pub const LYRICS_VISIBLE: bool = true;
pub const LYRICS_RECT: [f32; 4] = [16.0, 82.0, 360.0, 118.0];
pub const LYRICS_SIZE: f32 = 18.0;
pub const LYRICS_ALIGN: &str = "left";
pub const LYRICS_BOLD: bool = true;
pub const LYRICS_SINGLE: bool = false;

// Espectro
pub const SPECTRUM_VISIBLE: bool = true;
pub const SPECTRUM_RECT: [f32; 4] = [16.0, 206.0, 360.0, 14.0];
pub const SPECTRUM_STYLE: &str = "line";
pub const SPECTRUM_BANDS: u32 = 48;
pub const SPECTRUM_GAP: f32 = 2.0;
pub const SPECTRUM_PEAKS: bool = false;
pub const SPECTRUM_SENSITIVITY: f32 = 1.0;

// Progresso
pub const PROGRESS_VISIBLE: bool = true;
pub const PROGRESS_RECT: [f32; 4] = [16.0, 226.0, 360.0, 10.0];
pub const PROGRESS_STYLE: &str = "line";
pub const PROGRESS_KNOB: bool = false;
pub const PROGRESS_TIMES: bool = false;

// Botões
pub const BUTTONS_STYLE: &str = "minimal";
pub const BUTTONS_SIZE: f32 = 100.0;
pub const PREVIOUS_VISIBLE: bool = true;
pub const PREVIOUS_RECT: [f32; 4] = [264.0, 20.0, 36.0, 38.0];
pub const PLAY_VISIBLE: bool = true;
pub const PLAY_RECT: [f32; 4] = [302.0, 20.0, 38.0, 38.0];
pub const NEXT_VISIBLE: bool = true;
pub const NEXT_RECT: [f32; 4] = [342.0, 20.0, 36.0, 38.0];
