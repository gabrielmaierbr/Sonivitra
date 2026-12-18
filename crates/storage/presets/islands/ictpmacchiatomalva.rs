// Sonivitra · v2 · Ilha Macchiato Dock Malva
// Ilha Macchiato ancorada embaixo (bottom) em Malva #C6A0F6 + Rosa #F5BDE6, botões na capa (cover) e abertura Horizonte.
// Retângulos em DIP [x, y, largura, altura]. Uma constante por linha.
pub const SONIVITRA: u32 = 2;
pub const KIND: &str = "island";
pub const NAME: &str = "Ilha Macchiato Dock Malva";
pub const SIZE: [f32; 2] = [436.0, 150.0];
pub const FONT: &str = "";

// Tema e controles
pub const UI_THEME: &str = "dark";
pub const UI_COLORS: &str = "brand";
pub const UI_BAR_ORDER: &str = "low-high";
pub const UI_CONTROLS: &str = "cover";

// Cores em #RRGGBB. Uma string vazia usa a paleta.
pub const COLOR_BACKGROUND: &str = "#1E2030";
pub const COLOR_TEXT: &str = "#CAD3F5";
pub const COLOR_TITLE: &str = "";
pub const COLOR_ARTIST: &str = "#B8C0E0";
pub const COLOR_LYRICS: &str = "#F4DBD6";
pub const COLOR_HIGHLIGHT: &str = "#C6A0F6";
pub const COLOR_ROMAN: &str = "#91D7E3";
pub const COLOR_SPECTRUM: &str = "#F5BDE6";
pub const COLOR_BUTTONS: &str = "#C6A0F6";

// Fundo
pub const BG_OPACITY: f32 = 0.95;
pub const BG_RADIUS: f32 = 22.0;
pub const BG_BLUR: bool = true;
pub const BG_SHAPE: &str = "rounded";

// Capa
pub const COVER_VISIBLE: bool = true;
pub const COVER_RECT: [f32; 4] = [16.0, 17.0, 116.0, 116.0];
pub const COVER_SHAPE: &str = "rounded";
pub const COVER_RADIUS: f32 = 24.0;
pub const COVER_GLOW: bool = false;
pub const COVER_SPIN: bool = false;
pub const COVER_RING: bool = false;

// Título
pub const TITLE_VISIBLE: bool = true;
pub const TITLE_RECT: [f32; 4] = [148.0, 18.0, 272.0, 24.0];
pub const TITLE_SIZE: f32 = 18.0;
pub const TITLE_ALIGN: &str = "left";
pub const TITLE_BOLD: bool = true;

// Artista
pub const ARTIST_VISIBLE: bool = true;
pub const ARTIST_RECT: [f32; 4] = [148.0, 42.0, 272.0, 18.0];
pub const ARTIST_SIZE: f32 = 12.5;
pub const ARTIST_ALIGN: &str = "left";
pub const ARTIST_BOLD: bool = false;

// Letra
pub const LYRICS_VISIBLE: bool = true;
pub const LYRICS_RECT: [f32; 4] = [148.0, 66.0, 272.0, 32.0];
pub const LYRICS_SIZE: f32 = 17.5;
pub const LYRICS_ALIGN: &str = "left";
pub const LYRICS_BOLD: bool = true;
pub const LYRICS_SINGLE: bool = true;

// Espectro
pub const SPECTRUM_VISIBLE: bool = false;
pub const SPECTRUM_RECT: [f32; 4] = [148.0, 66.0, 272.0, 32.0];
pub const SPECTRUM_STYLE: &str = "bars";
pub const SPECTRUM_BANDS: u32 = 32;
pub const SPECTRUM_GAP: f32 = 2.0;
pub const SPECTRUM_PEAKS: bool = false;
pub const SPECTRUM_SENSITIVITY: f32 = 1.0;

// Progresso
pub const PROGRESS_VISIBLE: bool = true;
pub const PROGRESS_RECT: [f32; 4] = [148.0, 106.0, 272.0, 26.0];
pub const PROGRESS_STYLE: &str = "wavy";
pub const PROGRESS_KNOB: bool = false;
pub const PROGRESS_TIMES: bool = true;

// Botões
pub const BUTTONS_STYLE: &str = "capsule";
pub const BUTTONS_SIZE: f32 = 100.0;
pub const PREVIOUS_VISIBLE: bool = true;
pub const PREVIOUS_RECT: [f32; 4] = [22.0, 56.0, 34.0, 38.0];
pub const PLAY_VISIBLE: bool = true;
pub const PLAY_RECT: [f32; 4] = [57.0, 56.0, 34.0, 38.0];
pub const NEXT_VISIBLE: bool = true;
pub const NEXT_RECT: [f32; 4] = [92.0, 56.0, 34.0, 38.0];

// Ilha recolhida
pub const ISLAND_MODE: &str = "line";
pub const ISLAND_ANIM: &str = "unfold";
pub const ISLAND_POSITION: &str = "bottom";
pub const ISLAND_SCALE: f32 = 1.0;
pub const ISLAND_WIDTH: f32 = 1.28;
pub const ISLAND_ROUNDNESS: f32 = 1.0;
pub const ISLAND_COLOR: &str = "black";
pub const ISLAND_COLLAPSED_OPACITY: f32 = 0.96;

// Linha e notch
pub const ISLAND_COVER: bool = true;
pub const ISLAND_SPECTRUM: bool = true;
pub const ISLAND_SPECTRUM_BARS: u32 = 6;
pub const ISLAND_SPECTRUM_STYLE: &str = "dots";
pub const ISLAND_SPECTRUM_COLOR: &str = "accent";
pub const ISLAND_LINE_TEXT: bool = true;
pub const ISLAND_LINE_CENTER: bool = true;
pub const ISLAND_TEXT_COLOR: &str = "#F4DBD6";
pub const ISLAND_HIGHLIGHT_COLOR: &str = "#C6A0F6";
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
pub const FX_BUTTONS: &str = "ctp_macchiato_buttons";
pub const FX_BUTTONS_A: &str = "#C6A0F6";
pub const FX_BUTTONS_B: &str = "#F5BDE6";
pub const FX_BUTTONS_PERIOD: f32 = 4.0;
pub const FX_PROGRESS: &str = "ctp_macchiato_progress";
pub const FX_PROGRESS_A: &str = "#C6A0F6";
pub const FX_PROGRESS_B: &str = "#8BD5CA";
pub const FX_PROGRESS_PERIOD: f32 = 4.0;
pub const FX_COVER: &str = "ctp_macchiato_cover";
pub const FX_COVER_A: &str = "#C6A0F6";
pub const FX_COVER_B: &str = "#F5BDE6";
pub const FX_COVER_PERIOD: f32 = 4.0;
pub const FX_MOTION: &str = "ctp_macchiato_motion";
pub const FX_MOTION_A: &str = "#C6A0F6";
pub const FX_MOTION_B: &str = "#F5BDE6";
pub const FX_MOTION_PERIOD: f32 = 4.0;
pub const FX_LYRICS: &str = "ctp_macchiato_lyrics";
pub const FX_LYRICS_A: &str = "#C6A0F6";
pub const FX_LYRICS_B: &str = "#F5BDE6";
pub const FX_LYRICS_PERIOD: f32 = 4.0;
