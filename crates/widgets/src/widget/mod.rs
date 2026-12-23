//! Widget de mídia: capa, título, artista, espectro e botões, cada um onde o
//! desenho ([`Design`]) mandar. Os presets e o editor só mudam o desenho.

use sonivitra_render::{Align, FontWeight, Graphics, Image, Rect, TextStyle};
use sonivitra_storage::design::Design;

pub use crate::modules::buttons::{Button, ButtonStyle, ControlsView};
pub use crate::modules::lyrics::options::{Gaps, Romanization, WordSync};
pub use crate::modules::lyrics::text::LyricsFrame;
use crate::modules::lyrics::text::NOTE_SECONDS;
use crate::modules::picture::{Pictures, files_of};
pub use crate::modules::spectrum::BarOrder;
use crate::modules::text_style::{lyrics_style, roman_style, text_style};
use crate::palette::Palette;

pub mod clicks;
pub mod layout;
pub mod lyrics;
pub mod notice;
pub mod paint;

/// O que o widget mostra.
#[derive(Default)]
pub struct NowPlaying {
    pub title: String,
    pub artist: String,
    pub cover: Option<Image>,
    /// Ícone do aplicativo que está tocando, quando algum widget o mostra.
    pub app_icon: Option<Image>,
    /// Cores tiradas da capa; `None` sem capa ou com capa sem cor marcante.
    pub palette: Option<Palette>,
    /// Letra da faixa, quando as letras estão ligadas e o provedor a tem.
    pub lyrics: Option<std::sync::Arc<sonivitra_lyrics::Lyrics>>,
    /// O que mostrar no lugar da letra quando não há uma (já traduzido):
    /// procurando, não encontrada, instrumental…
    pub lyrics_note: Option<String>,
    /// O aviso é um resultado (não encontrada, instrumental…): aparece por
    /// alguns segundos e depois só com o mouse sobre o widget.
    pub lyrics_note_brief: bool,
    /// Crédito exigido pelo provedor, já traduzido, em duas partes com link
    /// ("Letra do Unison", "enviada por fulano").
    pub lyrics_credit: Option<(String, String)>,
}

/// Onde ficam os botões de reprodução.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ControlsPlacement {
    /// Sobre a capa, aparecendo ao passar o mouse.
    #[default]
    Cover,
    /// Sempre visíveis, no lugar do elemento Botões.
    Inline,
    /// No lugar do elemento Botões, aparecendo ao passar o mouse.
    Hover,
    /// Sem botões.
    None,
}

impl ControlsPlacement {
    pub fn parse(s: &str) -> Option<Self> {
        match s {
            "cover" => Some(Self::Cover),
            "inline" => Some(Self::Inline),
            "hover" => Some(Self::Hover),
            "none" => Some(Self::None),
            _ => None,
        }
    }

    /// Os botões só aparecem com o mouse sobre o widget?
    pub fn on_hover(self) -> bool {
        matches!(self, Self::Cover | Self::Hover)
    }
}

