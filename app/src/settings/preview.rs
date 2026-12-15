//! Prévias dos widgets dentro da central, desenhadas pelo mesmo código que
//! desenha o widget na área de trabalho.

use sonivitra_render::{Frame, Graphics, Rect};
use sonivitra_storage::portable::catalog;
use sonivitra_storage::{Design, WidgetConfig, design::PRESETS};
use sonivitra_widgets::palette::Palette;
use sonivitra_widgets::widget::{
    BarOrder, ControlsPlacement, ControlsView, MediaWidget, NowPlaying,
};

pub struct Previews {
    /// Letra de exemplo (traduzida), para as prévias que mostram a letra.
    lyrics_sample: Option<(String, std::sync::Arc<sonivitra_lyrics::Lyrics>)>,
    /// Um por preset, na ordem de [`PRESETS`].
    pub presets: Vec<MediaWidget>,
    /// Um por estilo pronto da ilha, na ordem de `ISLAND_STYLES`.
    pub island: Vec<MediaWidget>,
    /// Um por widget oficial do catálogo, na ordem dele.
    pub catalog_widgets: Vec<MediaWidget>,
    /// Um por ilha oficial do catálogo, na ordem dele.
    pub catalog_islands: Vec<MediaWidget>,
    /// O desenho do widget aberto na central.
    current: Option<MediaWidget>,
    /// Prévias dos estilos salvos, refeitas quando o desenho muda.
    saved: Vec<MediaWidget>,
    pub levels: Vec<f32>,
    /// Windows em modo claro (para a prévia de quem segue o Windows).
    pub system_light: bool,
}

impl Previews {
    pub fn new(graphics: &Graphics) -> windows::core::Result<Self> {
        let presets = PRESETS
            .iter()
            .map(|p| MediaWidget::new(graphics, &Design::preset(p).unwrap_or_default()))
            .collect::<windows::core::Result<Vec<_>>>()?;
        let island = sonivitra_storage::ISLAND_STYLES
            .iter()
            .map(|name| {
                let design = sonivitra_storage::Island::default()
                    .apply_style(name)
                    .unwrap_or_default();
                let mut view = MediaWidget::new(graphics, &design)?;
                // Alguns estilos põem os botões sobre a capa (só com o mouse).
                view.controls = match sonivitra_storage::Island::style_controls(name) {
                    "cover" => ControlsPlacement::Cover,
                    _ => ControlsPlacement::Inline,
                };
                Ok(view)
            })
            .collect::<windows::core::Result<Vec<_>>>()?;
        let view = |design: &Design, appearance: &sonivitra_storage::Appearance| {
            let mut v = MediaWidget::new(graphics, design)?;
            v.bar_order = BarOrder::parse(&appearance.bar_order).unwrap_or_default();
            v.controls = ControlsPlacement::parse(&appearance.controls).unwrap_or_default();
            Ok(v)
        };
        let catalog_widgets = catalog::widgets()
            .iter()
            .map(|e| view(&e.file.design, &e.file.appearance))
            .collect::<windows::core::Result<Vec<_>>>()?;
        let catalog_islands = catalog::islands()
            .iter()
            .map(|e| view(&e.file.design, &e.file.appearance))
            .collect::<windows::core::Result<Vec<_>>>()?;
        // Um espectro parado, com cara de música: graves mais fortes.
        let levels = (0..32)
            .map(|i| {
                let x = i as f32 / 31.0;
                (0.85 - 0.55 * x + 0.18 * (x * 19.0).sin()).clamp(0.08, 1.0)
            })
            .collect();
        Ok(Self {
            presets,
            island,
            catalog_widgets,
            catalog_islands,
            current: None,
            saved: Vec::new(),
            levels,
            system_light: false,
            lyrics_sample: None,
        })
    }

    /// Cores de um estilo do catálogo: as dele, no claro ou no escuro
    /// (`auto` segue o tema da central).
    pub fn catalog_palette(appearance: &sonivitra_storage::Appearance, dark_ui: bool) -> Palette {
        let light = match appearance.theme.as_str() {
            "light" => true,
            "dark" => false,
            _ => !dark_ui,
        };
        let base = if light {
            Palette::brand().light()
        } else {
            Palette::brand()
        };
        base.with_custom(&appearance.custom)
    }

