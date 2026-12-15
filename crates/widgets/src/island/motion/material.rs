//! Material You: a cápsula abre numa superfície com expansão elástica (a
//! altura passa mais do tamanho que a largura).

use super::{OpenFrame, Step};

pub(super) fn frame(s: &Step) -> OpenFrame {
    let over = (s.raw * std::f32::consts::PI).sin() * s.raw;
    let rect = s.grow(
        s.u + 0.21 * over * (1.0 - s.raw),
        s.u + 0.27 * over * (1.0 - s.raw),
    );
    s.morph(rect, s.radius(s.u), s.stage(0.41, 0.93))
}
