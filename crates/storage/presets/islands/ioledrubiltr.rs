// Sonivitra · v2 · OLED Letra Rubi Karaokê
// Layout espelhado OLED Rubi (#000000 + #FF1E42): capa à direita com botões no hover, título amplo à esquerda e 3 linhas grandes em Foco.
// Retângulos em DIP [x, y, largura, altura]. Uma constante por linha.
pub const SONIVITRA: u32 = 2;
pub const KIND: &str = "island";
pub const NAME: &str = "OLED Letra Rubi Karaokê";
pub const SIZE: [f32; 2] = [478.0, 290.0];
pub const FONT: &str = "";

// Tema e controles
pub const UI_THEME: &str = "dark";
pub const UI_COLORS: &str = "brand";
pub const UI_BAR_ORDER: &str = "low-high";
pub const UI_CONTROLS: &str = "cover";

// Cores em #RRGGBB. Uma string vazia usa a paleta.
pub const COLOR_BACKGROUND: &str = "#000000";
pub const COLOR_TEXT: &str = "#FFFFFF";
pub const COLOR_TITLE: &str = "";
pub const COLOR_ARTIST: &str = "#C499A3";
pub const COLOR_LYRICS: &str = "#FFFFFF";
pub const COLOR_HIGHLIGHT: &str = "#FF1E42";
pub const COLOR_ROMAN: &str = "#FDA4AF";
pub const COLOR_SPECTRUM: &str = "#FF1E42";
pub const COLOR_BUTTONS: &str = "#FF1E42";

// Fundo
pub const BG_OPACITY: f32 = 1.0;
pub const BG_RADIUS: f32 = 24.0;
pub const BG_BLUR: bool = false;
pub const BG_SHAPE: &str = "squircle";
pub const BG_BORDER_WIDTH: f32 = 1.0;
pub const BG_BORDER_COLOR: &str = "#FF1E42";
pub const BG_BORDER_OPACITY: f32 = 0.22;

// Capa
pub const COVER_VISIBLE: bool = true;
pub const COVER_RECT: [f32; 4] = [356.0, 18.0, 104.0, 104.0];
pub const COVER_SHAPE: &str = "rounded";
pub const COVER_RADIUS: f32 = 20.0;
pub const COVER_GLOW: bool = true;
pub const COVER_SPIN: bool = false;
pub const COVER_RING: bool = false;

// Título
pub const TITLE_VISIBLE: bool = true;
pub const TITLE_RECT: [f32; 4] = [18.0, 20.0, 324.0, 26.0];
pub const TITLE_SIZE: f32 = 19.0;
pub const TITLE_ALIGN: &str = "left";
pub const TITLE_BOLD: bool = true;

// Artista
pub const ARTIST_VISIBLE: bool = true;
pub const ARTIST_RECT: [f32; 4] = [18.0, 48.0, 324.0, 20.0];
pub const ARTIST_SIZE: f32 = 13.0;
pub const ARTIST_ALIGN: &str = "left";
pub const ARTIST_BOLD: bool = false;

// Letra
pub const LYRICS_VISIBLE: bool = true;
pub const LYRICS_RECT: [f32; 4] = [18.0, 136.0, 442.0, 136.0];
pub const LYRICS_SIZE: f32 = 18.0;
pub const LYRICS_ALIGN: &str = "left";
pub const LYRICS_BOLD: bool = true;
pub const LYRICS_SINGLE: bool = false;

// Espectro
pub const SPECTRUM_VISIBLE: bool = false;
pub const SPECTRUM_RECT: [f32; 4] = [18.0, 136.0, 442.0, 24.0];
pub const SPECTRUM_STYLE: &str = "bars";
pub const SPECTRUM_BANDS: u32 = 32;
pub const SPECTRUM_GAP: f32 = 2.0;
pub const SPECTRUM_PEAKS: bool = false;
pub const SPECTRUM_SENSITIVITY: f32 = 1.0;

// Progresso
pub const PROGRESS_VISIBLE: bool = true;
pub const PROGRESS_RECT: [f32; 4] = [18.0, 82.0, 324.0, 28.0];
pub const PROGRESS_STYLE: &str = "gradient";
pub const PROGRESS_KNOB: bool = true;
pub const PROGRESS_TIMES: bool = true;

// Botões
pub const BUTTONS_STYLE: &str = "capsule";
pub const BUTTONS_SIZE: f32 = 100.0;
pub const PREVIOUS_VISIBLE: bool = true;
pub const PREVIOUS_RECT: [f32; 4] = [359.5, 52.5, 31.0, 35.0];
pub const PLAY_VISIBLE: bool = true;
pub const PLAY_RECT: [f32; 4] = [392.5, 52.5, 31.0, 35.0];
pub const NEXT_VISIBLE: bool = true;
pub const NEXT_RECT: [f32; 4] = [425.5, 52.5, 31.0, 35.0];

// Ilha recolhida
pub const ISLAND_MODE: &str = "line";
pub const ISLAND_ANIM: &str = "zoom";
pub const ISLAND_POSITION: &str = "top";
pub const ISLAND_SCALE: f32 = 1.0;
pub const ISLAND_WIDTH: f32 = 1.8;
pub const ISLAND_HEIGHT: f32 = 42.0;
pub const ISLAND_ROUNDNESS: f32 = 1.0;
pub const ISLAND_COLOR: &str = "black";
pub const ISLAND_COLLAPSED_OPACITY: f32 = 1.0;

// Linha e notch
pub const ISLAND_COVER: bool = true;
pub const ISLAND_SPECTRUM: bool = true;
pub const ISLAND_COVER_RIGHT: bool = true;
pub const ISLAND_SPECTRUM_LEFT: bool = true;
pub const ISLAND_SPECTRUM_BARS: u32 = 5;
pub const ISLAND_SPECTRUM_STYLE: &str = "rise";
pub const ISLAND_SPECTRUM_COLOR: &str = "accent";
pub const ISLAND_LINE_TEXT: bool = true;
pub const ISLAND_LINE_CENTER: bool = true;
pub const ISLAND_LINE_MIDDLE: bool = true;
pub const ISLAND_TEXT_COLOR: &str = "#FFFFFF";
pub const ISLAND_HIGHLIGHT_COLOR: &str = "#FF1E42";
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
pub const FX_BUTTONS: &str = "material_buttons";
pub const FX_BUTTONS_A: &str = "#FF1E42";
pub const FX_BUTTONS_B: &str = "#FF6B6B";
pub const FX_BUTTONS_PERIOD: f32 = 4.0;
pub const FX_PROGRESS: &str = "braid";
pub const FX_PROGRESS_A: &str = "#FF1E42";
pub const FX_PROGRESS_B: &str = "#FF8A00";
pub const FX_PROGRESS_PERIOD: f32 = 4.5;
pub const FX_MOTION: &str = "eclipse";
pub const FX_MOTION_A: &str = "#FF1E42";
pub const FX_MOTION_B: &str = "#FF6B6B";
pub const FX_MOTION_PERIOD: f32 = 4.0;
pub const FX_LYRICS: &str = "focus";
pub const FX_LYRICS_A: &str = "#FF1E42";
pub const FX_LYRICS_B: &str = "#FF8A00";
pub const FX_LYRICS_PERIOD: f32 = 4.0;
