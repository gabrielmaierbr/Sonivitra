// Sonivitra · v2 · Gruvbox Vinil
// Gruvbox retrô quente (#282828) com disco de vinil sulcado girando e teclas mecânicas.
// Retângulos em DIP [x, y, largura, altura]. Uma constante por linha.
pub const SONIVITRA: u32 = 2;
pub const KIND: &str = "widget";
pub const NAME: &str = "Gruvbox Vinil";
pub const SIZE: [f32; 2] = [434.0, 146.0];
pub const FONT: &str = "";

// Tema e controles
pub const UI_THEME: &str = "dark";
pub const UI_COLORS: &str = "brand";
pub const UI_BAR_ORDER: &str = "low-high";
pub const UI_CONTROLS: &str = "inline";

// Cores em #RRGGBB. Uma string vazia usa a paleta.
pub const COLOR_BACKGROUND: &str = "#282828";
pub const COLOR_TEXT: &str = "#FBF1C7";
pub const COLOR_TITLE: &str = "";
pub const COLOR_ARTIST: &str = "#D5C4A1";
pub const COLOR_LYRICS: &str = "#EBDBB2";
pub const COLOR_HIGHLIGHT: &str = "#FABD2F";
pub const COLOR_SPECTRUM: &str = "#FE8019";
pub const COLOR_BUTTONS: &str = "#FABD2F";

// Fundo
pub const BG_OPACITY: f32 = 0.98;
pub const BG_RADIUS: f32 = 18.0;
pub const BG_BLUR: bool = false;
pub const BG_SHAPE: &str = "rounded";

// Capa
pub const COVER_VISIBLE: bool = true;
pub const COVER_RECT: [f32; 4] = [16.0, 15.0, 116.0, 116.0];
pub const COVER_SHAPE: &str = "circle";
pub const COVER_RADIUS: f32 = 12.0;
pub const COVER_GLOW: bool = false;
pub const COVER_SPIN: bool = true;
pub const COVER_RING: bool = true;

// Título
pub const TITLE_VISIBLE: bool = true;
pub const TITLE_RECT: [f32; 4] = [148.0, 18.0, 146.0, 24.0];
pub const TITLE_SIZE: f32 = 17.5;
pub const TITLE_ALIGN: &str = "left";
pub const TITLE_BOLD: bool = true;

// Artista
pub const ARTIST_VISIBLE: bool = true;
pub const ARTIST_RECT: [f32; 4] = [148.0, 42.0, 146.0, 18.0];
pub const ARTIST_SIZE: f32 = 12.5;
pub const ARTIST_ALIGN: &str = "left";
pub const ARTIST_BOLD: bool = false;

// Letra
pub const LYRICS_VISIBLE: bool = true;
pub const LYRICS_RECT: [f32; 4] = [148.0, 66.0, 270.0, 32.0];
pub const LYRICS_SIZE: f32 = 17.0;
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
pub const PROGRESS_RECT: [f32; 4] = [148.0, 106.0, 270.0, 24.0];
pub const PROGRESS_STYLE: &str = "segments";
pub const PROGRESS_KNOB: bool = false;
pub const PROGRESS_TIMES: bool = false;

// Botões
pub const BUTTONS_STYLE: &str = "outline";
pub const BUTTONS_SIZE: f32 = 100.0;
pub const PREVIOUS_VISIBLE: bool = true;
pub const PREVIOUS_RECT: [f32; 4] = [300.0, 18.0, 38.0, 38.0];
pub const PLAY_VISIBLE: bool = true;
pub const PLAY_RECT: [f32; 4] = [340.0, 18.0, 38.0, 38.0];
pub const NEXT_VISIBLE: bool = true;
pub const NEXT_RECT: [f32; 4] = [380.0, 18.0, 38.0, 38.0];

// Efeitos: estilo, cores A e B e período em segundos
pub const FX_BUTTONS: &str = "keys";
pub const FX_BUTTONS_A: &str = "#FABD2F";
pub const FX_BUTTONS_B: &str = "#FE8019";
pub const FX_BUTTONS_PERIOD: f32 = 4.0;
pub const FX_PROGRESS: &str = "runway";
pub const FX_PROGRESS_A: &str = "#FABD2F";
pub const FX_PROGRESS_B: &str = "#FE8019";
pub const FX_PROGRESS_PERIOD: f32 = 4.0;
pub const FX_COVER: &str = "vinyl";
pub const FX_COVER_A: &str = "#FABD2F";
pub const FX_COVER_B: &str = "#D65D0E";
pub const FX_COVER_PERIOD: f32 = 8.0;
pub const FX_LYRICS: &str = "spark";
pub const FX_LYRICS_A: &str = "#FABD2F";
pub const FX_LYRICS_B: &str = "#FE8019";
pub const FX_LYRICS_PERIOD: f32 = 4.0;
