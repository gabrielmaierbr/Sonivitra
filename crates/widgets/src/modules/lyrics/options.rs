//! Opções da letra, como ficam guardadas na configuração.

/// O que fazer nos trechos sem canto.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Gaps {
    /// A letra dá lugar a um símbolo musical.
    #[default]
    Note,
    /// A letra some até a próxima linha.
    Hide,
    /// A letra dá lugar a três pontos pulsando.
    Dots,
    /// A letra dá lugar a uma barra que enche até a próxima linha.
    Countdown,
    /// A letra fica mais apagada.
    Dim,
    /// A letra fica como está.
    Off,
}

impl Gaps {
    pub fn parse(s: &str) -> Self {
        match s {
            "hide" => Self::Hide,
            "dots" => Self::Dots,
            "countdown" => Self::Countdown,
            "dim" => Self::Dim,
            "off" => Self::Off,
            _ => Self::Note,
        }
    }
}

/// Destaque palavra por palavra na linha cantada.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum WordSync {
    /// Só a linha inteira em destaque.
    Off,
    /// Sílaba a sílaba, quando a letra traz os tempos (nada é estimado):
    /// o destaque varre a palavra.
    #[default]
    On,
    /// A palavra inteira acende aos poucos, em vez de ser varrida.
    Fade,
    /// O trecho cantado brilha na cor das barras.
    Glow,
    /// Um realce suave atrás da palavra cantada, deslizando de uma
    /// palavra para a outra (as letras não saem do lugar).
    Marker,
    /// Uma linha embaixo da palavra cantada, deslizando como o realce.
    Underline,
}

impl WordSync {
    /// Valores guardados na configuração, na ordem das opções.
    pub const KEYS: [&str; 6] = ["off", "on", "fade", "glow", "marker", "underline"];

    pub fn parse(s: &str) -> Self {
        match s {
            "off" => Self::Off,
            "fade" => Self::Fade,
            "glow" => Self::Glow,
            // "lift" (subindo) saiu: o realce faz o papel sem mexer na letra.
            "marker" | "lift" => Self::Marker,
            "underline" => Self::Underline,
            _ => Self::On,
        }
    }

    /// A palavra atual acende inteira (não é varrida).
    pub fn whole(self) -> bool {
        matches!(
            self,
            Self::Fade | Self::Glow | Self::Marker | Self::Underline
        )
    }
}

/// Como mostrar letras que têm romanização.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Romanization {
    #[default]
    Off,
    /// Original e, embaixo, a romanização menor.
    Both,
    /// Só a romanização.
    Only,
}

impl Romanization {
    pub fn parse(s: &str) -> Self {
        match s {
            "both" => Self::Both,
            "only" => Self::Only,
            _ => Self::Off,
        }
    }
}