/// Recursos de desenho do widget (estilos de texto) e opções de aparência.
pub struct MediaWidget {
    pub(crate) title: TextStyle,
    pub(crate) artist: TextStyle,
    pub(crate) lyrics: TextStyle,
    /// Romanização embaixo da linha original, menor.
    pub(crate) roman: TextStyle,
    /// Altura de cada linha da letra já medida (para não medir a cada quadro):
    /// letra, largura, tamanho do texto, modo e alturas.
    pub(crate) heights: std::cell::RefCell<(usize, f32, f32, Romanization, Vec<f32>)>,
    /// Partes clicáveis do crédito no último quadro (DIP) e o link de cada.
    pub(crate) credit_links: std::cell::RefCell<Vec<(Rect, String)>>,
    /// Ângulo da capa girando, em graus (quem desenha atualiza).
    pub cover_angle: std::cell::Cell<f32>,
    /// Quanto os botões estão à vista no quadro em desenho (0..1).
    pub(crate) reveal: std::cell::Cell<f32>,
    pub(crate) pointer: std::cell::Cell<f32>,
    /// Aviso da letra mostrado agora e desde quando.
    pub(crate) note_since: std::cell::RefCell<(String, std::time::Instant)>,
    /// Botão "voltar à linha cantada", visível com a letra rolada à mão.
    pub(crate) lyrics_return: std::cell::Cell<Option<Rect>>,
    /// Atribuição do provedor, pequena, no canto da letra.
    pub(crate) credit: TextStyle,
    /// Texto pequeno da ilha recolhida (letra ou nome da música).
    pub(crate) strip: TextStyle,
    /// Romanização embaixo da linha cantada na ilha recolhida.
    pub(crate) strip_small: TextStyle,
    /// Nome mostrado na ilha recolhida e desde quando (para a rolagem).
    pub(crate) strip_since: std::cell::RefCell<(String, std::time::Instant)>,
    /// Posição e estilo de cada elemento.
    pub(crate) design: Design,
    pub bar_order: BarOrder,
    /// Na barra: a linha acende palavra a palavra (com tempos por palavra).
    pub bar_words: bool,
    /// Na barra: título e artista longos rolam para mostrar o resto.
    pub bar_marquee: bool,
    /// Velocidade (DIP/s) e pausa nas pontas (s) do texto que rola.
    pub marquee_speed: std::cell::Cell<(f32, f32)>,
    /// O que a linha da ilha recolhida mostra numa música sem letra.
    pub no_lyrics: std::cell::Cell<crate::island::NoLyrics>,
    /// Trechos sem canto na ilha recolhida (a aberta usa os da letra).
    pub line_gaps: std::cell::Cell<crate::modules::lyrics::options::Gaps>,
    /// Início da rolagem do título e do artista (volta ao começo quando a
    /// música muda).
    pub(crate) marquee: std::cell::RefCell<(String, std::time::Instant)>,
    pub controls: ControlsPlacement,
    /// Posição para a letra no próximo quadro (quem desenha atualiza).
    pub lyrics_at: std::cell::Cell<LyricsFrame>,
    /// Aviso por cima do conteúdo e os textos dele.
    pub(crate) notice: std::cell::RefCell<Option<notice::Notice>>,
    pub(crate) notice_title: TextStyle,
    pub(crate) notice_text: TextStyle,
    /// Imagens dos elementos Imagem.
    pub(crate) pictures: Pictures,
    /// Quem captura mistura a transparência em luz linear (o OBS): o fundo
    /// compensa, para ficar com a mesma força que teria na tela.
    pub linear_blend: bool,
    /// A opacidade do widget inteiro é aplicada na janela (com o desfoque do
    /// Windows, que não é desenhado aqui).
    pub window_fade: bool,
    /// Margem em volta do widget onde os efeitos podem desenhar (DIP); 0 =
    /// tudo fica dentro das bordas.
    pub overflow: f32,
    /// Volume mudado pela roda do mouse (0 a 1) e quando: uma barra aparece
    /// por um instante embaixo do widget.
    pub volume_hint: std::cell::Cell<Option<(f32, std::time::Instant)>>,
    /// Quem desenha já pintou o fundo (a ilha aberta): o widget só recorta
    /// o conteúdo pelo formato, sem pintar o fundo de novo por cima.
    pub bare: std::cell::Cell<bool>,
}

/// Quanto tempo a barra do volume fica à vista.
pub(crate) const VOLUME_SECONDS: f32 = 1.4;

