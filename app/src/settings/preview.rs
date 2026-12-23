//! Prévias dos widgets dentro da central, desenhadas pelo mesmo código que
//! desenha o widget na área de trabalho.

use sonivitra_render::{Color, Frame, Graphics, Rect};
use sonivitra_storage::portable::catalog;
use sonivitra_storage::{Design, WidgetConfig};
use sonivitra_widgets::palette::Palette;
use sonivitra_widgets::widget::{
    BarOrder, ControlsPlacement, ControlsView, MediaWidget, NowPlaying,
};

pub struct Previews {
    /// Letra de exemplo (traduzida), para as prévias que mostram a letra.
    lyrics_sample: Option<(String, std::sync::Arc<sonivitra_lyrics::Lyrics>)>,
    /// Um por widget oficial do catálogo, na ordem dele.
    pub catalog_widgets: Vec<MediaWidget>,
    /// O desenho do widget aberto na central.
    current: Option<MediaWidget>,
    /// Prévias dos estilos salvos, refeitas quando o desenho muda.
    saved: Vec<MediaWidget>,
    pub levels: Vec<f32>,
    /// Windows em modo claro (para a prévia de quem segue o Windows).
    pub system_light: bool,
    /// Barra de tarefas em modo claro (tem tema próprio no Windows).
    pub bar_light: bool,
    /// Cor marcante do papel de parede, para os estilos que a seguem.
    pub wallpaper: Option<sonivitra_widgets::palette::Rgb>,
    /// Prévias das galerias já desenhadas, por (galeria, índice): o que as
    /// gerou (tamanho, nitidez, tema e textos) e a imagem.
    thumbs: std::collections::HashMap<(u8, usize), (String, sonivitra_render::Snapshot)>,
    /// Ícone de aplicativo de exemplo: o do próprio programa.
    app_icon: Option<sonivitra_render::Image>,
    /// Imagens da linha recolhida que está sendo desenhada.
    line_pictures: sonivitra_widgets::modules::picture::Pictures,
    /// Imagem do lembrete de água, pelo nome do arquivo (vazio = a padrão).
    reminder: Option<(String, Option<sonivitra_render::Image>)>,
}

/// Cor da capa de exemplo de um estilo: a do espectro dele ou, sem ela, a do
/// destaque; `None` = a da marca.
fn sample_cover(
    appearance: &sonivitra_storage::Appearance,
    wallpaper: Option<sonivitra_widgets::palette::Rgb>,
) -> Option<sonivitra_widgets::palette::Rgb> {
    if appearance.colors == "wallpaper" && wallpaper.is_some() {
        return wallpaper;
    }
    let custom = &appearance.custom;
    sonivitra_storage::parse_hex(&custom.spectrum)
        .or_else(|| sonivitra_storage::parse_hex(&custom.highlight))
}

/// A letra de exemplo com tempo por palavra: as de cada linha igualmente
/// espaçadas em um segundo, a duração dela.
fn timed_words(lyrics: &sonivitra_lyrics::Lyrics) -> sonivitra_lyrics::Lyrics {
    let mut lyrics = lyrics.clone();
    for line in &mut lyrics.lines {
        let Some(from) = line.time_ms else { continue };
        let starts: Vec<usize> = line
            .text
            .split_whitespace()
            .map(|w| w.as_ptr() as usize - line.text.as_ptr() as usize)
            .collect();
        let step = 1000 / starts.len().max(1) as i64;
        line.words = starts
            .iter()
            .enumerate()
            .map(|(i, &start)| sonivitra_lyrics::Word {
                time_ms: from + i as i64 * step,
                end_ms: None,
                start,
            })
            .collect();
    }
    lyrics
}

impl Previews {
    pub fn new(graphics: &Graphics) -> windows::core::Result<Self> {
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
        // Um espectro parado, com cara de música: graves mais fortes.
        let levels = (0..32)
            .map(|i| {
                let x = i as f32 / 31.0;
                (0.85 - 0.55 * x + 0.18 * (x * 19.0).sin()).clamp(0.08, 1.0)
            })
            .collect();
        Ok(Self {
            catalog_widgets,
            current: None,
            saved: Vec::new(),
            levels,
            system_light: false,
            bar_light: false,
            wallpaper: None,
            lyrics_sample: None,
            thumbs: std::collections::HashMap::new(),
            app_icon: graphics.image(crate::demo::APP_ICON).ok(),
            line_pictures: Default::default(),
            reminder: None,
        })
    }

