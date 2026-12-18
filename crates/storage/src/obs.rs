//! Janela para o OBS: um widget desenhado numa janela à parte, fora da
//! tela, que o OBS captura com transparência.

use serde::{Deserialize, Serialize};

/// Quantas janelas para o OBS cabem.
pub const MAX_OBS: usize = 8;
/// Tamanho na transmissão: vezes o tamanho do desenho.
pub const OBS_SCALE: (f32, f32) = (0.5, 4.0);

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct ObsWindow {
    /// Pixels por DIP do desenho (2 = nítido em 1080p mesmo ampliado).
    pub scale: f32,
}

impl Default for ObsWindow {
    fn default() -> Self {
        Self { scale: 2.0 }
    }
}

impl ObsWindow {
    pub(crate) fn is_default(&self) -> bool {
        *self == Self::default()
    }

    pub fn sanitize(&mut self) {
        self.scale = if self.scale.is_finite() {
            self.scale.clamp(OBS_SCALE.0, OBS_SCALE.1)
        } else {
            Self::default().scale
        };
    }
}
