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
    /// Cinco pontos em onda, que avisam quando a voz volta.
    WaveDots,
    /// Barrinhas de equalizador dançando.
    MiniEq,
    /// Anéis que se abrem como sonar.
    SonarRing,
    /// Cinco pontos que acendem até a próxima linha.
    CountdownDots,
    /// Notas musicais flutuando.
    FloatingNotes,
    /// Um ponto indo e vindo como metrônomo.
    Pendulum,
    /// Uma corda que vibra e assenta antes da voz.
    HarmonicWave,
    /// Uma pílula discreta respirando.
    NeutralBreathe,
    /// Um trilho fino que enche até a próxima linha.
    NeutralCountdownPill,
    /// Três traços acendendo em sequência.
    NeutralTick,
}

impl Gaps {
    /// Desenha algo no lugar da letra (não só esconde ou apaga).
    pub fn draws(self) -> bool {
        !matches!(self, Self::Hide | Self::Dim | Self::Off)
    }

    pub fn parse(s: &str) -> Self {
        match s {
            "hide" => Self::Hide,
            "dots" => Self::Dots,
            "countdown" => Self::Countdown,
            "dim" => Self::Dim,
            "off" => Self::Off,
            "wave_dots" => Self::WaveDots,
            "mini_eq" => Self::MiniEq,
            "sonar_ring" => Self::SonarRing,
            "countdown_dots" => Self::CountdownDots,
            "floating_notes" => Self::FloatingNotes,
            "pendulum" => Self::Pendulum,
            "harmonic_wave" => Self::HarmonicWave,
            "neutral_breathe" => Self::NeutralBreathe,
            "neutral_countdown_pill" => Self::NeutralCountdownPill,
            "neutral_tick" => Self::NeutralTick,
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
    /// Só a palavra cantada aparece; o resto da letra fica escondido.
    Only,
}

impl WordSync {
    /// Valores guardados na configuração, na ordem das opções.
    pub const KEYS: [&str; 7] = ["off", "on", "fade", "glow", "marker", "underline", "only"];

    pub fn parse(s: &str) -> Self {
        match s {
            "off" => Self::Off,
            "fade" => Self::Fade,
            "glow" => Self::Glow,
            // "lift" (subindo) saiu: o realce faz o papel sem mexer na letra.
            "marker" | "lift" => Self::Marker,
            "underline" => Self::Underline,
            "only" => Self::Only,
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
