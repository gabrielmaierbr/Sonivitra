//! Desenho de um widget: tamanho, fundo e posição e estilo de cada elemento
//! (capa, título, artista, espectro, botões). Os presets são desenhos prontos;
//! o editor avançado altera um desenho livremente.
//!
//! Coordenadas em DIP, a partir do canto superior esquerdo do widget.
//! Um arquivo de preset leva só aparência — nunca credenciais nem caminhos.

use serde::{Deserialize, Serialize};

/// Retângulo `[x, y, largura, altura]`.
pub type Rect = [f32; 4];

/// Tamanho mínimo e máximo do widget.
pub const MIN_SIZE: f32 = 64.0;
pub const MAX_SIZE: f32 = 800.0;
/// Menor elemento editável.
pub const MIN_PART: f32 = 8.0;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Design {
    /// Preset de origem (`fluent`, `minimal`, `spectrum`, `ambient`) ou
    /// `custom` depois de editado.
    pub preset: String,
    pub size: [f32; 2],
    pub background: Background,
    pub cover: Cover,
    pub title: Text,
    pub artist: Text,
    pub spectrum: Spectrum,
    /// Onde ficam os botões quando fixos (não sobre a capa).
    pub controls: Part,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Background {
    /// 0 = invisível, 1 = sólido.
    pub opacity: f32,
    pub radius: f32,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Cover {
    pub visible: bool,
    pub rect: Rect,
    /// `rounded`, `square` ou `circle`.
    pub shape: String,
    /// Raio dos cantos quando `rounded`.
    pub radius: f32,
    /// Brilho com a cor da capa em volta.
    pub glow: bool,
    pub locked: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Text {
    pub visible: bool,
    pub rect: Rect,
    pub size: f32,
    /// `left`, `center` ou `right`.
    pub align: String,
    pub bold: bool,
    pub locked: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Spectrum {
    pub visible: bool,
    pub rect: Rect,
    /// `bars`, `mirrored` (espelhadas a partir do meio) ou `curve`.
    pub style: String,
    /// Quantas barras desenhar (a análise é reagrupada).
    pub bands: u32,
    pub gap: f32,
    pub peaks: bool,
    pub locked: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Part {
    pub rect: Rect,
    pub locked: bool,
}

/// Elementos que o editor move e redimensiona.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum PartId {
    Cover,
    Title,
    Artist,
    Spectrum,
    Controls,
}

impl PartId {
    pub const ALL: [PartId; 5] = [
        Self::Cover,
        Self::Title,
        Self::Artist,
        Self::Spectrum,
        Self::Controls,
    ];
}

pub const PRESETS: [&str; 4] = ["fluent", "minimal", "spectrum", "ambient"];

impl Default for Design {
    fn default() -> Self {
        Self::fluent()
    }
}

impl Default for Background {
    fn default() -> Self {
        Self {
            opacity: 0.86,
            radius: 12.0,
        }
    }
}

impl Default for Cover {
    fn default() -> Self {
        Self {
            visible: true,
            rect: [12.0, 12.0, 112.0, 112.0],
            shape: "rounded".into(),
            radius: 8.0,
            glow: false,
            locked: false,
        }
    }
}

impl Default for Text {
    fn default() -> Self {
        Self {
            visible: true,
            rect: [0.0, 0.0, 100.0, 20.0],
            size: 14.0,
            align: "left".into(),
            bold: false,
            locked: false,
        }
    }
}

impl Default for Spectrum {
    fn default() -> Self {
        Self {
            visible: true,
            rect: [136.0, 70.0, 212.0, 54.0],
            style: "bars".into(),
            bands: 32,
            gap: 2.0,
            peaks: true,
            locked: false,
        }
    }
}

impl Default for Part {
    fn default() -> Self {
        Self {
            rect: [248.0, 16.0, 100.0, 40.0],
            locked: false,
        }
    }
}

fn text(rect: Rect, size: f32, align: &str, bold: bool) -> Text {
    Text {
        visible: true,
        rect,
        size,
        align: align.into(),
        bold,
        locked: false,
    }
}

impl Design {
    /// Preset pelo nome; `None` se não existir.
    pub fn preset(name: &str) -> Option<Self> {
        match name {
            "fluent" => Some(Self::fluent()),
            "minimal" => Some(Self::minimal()),
            "spectrum" => Some(Self::spectrum_preset()),
            "ambient" => Some(Self::ambient()),
            _ => None,
        }
    }

    /// Capa à esquerda, título e artista, espectro embaixo deles.
    pub fn fluent() -> Self {
        Self {
            preset: "fluent".into(),
            size: [360.0, 136.0],
            background: Background::default(),
            cover: Cover::default(),
            title: text([136.0, 14.0, 212.0, 26.0], 18.0, "left", true),
            artist: text([136.0, 40.0, 212.0, 20.0], 14.0, "left", false),
            spectrum: Spectrum::default(),
            controls: Part::default(),
        }
    }

    /// Faixa compacta: capa pequena e texto, sem espectro.
    pub fn minimal() -> Self {
        Self {
            preset: "minimal".into(),
            size: [300.0, 72.0],
            background: Background {
                opacity: 0.86,
                radius: 10.0,
            },
            cover: Cover {
                rect: [10.0, 10.0, 52.0, 52.0],
                radius: 6.0,
                ..Cover::default()
            },
            title: text([72.0, 13.0, 216.0, 24.0], 16.0, "left", true),
            artist: text([72.0, 37.0, 216.0, 20.0], 13.0, "left", false),
            spectrum: Spectrum {
                visible: false,
                rect: [72.0, 40.0, 216.0, 22.0],
                ..Spectrum::default()
            },
            controls: Part {
                rect: [200.0, 16.0, 90.0, 40.0],
                locked: false,
            },
        }
    }

    /// O espectro em destaque, espelhado; sem capa.
    pub fn spectrum_preset() -> Self {
        Self {
            preset: "spectrum".into(),
            size: [360.0, 128.0],
            background: Background::default(),
            cover: Cover {
                visible: false,
                ..Cover::default()
            },
            title: text([16.0, 12.0, 328.0, 24.0], 16.0, "left", true),
            artist: text([16.0, 34.0, 328.0, 18.0], 12.0, "left", false),
            spectrum: Spectrum {
                rect: [16.0, 58.0, 328.0, 58.0],
                style: "mirrored".into(),
                bands: 48,
                peaks: false,
                ..Spectrum::default()
            },
            controls: Part {
                rect: [244.0, 8.0, 100.0, 40.0],
                locked: false,
            },
        }
    }

    /// Capa circular com brilho, texto centralizado e curva suave; fundo leve.
    pub fn ambient() -> Self {
        Self {
            preset: "ambient".into(),
            size: [260.0, 330.0],
            background: Background {
                opacity: 0.35,
                radius: 20.0,
            },
            cover: Cover {
                rect: [40.0, 24.0, 180.0, 180.0],
                shape: "circle".into(),
                glow: true,
                ..Cover::default()
            },
            title: text([16.0, 216.0, 228.0, 26.0], 18.0, "center", true),
            artist: text([16.0, 242.0, 228.0, 20.0], 14.0, "center", false),
            spectrum: Spectrum {
                rect: [24.0, 272.0, 212.0, 40.0],
                style: "curve".into(),
                peaks: false,
                ..Spectrum::default()
            },
            controls: Part {
                rect: [80.0, 94.0, 100.0, 40.0],
                locked: false,
            },
        }
    }

    pub fn rect(&self, part: PartId) -> Rect {
        match part {
            PartId::Cover => self.cover.rect,
            PartId::Title => self.title.rect,
            PartId::Artist => self.artist.rect,
            PartId::Spectrum => self.spectrum.rect,
            PartId::Controls => self.controls.rect,
        }
    }

    pub fn rect_mut(&mut self, part: PartId) -> &mut Rect {
        match part {
            PartId::Cover => &mut self.cover.rect,
            PartId::Title => &mut self.title.rect,
            PartId::Artist => &mut self.artist.rect,
            PartId::Spectrum => &mut self.spectrum.rect,
            PartId::Controls => &mut self.controls.rect,
        }
    }

    pub fn visible(&self, part: PartId) -> bool {
        match part {
            PartId::Cover => self.cover.visible,
            PartId::Title => self.title.visible,
            PartId::Artist => self.artist.visible,
            PartId::Spectrum => self.spectrum.visible,
            PartId::Controls => true,
        }
    }

    pub fn set_visible(&mut self, part: PartId, on: bool) {
        match part {
            PartId::Cover => self.cover.visible = on,
            PartId::Title => self.title.visible = on,
            PartId::Artist => self.artist.visible = on,
            PartId::Spectrum => self.spectrum.visible = on,
            PartId::Controls => {}
        }
    }

    pub fn locked(&self, part: PartId) -> bool {
        match part {
            PartId::Cover => self.cover.locked,
            PartId::Title => self.title.locked,
            PartId::Artist => self.artist.locked,
            PartId::Spectrum => self.spectrum.locked,
            PartId::Controls => self.controls.locked,
        }
    }

    pub fn set_locked(&mut self, part: PartId, on: bool) {
        match part {
            PartId::Cover => self.cover.locked = on,
            PartId::Title => self.title.locked = on,
            PartId::Artist => self.artist.locked = on,
            PartId::Spectrum => self.spectrum.locked = on,
            PartId::Controls => self.controls.locked = on,
        }
    }

    /// Corrige valores fora do lugar (arquivo editado à mão, preset importado):
    /// tamanhos nos limites, elementos dentro do widget, nomes conhecidos.
    pub fn sanitize(&mut self) {
        let finite = |v: f32, d: f32| if v.is_finite() { v } else { d };
        for i in 0..2 {
            self.size[i] = finite(self.size[i], 200.0).clamp(MIN_SIZE, MAX_SIZE);
        }
        let [w, h] = self.size;
        for part in PartId::ALL {
            let r = self.rect_mut(part);
            for v in r.iter_mut() {
                *v = finite(*v, 0.0);
            }
            r[2] = r[2].clamp(MIN_PART, w);
            r[3] = r[3].clamp(MIN_PART, h);
            r[0] = r[0].clamp(0.0, w - r[2]);
            r[1] = r[1].clamp(0.0, h - r[3]);
        }
        let b = &mut self.background;
        b.opacity = finite(b.opacity, 0.86).clamp(0.0, 1.0);
        b.radius = finite(b.radius, 12.0).clamp(0.0, 64.0);
        let c = &mut self.cover;
        if !["rounded", "square", "circle"].contains(&c.shape.as_str()) {
            c.shape = "rounded".into();
        }
        c.radius = finite(c.radius, 8.0).clamp(0.0, 200.0);
        for t in [&mut self.title, &mut self.artist] {
            t.size = finite(t.size, 14.0).clamp(8.0, 72.0);
            if !["left", "center", "right"].contains(&t.align.as_str()) {
                t.align = "left".into();
            }
        }
        let s = &mut self.spectrum;
        if !["bars", "mirrored", "curve"].contains(&s.style.as_str()) {
            s.style = "bars".into();
        }
        s.bands = s.bands.clamp(4, 96);
        s.gap = finite(s.gap, 2.0).clamp(0.0, 16.0);
        if !PRESETS.contains(&self.preset.as_str()) {
            self.preset = "custom".into();
        }
    }
}

/// Arquivo de preset para importar e exportar (`.sonivitra-preset`, em TOML).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PresetFile {
    /// Sempre `sonivitra-preset`: evita importar outro TOML por engano.
    pub format: String,
    pub version: u32,
    pub name: String,
    pub design: Design,
    #[serde(default)]
    pub appearance: crate::Appearance,
}

pub const PRESET_FORMAT: &str = "sonivitra-preset";

impl PresetFile {
    pub fn new(name: &str, design: &Design, appearance: &crate::Appearance) -> Self {
        Self {
            format: PRESET_FORMAT.into(),
            version: 1,
            name: name.into(),
            design: design.clone(),
            appearance: appearance.clone(),
        }
    }

    pub fn to_toml(&self) -> Result<String, crate::Error> {
        toml::to_string_pretty(self).map_err(|e| crate::Error::Parse(e.to_string()))
    }

    /// Lê e valida; os valores já saem corrigidos.
    pub fn parse(text: &str) -> Result<Self, crate::Error> {
        let mut p: PresetFile =
            toml::from_str(text).map_err(|e| crate::Error::Parse(e.to_string()))?;
        if p.format != PRESET_FORMAT {
            return Err(crate::Error::Parse("não é um preset do Sonivitra".into()));
        }
        if p.version > 1 {
            return Err(crate::Error::NewerVersion(p.version));
        }
        p.design.sanitize();
        p.appearance.sanitize();
        p.name = p
            .name
            .chars()
            .filter(|c| !c.is_control())
            .take(40)
            .collect();
        Ok(p)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn presets_validos() {
        for name in PRESETS {
            let d = Design::preset(name).unwrap();
            let mut s = d.clone();
            s.sanitize();
            assert_eq!(d, s, "{name} já sai dentro dos limites");
        }
        assert!(Design::preset("outro").is_none());
    }

    #[test]
    fn corrige_valores_fora_do_lugar() {
        let mut d = Design::fluent();
        d.size = [5000.0, f32::NAN];
        d.cover.rect = [-50.0, 900.0, 2.0, 2000.0];
        d.cover.shape = "estrela".into();
        d.spectrum.bands = 1000;
        d.title.align = "?".into();
        d.preset = "x".into();
        d.sanitize();
        assert_eq!(d.size, [MAX_SIZE, 200.0]);
        let r = d.cover.rect;
        assert!(r[0] >= 0.0 && r[1] >= 0.0 && r[0] + r[2] <= 800.0 && r[1] + r[3] <= 200.0);
        assert_eq!(r[2], MIN_PART);
        assert_eq!(d.cover.shape, "rounded");
        assert_eq!(d.spectrum.bands, 96);
        assert_eq!(d.title.align, "left");
        assert_eq!(d.preset, "custom");
    }

    #[test]
    fn preset_ida_e_volta() {
        let p = PresetFile::new("Meu", &Design::ambient(), &crate::Appearance::default());
        let text = p.to_toml().unwrap();
        assert_eq!(PresetFile::parse(&text).unwrap(), p);
        // Outro TOML qualquer não é aceito.
        assert!(
            PresetFile::parse("format = \"x\"\nversion = 1\nname = \"a\"\n[design]\n").is_err()
        );
    }
}
