//! Seletor de cor: um quadrado de saturação (para a direita) e brilho (para
//! cima) e a barra do matiz embaixo, os dois arrastáveis.

use sonivitra_render::{Color, Rect};

use super::{Id, Ui, radius};

/// Cor em matiz (0 a 360), saturação e brilho (0 a 1).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Hsv {
    pub h: f32,
    pub s: f32,
    pub v: f32,
}

impl Hsv {
    pub fn from_rgb(r: u8, g: u8, b: u8) -> Self {
        let (r, g, b) = (r as f32 / 255.0, g as f32 / 255.0, b as f32 / 255.0);
        let max = r.max(g).max(b);
        let min = r.min(g).min(b);
        let d = max - min;
        let h = if d <= 0.0 {
            0.0
        } else if max == r {
            60.0 * ((g - b) / d).rem_euclid(6.0)
        } else if max == g {
            60.0 * ((b - r) / d + 2.0)
        } else {
            60.0 * ((r - g) / d + 4.0)
        };
        let s = if max <= 0.0 { 0.0 } else { d / max };
        Self { h, s, v: max }
    }

    pub fn rgb(self) -> (u8, u8, u8) {
        let c = self.v * self.s;
        let hp = (self.h.rem_euclid(360.0)) / 60.0;
        let x = c * (1.0 - (hp % 2.0 - 1.0).abs());
        let (r, g, b) = match hp as u32 {
            0 => (c, x, 0.0),
            1 => (x, c, 0.0),
            2 => (0.0, c, x),
            3 => (0.0, x, c),
            4 => (x, 0.0, c),
            _ => (c, 0.0, x),
        };
        let m = self.v - c;
        let to = |v: f32| ((v + m) * 255.0).round().clamp(0.0, 255.0) as u8;
        (to(r), to(g), to(b))
    }

    pub fn hex(self) -> String {
        let (r, g, b) = self.rgb();
        format!("#{r:02X}{g:02X}{b:02X}")
    }
}

/// Altura do seletor para a largura `w`.
pub fn picker_height(w: f32) -> f32 {
    (w * 0.55).clamp(120.0, 180.0) + 12.0 + 14.0
}

impl<'f, 'a> Ui<'f, 'a> {
    /// O seletor em `rect` (largura toda; altura de [`picker_height`]).
    /// Devolve a cor nova enquanto ela é arrastada.
    pub fn color_picker(&mut self, id: Id, rect: Rect, color: Hsv) -> Option<Hsv> {
        let t = self.theme;
        // O matiz fica guardado: no cinza (sem saturação) a cor não diz qual
        // era, e o quadrado não pode mudar de cor sozinho.
        let hue_key = id ^ 0x5eed_1e55;
        let mut hsv = color;
        if (color.s <= 0.001 || color.v <= 0.001)
            && let Some(&h) = self.state.anims.get(&hue_key)
        {
            hsv.h = h;
        }
        let square = Rect::new(rect.x, rect.y, rect.w, rect.h - 26.0);
        let bar = Rect::new(rect.x, square.bottom() + 12.0, rect.w, 14.0);
        let sid = id ^ 0x51;
        let hid = id ^ 0x52;
        let rs = self.interact(sid, square, false);
        let rh = self.interact(hid, bar, false);
        let mut changed = false;
        // Arrastando (mesmo para fora) ou um clique só.
        let on_square = (self.state.active == Some(sid) && self.input.down) || rs.clicked;
        let on_bar = (self.state.active == Some(hid) && self.input.down) || rh.clicked;
        if let Some((mx, my)) = self.input.mouse {
            if on_square {
                hsv.s = ((mx - square.x) / square.w).clamp(0.0, 1.0);
                hsv.v = 1.0 - ((my - square.y) / square.h).clamp(0.0, 1.0);
                changed = true;
            } else if on_bar {
                hsv.h = ((mx - bar.x) / bar.w).clamp(0.0, 1.0) * 360.0;
                changed = true;
            }
        }
        if changed {
            self.state.anims.insert(hue_key, hsv.h);
            self.request_frame();
        }

        // Quadrado: branco → matiz na horizontal, transparente → preto na
        // vertical.
        let pure = Hsv {
            h: hsv.h,
            s: 1.0,
            v: 1.0,
        }
        .rgb();
        let pure = Color::rgba(pure.0, pure.1, pure.2, 1.0);
        self.frame.fill_linear(
            square,
            radius::CONTROL,
            (square.x, square.y),
            (square.right(), square.y),
            &[(0.0, Color::WHITE), (1.0, pure)],
        );
        self.frame.fill_linear(
            square,
            radius::CONTROL,
            (square.x, square.y),
            (square.x, square.bottom()),
            &[
                (0.0, Color::rgba(0, 0, 0, 0.0)),
                (1.0, Color::rgba(0, 0, 0, 1.0)),
            ],
        );
        self.frame
            .stroke_round_rect(square, radius::CONTROL, 1.0, t.control_stroke);
        // Barra do matiz: as cores do arco-íris.
        let stops: Vec<(f32, Color)> = (0..=6)
            .map(|i| {
                let (r, g, b) = Hsv {
                    h: i as f32 * 60.0,
                    s: 1.0,
                    v: 1.0,
                }
                .rgb();
                (i as f32 / 6.0, Color::rgba(r, g, b, 1.0))
            })
            .collect();
        self.frame.fill_linear(
            bar,
            bar.h / 2.0,
            (bar.x, bar.y),
            (bar.right(), bar.y),
            &stops,
        );
        // Marcas: anel branco com contorno escuro, na cor escolhida.
        let (r, g, b) = hsv.rgb();
        let now = Color::rgba(r, g, b, 1.0);
        let knob = |x: f32, y: f32, fill: Color| {
            self.frame
                .fill_circle(x, y, 8.0, Color::rgba(0, 0, 0, 0.35));
            self.frame.fill_circle(x, y, 7.0, Color::WHITE);
            self.frame.fill_circle(x, y, 5.0, fill);
        };
        knob(
            square.x + square.w * hsv.s,
            square.y + square.h * (1.0 - hsv.v),
            now,
        );
        knob(bar.x + bar.w * hsv.h / 360.0, bar.y + bar.h / 2.0, pure);
        changed.then_some(hsv)
    }
}

#[cfg(test)]
mod tests {
    use super::Hsv;

    #[test]
    fn ida_e_volta() {
        for (r, g, b) in [
            (250, 134, 105),
            (0, 0, 0),
            (255, 255, 255),
            (12, 200, 90),
            (60, 60, 200),
        ] {
            assert_eq!(Hsv::from_rgb(r, g, b).rgb(), (r, g, b));
        }
        assert_eq!(
            Hsv {
                h: 0.0,
                s: 1.0,
                v: 1.0
            }
            .hex(),
            "#FF0000"
        );
    }
}
