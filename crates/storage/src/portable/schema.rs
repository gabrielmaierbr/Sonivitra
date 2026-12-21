//! Campos aceitos no arquivo: nome da constante, caminho na configuração
//! do programa e tipo. Qualquer outra constante é recusada.

/// Tipo de uma constante.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Ty {
    Bool,
    U32,
    F32,
    /// Número que pode ser negativo.
    Signed,
    Str,
    /// `[f32; 2]`
    Pair,
    /// `[f32; 4]`
    Rect,
}

impl Ty {
    /// Como o tipo é escrito no arquivo.
    pub fn rust(self) -> &'static str {
        match self {
            Self::Bool => "bool",
            Self::U32 => "u32",
            Self::F32 | Self::Signed => "f32",
            Self::Str => "&str",
            Self::Pair => "[f32; 2]",
            Self::Rect => "[f32; 4]",
        }
    }
}

/// Constante, caminho (vazio nos efeitos, que não vão para a configuração
/// atual) e tipo, na ordem em que o arquivo exportado os escreve.
pub const FIELDS: &[(&str, &str, Ty)] = &[
    ("SONIVITRA", "version", Ty::U32),
    ("KIND", "kind", Ty::Str),
    ("NAME", "name", Ty::Str),
    ("SIZE", "design.size", Ty::Pair),
    ("FONT", "design.font", Ty::Str),
    ("OPACITY", "design.opacity", Ty::F32),
    ("OVERFLOW", "design.overflow", Ty::Bool),
    ("ANIMATION_SPEED", "options.animation_speed", Ty::F32),
    ("ROMANIZE", "options.romanize", Ty::Bool),
    ("UI_THEME", "appearance.theme", Ty::Str),
    ("UI_COLORS", "appearance.colors", Ty::Str),
    ("UI_BAR_ORDER", "appearance.bar_order", Ty::Str),
    ("UI_CONTROLS", "appearance.controls", Ty::Str),
    ("UI_MARQUEE_SPEED", "appearance.marquee_speed", Ty::F32),
    ("UI_MARQUEE_PAUSE", "appearance.marquee_pause", Ty::F32),
    ("COLOR_BACKGROUND", "appearance.custom.background", Ty::Str),
    ("COLOR_TEXT", "appearance.custom.text", Ty::Str),
    ("COLOR_TITLE", "appearance.custom.title", Ty::Str),
    ("COLOR_ARTIST", "appearance.custom.artist", Ty::Str),
    ("COLOR_LYRICS", "appearance.custom.lyrics", Ty::Str),
    ("COLOR_HIGHLIGHT", "appearance.custom.highlight", Ty::Str),
    ("COLOR_ROMAN", "appearance.custom.roman", Ty::Str),
    ("COLOR_SPECTRUM", "appearance.custom.spectrum", Ty::Str),
    ("COLOR_BUTTONS", "appearance.custom.buttons", Ty::Str),
    ("BG_OPACITY", "design.background.opacity", Ty::F32),
    ("BG_RADIUS", "design.background.radius", Ty::F32),
    ("BG_BLUR", "design.background.blur", Ty::Bool),
    ("BG_SHAPE", "design.background.shape", Ty::Str),
    ("BG_INSET", "design.background.inset", Ty::Rect),
    ("BG_BORDER_WIDTH", "design.background.border_width", Ty::F32),
    ("BG_BORDER_COLOR", "design.background.border_color", Ty::Str),
    (
        "BG_BORDER_OPACITY",
        "design.background.border_opacity",
        Ty::F32,
    ),
    ("BG_SHADOW", "design.background.shadow", Ty::F32),
    ("COVER_VISIBLE", "design.cover.visible", Ty::Bool),
    ("COVER_RECT", "design.cover.rect", Ty::Rect),
    ("COVER_SHAPE", "design.cover.shape", Ty::Str),
    ("COVER_RADIUS", "design.cover.radius", Ty::F32),
    ("COVER_GLOW", "design.cover.glow", Ty::Bool),
    ("COVER_SPIN", "design.cover.spin", Ty::Bool),
    ("COVER_RING", "design.cover.ring", Ty::Bool),
    ("COVER_RING_BARS", "design.cover.ring_look.bars", Ty::U32),
    (
        "COVER_RING_HEIGHT",
        "design.cover.ring_look.height",
        Ty::F32,
    ),
    ("TITLE_VISIBLE", "design.title.visible", Ty::Bool),
    ("TITLE_RECT", "design.title.rect", Ty::Rect),
    ("TITLE_SIZE", "design.title.size", Ty::F32),
    ("TITLE_ALIGN", "design.title.align", Ty::Str),
    ("TITLE_BOLD", "design.title.bold", Ty::Bool),
    ("ARTIST_VISIBLE", "design.artist.visible", Ty::Bool),
    ("ARTIST_RECT", "design.artist.rect", Ty::Rect),
    ("ARTIST_SIZE", "design.artist.size", Ty::F32),
    ("ARTIST_ALIGN", "design.artist.align", Ty::Str),
    ("ARTIST_BOLD", "design.artist.bold", Ty::Bool),
    ("LYRICS_VISIBLE", "design.lyrics.visible", Ty::Bool),
    ("LYRICS_RECT", "design.lyrics.rect", Ty::Rect),
    ("LYRICS_SIZE", "design.lyrics.size", Ty::F32),
    ("LYRICS_ALIGN", "design.lyrics.align", Ty::Str),
    ("LYRICS_BOLD", "design.lyrics.bold", Ty::Bool),
    ("LYRICS_SINGLE", "design.lyrics.single", Ty::Bool),
    ("LYRICS_STANDARD", "options.lyrics.standard", Ty::Bool),
    ("LYRICS_WORDS", "options.lyrics.word_sync", Ty::Str),
    ("LYRICS_GAPS", "options.lyrics.gaps", Ty::Str),
    ("LYRICS_BLUR", "options.lyrics.blur_neighbors", Ty::Bool),
    ("LYRICS_BLUR_AMOUNT", "options.lyrics.blur_amount", Ty::F32),
    ("SPECTRUM_VISIBLE", "design.spectrum.visible", Ty::Bool),
    ("SPECTRUM_RECT", "design.spectrum.rect", Ty::Rect),
    ("SPECTRUM_STYLE", "design.spectrum.style", Ty::Str),
    ("SPECTRUM_BANDS", "design.spectrum.bands", Ty::U32),
    ("SPECTRUM_GAP", "design.spectrum.gap", Ty::F32),
    ("SPECTRUM_PEAKS", "design.spectrum.peaks", Ty::Bool),
    (
        "SPECTRUM_SENSITIVITY",
        "design.spectrum.sensitivity",
        Ty::F32,
    ),
    ("PROGRESS_VISIBLE", "design.progress.visible", Ty::Bool),
    ("PROGRESS_RECT", "design.progress.rect", Ty::Rect),
    ("PROGRESS_STYLE", "design.progress.style", Ty::Str),
    ("PROGRESS_KNOB", "design.progress.knob", Ty::Bool),
    ("PROGRESS_TIMES", "design.progress.times", Ty::Bool),
    ("BUTTONS_STYLE", "design.buttons.style", Ty::Str),
    ("BUTTONS_SIZE", "design.buttons.size", Ty::F32),
    (
        "PREVIOUS_VISIBLE",
        "design.buttons.previous.visible",
        Ty::Bool,
    ),
    ("PREVIOUS_RECT", "design.buttons.previous.rect", Ty::Rect),
    ("PLAY_VISIBLE", "design.buttons.play.visible", Ty::Bool),
    ("PLAY_RECT", "design.buttons.play.rect", Ty::Rect),
    ("NEXT_VISIBLE", "design.buttons.next.visible", Ty::Bool),
    ("NEXT_RECT", "design.buttons.next.rect", Ty::Rect),
    ("SHUFFLE_VISIBLE", "design.shuffle.visible", Ty::Bool),
    ("SHUFFLE_RECT", "design.shuffle.rect", Ty::Rect),
    ("REPEAT_VISIBLE", "design.repeat.visible", Ty::Bool),
    ("REPEAT_RECT", "design.repeat.rect", Ty::Rect),
    ("PICTURE_VISIBLE", "design.picture.visible", Ty::Bool),
    ("PICTURE_RECT", "design.picture.rect", Ty::Rect),
    ("PICTURE_FIT", "design.picture.fit", Ty::Str),
    ("PICTURE_RADIUS", "design.picture.radius", Ty::F32),
    ("PICTURE_FILE", "design.picture.file", Ty::Str),
    ("APP_ICON_VISIBLE", "design.app_icon.visible", Ty::Bool),
    ("APP_ICON_RECT", "design.app_icon.rect", Ty::Rect),
    ("LAYERS", "", Ty::Str),
    ("ROTATE_COVER", "", Ty::F32),
    ("ROTATE_TITLE", "", Ty::F32),
    ("ROTATE_ARTIST", "", Ty::F32),
    ("ROTATE_LYRICS", "", Ty::F32),
    ("ROTATE_SPECTRUM", "", Ty::F32),
    ("ROTATE_PICTURE", "", Ty::F32),
    ("ROTATE_PROGRESS", "", Ty::F32),
    ("ROTATE_PREVIOUS", "", Ty::F32),
    ("ROTATE_PLAY", "", Ty::F32),
    ("ROTATE_NEXT", "", Ty::F32),
    ("ROTATE_SHUFFLE", "", Ty::F32),
    ("ROTATE_REPEAT", "", Ty::F32),
    ("ROTATE_APP_ICON", "", Ty::F32),
    ("PICTURE_DATA", "", Ty::Str),
    ("ISLAND_MODE", "island.mode", Ty::Str),
    ("ISLAND_ANIM", "island.anim", Ty::Str),
    ("ISLAND_POSITION", "island.position", Ty::Str),
    ("ISLAND_SCALE", "island.scale", Ty::F32),
    ("ISLAND_WIDTH", "island.width", Ty::F32),
    ("ISLAND_HEIGHT", "island.height", Ty::F32),
    ("ISLAND_ROUNDNESS", "island.roundness", Ty::F32),
    ("ISLAND_COLOR", "island.color", Ty::Str),
    (
        "ISLAND_COLLAPSED_OPACITY",
        "island.collapsed_opacity",
        Ty::F32,
    ),
    ("ISLAND_COVER", "island.cover", Ty::Bool),
    ("ISLAND_SPECTRUM", "island.spectrum", Ty::Bool),
    ("ISLAND_COVER_RIGHT", "island.cover_right", Ty::Bool),
    ("ISLAND_COVER_SHAPE", "island.cover_shape", Ty::Str),
    ("ISLAND_COVER_RING", "island.cover_ring", Ty::Bool),
    ("ISLAND_COVER_SIZE", "island.cover_size", Ty::F32),
    ("ISLAND_RING_BARS", "island.ring_look.bars", Ty::U32),
    ("ISLAND_RING_HEIGHT", "island.ring_look.height", Ty::F32),
    ("ISLAND_APP_ICON", "island.app_icon", Ty::Bool),
    ("ISLAND_APP_ICON_LEFT", "island.app_icon_left", Ty::Bool),
    ("ISLAND_APP_ICON_SIZE", "island.app_icon_size", Ty::F32),
    ("ISLAND_SPECTRUM_LEFT", "island.spectrum_left", Ty::Bool),
    ("ISLAND_SPECTRUM_BARS", "island.spectrum_bars", Ty::U32),
    ("ISLAND_SPECTRUM_STYLE", "island.spectrum_style", Ty::Str),
    ("ISLAND_SPECTRUM_COLOR", "island.spectrum_color", Ty::Str),
    (
        "ISLAND_SPECTRUM_SENSITIVITY",
        "island.spectrum_sensitivity",
        Ty::F32,
    ),
    ("ISLAND_LINE_TEXT", "island.line_text", Ty::Bool),
    ("ISLAND_LINE_CENTER", "island.line_center", Ty::Bool),
    ("ISLAND_LINE_MIDDLE", "island.line_middle", Ty::Bool),
    ("ISLAND_FIT_TEXT", "island.fit_text", Ty::Bool),
    ("ISLAND_FIT_WIDTH", "island.fit_width", Ty::F32),
    ("ISLAND_NO_LYRICS", "island.no_lyrics", Ty::Str),
    ("ISLAND_TEXT_COLOR", "island.text_color", Ty::Str),
    ("ISLAND_HIGHLIGHT_COLOR", "island.highlight_color", Ty::Str),
    ("ISLAND_SPIN", "island.spin", Ty::Bool),
    ("ISLAND_BUBBLE_SIZE", "island.bubble_size", Ty::F32),
    ("ISLAND_BUBBLE_RING", "island.bubble_ring", Ty::Bool),
    ("ISLAND_BUBBLE_DOCK", "island.bubble_dock", Ty::Str),
    ("ISLAND_BUBBLE_OPEN", "island.bubble_open", Ty::Str),
    ("ISLAND_OPEN", "island.open", Ty::Str),
    ("ISLAND_OPEN_DELAY", "island.open_delay", Ty::F32),
    ("ISLAND_CLOSE_DELAY", "island.close_delay", Ty::F32),
    ("ISLAND_TRACK_SECONDS", "island.track_seconds", Ty::F32),
    ("ISLAND_IDLE", "island.idle", Ty::Str),
    ("ISLAND_IDLE_SECONDS", "island.idle_seconds", Ty::F32),
    ("ISLAND_GAP", "island.gap", Ty::F32),
    ("ISLAND_SLIDE", "island.slide", Ty::Signed),
    ("ISLAND_TURN", "island.turn", Ty::Str),
    ("ISLAND_SHIFT", "island.shift", Ty::Bool),
    ("ISLAND_CLICK_THROUGH", "island.click_through", Ty::Bool),
    ("ISLAND_BUBBLE_CENTER", "island.bubble_center", Ty::Bool),
    ("ISLAND_BUBBLE_POS", "island.bubble_pos", Ty::Pair),
    ("ISLAND_HIDE_FULLSCREEN", "island.hide_fullscreen", Ty::Bool),
    ("ISLAND_HIDE_MAXIMIZED", "island.hide_maximized", Ty::Bool),
    (
        "ISLAND_LINE_WORDS",
        "options.lyrics.line_word_sync",
        Ty::Str,
    ),
    ("ISLAND_LINE_GAPS", "options.lyrics.line_gaps", Ty::Str),
    ("FX_BUTTONS", "", Ty::Str),
    ("FX_BUTTONS_A", "", Ty::Str),
    ("FX_BUTTONS_B", "", Ty::Str),
    ("FX_BUTTONS_PERIOD", "", Ty::F32),
    ("FX_PROGRESS", "", Ty::Str),
    ("FX_PROGRESS_A", "", Ty::Str),
    ("FX_PROGRESS_B", "", Ty::Str),
    ("FX_PROGRESS_PERIOD", "", Ty::F32),
    ("FX_COVER", "", Ty::Str),
    ("FX_COVER_A", "", Ty::Str),
    ("FX_COVER_B", "", Ty::Str),
    ("FX_COVER_PERIOD", "", Ty::F32),
    ("FX_MOTION", "", Ty::Str),
    ("FX_MOTION_A", "", Ty::Str),
    ("FX_MOTION_B", "", Ty::Str),
    ("FX_MOTION_PERIOD", "", Ty::F32),
    ("FX_LYRICS", "", Ty::Str),
    ("FX_LYRICS_A", "", Ty::Str),
    ("FX_LYRICS_B", "", Ty::Str),
    ("FX_LYRICS_PERIOD", "", Ty::F32),
];

