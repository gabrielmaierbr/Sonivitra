//! Widgets: layout e desenho, a partir do estado da faixa e do espectro.
//!
//! Este crate não fala com o Windows diretamente: recebe os dados prontos
//! (texto, capa decodificada, barras) e desenha num [`Frame`].

pub mod island;
pub mod modules;
pub mod palette;
pub mod taskbar;
pub mod widget;
