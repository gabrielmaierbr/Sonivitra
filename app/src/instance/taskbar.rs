//! Widget na barra de tarefas: pedido de espaço, lugar e tela cheia.

use std::time::Instant;

use sonivitra_platform::taskbar::{Align, OverlayPlacement, OverlayRequest, Snapshot};
use sonivitra_render::Graphics;
use sonivitra_storage::design::BarStyle;
use sonivitra_storage::effects::Effect;
use sonivitra_storage::{BAR_WIDTH, Design, WidgetConfig};
use sonivitra_widgets::widget::{MediaWidget, NowPlaying, Romanization};

use crate::instance::Instance;
use crate::source::Source;

pub(crate) fn taskbar_request(config: &WidgetConfig) -> Option<(f32, f32, Align)> {
    let p = &config.placement;
    p.on_taskbar().then(|| {
        (
            p.taskbar_width,
            p.taskbar_min,
            Align::parse(&p.taskbar_align).unwrap_or(Align::End),
        )
    })
}

/// Largura adaptativa: o que o texto da música pede.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct BarFit {
    pub width: f32,
    info: f32,
    lyric: f32,
}

impl BarFit {
    /// Mede a música de `now` com as fontes de `view`, que já tem um desenho
    /// da barra.
    pub fn of(
        view: &MediaWidget,
        now: &NowPlaying,
        roman: Romanization,
        items: &[String],
        lyrics: bool,
        style: BarStyle,
    ) -> Self {
        let (info, lyric) = view.bar_needs(now, roman);
        // A largura do nome escolhida à mão, com a letra ao lado, vale.
        let lyric = if lyrics { lyric } else { 0.0 };
        let info = if lyric > 0.0 && !style.below && style.info_w > 0.0 {
            style.info_w
        } else {
            info
        };
        let h = view.design().size[1];
        let width = Design::taskbar_fit(h, items, info, lyric, style.below, style.spectrum.width);
        Self {
            width: width.clamp(h, BAR_WIDTH.1),
            info,
            lyric,
        }
    }
}

/// Desenho da barra no tamanho dado, com o efeito de letra `fx` do widget;
/// com `fit`, o nome e a letra dividem o espaço pelo que precisam.
pub(crate) fn bar_design(
    size: (f32, f32),
    items: &[String],
    lyrics: bool,
    style: BarStyle,
    fit: Option<BarFit>,
    fx: Option<&Effect>,
) -> Design {
    let mut design = plain_design(size, items, lyrics, style, fit);
    design.effects.lyrics = fx.cloned();
    design
}

fn plain_design(
    (w, h): (f32, f32),
    items: &[String],
    lyrics: bool,
    mut style: BarStyle,
    fit: Option<BarFit>,
) -> Design {
    let Some(f) = fit else {
        return Design::taskbar(w, h, items, lyrics, style);
    };
    style.info_w = f.info;
    style.lyric_w = f.lyric;
    // Sem letra nesta música, o nome fica com o lugar dela.
    Design::taskbar(w, h, items, lyrics && f.lyric > 0.0, style)
}

/// O que mudaria a medida: música, letra, romanização e tamanho dos textos.
#[derive(Clone)]
pub(crate) struct BarKey {
    title: String,
    artist: String,
    lyrics: Option<std::sync::Arc<sonivitra_lyrics::Lyrics>>,
    roman: Romanization,
    h: f32,
    sizes: [f32; 3],
}

impl BarKey {
    fn same(&self, o: &Self) -> bool {
        let lyrics = match (&self.lyrics, &o.lyrics) {
            (Some(a), Some(b)) => std::sync::Arc::ptr_eq(a, b),
            (None, None) => true,
            _ => false,
        };
        lyrics
            && self.title == o.title
            && self.artist == o.artist
            && self.roman == o.roman
            && self.h == o.h
            && self.sizes == o.sizes
    }
}

impl Instance {
    /// Largura adaptativa: mede de novo quando a música, a letra ou as
    /// fontes mudam. `true` quando a largura pedida mudou.
    pub fn fit_taskbar(&mut self, source: &Source) -> bool {
        if self.taskbar.is_none() || !self.bar_adaptive {
            self.bar_key = None;
            return self.bar_fit.take().is_some();
        }
        // Sem música o widget some: fica a última medida.
        if !source.present {
            return false;
        }
        let d = self.view.design();
        let key = BarKey {
            title: source.now.title.clone(),
            artist: source.now.artist.clone(),
            lyrics: source.now.lyrics.clone(),
            roman: self.romanization,
            h: d.size[1],
            sizes: [d.title.size, d.artist.size, d.lyrics.size],
        };
        if self.bar_key.as_ref().is_some_and(|k| k.same(&key)) {
            return false;
        }
        self.bar_key = Some(key);
        let fit = BarFit::of(
            &self.view,
            &source.now,
            self.romanization,
            &self.bar_items,
            self.bar_lyrics,
            self.bar_style,
        );
        let changed = self.bar_fit != Some(fit);
        self.bar_fit = Some(fit);
        changed
    }

    /// O desenho da barra num tamanho, com as opções de agora.
    pub(crate) fn bar_design(&self, size: (f32, f32)) -> Design {
        bar_design(
            size,
            &self.bar_items,
            self.bar_lyrics,
            self.bar_style,
            self.bar_fit,
            self.bar_fx.as_ref(),
        )
    }

    /// Pedido de espaço na barra, em pixels (`scale` = pixels por DIP).
    pub fn taskbar_request(&self, scale: f32) -> Option<OverlayRequest> {
        let (mut width, mut min, align) = self.taskbar?;
        if let Some(f) = self.bar_fit {
            width = f.width;
            min = BAR_WIDTH.0.min(width);
        }
        Some(OverlayRequest {
            width: (width * scale).round() as i32,
            min_width: (min * scale).round() as i32,
            align,
        })
    }

    /// Lugar calculado na barra: muda o tamanho e o desenho se preciso.
    pub fn place_on_taskbar(
        &mut self,
        graphics: &Graphics,
        placed: OverlayPlacement,
        snapshot: Option<&Snapshot>,
    ) -> windows::core::Result<()> {
        let spot = match placed {
            OverlayPlacement::Full(r) | OverlayPlacement::Compact(r) => Some(r),
            OverlayPlacement::Hidden => None,
        };
        if let (Some(r), Some(snap)) = (spot, snapshot) {
            let size = (
                (r.right - r.left) as f32 / snap.scale,
                (r.bottom - r.top) as f32 / snap.scale,
            );
            let fresh = self.bar_design(size);
            if fresh != *self.view.design() {
                self.view.set_design(graphics, &fresh)?;
            }
            self.host.set_spot(spot, Some(snap.bar));
            self.drawn_settled = false;
            self.next_frame = Instant::now();
            return self.surface.resize(
                (r.right - r.left) as u32,
                (r.bottom - r.top) as u32,
                snap.scale * 96.0,
            );
        }
        self.host.set_spot(None, snapshot.map(|s| s.bar));
        Ok(())
    }

    /// Tela cheia no monitor da barra: o widget da barra some.
    pub fn set_covered(&mut self, covered: bool) {
        self.host.set_covered(covered);
    }

    /// Acompanha a barra (ocultar automaticamente) e fica acima dela.
    pub fn track_taskbar(&mut self) {
        self.host.track_taskbar(false);
    }
}