    /// Imagem do lembrete de água; a padrão se o arquivo sumiu.
    pub fn reminder_image(
        &mut self,
        graphics: &Graphics,
        file: &str,
    ) -> Option<&sonivitra_render::Image> {
        if self.reminder.as_ref().is_none_or(|(f, _)| f != file) {
            let own = (!file.is_empty())
                .then(|| std::fs::read(sonivitra_storage::pictures_dir().join(file)).ok())
                .flatten()
                .and_then(|b| graphics.image(&b).ok());
            let image = own.or_else(|| graphics.image(crate::extras::WATER_PICTURE).ok());
            self.reminder = Some((file.to_string(), image));
        }
        self.reminder.as_ref()?.1.as_ref()
    }

    /// Prévia do widget `j` do catálogo, guardada numa imagem e só copiada
    /// nos quadros seguintes (desenhar dezenas de widgets inteiros a cada
    /// quadro deixava a galeria lenta). Refeita se o tamanho, a nitidez, o
    /// tema ou os textos mudam.
    #[allow(clippy::too_many_arguments)]
    pub fn draw_catalog(
        &mut self,
        graphics: &Graphics,
        frame: &Frame<'_>,
        j: usize,
        palette: &Palette,
        dark: bool,
        area: Rect,
        title: &str,
        artist: &str,
    ) {
        let lyrics = self
            .lyrics_sample
            .as_ref()
            .map_or(String::new(), |(t, _)| t.clone());
        let sig = format!("{dark}|{:?}|{title}|{artist}|{lyrics}", self.wallpaper);
        // O mapa sai por um momento: o desenho usa o resto de `self`.
        let mut thumbs = std::mem::take(&mut self.thumbs);
        cached_in(&mut thumbs, graphics, frame, (0, j), &sig, area, |f, r| {
            self.draw(f, &self.catalog_widgets[j], palette, r, title, artist, 1.0);
        });
        self.thumbs = thumbs;
    }

    /// Solta as prévias guardadas (ao sair da galeria).
    pub fn forget_thumbs(&mut self) {
        self.thumbs.clear();
    }

    /// Cores de um estilo do catálogo: as dele, no claro ou no escuro
    /// (`auto` segue o tema da central).
    pub fn catalog_palette(
        &self,
        appearance: &sonivitra_storage::Appearance,
        dark_ui: bool,
    ) -> Palette {
        let light = match appearance.theme.as_str() {
            "light" => true,
            "dark" => false,
            _ => !dark_ui,
        };
        self.base_palette(appearance, light)
    }

    /// Cores de `appearance` sem uma faixa tocando: as da marca (ou as do
    /// papel de parede, para quem o segue), com as escolhidas por cima.
    fn base_palette(&self, appearance: &sonivitra_storage::Appearance, light: bool) -> Palette {
        let base = if appearance.colors == "wallpaper" {
            Palette::from_wallpaper(self.wallpaper)
        } else {
            Palette::brand()
        };
        let base = if light { base.light() } else { base };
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
        let design = config.drawn_design();
        let mut view = match self.current.take() {
            Some(mut v) => {
                v.set_design(graphics, &design)?;
                v
            }
            None => MediaWidget::new(graphics, &design)?,
        };
        view.bar_order = BarOrder::parse(&config.appearance.bar_order).unwrap_or_default();
        view.controls = if config.placement.on_obs() {
            ControlsPlacement::None
        } else {
            ControlsPlacement::parse(&config.appearance.controls).unwrap_or_default()
        };
        view.bar_marquee = config.placement.taskbar_marquee;
        view.marquee_speed.set(config.marquee());
        let light = match config.appearance.theme.as_str() {
            "light" => true,
            "dark" => false,
            _ => self.system_light && !config.placement.on_island(),
        };
        let palette = self.base_palette(&config.appearance, light);
        let result = self.draw(frame, &view, &palette, area, title, artist, max_scale);
        self.current = Some(view);
        Ok(result)
    }

    /// Desenha o widget da barra de `config` numa barra de tarefas no pé de
    /// `area`, entre os aplicativos e a bandeja, no alinhamento escolhido.
    #[allow(clippy::too_many_arguments)]
    pub fn draw_taskbar(
        &mut self,
        graphics: &Graphics,
        frame: &Frame<'_>,
        config: &WidgetConfig,
        area: Rect,
        lyrics: bool,
        title: &str,
        artist: &str,
    ) -> windows::core::Result<()> {
        self.paint_bar(graphics, frame, config, area, lyrics, title, artist, false)
    }

