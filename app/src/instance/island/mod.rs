//! Ilha: estado de abrir e fechar, atalho, tela cheia e lugar no monitor.

use std::time::{Duration, Instant};

use sonivitra_storage::WidgetConfig;

use crate::instance::{Instance, island::geometry::IslandGeom};

pub(crate) mod geometry;
pub(crate) mod paint;
pub(crate) mod track;

/// A ilha aparecendo ou sumindo (com a animação de abrir).
pub(crate) const ISLAND_FADE: Duration = Duration::from_millis(550);

/// Margem em volta da ilha (a mola passa um pouco do tamanho final).
pub(crate) const ISLAND_MARGIN: f32 = 16.0;

/// Ilha: estado de abrir e fechar e onde cada parte fica.
pub(crate) struct IslandState {
    /// Como ela está agora: a configuração, reduzida quando está sem música
    /// (ver [`IslandState::shown`]).
    pub(crate) cfg: sonivitra_storage::Island,
    /// A configuração como o usuário escolheu.
    pub(crate) saved: sonivitra_storage::Island,
    /// Sem música desde quando, e se já passou do tempo da opção.
    pub(crate) quiet_since: Option<Instant>,
    pub(crate) quiet: bool,
    /// Monitor escolhido (ausente = principal).
    pub(crate) monitor: Option<String>,
    /// Abertura (0 = recolhida, 1 = aberta) e velocidade da mola.
    pub(crate) t: f32,
    pub(crate) v: f32,
    /// Mouse sobre a ilha desde quando, ou fora dela desde quando.
    pub(crate) over_since: Option<Instant>,
    pub(crate) away_since: Option<Instant>,
    /// Aberta pelo mouse (modo "passar o mouse") ou por clique.
    pub(crate) by_pointer: bool,
    /// Aberta até esta hora (troca de faixa, atalho "mostrar").
    pub(crate) forced_until: Option<Instant>,
    /// Chamada pelo atalho "mostrar" até esta hora.
    pub(crate) called_until: Option<Instant>,
    /// Aberta pelo atalho até ele ser apertado de novo.
    pub(crate) pinned: bool,
    /// Faixa vista por último (para abrir quando ela muda).
    pub(crate) last_title: String,
    /// Cliques atravessando a janela agora.
    pub(crate) pass: bool,
    /// Tela cheia no monitor dela, com a opção de sumir ligada.
    pub(crate) covered: bool,
    /// Quanto a linha recolhida cresceu para a romanização (0 a 1).
    pub(crate) roman: f32,
    /// Comprimento da linha acompanhando o texto, em DIP (ausente = o
    /// inteiro).
    pub(crate) length: Option<f32>,
    pub(crate) geom: IslandGeom,
    /// Imagens da linha recolhida.
    pub(crate) pictures: sonivitra_widgets::modules::picture::Pictures,
}

/// Quanto a linha recolhida cresce para mostrar a romanização, em DIP.
pub(crate) const ROMAN_GROW: f32 = 14.0;
/// Altura de sempre da linha recolhida com capa, espectro ou texto.
pub(crate) const TALL_LINE: f32 = 30.0;

impl IslandState {
    /// A configuração como aparece: sem música há um tempo, com a opção
    /// "reduzir", só a linha fina (ou uma bolha menor).
    pub(crate) fn shown(&self) -> sonivitra_storage::Island {
        let mut c = self.saved.clone();
        if self.quiet && c.idle == "shrink" {
            c.cover = false;
            c.spectrum = false;
            c.floor.style.clear();
            c.app_icon = false;
            c.pictures.clear();
            c.line_text = false;
            // A altura escolhida é para a linha com conteúdo; encolhida,
            // ela fica fina também na altura, não só mais estreita.
            c.height = 0.0;
            c.bubble_ring = false;
            c.bubble_size = (c.bubble_size * 0.5).max(sonivitra_storage::BUBBLE_SIZE.0 * 0.75);
        }
        c
    }

    /// A linha recolhida como está desenhada agora: do tamanho do texto, se
    /// ela o acompanha, e crescida para a romanização.
    pub(crate) fn line(&self) -> sonivitra_render::Rect {
        let r = geometry::fitted(self.geom.collapsed, &self.cfg, self.length);
        geometry::grown(r, &self.cfg, self.roman)
    }

    /// Lê as imagens da linha que ainda não estão carregadas.
    pub(crate) fn load_pictures(&mut self, graphics: &sonivitra_render::Graphics) {
        let files = self.saved.pictures.iter().map(|p| p.file.as_str());
        self.pictures.set(graphics, files);
    }

    pub(crate) fn new(config: &WidgetConfig) -> Self {
        Self {
            cfg: config.island.clone(),
            saved: config.island.clone(),
            quiet_since: None,
            quiet: false,
            monitor: config.placement.monitor.clone(),
            t: 0.0,
            v: 0.0,
            over_since: None,
            away_since: None,
            by_pointer: false,
            forced_until: None,
            called_until: None,
            pinned: false,
            last_title: String::new(),
            pass: true,
            covered: false,
            roman: 0.0,
            length: None,
            geom: IslandGeom {
                window: Default::default(),
                scale: 1.0,
                card: sonivitra_render::Rect::new(0.0, 0.0, 1.0, 1.0),
                collapsed: sonivitra_render::Rect::new(0.0, 0.0, 1.0, 1.0),
                hot: sonivitra_render::Rect::new(0.0, 0.0, 1.0, 1.0),
                pointer: sonivitra_render::Rect::new(0.0, 0.0, 1.0, 1.0),
                top: 0.0,
                bottom: false,
            },
            pictures: Default::default(),
        }
    }
}

impl Instance {
    /// Atalho da ilha: abre e deixa aberta até o próximo toque.
    pub fn island_toggle(&mut self) {
        if let Some(st) = &mut self.island {
            st.pinned = !(st.pinned || st.t > 0.5);
            if !st.pinned {
                st.forced_until = None;
                st.by_pointer = false;
            }
            self.drawn_settled = false;
            self.next_frame = Instant::now();
        }
    }

    /// Tela cheia ou janela maximizada no monitor da ilha (ela some, se a
    /// opção pede).
    pub fn set_island_covered(&mut self, fullscreen: bool, maximized: bool) {
        if let Some(st) = &mut self.island {
            let covered =
                (fullscreen && st.cfg.hide_fullscreen) || (maximized && st.cfg.hide_maximized);
            if covered != st.covered {
                st.covered = covered;
                self.drawn_settled = false;
            }
        }
    }

    /// Recalcula o lugar da ilha (monitor, escala, opções, deslocamento da
    /// linha) e ajusta janela e superfície se mudou.
    pub(crate) fn layout_island(&mut self) -> windows::core::Result<()> {
        let size = self.view.size();
        let text_scale = self.appearance.text_scale;
        let Some(st) = &mut self.island else {
            return Ok(());
        };
        let g = st.geometry(size, text_scale);
        if g == st.geom {
            return Ok(());
        }
        let resize = g.window != st.geom.window || g.scale != st.geom.scale;
        st.geom = g;
        self.host.set_snap_body(g.snap_body());
        self.drawn_settled = false;
        if resize {
            self.host.set_fixed(g.window);
            let r = g.window;
            self.surface.resize(
                (r.right - r.left) as u32,
                (r.bottom - r.top) as u32,
                g.scale * 96.0,
            )?;
        }
        Ok(())
    }
}
