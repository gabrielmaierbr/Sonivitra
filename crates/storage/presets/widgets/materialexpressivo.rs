// Sonivitra · v2 · Material Expressivo
// Cartão vertical expressivo estilo Pixel Lockscreen com capa Rosácea e onda suave.
// Retângulos em DIP [x, y, largura, altura]. Uma constante por linha.
pub const SONIVITRA: u32 = 2;
pub const KIND: &str = "widget";
pub const NAME: &str = "Material Expressivo";
pub const SIZE: [f32; 2] = [272.0, 354.0];
pub const FONT: &str = "";

// Tema e controles
pub const UI_THEME: &str = "dark";
pub const UI_COLORS: &str = "cover";
pub const UI_BAR_ORDER: &str = "low-high";
pub const UI_CONTROLS: &str = "inline";

// Cores em #RRGGBB. Uma string vazia usa a paleta.
pub const COLOR_BACKGROUND: &str = "#221D2E";
pub const COLOR_TEXT: &str = "#FBF8FF";
pub const COLOR_TITLE: &str = "";
pub const COLOR_ARTIST: &str = "#C7BCE0";
pub const COLOR_LYRICS: &str = "#F3ECFF";
pub const COLOR_HIGHLIGHT: &str = "#E2B8FF";
pub const COLOR_SPECTRUM: &str = "#C8A2FF";
pub const COLOR_BUTTONS: &str = "#E2B8FF";

// Fundo
pub const BG_OPACITY: f32 = 0.98;
pub const BG_RADIUS: f32 = 28.0;
pub const BG_BLUR: bool = false;
pub const BG_SHAPE: &str = "rounded";

// Capa
pub const COVER_VISIBLE: bool = true;
pub const COVER_RECT: [f32; 4] = [46.0, 20.0, 180.0, 180.0];
pub const COVER_SHAPE: &str = "rounded";
pub const COVER_RADIUS: f32 = 44.0;
pub const COVER_GLOW: bool = false;
pub const COVER_SPIN: bool = false;
pub const COVER_RING: bool = false;

// Título
pub const TITLE_VISIBLE: bool = true;
pub const TITLE_RECT: [f32; 4] = [22.0, 210.0, 228.0, 26.0];
pub const TITLE_SIZE: f32 = 19.0;
pub const TITLE_ALIGN: &str = "center";
pub const TITLE_BOLD: bool = true;

// Artista
pub const ARTIST_VISIBLE: bool = true;
pub const ARTIST_RECT: [f32; 4] = [22.0, 236.0, 228.0, 18.0];
pub const ARTIST_SIZE: f32 = 13.0;
pub const ARTIST_ALIGN: &str = "center";
pub const ARTIST_BOLD: bool = false;

// Letra
pub const LYRICS_VISIBLE: bool = false;
pub const LYRICS_RECT: [f32; 4] = [16.0, 62.0, 256.0, 34.0];
pub const LYRICS_SIZE: f32 = 17.5;
pub const LYRICS_ALIGN: &str = "left";
pub const LYRICS_BOLD: bool = true;
pub const LYRICS_SINGLE: bool = true;

// Espectro
pub const SPECTRUM_VISIBLE: bool = false;
pub const SPECTRUM_RECT: [f32; 4] = [16.0, 62.0, 256.0, 34.0];
pub const SPECTRUM_STYLE: &str = "bars";
pub const SPECTRUM_BANDS: u32 = 32;
pub const SPECTRUM_GAP: f32 = 2.0;
pub const SPECTRUM_PEAKS: bool = false;
pub const SPECTRUM_SENSITIVITY: f32 = 1.0;

// Progresso
pub const PROGRESS_VISIBLE: bool = true;
pub const PROGRESS_RECT: [f32; 4] = [24.0, 264.0, 224.0, 26.0];
pub const PROGRESS_STYLE: &str = "wavy";
pub const PROGRESS_KNOB: bool = false;
pub const PROGRESS_TIMES: bool = true;

// Botões
pub const BUTTONS_STYLE: &str = "capsule";
pub const BUTTONS_SIZE: f32 = 100.0;
pub const PREVIOUS_VISIBLE: bool = true;
pub const PREVIOUS_RECT: [f32; 4] = [48.0, 296.0, 52.0, 44.0];
pub const PLAY_VISIBLE: bool = true;
pub const PLAY_RECT: [f32; 4] = [110.0, 294.0, 52.0, 46.0];
pub const NEXT_VISIBLE: bool = true;
pub const NEXT_RECT: [f32; 4] = [172.0, 296.0, 52.0, 44.0];

// Efeitos: estilo, cores A e B e período em segundos
pub const FX_BUTTONS: &str = "material_buttons";
pub const FX_BUTTONS_A: &str = "#E2B8FF";
pub const FX_BUTTONS_B: &str = "#9B6CE8";
pub const FX_BUTTONS_PERIOD: f32 = 4.0;
pub const FX_PROGRESS: &str = "material_progress";
pub const FX_PROGRESS_A: &str = "#E2B8FF";
pub const FX_PROGRESS_B: &str = "#9B6CE8";
pub const FX_PROGRESS_PERIOD: f32 = 4.0;
pub const FX_COVER: &str = "rosette";
pub const FX_COVER_A: &str = "#E2B8FF";
pub const FX_COVER_B: &str = "#FF9AD5";
pub const FX_COVER_PERIOD: f32 = 4.0;
