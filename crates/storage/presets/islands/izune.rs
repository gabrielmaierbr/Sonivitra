// Sonivitra · v2 · Ilha Metro Zune
// Notch Zune escuro com abertura Persiana em lâminas escalonadas e destaque âmbar-magenta.
// Retângulos em DIP [x, y, largura, altura]. Uma constante por linha.
pub const SONIVITRA: u32 = 2;
pub const KIND: &str = "island";
pub const NAME: &str = "Ilha Metro Zune";
pub const SIZE: [f32; 2] = [448.0, 142.0];
pub const FONT: &str = "Bahnschrift";

// Tema e controles
pub const UI_THEME: &str = "dark";
pub const UI_COLORS: &str = "brand";
pub const UI_BAR_ORDER: &str = "low-high";
pub const UI_CONTROLS: &str = "inline";

// Cores em #RRGGBB. Uma string vazia usa a paleta.
pub const COLOR_BACKGROUND: &str = "#111111";
pub const COLOR_TEXT: &str = "#FFFFFF";
pub const COLOR_TITLE: &str = "";
pub const COLOR_ARTIST: &str = "#D89AB8";
pub const COLOR_LYRICS: &str = "#FFF0E5";
pub const COLOR_HIGHLIGHT: &str = "#FF6A00";
pub const COLOR_SPECTRUM: &str = "#FF3B8D";
pub const COLOR_BUTTONS: &str = "#FF6A00";

// Fundo
pub const BG_OPACITY: f32 = 1.0;
pub const BG_RADIUS: f32 = 0.0;
pub const BG_BLUR: bool = false;
pub const BG_SHAPE: &str = "rounded";

// Capa
pub const COVER_VISIBLE: bool = true;
pub const COVER_RECT: [f32; 4] = [0.0, 0.0, 142.0, 142.0];
pub const COVER_SHAPE: &str = "square";
pub const COVER_RADIUS: f32 = 0.0;
pub const COVER_GLOW: bool = false;
pub const COVER_SPIN: bool = false;
pub const COVER_RING: bool = false;

// Título
pub const TITLE_VISIBLE: bool = true;
pub const TITLE_RECT: [f32; 4] = [158.0, 14.0, 154.0, 26.0];
pub const TITLE_SIZE: f32 = 20.0;
pub const TITLE_ALIGN: &str = "left";
pub const TITLE_BOLD: bool = true;

// Artista
pub const ARTIST_VISIBLE: bool = true;
pub const ARTIST_RECT: [f32; 4] = [158.0, 40.0, 154.0, 18.0];
pub const ARTIST_SIZE: f32 = 13.0;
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
pub const SPECTRUM_RECT: [f32; 4] = [158.0, 64.0, 274.0, 42.0];
pub const SPECTRUM_STYLE: &str = "blocks";
pub const SPECTRUM_BANDS: u32 = 36;
pub const SPECTRUM_GAP: f32 = 2.0;
pub const SPECTRUM_PEAKS: bool = true;
pub const SPECTRUM_SENSITIVITY: f32 = 1.0;

// Progresso
pub const PROGRESS_VISIBLE: bool = true;
pub const PROGRESS_RECT: [f32; 4] = [158.0, 112.0, 274.0, 18.0];
pub const PROGRESS_STYLE: &str = "line";
pub const PROGRESS_KNOB: bool = false;
pub const PROGRESS_TIMES: bool = false;

// Botões
pub const BUTTONS_STYLE: &str = "minimal";
pub const BUTTONS_SIZE: f32 = 100.0;
pub const PREVIOUS_VISIBLE: bool = true;
pub const PREVIOUS_RECT: [f32; 4] = [318.0, 14.0, 38.0, 36.0];
pub const PLAY_VISIBLE: bool = true;
pub const PLAY_RECT: [f32; 4] = [356.0, 14.0, 38.0, 36.0];
pub const NEXT_VISIBLE: bool = true;
pub const NEXT_RECT: [f32; 4] = [394.0, 14.0, 38.0, 36.0];

// Ilha recolhida
pub const ISLAND_MODE: &str = "notch";
pub const ISLAND_ANIM: &str = "curtain";
pub const ISLAND_POSITION: &str = "top";
pub const ISLAND_SCALE: f32 = 1.0;
pub const ISLAND_WIDTH: f32 = 1.32;
pub const ISLAND_ROUNDNESS: f32 = 0.15;
pub const ISLAND_COLOR: &str = "style";
pub const ISLAND_COLLAPSED_OPACITY: f32 = 1.0;

// Linha e notch
pub const ISLAND_COVER: bool = true;
pub const ISLAND_SPECTRUM: bool = true;
pub const ISLAND_SPECTRUM_BARS: u32 = 8;
pub const ISLAND_SPECTRUM_STYLE: &str = "blocks";
pub const ISLAND_SPECTRUM_COLOR: &str = "style";
pub const ISLAND_LINE_TEXT: bool = true;
pub const ISLAND_LINE_CENTER: bool = true;
pub const ISLAND_TEXT_COLOR: &str = "#FFD4B8";
pub const ISLAND_HIGHLIGHT_COLOR: &str = "#FF3B8D";
pub const ISLAND_SPIN: bool = false;

// Bolha
pub const ISLAND_BUBBLE_SIZE: f32 = 64.0;
pub const ISLAND_BUBBLE_RING: bool = false;
pub const ISLAND_BUBBLE_DOCK: &str = "free";
pub const ISLAND_BUBBLE_OPEN: &str = "center";

// Abertura e repouso em segundos
pub const ISLAND_OPEN: &str = "hover";
pub const ISLAND_OPEN_DELAY: f32 = 0.2;
pub const ISLAND_CLOSE_DELAY: f32 = 0.5;
pub const ISLAND_TRACK_SECONDS: f32 = 3.0;
pub const ISLAND_IDLE: &str = "shrink";
pub const ISLAND_IDLE_SECONDS: f32 = 8.0;

// Efeitos: estilo, cores A e B e período em segundos
pub const FX_BUTTONS: &str = "metro_buttons";
pub const FX_BUTTONS_A: &str = "#FF6A00";
pub const FX_BUTTONS_B: &str = "#D91A6B";
pub const FX_BUTTONS_PERIOD: f32 = 4.0;
pub const FX_PROGRESS: &str = "metro_progress";
pub const FX_PROGRESS_A: &str = "#FF6A00";
pub const FX_PROGRESS_B: &str = "#D91A6B";
pub const FX_PROGRESS_PERIOD: f32 = 4.0;
pub const FX_COVER: &str = "metro_cover";
pub const FX_COVER_A: &str = "#FF6A00";
pub const FX_COVER_B: &str = "#D91A6B";
pub const FX_COVER_PERIOD: f32 = 4.0;
pub const FX_MOTION: &str = "shutter";
pub const FX_MOTION_A: &str = "#FF6A00";
pub const FX_MOTION_B: &str = "#D91A6B";
pub const FX_MOTION_PERIOD: f32 = 4.0;
