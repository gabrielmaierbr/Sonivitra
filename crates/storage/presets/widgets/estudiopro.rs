// Sonivitra · v3 · Estúdio Pro v3
// Widget de mesa v3 completo: Aleatório, Repetir, espectro, letra, tempos e capa inclinada 356°.
// Retângulos em DIP [x, y, largura, altura]. Uma constante por linha.
pub const SONIVITRA: u32 = 3;
pub const KIND: &str = "widget";
pub const NAME: &str = "Estúdio Pro v3";
pub const SIZE: [f32; 2] = [484.0, 176.0];
pub const FONT: &str = "";

// Tema e controles
pub const UI_THEME: &str = "dark";
pub const UI_COLORS: &str = "brand";
pub const UI_BAR_ORDER: &str = "low-high";
pub const UI_CONTROLS: &str = "inline";

// Cores em #RRGGBB. Uma string vazia usa a paleta.
pub const COLOR_BACKGROUND: &str = "#141622";
pub const COLOR_TEXT: &str = "#F8FAFF";
pub const COLOR_TITLE: &str = "";
pub const COLOR_ARTIST: &str = "#A7B1C9";
pub const COLOR_LYRICS: &str = "#EAEFFF";
pub const COLOR_HIGHLIGHT: &str = "#66D9FF";
pub const COLOR_SPECTRUM: &str = "#7C6CFF";
pub const COLOR_BUTTONS: &str = "#8CE0FF";

// Fundo
pub const BG_OPACITY: f32 = 0.94;
pub const BG_RADIUS: f32 = 22.0;
pub const BG_BLUR: bool = true;
pub const BG_SHAPE: &str = "rounded";

// Capa
pub const COVER_VISIBLE: bool = true;
pub const COVER_RECT: [f32; 4] = [22.0, 22.0, 130.0, 130.0];
pub const COVER_SHAPE: &str = "rounded";
pub const COVER_RADIUS: f32 = 16.0;
pub const COVER_GLOW: bool = true;
pub const COVER_SPIN: bool = false;
pub const COVER_RING: bool = false;

// Título
pub const TITLE_VISIBLE: bool = true;
pub const TITLE_RECT: [f32; 4] = [172.0, 18.0, 294.0, 26.0];
pub const TITLE_SIZE: f32 = 19.0;
pub const TITLE_ALIGN: &str = "left";
pub const TITLE_BOLD: bool = true;

// Artista
pub const ARTIST_VISIBLE: bool = true;
pub const ARTIST_RECT: [f32; 4] = [172.0, 44.0, 294.0, 18.0];
pub const ARTIST_SIZE: f32 = 13.0;
pub const ARTIST_ALIGN: &str = "left";
pub const ARTIST_BOLD: bool = false;

// Letra
pub const LYRICS_VISIBLE: bool = true;
pub const LYRICS_RECT: [f32; 4] = [172.0, 68.0, 294.0, 26.0];
pub const LYRICS_SIZE: f32 = 16.0;
pub const LYRICS_ALIGN: &str = "left";
pub const LYRICS_BOLD: bool = true;
pub const LYRICS_SINGLE: bool = true;

// Espectro
pub const SPECTRUM_VISIBLE: bool = true;
pub const SPECTRUM_RECT: [f32; 4] = [172.0, 96.0, 294.0, 22.0];
pub const SPECTRUM_STYLE: &str = "mirrored";
pub const SPECTRUM_BANDS: u32 = 36;
pub const SPECTRUM_GAP: f32 = 2.0;
pub const SPECTRUM_PEAKS: bool = false;
pub const SPECTRUM_SENSITIVITY: f32 = 1.0;

// Progresso
pub const PROGRESS_VISIBLE: bool = true;
pub const PROGRESS_RECT: [f32; 4] = [172.0, 120.0, 294.0, 14.0];
pub const PROGRESS_STYLE: &str = "gradient";
pub const PROGRESS_KNOB: bool = false;
pub const PROGRESS_TIMES: bool = false;

// Botões
pub const BUTTONS_STYLE: &str = "fluent";
pub const BUTTONS_SIZE: f32 = 100.0;
pub const PREVIOUS_VISIBLE: bool = true;
pub const PREVIOUS_RECT: [f32; 4] = [256.0, 136.0, 38.0, 32.0];
pub const PLAY_VISIBLE: bool = true;
pub const PLAY_RECT: [f32; 4] = [300.0, 134.0, 42.0, 34.0];
pub const NEXT_VISIBLE: bool = true;
pub const NEXT_RECT: [f32; 4] = [348.0, 136.0, 38.0, 32.0];

// Recursos v3 (Sonivitra 1.3.0+): aleatório, repetir, camadas e giro
pub const SHUFFLE_VISIBLE: bool = true;
pub const SHUFFLE_RECT: [f32; 4] = [204.0, 136.0, 36.0, 32.0];
pub const REPEAT_VISIBLE: bool = true;
pub const REPEAT_RECT: [f32; 4] = [400.0, 136.0, 36.0, 32.0];
pub const LAYERS: &str = "spectrum,cover,title,artist,lyrics,progress,shuffle,previous,play,next,repeat";
pub const ROTATE_COVER: f32 = 356.0;

// Efeitos: estilo, cores A e B e período em segundos
pub const FX_BUTTONS: &str = "satellite";
pub const FX_BUTTONS_A: &str = "#66D9FF";
pub const FX_BUTTONS_B: &str = "#7C6CFF";
pub const FX_BUTTONS_PERIOD: f32 = 4.0;
pub const FX_PROGRESS: &str = "comet";
pub const FX_PROGRESS_A: &str = "#66D9FF";
pub const FX_PROGRESS_B: &str = "#7C6CFF";
pub const FX_PROGRESS_PERIOD: f32 = 4.0;
pub const FX_LYRICS: &str = "glow";
pub const FX_LYRICS_A: &str = "#66D9FF";
pub const FX_LYRICS_B: &str = "#A78BFA";
pub const FX_LYRICS_PERIOD: f32 = 4.0;
