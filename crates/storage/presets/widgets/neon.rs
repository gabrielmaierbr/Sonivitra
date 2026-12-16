// Sonivitra · v1 · Neon Blocos
// Releitura do Neon: fundo escuro sólido, capa com brilho ambiente, espectro em blocos com picos e botões terminal.
// Retângulos em DIP [x, y, largura, altura]. Uma constante por linha.
pub const SONIVITRA: u32 = 1;
pub const KIND: &str = "widget";
pub const NAME: &str = "Neon Blocos";
pub const SIZE: [f32; 2] = [416.0, 146.0];
pub const FONT: &str = "";

// Tema e controles
pub const UI_THEME: &str = "dark";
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
pub const BG_OPACITY: f32 = 0.94;
pub const BG_RADIUS: f32 = 14.0;
pub const BG_BLUR: bool = false;
pub const BG_SHAPE: &str = "rounded";

// Capa
pub const COVER_VISIBLE: bool = true;
pub const COVER_RECT: [f32; 4] = [20.0, 20.0, 106.0, 106.0];
pub const COVER_SHAPE: &str = "rounded";
pub const COVER_RADIUS: f32 = 12.0;
pub const COVER_GLOW: bool = true;
pub const COVER_SPIN: bool = false;
pub const COVER_RING: bool = false;

// Título
pub const TITLE_VISIBLE: bool = true;
pub const TITLE_RECT: [f32; 4] = [142.0, 18.0, 140.0, 24.0];
pub const TITLE_SIZE: f32 = 17.0;
pub const TITLE_ALIGN: &str = "left";
pub const TITLE_BOLD: bool = true;

// Artista
pub const ARTIST_VISIBLE: bool = true;
pub const ARTIST_RECT: [f32; 4] = [142.0, 42.0, 140.0, 18.0];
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
pub const SPECTRUM_RECT: [f32; 4] = [142.0, 66.0, 258.0, 44.0];
pub const SPECTRUM_STYLE: &str = "blocks";
pub const SPECTRUM_BANDS: u32 = 34;
pub const SPECTRUM_GAP: f32 = 2.0;
pub const SPECTRUM_PEAKS: bool = true;
pub const SPECTRUM_SENSITIVITY: f32 = 1.3;

// Progresso
pub const PROGRESS_VISIBLE: bool = true;
pub const PROGRESS_RECT: [f32; 4] = [142.0, 118.0, 258.0, 12.0];
pub const PROGRESS_STYLE: &str = "segments";
pub const PROGRESS_KNOB: bool = false;
pub const PROGRESS_TIMES: bool = false;

// Botões
pub const BUTTONS_STYLE: &str = "terminal";
pub const BUTTONS_SIZE: f32 = 100.0;
pub const PREVIOUS_VISIBLE: bool = true;
pub const PREVIOUS_RECT: [f32; 4] = [288.0, 18.0, 36.0, 36.0];
pub const PLAY_VISIBLE: bool = true;
pub const PLAY_RECT: [f32; 4] = [326.0, 18.0, 36.0, 36.0];
pub const NEXT_VISIBLE: bool = true;
pub const NEXT_RECT: [f32; 4] = [364.0, 18.0, 36.0, 36.0];
