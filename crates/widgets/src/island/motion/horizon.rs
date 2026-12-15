//! Horizonte: a faixa se alonga para os lados e só então desce, revelando o
//! painel.

use super::{OpenFrame, Step};

pub(super) fn frame(s: &Step) -> OpenFrame {
    let rect = s.grow(s.stage(0.0, 0.54), s.stage(0.27, 1.0));
    s.morph(rect, s.radius(s.u), s.stage(0.55, 1.0))
}