    /// Só o pedaço da barra com o widget, para as miniaturas.
    #[allow(clippy::too_many_arguments)]
    pub fn draw_bar_tile(
        &mut self,
        graphics: &Graphics,
        frame: &Frame<'_>,
        config: &WidgetConfig,
        area: Rect,
        lyrics: bool,
        title: &str,
        artist: &str,
    ) -> windows::core::Result<()> {
        self.paint_bar(graphics, frame, config, area, lyrics, title, artist, true)
    }

    #[allow(clippy::too_many_arguments)]
    fn paint_bar(
        &mut self,
        graphics: &Graphics,
        frame: &Frame<'_>,
        config: &WidgetConfig,
        area: Rect,
        lyrics: bool,
        title: &str,
        artist: &str,
        tile: bool,
    ) -> windows::core::Result<()> {
        use crate::instance::taskbar::{BarFit, bar_design};
        const BAR_H: f32 = 48.0;
        // Lugar dos aplicativos e da bandeja, dos lados.
        let (apps, tray) = if tile { (8.0, 8.0) } else { (148.0, 84.0) };
        let wp = &config.placement;
        let style = wp.bar_style();
        let lyrics = lyrics && wp.taskbar_lyrics;
        let fx = config.design.effects.lyrics.as_ref();
        let mut width = wp.taskbar_width;
        let mut design = bar_design((width, BAR_H), &wp.taskbar_items, lyrics, style, None, fx);
        let mut view = match self.current.take() {
            Some(mut v) => {
                v.set_design(graphics, &design)?;
                v
            }
            None => MediaWidget::new(graphics, &design)?,
        };
        if wp.taskbar_adaptive {
            let now = NowPlaying {
                title: title.into(),
                artist: artist.into(),
                lyrics: self.lyrics_sample.as_ref().map(|(_, l)| l.clone()),
                app_icon: self.app_icon.clone(),
                ..Default::default()
            };
            let fit = BarFit::of(
                &view,
                &now,
                Default::default(),
                &wp.taskbar_items,
                lyrics,
                style,
            );
            width = fit.width;
            design = bar_design(
                (width, BAR_H),
                &wp.taskbar_items,
                lyrics,
                style,
                Some(fit),
                fx,
            );
            view.set_design(graphics, &design)?;
        }
        view.bar_order = BarOrder::parse(&config.appearance.bar_order).unwrap_or_default();
        view.controls = crate::instance::controls::controls_for(config);
        view.bar_marquee = false;
        let light = match config.appearance.theme.as_str() {
            "light" => true,
            "dark" => false,
            _ => self.bar_light,
        };
        let palette = self.base_palette(&config.appearance, light);

        // Ampliada quando cabe; uma largura grande encolhe a barra toda.
        // Com os aplicativos no centro, há espaço livre dos dois lados.
        let centered = !tile && sonivitra_platform::taskbar::centered();
        let side = crate::settings::pages::widget::place::bar_side(wp, centered);
        let before = side == "before";
        let whole = if centered {
            let room = width + if before { 20.0 } else { tray + 10.0 };
            apps + 2.0 * room
        } else {
            apps + width + tray
        };
        let k = (area.w / whole)
            .min(1.4)
            .min(area.h * if tile { 1.0 } else { 0.5 } / BAR_H);
        let y = if tile {
            area.y + (area.h - BAR_H * k) / 2.0
        } else {
            area.bottom() - BAR_H * k
        };
        let bar = Rect::new(area.x, y, area.w, BAR_H * k);
        let outline = crate::settings::modules::scenery::rounded_outline(
            area,
            crate::settings::ui::radius::CARD,
        );
        let clipped = frame.push_shape_clip(&outline);
        let (back, mark) = if self.bar_light {
            (
                Color::rgba(0xEE, 0xF0, 0xF6, 0.94),
                Color::rgba(0x20, 0x20, 0x30, 0.22),
            )
        } else {
            (
                Color::rgba(0x1B, 0x1A, 0x26, 0.94),
                Color::rgba(0xFF, 0xFF, 0xFF, 0.20),
            )
        };
        frame.fill_rect(bar, back);
        let cy = bar.y + bar.h / 2.0;
        for i in 0..if tile { 0 } else { 3 } {
            let first = if centered {
                bar.x + bar.w / 2.0 - 54.0 * k
            } else {
                bar.x + 14.0 * k
            };
            let x = first + i as f32 * 42.0 * k;
            frame.fill_round_rect(
                Rect::new(x, cy - 12.0 * k, 24.0 * k, 24.0 * k),
                5.0 * k,
                mark,
            );
        }
        for dy in [-9.0, 3.0].into_iter().filter(|_| !tile) {
            let w = 52.0 * k;
            frame.fill_round_rect(
                Rect::new(bar.right() - 14.0 * k - w, cy + dy * k, w, 6.0 * k),
                3.0 * k,
                mark,
            );
        }
        if clipped {
            frame.pop_shape_clip();
        }
        let (start, end) = match (centered, before) {
            (false, _) => (bar.x + apps * k, bar.right() - tray * k),
            (true, true) => (bar.x, bar.x + (bar.w - apps * k) / 2.0),
            (true, false) => (bar.x + (bar.w + apps * k) / 2.0, bar.right() - tray * k),
        };
        let free = (end - start - width * k).max(0.0);
        let x = start
            + match wp.taskbar_align.as_str() {
                "start" => 0.0,
                "center" => free / 2.0,
                _ => free,
            };
        let shift = if tile { 0.0 } else { wp.taskbar_shift * k };
        let x = (x + shift).clamp(start, start + free);
        let spot = Rect::new(x, bar.y, width * k, bar.h);
        self.draw(frame, &view, &palette, spot, title, artist, k);
        self.current = Some(view);
        Ok(())
    }

