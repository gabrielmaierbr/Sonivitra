//! Página Doações: Ko-fi, PayPal e Pix. Só aparece na navegação quando há
//! algum destino preenchido aqui.

use qrcodegen::{QrCode, QrCodeEcc};
use sonivitra_render::{Color, Rect};

use crate::modules::links::open_url;
use crate::settings::modules::card::{block_card, setting_card};
use crate::settings::modules::heading::page_header;
use crate::settings::ui::{Ui, icon, id};
use crate::settings::{Model, PageCtx};

/// Destinos das doações; vazio = o cartão não aparece.
const KOFI: &str = "https://ko-fi.com/gabrielmaierbr";
const PAYPAL: &str = "https://www.paypal.com/donate/?hosted_button_id=ZUAFT23XBN94E";
/// Chave Pix aleatória.
const PIX_KEY: &str = "31c325a0-cbc4-40e3-8e78-5a89b6541cc9";
/// Nome e cidade que o código Pix exige, sem acentos (até 25 e 15 letras).
/// Quem paga vê o nome da conta, que vem do banco.
const PIX_NAME: &str = "Sonivitra";
const PIX_CITY: &str = "BRASIL";

const QR_SIDE: f32 = 200.0;

/// Há para onde doar?
pub(crate) fn available() -> bool {
    [KOFI, PAYPAL, PIX_KEY].iter().any(|d| !d.is_empty())
}

pub(crate) fn page_donate(ui: &mut Ui, p: &mut PageCtx, model: &mut Model) {
    let s = model.strings;
    page_header(ui, p, s.get("donate.title"), s.get("donate.desc"), None);
    for (name, glyph, url, desc) in [
        ("Ko-fi", icon::CUP, KOFI, "donate.kofi"),
        ("PayPal", icon::CARD, PAYPAL, "donate.paypal"),
    ] {
        if !url.is_empty()
            && link_button(
                ui,
                p,
                name,
                glyph,
                name,
                s.get(desc),
                s.get("link.open"),
                true,
            )
        {
            open_url(url);
        }
    }
    if PIX_KEY.is_empty() {
        return;
    }
    let code = pix_code(PIX_KEY, PIX_NAME, PIX_CITY);
    let copied = p.notice.as_deref() == Some(code.as_str());
    let label = s.get(if copied {
        "donate.copied"
    } else {
        "donate.copy"
    });
    if link_button(
        ui,
        p,
        "pix",
        icon::QR_CODE,
        "Pix",
        s.get("donate.pix"),
        label,
        true,
    ) && crate::settings::window::copy_text(p.hwnd, &code)
    {
        *p.notice = Some(code.clone());
    }
    let card = block_card(ui, p, QR_SIDE + 32.0);
    let area = Rect::new(
        card.x + (card.w - QR_SIDE) / 2.0,
        card.y + 16.0,
        QR_SIDE,
        QR_SIDE,
    );
    paint_qr(ui, &code, area);
}

/// Cartão com um botão à direita; `true` no clique.
#[allow(clippy::too_many_arguments)]
pub(crate) fn link_button(
    ui: &mut Ui,
    p: &mut PageCtx,
    key: &str,
    glyph: &str,
    title: &str,
    desc: &str,
    label: &str,
    accent: bool,
) -> bool {
    let w = ui.st.body.measure(label, 400.0).0 + 32.0;
    let (_, c) = setting_card(ui, p, glyph, title, desc, w);
    let r = Rect::new(c.x, c.y + (c.h - 32.0) / 2.0, w, 32.0);
    ui.button(id(&format!("link.{key}")), r, label, accent)
}

/// QR Code preto no branco (nos dois temas: é assim que os leitores leem).
fn paint_qr(ui: &Ui, text: &str, area: Rect) {
    let Ok(qr) = QrCode::encode_text(text, QrCodeEcc::Medium) else {
        return;
    };
    ui.frame.fill_round_rect(area, 8.0, Color::WHITE);
    let n = qr.size();
    // Margem de quatro módulos, como a norma pede. Módulos em pixels
    // inteiros da tela, para não sobrar fresta entre eles.
    let px = ui.frame.dpi() / 96.0;
    let m = (area.w * px / (n + 8) as f32).floor().max(1.0) / px;
    let snap = |v: f32| (v * px).round() / px;
    let (x0, y0) = (
        snap(area.x + (area.w - m * n as f32) / 2.0),
        snap(area.y + (area.h - m * n as f32) / 2.0),
    );
    for y in 0..n {
        let mut x = 0;
        while x < n {
            let run = (x..n).take_while(|&i| qr.get_module(i, y)).count() as i32;
            if run > 0 {
                ui.frame.fill_rect(
                    Rect::new(x0 + x as f32 * m, y0 + y as f32 * m, run as f32 * m, m),
                    Color::rgba(0, 0, 0, 1.0),
                );
            }
            x += run.max(1);
        }
    }
}

/// Código "copia e cola" de um Pix sem valor definido.
fn pix_code(key: &str, name: &str, city: &str) -> String {
    let field = |id: &str, v: &str| format!("{id}{:02}{v}", v.len());
    let account = field("00", "br.gov.bcb.pix") + &field("01", key);
    let body = [
        field("00", "01"),
        field("26", &account),
        field("52", "0000"),
        field("53", "986"),
        field("58", "BR"),
        field("59", name),
        field("60", city),
        field("62", &field("05", "***")),
        "6304".to_string(),
    ]
    .concat();
    let crc = crc16(body.as_bytes());
    format!("{body}{crc:04X}")
}

/// CRC-16/CCITT-FALSE, o do padrão do código.
fn crc16(bytes: &[u8]) -> u16 {
    let mut crc = 0xFFFFu16;
    for b in bytes {
        crc ^= u16::from(*b) << 8;
        for _ in 0..8 {
            crc = if crc & 0x8000 != 0 {
                (crc << 1) ^ 0x1021
            } else {
                crc << 1
            };
        }
    }
    crc
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn codigo_pix_do_manual() {
        // O exemplo do manual do Banco Central.
        assert_eq!(
            pix_code(
                "123e4567-e12b-12d1-a456-426655440000",
                "Fulano de Tal",
                "BRASILIA"
            ),
            "00020126580014br.gov.bcb.pix0136123e4567-e12b-12d1-a456-426655440000\
             5204000053039865802BR5913Fulano de Tal6008BRASILIA62070503***63041D3D"
        );
        assert!(PIX_NAME.is_ascii() && PIX_NAME.len() <= 25);
        assert!(PIX_CITY.is_ascii() && PIX_CITY.len() <= 15);
    }

    #[test]
    fn destinos_seguros() {
        for url in [KOFI, PAYPAL] {
            assert!(url.is_empty() || url.starts_with("https://"));
        }
        assert!(PIX_KEY.is_empty() || PIX_KEY.len() == 36);
    }
}