/// Como a ilha se comporta no lugar em que está. Vão juntos ou nenhum: sem
/// eles, quem importa mantém os dele.
pub const BEHAVIOR: &[&str] = &[
    "ISLAND_GAP",
    "ISLAND_SHIFT",
    "ISLAND_CLICK_THROUGH",
    "ISLAND_BUBBLE_CENTER",
    "ISLAND_BUBBLE_POS",
    "ISLAND_HIDE_FULLSCREEN",
    "ISLAND_HIDE_MAXIMIZED",
];

/// Letra e animações do widget, fora do desenho. Vão juntos ou nenhum, como
/// [`BEHAVIOR`].
pub const OPTIONS_OF_USE: &[&str] = &[
    "ANIMATION_SPEED",
    "ROMANIZE",
    "LYRICS_STANDARD",
    "LYRICS_WORDS",
    "LYRICS_GAPS",
    "LYRICS_BLUR",
    "LYRICS_BLUR_AMOUNT",
    "ISLAND_LINE_WORDS",
    "ISLAND_LINE_GAPS",
];

/// Campos da versão 3 (aleatório, repetir, imagem, ícone, camadas e giro): todos
/// opcionais; com qualquer um deles o arquivo é da versão 3.
pub fn later(key: &str) -> bool {
    key == "LAYERS"
        || ["SHUFFLE_", "REPEAT_", "PICTURE_", "APP_ICON_", "ROTATE_"]
            .iter()
            .any(|p| key.starts_with(p))
}

/// Constante do giro de um elemento.
pub fn rotate_key(part: crate::design::PartId) -> String {
    format!("ROTATE_{}", part.key().to_uppercase())
}

/// Procura um campo pelo nome da constante.
pub fn field(name: &str) -> Option<(&'static str, &'static str, Ty)> {
    FIELDS.iter().copied().find(|(k, _, _)| *k == name)
}