    /// Desenha a ilha recolhida de `config` como ela fica na tela: `area`
    /// faz o papel do monitor (a borda de cima é a de cima da tela), a ilha
    /// fica no lugar escolhido, ampliada para se ver bem. `accent` é a cor de
    /// destaque do Windows.
    #[allow(clippy::too_many_arguments)]
    pub fn draw_island(
        &mut self,
        graphics: &Graphics,
        frame: &Frame<'_>,
        config: &WidgetConfig,
        area: Rect,
        accent: sonivitra_widgets::palette::Rgb,
        title: &str,
        artist: &str,
    ) -> windows::core::Result<()> {
        let view = match self.current.take() {
            Some(mut v) => {
                v.set_design(graphics, &config.design)?;
                v
            }
            None => MediaWidget::new(graphics, &config.design)?,
        };
        view.marquee_speed.set(config.marquee());
        let files = config.island.pictures.iter().map(|p| p.file.as_str());
        self.line_pictures.set(graphics, files);
        self.paint_island(
            frame,
            &view,
            &config.island,
            area,
            accent,
            &config.appearance,
            false,
            title,
            artist,
        );
        self.current = Some(view);
        Ok(())
    }

    /// Miniatura da ilha recolhida de um estilo pronto, como ela fica na
    /// tela, guardada numa imagem (ver [`Self::draw_catalog`]).
    #[allow(clippy::too_many_arguments)]
    pub fn draw_island_thumb(
        &mut self,
        graphics: &Graphics,
        frame: &Frame<'_>,
        slot: (u8, usize),
        isl: &sonivitra_storage::Island,
        design: &Design,
        appearance: &sonivitra_storage::Appearance,
        area: Rect,
        accent: sonivitra_widgets::palette::Rgb,
        title: &str,
        artist: &str,
    ) {
        let lyrics = self
            .lyrics_sample
            .as_ref()
            .map_or(String::new(), |(t, _)| t.clone());
        // A ilha entra na assinatura: a de um estilo salvo muda.
        let (custom, wall) = (&appearance.custom, self.wallpaper);
        let sig = format!("{accent:?}|{wall:?}|{custom:?}|{title}|{artist}|{lyrics}|{isl:?}");
        let files = isl.pictures.iter().map(|p| p.file.as_str());
        self.line_pictures.set(graphics, files);
        let mut thumbs = std::mem::take(&mut self.thumbs);
        cached_in(&mut thumbs, graphics, frame, slot, &sig, area, |f, r| {
            crate::settings::modules::scenery::paint_scenery(f, r, 4.0);
            if let Ok(view) = MediaWidget::new(graphics, design) {
                self.paint_island(f, &view, isl, r, accent, appearance, true, title, artist);
            }
        });
        self.thumbs = thumbs;
    }

