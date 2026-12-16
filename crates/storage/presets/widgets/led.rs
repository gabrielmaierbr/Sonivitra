// Sonivitra · v2 · Winamp Clássico LED
// Nostalgia Winamp clássico: grafite metálico #1E2228, LED verde-limão #00FF66, Consolas e 44 bandas com picos.
// Retângulos em DIP [x, y, largura, altura]. Uma constante por linha.
pub const SONIVITRA: u32 = 2;
pub const KIND: &str = "widget";
pub const NAME: &str = "Winamp Clássico LED";
pub const SIZE: [f32; 2] = [456.0, 152.0];
pub const FONT: &str = "Consolas";

// Tema e controles
pub const UI_THEME: &str = "dark";
pub const UI_COLORS: &str = "brand";
pub const UI_BAR_ORDER: &str = "low-high";
pub const UI_CONTROLS: &str = "inline";

// Cores em #RRGGBB. Uma string vazia usa a paleta.
pub const COLOR_BACKGROUND: &str = "#1E2228";
pub const COLOR_TEXT: &str = "#00FF66";
pub const COLOR_TITLE: &str = "";
pub const COLOR_ARTIST: &str = "#A7F3C0";
pub const COLOR_LYRICS: &str = "#00FF66";
pub const COLOR_HIGHLIGHT: &str = "#FFE600";
pub const COLOR_SPECTRUM: &str = "#00FF66";
pub const COLOR_BUTTONS: &str = "#00FF66";

// Fundo
pub const BG_OPACITY: f32 = 1.0;
pub const BG_RADIUS: f32 = 4.0;
pub const BG_BLUR: bool = false;
pub const BG_SHAPE: &str = "rounded";

// Capa
pub const COVER_VISIBLE: bool = true;
pub const COVER_RECT: [f32; 4] = [14.0, 14.0, 56.0, 56.0];
pub const COVER_SHAPE: &str = "square";
pub const COVER_RADIUS: f32 = 0.0;
pub const COVER_GLOW: bool = false;
pub const COVER_SPIN: bool = false;
pub const COVER_RING: bool = false;

// Título
pub const TITLE_VISIBLE: bool = true;
pub const TITLE_RECT: [f32; 4] = [82.0, 14.0, 210.0, 22.0];
pub const TITLE_SIZE: f32 = 16.5;
pub const TITLE_ALIGN: &str = "left";
pub const TITLE_BOLD: bool = true;

// Artista
pub const ARTIST_VISIBLE: bool = true;
pub const ARTIST_RECT: [f32; 4] = [82.0, 38.0, 210.0, 18.0];
pub const ARTIST_SIZE: f32 = 12.0;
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
pub const SPECTRUM_RECT: [f32; 4] = [14.0, 78.0, 428.0, 42.0];
pub const SPECTRUM_STYLE: &str = "blocks";
pub const SPECTRUM_BANDS: u32 = 44;
pub const SPECTRUM_GAP: f32 = 2.0;
pub const SPECTRUM_PEAKS: bool = true;
pub const SPECTRUM_SENSITIVITY: f32 = 1.3;

// Progresso
pub const PROGRESS_VISIBLE: bool = true;
pub const PROGRESS_RECT: [f32; 4] = [14.0, 126.0, 428.0, 14.0];
pub const PROGRESS_STYLE: &str = "segments";
pub const PROGRESS_KNOB: bool = false;
pub const PROGRESS_TIMES: bool = false;

// Botões
pub const BUTTONS_STYLE: &str = "terminal";
pub const BUTTONS_SIZE: f32 = 100.0;
pub const PREVIOUS_VISIBLE: bool = true;
pub const PREVIOUS_RECT: [f32; 4] = [304.0, 16.0, 44.0, 38.0];
pub const PLAY_VISIBLE: bool = true;
pub const PLAY_RECT: [f32; 4] = [350.0, 16.0, 46.0, 38.0];
pub const NEXT_VISIBLE: bool = true;
pub const NEXT_RECT: [f32; 4] = [398.0, 16.0, 44.0, 38.0];

// Efeitos: estilo, cores A e B e período em segundos
pub const FX_PROGRESS: &str = "runway";
pub const FX_PROGRESS_A: &str = "#00FF66";
pub const FX_PROGRESS_B: &str = "#FFE600";
pub const FX_PROGRESS_PERIOD: f32 = 4.0;
