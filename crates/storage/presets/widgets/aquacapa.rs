// Sonivitra · v2 · Aqua Capa-Hover Letras
// Aqua macOS com botões DENTRO da capa ao passar o mouse (UI_CONTROLS=cover), 3 linhas de letra e tempos.
// Retângulos em DIP [x, y, largura, altura]. Uma constante por linha.
pub const SONIVITRA: u32 = 2;
pub const KIND: &str = "widget";
pub const NAME: &str = "Aqua Capa-Hover Letras";
pub const SIZE: [f32; 2] = [436.0, 230.0];
pub const FONT: &str = "";

// Tema e controles
pub const UI_THEME: &str = "dark";
pub const UI_COLORS: &str = "brand";
pub const UI_BAR_ORDER: &str = "low-high";
pub const UI_CONTROLS: &str = "cover";

// Cores em #RRGGBB. Uma string vazia usa a paleta.
pub const COLOR_BACKGROUND: &str = "#24232A";
pub const COLOR_TEXT: &str = "#FCFBFF";
pub const COLOR_TITLE: &str = "";
pub const COLOR_ARTIST: &str = "#C7C4CC";
pub const COLOR_LYRICS: &str = "#F3F2FF";
pub const COLOR_HIGHLIGHT: &str = "#FFD1CA";
pub const COLOR_ROMAN: &str = "#C7C4CC";
pub const COLOR_SPECTRUM: &str = "#FFD1CA";
pub const COLOR_BUTTONS: &str = "#FFD1CA";

// Fundo
pub const BG_OPACITY: f32 = 0.94;
pub const BG_RADIUS: f32 = 24.0;
pub const BG_BLUR: bool = true;
pub const BG_SHAPE: &str = "rounded";

// Capa
pub const COVER_VISIBLE: bool = true;
pub const COVER_RECT: [f32; 4] = [16.0, 16.0, 112.0, 112.0];
pub const COVER_SHAPE: &str = "rounded";
pub const COVER_RADIUS: f32 = 22.0;
pub const COVER_GLOW: bool = false;
pub const COVER_SPIN: bool = false;
pub const COVER_RING: bool = false;

// Título
pub const TITLE_VISIBLE: bool = true;
pub const TITLE_RECT: [f32; 4] = [144.0, 16.0, 276.0, 24.0];
pub const TITLE_SIZE: f32 = 17.5;
pub const TITLE_ALIGN: &str = "left";
pub const TITLE_BOLD: bool = true;

// Artista
pub const ARTIST_VISIBLE: bool = true;
pub const ARTIST_RECT: [f32; 4] = [144.0, 40.0, 276.0, 18.0];
pub const ARTIST_SIZE: f32 = 12.5;
pub const ARTIST_ALIGN: &str = "left";
pub const ARTIST_BOLD: bool = false;

// Letra
pub const LYRICS_VISIBLE: bool = true;
pub const LYRICS_RECT: [f32; 4] = [144.0, 64.0, 276.0, 116.0];
pub const LYRICS_SIZE: f32 = 16.5;
pub const LYRICS_ALIGN: &str = "left";
pub const LYRICS_BOLD: bool = true;
pub const LYRICS_SINGLE: bool = false;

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
pub const PROGRESS_RECT: [f32; 4] = [16.0, 188.0, 404.0, 28.0];
pub const PROGRESS_STYLE: &str = "thick";
pub const PROGRESS_KNOB: bool = false;
pub const PROGRESS_TIMES: bool = true;

// Botões
pub const BUTTONS_STYLE: &str = "minimal";
pub const BUTTONS_SIZE: f32 = 100.0;
pub const PREVIOUS_VISIBLE: bool = true;
pub const PREVIOUS_RECT: [f32; 4] = [22.0, 54.0, 32.0, 36.0];
pub const PLAY_VISIBLE: bool = true;
pub const PLAY_RECT: [f32; 4] = [56.0, 54.0, 32.0, 36.0];
pub const NEXT_VISIBLE: bool = true;
pub const NEXT_RECT: [f32; 4] = [90.0, 54.0, 32.0, 36.0];

// Efeitos: estilo, cores A e B e período em segundos
pub const FX_BUTTONS: &str = "aqua_buttons";
pub const FX_BUTTONS_A: &str = "#FFD1CA";
pub const FX_BUTTONS_B: &str = "#F38397";
pub const FX_BUTTONS_PERIOD: f32 = 4.0;
pub const FX_PROGRESS: &str = "aqua_progress";
pub const FX_PROGRESS_A: &str = "#FFD1CA";
pub const FX_PROGRESS_B: &str = "#F38397";
pub const FX_PROGRESS_PERIOD: f32 = 4.0;
pub const FX_COVER: &str = "aqua_cover";
pub const FX_COVER_A: &str = "#FFD1CA";
pub const FX_COVER_B: &str = "#F38397";
pub const FX_COVER_PERIOD: f32 = 4.0;
pub const FX_LYRICS: &str = "aqua_lyrics";
pub const FX_LYRICS_A: &str = "#FFD1CA";
pub const FX_LYRICS_B: &str = "#F38397";
pub const FX_LYRICS_PERIOD: f32 = 4.0;
