//! Aqua: o notch se alarga preso à borda e só depois solta o painel para
//! baixo, com os controles chegando por último.

use super::{OpenFrame, Step};

pub(super) fn frame(s: &Step) -> OpenFrame {
    let rect = s.grow(s.stage(0.0, 0.72), s.stage(0.23, 1.0));
    s.morph(rect, s.radius(s.u), s.stage(0.58, 1.0))
}
