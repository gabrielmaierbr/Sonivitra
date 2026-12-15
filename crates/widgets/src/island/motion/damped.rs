//! Mola amortecida: o painel passa um pouco do tamanho e volta, a altura
//! um pouco depois da largura, e o conteúdo entra aos poucos.

use super::{OpenFrame, Step};

pub(super) fn frame(s: &Step) -> OpenFrame {
    let tau = std::f32::consts::TAU;
    let spring =
        |f: f32| s.u + f * (s.raw * tau * 1.5).sin() * (s.raw * std::f32::consts::PI).sin() * s.raw;
    let rect = s.grow(spring(0.2), spring(0.32));
    s.morph(rect, s.radius(s.u), s.stage(0.45, 0.9))
}
