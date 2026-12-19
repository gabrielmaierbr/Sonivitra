//! Efeitos de um desenho (os componentes do formato `.rs`): um estilo
//! animado com duas cores para a letra, a barra de progresso, os botões ou
//! a capa. Sem efeito, a parte usa o desenho de sempre.

use serde::{Deserialize, Serialize};

use crate::portable::FxKind;

/// Um efeito: estilo (um de [`FxKind::styles`]), cores A e B (`#RRGGBB`) e
/// o período da demonstração, em segundos.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Effect {
    pub style: String,
    pub a: String,
    pub b: String,
    pub period: f32,
}

/// Efeitos de cada parte do widget.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Effects {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub lyrics: Option<Effect>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub progress: Option<Effect>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub buttons: Option<Effect>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cover: Option<Effect>,
}

/// Efeitos de letra com as cores de cada um.
pub const LYRICS: [(&str, &str, &str); 14] = [
    ("wash", "#6DE5EF", "#A293FF"),
    ("dew", "#FFD892", "#FFA5AE"),
    ("echo", "#FF96CE", "#B291FF"),
    ("focus", "#A1F6CB", "#6DD7FF"),
    ("spark", "#FFD686", "#FF8764"),
    ("glow", "#E4ABFF", "#9872FA"),
    ("fluent11_lyrics", "#70CCFF", "#5776DB"),
    ("metro_lyrics", "#46B5FF", "#0078D4"),
    ("material_lyrics", "#D0BCFF", "#9971E2"),
    ("aqua_lyrics", "#FFD1CA", "#F38397"),
    ("ctp_macchiato_lyrics", "#7DC4E4", "#B7BDF8"),
    ("ctp_frappe_lyrics", "#BABBF1", "#EEBEBE"),
    ("ctp_latte_lyrics", "#8839EF", "#FE640B"),
    ("ctp_mocha_lyrics", "#CBA6F7", "#F5C2E7"),
];

/// Efeitos de progresso com as cores de cada um.
pub const PROGRESS: [(&str, &str, &str); 14] = [
    ("comet", "#60E4FF", "#9782FF"),
    ("terrain", "#FFB369", "#FF7077"),
    ("stars", "#D9B1FF", "#8881FF"),
    ("braid", "#5CEDBE", "#50C8FA"),
    ("runway", "#FFE293", "#FF7A70"),
    ("softwave", "#FF94D1", "#A688FF"),
    ("fluent11_progress", "#70CCFF", "#5776DB"),
    ("metro_progress", "#46B5FF", "#0078D4"),
    ("material_progress", "#D0BCFF", "#9971E2"),
    ("aqua_progress", "#FFD1CA", "#F38397"),
    ("ctp_macchiato_progress", "#7DC4E4", "#B7BDF8"),
    ("ctp_frappe_progress", "#BABBF1", "#81C8BE"),
    ("ctp_latte_progress", "#8839EF", "#FE640B"),
    ("ctp_mocha_progress", "#CBA6F7", "#F5C2E7"),
];

/// Efeitos de botões com as cores de cada um.
pub const BUTTONS: [(&str, &str, &str); 14] = [
    ("satellite", "#BBA2FF", "#76DFFF"),
    ("keys", "#FFAE68", "#FF805E"),
    ("wing", "#80F4D3", "#6DB1FF"),
    ("ribbon", "#FF89BA", "#C6A7FF"),
    ("facet", "#96E3FF", "#7781FF"),
    ("frost", "#D2EBFF", "#B9A4FF"),
    ("fluent11_buttons", "#70CCFF", "#5776DB"),
    ("metro_buttons", "#46B5FF", "#0078D4"),
    ("material_buttons", "#D0BCFF", "#9971E2"),
    ("aqua_buttons", "#FFD1CA", "#F38397"),
    ("ctp_macchiato_buttons", "#7DC4E4", "#B7BDF8"),
    ("ctp_frappe_buttons", "#BABBF1", "#EEBEBE"),
    ("ctp_latte_buttons", "#8839EF", "#FE640B"),
    ("ctp_mocha_buttons", "#CBA6F7", "#F5C2E7"),
];

