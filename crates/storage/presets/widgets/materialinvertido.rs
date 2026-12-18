// Sonivitra · v2 · Material Invertido
// Layout invertido: botões verticais cápsula à esquerda, letra + onda no centro e capa folha à direita.
// Retângulos em DIP [x, y, largura, altura]. Uma constante por linha.
pub const SONIVITRA: u32 = 2;
pub const KIND: &str = "widget";
pub const NAME: &str = "Material Invertido";
pub const SIZE: [f32; 2] = [460.0, 158.0];
pub const FONT: &str = "";

// Tema e controles
pub const UI_THEME: &str = "dark";
pub const UI_COLORS: &str = "brand";
pub const UI_BAR_ORDER: &str = "low-high";
pub const UI_CONTROLS: &str = "inline";

// Cores em #RRGGBB. Uma string vazia usa a paleta.
pub const COLOR_BACKGROUND: &str = "#211D29";
pub const COLOR_TEXT: &str = "#FCFBFF";
pub const COLOR_TITLE: &str = "";
pub const COLOR_ARTIST: &str = "#C7C4CC";
pub const COLOR_LYRICS: &str = "#F3F2FF";
pub const COLOR_HIGHLIGHT: &str = "#D0BCFF";
pub const COLOR_SPECTRUM: &str = "#D0BCFF";
pub const COLOR_BUTTONS: &str = "#D0BCFF";

// Fundo
pub const BG_OPACITY: f32 = 1.0;
pub const BG_RADIUS: f32 = 34.0;
pub const BG_BLUR: bool = false;
pub const BG_SHAPE: &str = "rounded";

// Capa
pub const COVER_VISIBLE: bool = true;
pub const COVER_RECT: [f32; 4] = [324.0, 19.0, 120.0, 120.0];
pub const COVER_SHAPE: &str = "rounded";
pub const COVER_RADIUS: f32 = 34.0;
pub const COVER_GLOW: bool = false;
pub const COVER_SPIN: bool = false;
pub const COVER_RING: bool = false;

// Título
pub const TITLE_VISIBLE: bool = true;
pub const TITLE_RECT: [f32; 4] = [76.0, 20.0, 234.0, 24.0];
pub const TITLE_SIZE: f32 = 17.5;
pub const TITLE_ALIGN: &str = "right";
pub const TITLE_BOLD: bool = true;

// Artista
pub const ARTIST_VISIBLE: bool = true;
pub const ARTIST_RECT: [f32; 4] = [76.0, 44.0, 234.0, 18.0];
pub const ARTIST_SIZE: f32 = 12.5;
pub const ARTIST_ALIGN: &str = "right";
pub const ARTIST_BOLD: bool = false;

// Letra
pub const LYRICS_VISIBLE: bool = true;
pub const LYRICS_RECT: [f32; 4] = [76.0, 68.0, 234.0, 38.0];
pub const LYRICS_SIZE: f32 = 17.5;
pub const LYRICS_ALIGN: &str = "right";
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
pub const PROGRESS_RECT: [f32; 4] = [76.0, 118.0, 234.0, 22.0];
pub const PROGRESS_STYLE: &str = "wavy";
pub const PROGRESS_KNOB: bool = false;
pub const PROGRESS_TIMES: bool = false;

// Botões
pub const BUTTONS_STYLE: &str = "capsule";
pub const BUTTONS_SIZE: f32 = 100.0;
pub const PREVIOUS_VISIBLE: bool = true;
pub const PREVIOUS_RECT: [f32; 4] = [16.0, 18.0, 44.0, 38.0];
pub const PLAY_VISIBLE: bool = true;
pub const PLAY_RECT: [f32; 4] = [16.0, 60.0, 44.0, 38.0];
pub const NEXT_VISIBLE: bool = true;
pub const NEXT_RECT: [f32; 4] = [16.0, 102.0, 44.0, 38.0];

// Efeitos: estilo, cores A e B e período em segundos
pub const FX_BUTTONS: &str = "material_buttons";
pub const FX_BUTTONS_A: &str = "#D0BCFF";
pub const FX_BUTTONS_B: &str = "#9971E2";
pub const FX_BUTTONS_PERIOD: f32 = 4.0;
pub const FX_PROGRESS: &str = "material_progress";
pub const FX_PROGRESS_A: &str = "#D0BCFF";
pub const FX_PROGRESS_B: &str = "#9971E2";
pub const FX_PROGRESS_PERIOD: f32 = 4.0;
pub const FX_COVER: &str = "material_cover";
pub const FX_COVER_A: &str = "#D0BCFF";
pub const FX_COVER_B: &str = "#9971E2";
pub const FX_COVER_PERIOD: f32 = 4.0;
pub const FX_LYRICS: &str = "material_lyrics";
pub const FX_LYRICS_A: &str = "#D0BCFF";
pub const FX_LYRICS_B: &str = "#9971E2";
pub const FX_LYRICS_PERIOD: f32 = 4.0;
