//! Cores que o widget deve ter agora.

use sonivitra_widgets::palette::Palette;

use crate::instance::Instance;
use crate::source::Source;

impl Instance {
    /// Cores que o widget deve ter agora (na ilha: o widget aberto).
    pub(crate) fn target_palette(&self, source: &Source) -> Palette {
        if let Some(hc) = self.appearance.high_contrast {
            return Palette::high_contrast(hc.window, hc.text, hc.highlight);
        }
        let palette = match self.colors.as_str() {
            "brand" => None,
            "accent" => Palette::from_color(self.appearance.accent),
            "wallpaper" => Some(Palette::from_wallpaper(self.appearance.wallpaper)),
            _ => source.now.palette,
        }
        .unwrap_or_else(Palette::brand);
        // Modo claro: a ilha é escura salvo quando o claro é escolhido
        // (no automático, fica como um recorte da tela); na barra, segue o
        // tema da barra; nos outros, o dos aplicativos.
        let light = match self.theme.as_str() {
            "light" => true,
            "dark" => false,
            _ if self.island.is_some() => false,
            _ if self.on_taskbar() || self.card => !self.appearance.taskbar_dark,
            _ => !self.appearance.dark,
        };
        let palette = if light { palette.light() } else { palette };
        // A transparência do fundo é escolha do widget ("Fundo"): vale mesmo
        // com os efeitos de transparência do Windows desligados.
        let mut palette = palette.with_custom(&self.custom_colors);
        // Ilha com as cores da capa e sem fundo próprio: o widget aberto tem
        // o fundo da cor da ilha (preto, por padrão), como a linha.
        // (No claro, o fundo claro fica: o texto escuro precisa dele.)
        if self.island.is_some()
            && !light
            && self.custom_colors.background.is_empty()
            && self.colors == "cover"
        {
            palette.background = self.target_line_palette(source).background;
        }
        // O mesmo com as do papel de parede, na linha e no widget.
        if let Some(island) = &self.island
            && !light
            && self.custom_colors.background.is_empty()
            && self.colors == "wallpaper"
            && island.cfg.color == "wallpaper"
            && let Some(c) = self.appearance.wallpaper
        {
            palette = Palette::from_wallpaper(Some(c))
                .with_island_fill(c)
                .with_custom(&self.custom_colors);
        }
        palette
    }
}
