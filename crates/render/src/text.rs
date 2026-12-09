//! Estilos de texto (DirectWrite).

use windows::Win32::Graphics::Direct2D::Common::D2D_RECT_F;
use windows::Win32::Graphics::Direct2D::{
    D2D1_DRAW_TEXT_OPTIONS_CLIP, D2D1_DRAW_TEXT_OPTIONS_ENABLE_COLOR_FONT, ID2D1DeviceContext,
    ID2D1SolidColorBrush,
};
use windows::Win32::Graphics::DirectWrite::{
    DWRITE_FONT_STRETCH_NORMAL, DWRITE_FONT_STYLE_NORMAL, DWRITE_FONT_WEIGHT,
    DWRITE_FONT_WEIGHT_NORMAL, DWRITE_FONT_WEIGHT_SEMI_BOLD, DWRITE_HIT_TEST_METRICS,
    DWRITE_MEASURING_MODE_NATURAL, DWRITE_PARAGRAPH_ALIGNMENT_CENTER,
    DWRITE_PARAGRAPH_ALIGNMENT_NEAR, DWRITE_TEXT_ALIGNMENT, DWRITE_TEXT_ALIGNMENT_CENTER,
    DWRITE_TEXT_ALIGNMENT_LEADING, DWRITE_TEXT_ALIGNMENT_TRAILING, DWRITE_TEXT_METRICS,
    DWRITE_TRIMMING, DWRITE_TRIMMING_GRANULARITY_CHARACTER, DWRITE_WORD_WRAPPING_NO_WRAP,
    DWRITE_WORD_WRAPPING_WRAP, IDWriteFactory, IDWriteTextFormat,
};
use windows::core::{HSTRING, Result};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FontWeight {
    Regular,
    Semibold,
}

impl FontWeight {
    fn dwrite(self) -> DWRITE_FONT_WEIGHT {
        match self {
            Self::Regular => DWRITE_FONT_WEIGHT_NORMAL,
            Self::Semibold => DWRITE_FONT_WEIGHT_SEMI_BOLD,
        }
    }
}

/// Alinhamento horizontal do texto no retângulo.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Align {
    #[default]
    Leading,
    Center,
    Trailing,
}

impl Align {
    fn dwrite(self) -> DWRITE_TEXT_ALIGNMENT {
        match self {
            Self::Leading => DWRITE_TEXT_ALIGNMENT_LEADING,
            Self::Center => DWRITE_TEXT_ALIGNMENT_CENTER,
            Self::Trailing => DWRITE_TEXT_ALIGNMENT_TRAILING,
        }
    }
}

/// Fonte, peso e tamanho.
///
/// Numa linha só (padrão), o texto fica centralizado na vertical e o que não
/// couber vira reticências. Com quebra de linha, começa no topo e quebra entre
/// palavras.
pub struct TextStyle {
    format: IDWriteTextFormat,
    factory: IDWriteFactory,
    /// Reaproveitado entre quadros para não alocar a cada desenho.
    buffer: std::cell::RefCell<Vec<u16>>,
}

impl TextStyle {
    pub(crate) fn new(
        factory: &IDWriteFactory,
        family: &str,
        weight: FontWeight,
        size_dip: f32,
        align: Align,
        wrap: bool,
    ) -> Result<Self> {
        unsafe {
            let format = factory.CreateTextFormat(
                &HSTRING::from(family),
                None,
                weight.dwrite(),
                DWRITE_FONT_STYLE_NORMAL,
                DWRITE_FONT_STRETCH_NORMAL,
                size_dip,
                &HSTRING::from(""),
            )?;
            format.SetTextAlignment(align.dwrite())?;
            if wrap {
                format.SetWordWrapping(DWRITE_WORD_WRAPPING_WRAP)?;
                format.SetParagraphAlignment(DWRITE_PARAGRAPH_ALIGNMENT_NEAR)?;
            } else {
                format.SetWordWrapping(DWRITE_WORD_WRAPPING_NO_WRAP)?;
                format.SetParagraphAlignment(DWRITE_PARAGRAPH_ALIGNMENT_CENTER)?;
                let sign = factory.CreateEllipsisTrimmingSign(&format)?;
                format.SetTrimming(
                    &DWRITE_TRIMMING {
                        granularity: DWRITE_TRIMMING_GRANULARITY_CHARACTER,
                        delimiter: 0,
                        delimiterCount: 0,
                    },
                    &sign,
                )?;
            }
            Ok(Self {
                format,
                factory: factory.clone(),
                buffer: std::cell::RefCell::new(Vec::with_capacity(128)),
            })
        }
    }

    /// Largura e altura do texto em DIP, quebrando em `max_width` se o estilo
    /// quebra linhas.
    pub fn measure(&self, text: &str, max_width: f32) -> (f32, f32) {
        let utf16: Vec<u16> = text.encode_utf16().collect();
        unsafe {
            let Ok(layout) =
                self.factory
                    .CreateTextLayout(&utf16, &self.format, max_width.max(1.0), 10_000.0)
            else {
                return (0.0, 0.0);
            };
            let mut m = DWRITE_TEXT_METRICS::default();
            if layout.GetMetrics(&mut m).is_err() {
                return (0.0, 0.0);
            }
            (m.widthIncludingTrailingWhitespace, m.height)
        }
    }

    /// Retângulos (relativos ao canto do texto) que o trecho `start..start+len`
    /// (em unidades UTF-16) ocupa quando `text` é desenhado com largura
    /// `max_width` — um por linha visual se o trecho quebrar.
    pub fn range_rects(
        &self,
        text: &str,
        max_width: f32,
        start: u32,
        len: u32,
    ) -> Vec<crate::Rect> {
        if len == 0 {
            return Vec::new();
        }
        let utf16: Vec<u16> = text.encode_utf16().collect();
        unsafe {
            let Ok(layout) =
                self.factory
                    .CreateTextLayout(&utf16, &self.format, max_width.max(1.0), 10_000.0)
            else {
                return Vec::new();
            };
            let mut buf = vec![DWRITE_HIT_TEST_METRICS::default(); 8];
            let mut count = 0u32;
            if layout
                .HitTestTextRange(start, len, 0.0, 0.0, Some(&mut buf), &mut count)
                .is_err()
            {
                buf = vec![DWRITE_HIT_TEST_METRICS::default(); count as usize];
                if layout
                    .HitTestTextRange(start, len, 0.0, 0.0, Some(&mut buf), &mut count)
                    .is_err()
                {
                    return Vec::new();
                }
            }
            buf.truncate(count as usize);
            buf.iter()
                .map(|m| crate::Rect::new(m.left, m.top, m.width, m.height))
                .collect()
        }
    }

    pub(crate) fn draw(
        &self,
        dc: &ID2D1DeviceContext,
        brush: &ID2D1SolidColorBrush,
        text: &str,
        rect: D2D_RECT_F,
    ) {
        let mut buf = self.buffer.borrow_mut();
        buf.clear();
        buf.extend(text.encode_utf16());
        unsafe {
            dc.DrawText(
                &buf,
                &self.format,
                &rect,
                brush,
                D2D1_DRAW_TEXT_OPTIONS_CLIP | D2D1_DRAW_TEXT_OPTIONS_ENABLE_COLOR_FONT,
                DWRITE_MEASURING_MODE_NATURAL,
            );
        }
    }
}