    /// A ilha recolhida `isl` em `area`, que faz o papel do monitor: mesmo
    /// formato, cor, opacidade e borda da tela que ela tem de verdade. Com
    /// `sung`, a letra aparece cantada até a metade, na cor de destaque.
    #[allow(clippy::too_many_arguments)]
    fn paint_island(
        &self,
        frame: &Frame<'_>,
        view: &MediaWidget,
        isl: &sonivitra_storage::Island,
        area: Rect,
        accent: sonivitra_widgets::palette::Rgb,
        appearance: &sonivitra_storage::Appearance,
        sung: bool,
        title: &str,
        artist: &str,
    ) {
        use sonivitra_widgets::island;
        // A capa de exemplo tem a cor do estilo; as cores que saem da capa
        // (o anel, o espectro automático) vêm dela, como na ilha de verdade.
        let cover = sample_cover(appearance, self.wallpaper);
        let track = cover.and_then(Palette::from_color);
        let mut palette = crate::modules::island_line::line_palette(
            isl,
            track,
            accent,
            self.wallpaper,
            &appearance.custom,
        );
        if let Some((r, g, b)) = cover {
            palette.placeholder = sonivitra_render::Color::rgba(r, g, b, 1.0);
        }
        let (lw, lh) = isl.collapsed_size();
        let turn = isl.turn_degrees();
        let now = NowPlaying {
            title: title.into(),
            artist: artist.into(),
            lyrics: self.lyrics_sample.as_ref().map(|(_, l)| {
                if sung {
                    std::sync::Arc::new(timed_words(l))
                } else {
                    l.clone()
                }
            }),
            app_icon: self.app_icon.clone(),
            ..Default::default()
        };
        view.lyrics_at.set(sonivitra_widgets::widget::LyricsFrame {
            position_ms: 1500,
            duration_ms: 4000,
            still: true,
            ..Default::default()
        });
        view.no_lyrics.set(island::NoLyrics::parse(&isl.no_lyrics));
        let look = crate::modules::island_line::line_spectrum(
            isl,
            &palette,
            sonivitra_render::Color::rgba(accent.0, accent.1, accent.2, 1.0),
        );
        let parts = |rect| island::Collapsed {
            rect,
            bubble: isl.bubble(),
            cover: isl.cover,
            spectrum: isl.spectrum,
            cover_right: isl.cover_right,
            app_icon: isl.app_icon,
            app_icon_left: isl.app_icon_left,
            app_icon_size: isl.app_icon_size,
            pictures: island::line_pictures(isl, &self.line_pictures),
            upright: 0.0,
            spectrum_left: isl.spectrum_left,
            look,
            gain: isl.spectrum_sensitivity,
            ring: isl.bubble_ring,
            cover_shape: isl.cover_shape_static(),
            cover_ring: isl.cover_ring,
            ring_look: isl.ring_look,
            cover_size: isl.cover_size,
            angle: 0.0,
        };
        // Acompanhando a letra, o comprimento é o do texto da prévia.
        let lw = if isl.fits_text() {
            let full = parts(Rect::new(0.0, 0.0, lw, lh));
            let text = view.strip_width(&now, true);
            island::fitted_length(&full, text, isl.line_center && isl.line_middle)
        } else {
            lw
        };
        let (lw, lh) = if turn == 0.0 { (lw, lh) } else { (lh, lw) };
        // Ampliada, mas sem passar de uma boa parte da prévia.
        // A bolha já é grande: cresce menos.
        let most = if isl.bubble() { 1.3 } else { 2.0 };
        // Em pé, ela pode ocupar quase toda a altura.
        let tall = if turn == 0.0 { 0.5 } else { 0.86 };
        let k = (area.w * 0.72 / lw)
            .min(area.h * tall / lh)
            .clamp(0.3, most);
        let (w, h) = (lw * k, lh * k);
        let notch = isl.notch();
        let pos = isl.position.as_str();
        let (_, at_right) = isl.at_sides();
        let side = if notch {
            28.0
        } else if at_right {
            // Na direita, fora do botão de fixar a prévia.
            52.0
        } else {
            16.0
        };
        let gap = if notch { 0.0 } else { 6.0 * k };
        let x = if isl.bubble_free() || !sonivitra_storage::Island::on_side(pos) {
            area.x + (area.w - w) / 2.0
        } else if pos == "left" {
            area.x + side
        } else {
            area.right() - w - side
        };
        let y = if isl.bubble_free() {
            area.y + (area.h - h) / 2.0
        } else if pos.starts_with("top") {
            area.y + gap
        } else if pos.starts_with("bottom") {
            area.bottom() - h - gap
        } else {
            area.y + (area.h - h) / 2.0
        };
        // O deslocamento, na proporção de uma tela comum.
        let nudge = |v: f32, by: f32, lo: f32, hi: f32| (v + by).clamp(lo.min(v), hi.max(v));
        let (x, y) = if isl.bubble_free() || isl.slide == 0.0 {
            (x, y)
        } else if sonivitra_storage::Island::on_side(pos) {
            let by = isl.slide * area.h / 1080.0;
            (x, nudge(y, by, area.y + 6.0, area.bottom() - h - 6.0))
        } else {
            let by = isl.slide * area.w / 1920.0;
            (nudge(x, by, area.x + side, area.right() - w - side), y)
        };
        // Desenha no tamanho de verdade, ampliado pela transformação.
        let rect = Rect::new(0.0, 0.0, lw, lh);
        let bottom = isl.at_bottom();
        let edge = if bottom { lh } else { 0.0 };
        let radius = if isl.bubble() {
            lw / 2.0
        } else if notch {
            (lh * 0.45).min(14.0) * isl.roundness
        } else {
            lw.min(lh) / 2.0 * isl.roundness
        };
        let line = palette.background.with_alpha(isl.collapsed_opacity);
        frame.push_clip(area);
        frame.set_transform(k, x, y);
        if notch {
            island::paint_notch(frame, rect, radius, edge, bottom, line);
        } else if !isl.bubble() {
            frame.fill_round_rect(rect, radius, line);
        }
        let c = parts(rect);
        let (mx, my) = c.middle();
        let c = c.turned(turn);
        let fill = if isl.bubble() && !notch {
            line
        } else {
            line.with_alpha(0.0)
        };
        let outline = if notch {
            island::notch_outline(rect, radius, edge, bottom)
        } else {
            island::outline_of(c.rect, radius)
        };
        let inside = || {
            if isl.floors() {
                let floor = island::Floor {
                    look: &isl.floor,
                    outline: &outline,
                    gain: isl.spectrum_sensitivity,
                    color: c.look.color,
                    order: BarOrder::parse(&appearance.bar_order).unwrap_or_default(),
                };
                island::paint_floor(frame, &palette, &self.levels, c.rect, &floor, 1.0);
            }
            island::paint_collapsed(frame, &palette, &now, &self.levels, &c, fill, 1.0);
            island::paint_pictures(frame, &c, &self.line_pictures, true, 1.0);
            if isl.tall() && isl.line_text {
                view.paint_strip_text(
                    frame,
                    &palette,
                    &now,
                    island::live_text_rect(&c),
                    1.0,
                    island::StripText {
                        center: isl.line_center,
                        whole: isl.line_middle.then_some(c.rect),
                        playing: true,
                        words: if sung {
                            sonivitra_widgets::widget::WordSync::On
                        } else {
                            sonivitra_widgets::widget::WordSync::Off
                        },
                        room: 0.0,
                    },
                );
            }
        };
        if turn == 0.0 {
            inside();
        } else {
            frame.rotated(turn, mx, my, inside);
        }
        frame.reset_transform();
        frame.pop_clip();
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
            app_icon: self.app_icon.clone(),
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

/// Ver [`Previews::cached`].
fn cached_in(
    thumbs: &mut std::collections::HashMap<(u8, usize), (String, sonivitra_render::Snapshot)>,
    graphics: &Graphics,
    frame: &Frame<'_>,
    slot: (u8, usize),
    sig: &str,
    area: Rect,
    draw: impl Fn(&Frame<'_>, Rect),
) {
    let dpi = frame.dpi();
    let sig = format!("{:.1}x{:.1}@{dpi}|{sig}", area.w, area.h);
    if thumbs.get(&slot).is_none_or(|(s, _)| *s != sig) {
        let local = Rect::new(0.0, 0.0, area.w, area.h);
        match graphics.snapshot(area.w, area.h, dpi, |f| draw(f, local)) {
            Ok(snap) => {
                thumbs.insert(slot, (sig, snap));
            }
            Err(_) => {
                draw(frame, area);
                return;
            }
        }
    }
    if let Some((_, snap)) = thumbs.get(&slot) {
        frame.snapshot(snap, area.x, area.y);
    }
}
