//! Estilos de texto (DirectWrite).

use windows::Win32::Graphics::Direct2D::Common::D2D_RECT_F;
use windows::Win32::Graphics::Direct2D::{
    D2D1_DRAW_TEXT_OPTIONS_CLIP, D2D1_DRAW_TEXT_OPTIONS_ENABLE_COLOR_FONT, ID2D1DeviceContext,
    ID2D1SolidColorBrush,
};
use windows::Win32::Graphics::DirectWrite::{
    DWRITE_FONT_STRETCH_NORMAL, DWRITE_FONT_STYLE_NORMAL, DWRITE_FONT_WEIGHT,
    DWRITE_FONT_WEIGHT_NORMAL, DWRITE_FONT_WEIGHT_SEMI_BOLD, DWRITE_MEASURING_MODE_NATURAL,
    DWRITE_PARAGRAPH_ALIGNMENT_CENTER, DWRITE_TRIMMING, DWRITE_TRIMMING_GRANULARITY_CHARACTER,
    DWRITE_WORD_WRAPPING_NO_WRAP, IDWriteFactory, IDWriteTextFormat,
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

/// Fonte, peso e tamanho; uma linha, centralizada na vertical, com reticências.
pub struct TextStyle {
    format: IDWriteTextFormat,
    /// Reaproveitado entre quadros para não alocar a cada desenho.
    buffer: std::cell::RefCell<Vec<u16>>,
}

impl TextStyle {
    pub(crate) fn new(
        factory: &IDWriteFactory,
        family: &str,
        weight: FontWeight,
        size_dip: f32,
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
            Ok(Self {
                format,
                buffer: std::cell::RefCell::new(Vec::with_capacity(128)),
            })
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
