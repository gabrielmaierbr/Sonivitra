//! A bolha abrindo: todas as animações saem dela, para o lado escolhido.

use sonivitra_render::Rect;

use super::{OpenFrame, lerp_rect, open_frame, riding, toward};
use crate::modules::easing::smoothstep;

/// Direção (unitária) em que o widget sai da bolha: a escolhida ou, sem
/// uma (`center`), a do lugar em que ele abre.
fn direction(way: &str, from: Rect, card: Rect) -> (f32, f32) {
    match way {
        "down" => (0.0, 1.0),
        "up" => (0.0, -1.0),
        "left" => (-1.0, 0.0),
        "right" => (1.0, 0.0),
        _ => toward(from, card),
    }
}

/// Troca os eixos: o que desce passa a ir para o lado.
fn flip(r: Rect) -> Rect {
    Rect::new(r.y, r.x, r.h, r.w)
}

/// Quadro da abertura da bolha, como [`open_frame`]: as animações em que o
/// widget apareceria já perto do lugar dele crescem da bolha, e as que
/// descem seguem a direção `way`.
pub fn open_from_bubble(
    anim: &str,
    t: f32,
    from: Rect,
    card: Rect,
    from_radius: f32,
    card_radius: f32,
    way: &str,
) -> OpenFrame {
    let (dx, dy) = direction(way, from, card);
    let sideways = dx.abs() > dy.abs();
    let base = open_frame(anim, t, from, card, from_radius, card_radius);
    let tt = base.t;
    let lin = t.clamp(0.0, 1.0);
    let ramp = |a: f32, b: f32| ((tt - a) / (b - a)).clamp(0.0, 1.0);
    // Do tamanho e do lugar da bolha aos do widget, sempre na proporção dele.
    let small = (from.w / card.w).min(from.h / card.h).min(1.0);
    let scaled = |k: f32, fill: f32, content: f32| {
        let (w, h) = (card.w * k, card.h * k);
        let mid = |a: f32, aw: f32, b: f32, bw: f32| {
            let (a, b) = (a + aw / 2.0, b + bw / 2.0);
            a + (b - a) * lin
        };
        let x = mid(from.x, from.w, card.x, card.w) - w / 2.0;
        let y = mid(from.y, from.h, card.y, card.h) - h / 2.0;
        OpenFrame {
            t: tt,
            morph: false,
            rect: Rect::new(x, y, w, h),
            radius: card_radius * k,
            scale: k,
            origin: (x, y),
            fill,
            content,
            collapsed: 1.0 - ramp(0.0, 0.4),
            collapsed_fill: 0.0,
        }
    };
    match anim {
        "zoom" => scaled(small + (1.0 - small) * tt, ramp(0.0, 0.2), ramp(0.1, 0.7)),
        "pop" => {
            let over = 0.14 * (lin * std::f32::consts::PI).sin();
            scaled(
                small + (1.0 - small) * lin + over,
                ramp(0.0, 0.15),
                ramp(0.05, 0.5),
            )
        }
        "fade" => {
            let k = smoothstep(lin);
            let k = small.max(0.4) + (1.0 - small.max(0.4)) * k;
            scaled(k, lin, lin)
        }
        // Como uma gaveta: ganha a largura do widget e corre para o lado
        // escolhido, com o conteúdo preso à ponta que avança.
        "slide" => {
            let across = lerp_rect(from, card, smoothstep(ramp(0.0, 0.45)));
            let along = lerp_rect(from, card, tt);
            let rect = if sideways {
                Rect::new(along.x, across.y, along.w, across.h)
            } else {
                Rect::new(across.x, along.y, across.w, along.h)
            };
            let origin = if sideways {
                let x = if dx > 0.0 {
                    rect.right() - card.w
                } else {
                    rect.x
                };
                (x, card.y)
            } else if dy > 0.0 {
                (card.x, rect.bottom() - card.h)
            } else {
                (card.x, rect.y)
            };
            OpenFrame {
                morph: true,
                rect,
                radius: from_radius + (card_radius - from_radius) * lin,
                scale: 1.0,
                origin,
                fill: 1.0,
                content: ramp(0.3, 0.85),
                collapsed: 1.0 - ramp(0.0, 0.3),
                collapsed_fill: 0.0,
                ..base
            }
        }
        // Escritas para descer: de lado, são as mesmas com os eixos trocados.
        "stretch" | "capsule" if sideways => {
            let f = open_frame(anim, t, flip(from), flip(card), from_radius, card_radius);
            riding(
                OpenFrame {
                    rect: flip(f.rect),
                    ..f
                },
                card,
            )
        }
        _ => base,
    }
}