impl MediaWidget {
    pub fn new(graphics: &Graphics, design: &Design) -> windows::core::Result<Self> {
        let mut pictures = Pictures::default();
        pictures.set(graphics, files_of(design));
        Ok(Self {
            title: text_style(
                graphics,
                &design.shown_text(&design.title),
                true,
                &design.font,
            )?,
            artist: text_style(
                graphics,
                &design.shown_text(&design.artist),
                false,
                &design.font,
            )?,
            lyrics: lyrics_style(
                graphics,
                &design.shown_text(&design.lyrics),
                &design.font,
                design.preset != "taskbar",
            )?,
            roman: roman_style(graphics, &design.shown_text(&design.lyrics), &design.font)?,
            cover_angle: Default::default(),
            heights: Default::default(),
            credit_links: Default::default(),
            reveal: Default::default(),
            pointer: Default::default(),
            note_since: std::cell::RefCell::new((String::new(), std::time::Instant::now())),
            lyrics_return: Default::default(),
            credit: graphics.text_style_with(
                "Segoe UI Variable Text",
                FontWeight::Regular,
                9.0,
                Align::Trailing,
                false,
            )?,
            strip: graphics.text_style_with(
                "Segoe UI Variable Text",
                FontWeight::Semibold,
                12.0,
                Align::Leading,
                false,
            )?,
            strip_small: graphics.text_style_with(
                "Segoe UI Variable Text",
                FontWeight::Regular,
                10.5,
                Align::Leading,
                false,
            )?,
            notice: Default::default(),
            notice_title: graphics.text_style_with(
                "Segoe UI Variable Text",
                FontWeight::Semibold,
                15.0,
                Align::Leading,
                true,
            )?,
            notice_text: graphics.text_style_with(
                "Segoe UI Variable Text",
                FontWeight::Regular,
                12.0,
                Align::Leading,
                true,
            )?,
            strip_since: std::cell::RefCell::new((String::new(), std::time::Instant::now())),
            design: design.clone(),
            bar_order: BarOrder::default(),
            bar_words: false,
            bar_marquee: false,
            linear_blend: false,
            window_fade: false,
            marquee_speed: std::cell::Cell::new((30.0, 2.0)),
            no_lyrics: Default::default(),
            line_gaps: std::cell::Cell::new(Default::default()),
            marquee: std::cell::RefCell::new((String::new(), std::time::Instant::now())),
            controls: ControlsPlacement::default(),
            lyrics_at: std::cell::Cell::new(LyricsFrame::default()),
            pictures,
            volume_hint: std::cell::Cell::new(None),
            bare: std::cell::Cell::new(false),
            overflow: 0.0,
        })
    }

    /// Um elemento Imagem é um GIF animado à vista: precisa de quadros.
    pub fn animating(&self) -> bool {
        let gif = sonivitra_storage::PartId::PICTURES
            .into_iter()
            .enumerate()
            .any(|(i, p)| self.design.visible(p) && self.pictures.animated(i));
        // O aviso da letra ainda vai sumir: continua desenhando até lá.
        let note = {
            let n = self.note_since.borrow();
            !n.0.is_empty() && n.1.elapsed().as_secs_f32() < NOTE_SECONDS + 0.5
        };
        let volume = self
            .volume_hint
            .get()
            .is_some_and(|(_, t)| t.elapsed().as_secs_f32() < VOLUME_SECONDS);
        gif || note || volume || self.noticing()
    }

    /// Troca o desenho; os estilos de texto só são refeitos se mudaram.
    pub fn set_design(
        &mut self,
        graphics: &Graphics,
        design: &Design,
    ) -> windows::core::Result<()> {
        let font = design.font != self.design.font || design.text_scale != self.design.text_scale;
        if font || design.title != self.design.title {
            self.title = text_style(
                graphics,
                &design.shown_text(&design.title),
                true,
                &design.font,
            )?;
        }
        if font || design.artist != self.design.artist {
            self.artist = text_style(
                graphics,
                &design.shown_text(&design.artist),
                false,
                &design.font,
            )?;
        }
        if font || design.lyrics != self.design.lyrics {
            self.lyrics = lyrics_style(
                graphics,
                &design.shown_text(&design.lyrics),
                &design.font,
                design.preset != "taskbar",
            )?;
            self.roman = roman_style(graphics, &design.shown_text(&design.lyrics), &design.font)?;
            *self.heights.borrow_mut() = Default::default();
        }
        self.pictures.set(graphics, files_of(design));
        self.design = design.clone();
        Ok(())
    }

    pub fn design(&self) -> &Design {
        &self.design
    }
}