    /// Desenha o widget como está configurado agora (mesma regra de [`Self::draw`]).
    #[allow(clippy::too_many_arguments)]
    pub fn draw_current(
        &mut self,
        graphics: &Graphics,
        frame: &Frame<'_>,
        config: &WidgetConfig,
        area: Rect,
        title: &str,
        artist: &str,
        max_scale: f32,
    ) -> windows::core::Result<(f32, f32, f32)> {
        let mut view = match self.current.take() {
            Some(mut v) => {
                v.set_design(graphics, &config.design)?;
                v
            }
            None => MediaWidget::new(graphics, &config.design)?,
        };
        view.bar_order = BarOrder::parse(&config.appearance.bar_order).unwrap_or_default();
        view.controls = ControlsPlacement::parse(&config.appearance.controls).unwrap_or_default();
        let light = match config.appearance.theme.as_str() {
            "light" => true,
            "dark" => false,
            _ => self.system_light,
        } && !config.placement.on_island();
        let palette = if light {
            Palette::brand().light()
        } else {
            Palette::brand()
        }
        .with_custom(&config.appearance.custom);
        let result = self.draw(frame, &view, &palette, area, title, artist, max_scale);
        self.current = Some(view);
        Ok(result)
    }

    /// Desenha a prévia do estilo salvo `i` (cria ou atualiza o desenho
    /// guardado para ele).
    #[allow(clippy::too_many_arguments)]
    pub fn draw_saved(
        &mut self,
        graphics: &Graphics,
        frame: &Frame<'_>,
        i: usize,
        design: &Design,
        palette: &Palette,
        area: Rect,
        title: &str,
        artist: &str,
    ) -> windows::core::Result<()> {
        while self.saved.len() <= i {
            self.saved.push(MediaWidget::new(graphics, design)?);
        }
        if self.saved[i].design() != design {
            self.saved[i].set_design(graphics, design)?;
        }
        let view = &self.saved[i];
        self.draw(frame, view, palette, area, title, artist, 1.0);
        Ok(())
    }

    /// Letra de exemplo: linhas separadas por `|`, uma por segundo.
    pub fn set_lyrics_sample(&mut self, text: &str) {
        if self.lyrics_sample.as_ref().is_some_and(|(t, _)| t == text) {
            return;
        }
        let lrc: String = text
            .split('|')
            .enumerate()
            .map(|(i, l)| {
                format!(
                    "[00:{i:02}.00]{l}
"
                )
            })
            .collect();
        self.lyrics_sample = sonivitra_lyrics::Lyrics::parse_lrc(&lrc, "LRCLIB")
            .map(|l| (text.to_string(), std::sync::Arc::new(l)));
    }

    /// Desenha `view` em `area`, na maior escala que couber, centralizado.
    /// Devolve a escala e a origem (para converter o mouse).
    #[allow(clippy::too_many_arguments)]
    pub fn draw(
        &self,
        frame: &Frame<'_>,
        view: &MediaWidget,
        palette: &Palette,
        area: Rect,
        title: &str,
        artist: &str,
        max_scale: f32,
    ) -> (f32, f32, f32) {
        let (w, h) = view.size();
        let scale = (area.w / w).min(area.h / h).min(max_scale);
        let ox = area.x + (area.w - w * scale) / 2.0;
        let oy = area.y + (area.h - h * scale) / 2.0;
        let now = NowPlaying {
            title: title.into(),
            artist: artist.into(),
            lyrics: self.lyrics_sample.as_ref().map(|(_, l)| l.clone()),
            ..Default::default()
        };
        // Segunda linha em foco, sem animação.
        view.lyrics_at.set(sonivitra_widgets::widget::LyricsFrame {
            position_ms: 1500,
            duration_ms: 4000,
            still: true,
            ..Default::default()
        });
        let peaks: Vec<f32> = self.levels.iter().map(|l| (l + 0.08).min(1.0)).collect();
        // Botões fixos aparecem; os sobre a capa só com o mouse (escondidos).
        let controls = ControlsView {
            reveal: if matches!(
                view.controls,
                ControlsPlacement::Inline | ControlsPlacement::Hover
            ) {
                1.0
            } else {
                0.0
            },
            enabled: [1.0; 5],
            ..Default::default()
        };
        frame.set_transform(scale, ox, oy);
        view.paint(frame, palette, &now, &self.levels, &peaks, &controls, 1.0);
        frame.reset_transform();
        (scale, ox, oy)
    }
}