/// O conteúdo de um movimento pronto chega pela direção `way`, em vez de
/// sempre de baixo.
pub fn flow(f: OpenFrame, from: Rect, card: Rect, way: &str) -> OpenFrame {
    let off = f.origin.1 - card.y;
    let (dx, dy) = direction(way, from, card);
    OpenFrame {
        origin: (card.x - dx * off, card.y - dy * off),
        ..f
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A bolha no canto de onde o widget sai, para cada direção.
    fn places() -> [(&'static str, Rect); 5] {
        let b = Rect::new(500.0, 400.0, 64.0, 64.0);
        let (w, h) = (380.0, 150.0);
        let (mx, my) = (b.x + 32.0 - w / 2.0, b.y + 32.0 - h / 2.0);
        [
            ("center", Rect::new(mx, my, w, h)),
            ("down", Rect::new(mx, b.y, w, h)),
            ("up", Rect::new(mx, b.bottom() - h, w, h)),
            ("right", Rect::new(b.x, my, w, h)),
            ("left", Rect::new(b.right() - w, my, w, h)),
        ]
    }

    #[test]
    fn toda_animacao_comeca_na_bolha_e_termina_no_widget() {
        let b = Rect::new(500.0, 400.0, 64.0, 64.0);
        for anim in sonivitra_storage::ISLAND_ANIMS {
            for (way, card) in places() {
                let f = open_from_bubble(anim, 0.0, b, card, 32.0, 28.0, way);
                let r = f.rect;
                assert_eq!(f.content, 0.0, "{anim} {way}");
                // O centro de onde sai é o da bolha.
                assert!(
                    (r.x + r.w / 2.0 - 532.0).abs() < 0.5 && (r.y + r.h / 2.0 - 432.0).abs() < 0.5,
                    "{anim} {way}: {r:?}"
                );
                let f = open_from_bubble(anim, 1.0, b, card, 32.0, 28.0, way);
                for (a, b) in [
                    (f.rect.x, card.x),
                    (f.rect.y, card.y),
                    (f.rect.w, card.w),
                    (f.rect.h, card.h),
                    (f.origin.0, card.x),
                    (f.origin.1, card.y),
                    (f.content, 1.0),
                ] {
                    assert!((a - b).abs() < 0.5, "{anim} {way}: {f:?}");
                }
            }
        }
    }

    #[test]
    fn corre_para_o_lado_escolhido() {
        let b = Rect::new(500.0, 400.0, 64.0, 64.0);
        for anim in ["slide", "stretch", "capsule"] {
            for (way, card) in places() {
                let r = open_from_bubble(anim, 0.4, b, card, 32.0, 28.0, way).rect;
                let (cx, cy) = (r.x + r.w / 2.0 - 532.0, r.y + r.h / 2.0 - 432.0);
                let ok = match way {
                    "down" => cy > 1.0 && cx.abs() < 1.0,
                    "up" => cy < -1.0 && cx.abs() < 1.0,
                    "right" => cx > 1.0 && cy.abs() < 1.0,
                    "left" => cx < -1.0 && cy.abs() < 1.0,
                    _ => true,
                };
                assert!(ok, "{anim} {way}: {r:?}");
            }
        }
    }
}