/// Efeitos de capa com as cores de cada um.
pub const COVER: [(&str, &str, &str); 14] = [
    ("arch", "#FFB065", "#FF7284"),
    ("rosette", "#FC99C8", "#B17BFF"),
    ("gem", "#56E8D1", "#545CE2"),
    ("drop", "#7FDAFF", "#A08DFF"),
    ("ticket", "#FFB884", "#EB689C"),
    ("vinyl", "#EDABFF", "#798CFF"),
    ("fluent11_cover", "#70CCFF", "#5776DB"),
    ("metro_cover", "#46B5FF", "#0078D4"),
    ("material_cover", "#D0BCFF", "#9971E2"),
    ("aqua_cover", "#FFD1CA", "#F38397"),
    ("ctp_macchiato_cover", "#7DC4E4", "#B7BDF8"),
    ("ctp_frappe_cover", "#BABBF1", "#EEBEBE"),
    ("ctp_latte_cover", "#8839EF", "#FE640B"),
    ("ctp_mocha_cover", "#CBA6F7", "#F5C2E7"),
];

/// Movimentos da ilha com as cores de cada um (guardados na ilha, não no
/// desenho).
pub const MOTION: [(&str, &str, &str); 14] = [
    ("fusion", "#B4A2FF", "#6BC8FF"),
    ("horizon", "#64ECDE", "#8C9FFF"),
    ("shutter", "#FFC375", "#FF7A83"),
    ("eclipse", "#FF96D4", "#9B81FF"),
    ("fold", "#B1F178", "#3DDAD9"),
    ("damped", "#94D9FF", "#907EFF"),
    ("fluent11_motion", "#70CCFF", "#5776DB"),
    ("metro_motion", "#46B5FF", "#0078D4"),
    ("material_motion", "#D0BCFF", "#9971E2"),
    ("aqua_motion", "#FFD1CA", "#F38397"),
    ("ctp_macchiato_motion", "#7DC4E4", "#B7BDF8"),
    ("ctp_frappe_motion", "#BABBF1", "#EEBEBE"),
    ("ctp_latte_motion", "#8839EF", "#FE640B"),
    ("ctp_mocha_motion", "#CBA6F7", "#F5C2E7"),
];

/// Quantas das duas cores o efeito `style` usa no desenho.
pub fn colors_used(style: &str) -> usize {
    match style {
        "fluent11_lyrics" | "focus" | "fluent11_progress" | "aqua_progress" | "softwave"
        | "aqua_buttons" | "eclipse" | "metro_motion" => 1,
        "fluent11_motion" | "aqua_motion" | "material_motion" | "ctp_latte_motion" | "fusion"
        | "horizon" | "shutter" | "damped" => 0,
        _ => 2,
    }
}

fn is_hex(c: &str) -> bool {
    c.len() == 7 && c.starts_with('#') && c[1..].bytes().all(|b| b.is_ascii_hexdigit())
}

impl Effect {
    /// O efeito de letra `style` com as cores dele.
    pub fn lyrics(style: &str) -> Option<Self> {
        Self::from_list(&LYRICS, style)
    }

    /// O efeito de progresso `style` com as cores dele.
    pub fn progress(style: &str) -> Option<Self> {
        Self::from_list(&PROGRESS, style)
    }

    /// O efeito de botões `style` com as cores dele.
    pub fn buttons(style: &str) -> Option<Self> {
        Self::from_list(&BUTTONS, style)
    }

    /// O efeito de capa `style` com as cores dele.
    pub fn cover(style: &str) -> Option<Self> {
        Self::from_list(&COVER, style)
    }

