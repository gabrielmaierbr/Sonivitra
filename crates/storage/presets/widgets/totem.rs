// Sonivitra · v2 · Totem Karaokê
// Totem vertical de karaokê (268x388): capa Arco no topo, 3 linhas grandes centradas em Aquarela, Trança e Satélites.
// Retângulos em DIP [x, y, largura, altura]. Uma constante por linha.
pub const SONIVITRA: u32 = 2;
pub const KIND: &str = "widget";
pub const NAME: &str = "Totem Karaokê";
pub const SIZE: [f32; 2] = [268.0, 408.0];
pub const FONT: &str = "";

// Tema e controles
pub const UI_THEME: &str = "dark";
pub const UI_COLORS: &str = "brand";
pub const UI_BAR_ORDER: &str = "low-high";
pub const UI_CONTROLS: &str = "inline";

// Cores em #RRGGBB. Uma string vazia usa a paleta.
pub const COLOR_BACKGROUND: &str = "#171326";
pub const COLOR_TEXT: &str = "#FFF9FF";
pub const COLOR_TITLE: &str = "";
pub const COLOR_ARTIST: &str = "#C7B9E0";
pub const COLOR_LYRICS: &str = "#FAF5FF";
pub const COLOR_HIGHLIGHT: &str = "#F472B6";
pub const COLOR_ROMAN: &str = "#C7B9E0";
pub const COLOR_SPECTRUM: &str = "#60CDFF";
pub const COLOR_BUTTONS: &str = "#E8B8FF";

// Fundo
pub const BG_OPACITY: f32 = 0.94;
pub const BG_RADIUS: f32 = 24.0;
pub const BG_BLUR: bool = true;
pub const BG_SHAPE: &str = "rounded";

// Capa
pub const COVER_VISIBLE: bool = true;
pub const COVER_RECT: [f32; 4] = [64.0, 18.0, 140.0, 126.0];
pub const COVER_SHAPE: &str = "rounded";
pub const COVER_RADIUS: f32 = 20.0;
pub const COVER_GLOW: bool = true;
pub const COVER_SPIN: bool = false;
pub const COVER_RING: bool = false;

// Título
pub const TITLE_VISIBLE: bool = true;
pub const TITLE_RECT: [f32; 4] = [18.0, 152.0, 232.0, 24.0];
pub const TITLE_SIZE: f32 = 18.0;
pub const TITLE_ALIGN: &str = "center";
pub const TITLE_BOLD: bool = true;

// Artista
pub const ARTIST_VISIBLE: bool = true;
pub const ARTIST_RECT: [f32; 4] = [18.0, 176.0, 232.0, 18.0];
pub const ARTIST_SIZE: f32 = 12.5;
pub const ARTIST_ALIGN: &str = "center";
pub const ARTIST_BOLD: bool = false;

// Letra
pub const LYRICS_VISIBLE: bool = true;
pub const LYRICS_RECT: [f32; 4] = [16.0, 202.0, 236.0, 116.0];
pub const LYRICS_SIZE: f32 = 16.5;
pub const LYRICS_ALIGN: &str = "center";
pub const LYRICS_BOLD: bool = true;
pub const LYRICS_SINGLE: bool = false;

// Espectro
pub const SPECTRUM_VISIBLE: bool = false;
pub const SPECTRUM_RECT: [f32; 4] = [16.0, 62.0, 252.0, 34.0];
pub const SPECTRUM_STYLE: &str = "bars";
pub const SPECTRUM_BANDS: u32 = 32;
pub const SPECTRUM_GAP: f32 = 2.0;
pub const SPECTRUM_PEAKS: bool = false;
pub const SPECTRUM_SENSITIVITY: f32 = 1.0;

// Progresso
pub const PROGRESS_VISIBLE: bool = true;
pub const PROGRESS_RECT: [f32; 4] = [22.0, 324.0, 224.0, 22.0];
pub const PROGRESS_STYLE: &str = "wavy";
pub const PROGRESS_KNOB: bool = false;
pub const PROGRESS_TIMES: bool = false;

// Botões
pub const BUTTONS_STYLE: &str = "fluent";
pub const BUTTONS_SIZE: f32 = 100.0;
pub const PREVIOUS_VISIBLE: bool = true;
pub const PREVIOUS_RECT: [f32; 4] = [56.0, 354.0, 44.0, 40.0];
pub const PLAY_VISIBLE: bool = true;
pub const PLAY_RECT: [f32; 4] = [112.0, 352.0, 44.0, 42.0];
pub const NEXT_VISIBLE: bool = true;
pub const NEXT_RECT: [f32; 4] = [168.0, 354.0, 44.0, 40.0];

// Efeitos: estilo, cores A e B e período em segundos
pub const FX_BUTTONS: &str = "satellite";
pub const FX_BUTTONS_A: &str = "#F472B6";
pub const FX_BUTTONS_B: &str = "#60CDFF";
pub const FX_BUTTONS_PERIOD: f32 = 4.0;
pub const FX_PROGRESS: &str = "braid";
pub const FX_PROGRESS_A: &str = "#F472B6";
pub const FX_PROGRESS_B: &str = "#60CDFF";
pub const FX_PROGRESS_PERIOD: f32 = 4.0;
pub const FX_COVER: &str = "arch";
pub const FX_COVER_A: &str = "#F472B6";
pub const FX_COVER_B: &str = "#A78BFA";
pub const FX_COVER_PERIOD: f32 = 4.0;
pub const FX_LYRICS: &str = "wash";
pub const FX_LYRICS_A: &str = "#F472B6";
pub const FX_LYRICS_B: &str = "#60CDFF";
pub const FX_LYRICS_PERIOD: f32 = 4.0;
