// Sonivitra · v2 · Metro Zune Âmbar
// Homenagem ao Zune HD e Windows Phone 7: tipografia Bahnschrift, âmbar e magenta.
// Retângulos em DIP [x, y, largura, altura]. Uma constante por linha.
pub const SONIVITRA: u32 = 2;
pub const KIND: &str = "widget";
pub const NAME: &str = "Metro Zune Âmbar";
pub const SIZE: [f32; 2] = [448.0, 146.0];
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
pub const COVER_RECT: [f32; 4] = [0.0, 0.0, 146.0, 146.0];
pub const COVER_SHAPE: &str = "square";
pub const COVER_RADIUS: f32 = 0.0;
pub const COVER_GLOW: bool = false;
pub const COVER_SPIN: bool = false;
pub const COVER_RING: bool = false;

// Título
pub const TITLE_VISIBLE: bool = true;
pub const TITLE_RECT: [f32; 4] = [162.0, 14.0, 152.0, 28.0];
pub const TITLE_SIZE: f32 = 21.0;
pub const TITLE_ALIGN: &str = "left";
pub const TITLE_BOLD: bool = true;

// Artista
pub const ARTIST_VISIBLE: bool = true;
pub const ARTIST_RECT: [f32; 4] = [162.0, 42.0, 152.0, 18.0];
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
pub const SPECTRUM_RECT: [f32; 4] = [162.0, 66.0, 270.0, 42.0];
pub const SPECTRUM_STYLE: &str = "blocks";
pub const SPECTRUM_BANDS: u32 = 36;
pub const SPECTRUM_GAP: f32 = 2.0;
pub const SPECTRUM_PEAKS: bool = true;
pub const SPECTRUM_SENSITIVITY: f32 = 1.15;

// Progresso
pub const PROGRESS_VISIBLE: bool = true;
pub const PROGRESS_RECT: [f32; 4] = [162.0, 114.0, 270.0, 20.0];
pub const PROGRESS_STYLE: &str = "line";
pub const PROGRESS_KNOB: bool = false;
pub const PROGRESS_TIMES: bool = false;

// Botões
pub const BUTTONS_STYLE: &str = "minimal";
pub const BUTTONS_SIZE: f32 = 100.0;
pub const PREVIOUS_VISIBLE: bool = true;
pub const PREVIOUS_RECT: [f32; 4] = [320.0, 14.0, 36.0, 36.0];
pub const PLAY_VISIBLE: bool = true;
pub const PLAY_RECT: [f32; 4] = [358.0, 14.0, 38.0, 36.0];
pub const NEXT_VISIBLE: bool = true;
pub const NEXT_RECT: [f32; 4] = [398.0, 14.0, 36.0, 36.0];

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