    /// O movimento da ilha `style` com as cores dele.
    pub fn motion(style: &str) -> Option<Self> {
        Self::from_list(&MOTION, style)
    }

    fn from_list(list: &[(&str, &str, &str)], style: &str) -> Option<Self> {
        let (style, a, b) = list.iter().find(|(k, _, _)| *k == style)?;
        Some(Self {
            style: (*style).into(),
            a: (*a).into(),
            b: (*b).into(),
            period: 4.0,
        })
    }

    /// Válido para a categoria `kind`: estilo conhecido e cores certas (o
    /// período volta para os limites).
    pub(crate) fn sanitize(mut self, kind: FxKind) -> Option<Self> {
        if !kind.styles().contains(&self.style.as_str()) || !is_hex(&self.a) || !is_hex(&self.b) {
            return None;
        }
        self.period = if self.period.is_finite() {
            self.period.clamp(1.0, 30.0)
        } else {
            4.0
        };
        Some(self)
    }
}

impl Effects {
    pub fn is_empty(&self) -> bool {
        *self == Self::default()
    }

    /// O efeito da categoria `kind` (movimento é da ilha, não do desenho).
    pub fn get(&self, kind: FxKind) -> Option<&Effect> {
        match kind {
            FxKind::Lyrics => self.lyrics.as_ref(),
            FxKind::Progress => self.progress.as_ref(),
            FxKind::Buttons => self.buttons.as_ref(),
            FxKind::Cover => self.cover.as_ref(),
            FxKind::Motion => None,
        }
    }

    /// Lugar do efeito da categoria `kind` (`None` para movimento).
    pub fn slot(&mut self, kind: FxKind) -> Option<&mut Option<Effect>> {
        match kind {
            FxKind::Lyrics => Some(&mut self.lyrics),
            FxKind::Progress => Some(&mut self.progress),
            FxKind::Buttons => Some(&mut self.buttons),
            FxKind::Cover => Some(&mut self.cover),
            FxKind::Motion => None,
        }
    }

    /// Tira os efeitos inválidos (estilo desconhecido, cor errada).
    pub fn sanitize(&mut self) {
        for kind in FxKind::ALL {
            if let Some(slot) = self.slot(kind) {
                *slot = slot.take().and_then(|e| e.sanitize(kind));
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn efeitos_de_letra_do_formato() {
        let styles = FxKind::Lyrics.styles();
        assert_eq!(styles.len(), LYRICS.len());
        for (k, _, _) in LYRICS {
            let e = Effect::lyrics(k).unwrap();
            assert_eq!(e.clone().sanitize(FxKind::Lyrics), Some(e));
        }
        let mut fx = Effects {
            lyrics: Some(Effect {
                style: "nada".into(),
                ..Effect::lyrics("dew").unwrap()
            }),
            ..Default::default()
        };
        fx.sanitize();
        assert!(fx.is_empty());
        assert_eq!(FxKind::Progress.styles().len(), PROGRESS.len());
        for (k, _, _) in PROGRESS {
            let e = Effect::progress(k).unwrap();
            assert_eq!(e.clone().sanitize(FxKind::Progress), Some(e));
        }
        assert_eq!(FxKind::Buttons.styles().len(), BUTTONS.len());
        for (k, _, _) in BUTTONS {
            let e = Effect::buttons(k).unwrap();
            assert_eq!(e.clone().sanitize(FxKind::Buttons), Some(e));
        }
        assert_eq!(FxKind::Cover.styles().len(), COVER.len());
        for (k, _, _) in COVER {
            let e = Effect::cover(k).unwrap();
            assert_eq!(e.clone().sanitize(FxKind::Cover), Some(e));
        }
        assert_eq!(FxKind::Motion.styles().len(), MOTION.len());
        for (k, _, _) in MOTION {
            let e = Effect::motion(k).unwrap();
            assert_eq!(e.clone().sanitize(FxKind::Motion), Some(e));
        }
    }
}
