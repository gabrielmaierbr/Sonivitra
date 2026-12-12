//! Widget de mídia: capa, título, artista, espectro e botões, cada um onde o
//! desenho ([`Design`]) mandar. Os presets e o editor só mudam o desenho.

use sonivitra_render::{Align, Color, FontWeight, Frame, Graphics, Image, Rect, TextStyle};
use sonivitra_storage::design::{self, Design};

use crate::palette::{Palette, mix};

/// Como o texto da ilha recolhida aparece.
#[derive(Debug, Clone, Copy)]
pub struct StripText {
    /// No meio quando cabe.
    pub center: bool,
    /// Tocando: a linha cantada; pausada, o nome da música.
    pub playing: bool,
}

/// O que o widget mostra.
#[derive(Default)]
pub struct NowPlaying {
    pub title: String,
    pub artist: String,
    pub cover: Option<Image>,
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

/// Letra num quadro: posição na faixa e se pode animar.
#[derive(Debug, Clone, Copy, Default)]
pub struct LyricsFrame {
    pub position_ms: i64,
    /// Duração da faixa (0 = desconhecida: a barra de progresso fica vazia).
    pub duration_ms: i64,
    /// Sem efeitos de animação: a troca de linha é imediata.
    pub still: bool,
    pub romanization: Romanization,
    pub words: WordSync,
    /// Rolagem feita com a roda do mouse, em DIP (0 = a automática).
    pub scroll: f32,
    pub gaps: Gaps,
    /// Desfoque das linhas que não estão sendo cantadas, de 0 (nenhum) a 1.
    pub blur: f32,
}

/// O que fazer nos trechos sem canto.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Gaps {
    /// A letra dá lugar a um símbolo musical.
    #[default]
    Note,
    /// A letra some até a próxima linha.
    Hide,
    /// A letra dá lugar a três pontos pulsando.
    Dots,
    /// A letra dá lugar a uma barra que enche até a próxima linha.
    Countdown,
    /// A letra fica mais apagada.
    Dim,
    /// A letra fica como está.
    Off,
}

impl Gaps {
    pub fn parse(s: &str) -> Self {
        match s {
            "hide" => Self::Hide,
            "dots" => Self::Dots,
            "countdown" => Self::Countdown,
            "dim" => Self::Dim,
            "off" => Self::Off,
            _ => Self::Note,
        }
    }
}

/// Destaque palavra por palavra na linha cantada.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum WordSync {
    /// Só a linha inteira em destaque.
    Off,
    /// Sílaba a sílaba, quando a letra traz os tempos (nada é estimado):
    /// o destaque varre a palavra.
    #[default]
    On,
    /// A palavra inteira acende aos poucos, em vez de ser varrida.
    Fade,
    /// O trecho cantado brilha na cor das barras.
    Glow,
    /// Um realce suave atrás da palavra cantada, deslizando de uma
    /// palavra para a outra (as letras não saem do lugar).
    Marker,
    /// Uma linha embaixo da palavra cantada, deslizando como o realce.
    Underline,
}

impl WordSync {
    /// Valores guardados na configuração, na ordem das opções.
    pub const KEYS: [&str; 6] = ["off", "on", "fade", "glow", "marker", "underline"];

    pub fn parse(s: &str) -> Self {
        match s {
            "off" => Self::Off,
            "fade" => Self::Fade,
            "glow" => Self::Glow,
            // "lift" (subindo) saiu: o realce faz o papel sem mexer na letra.
            "marker" | "lift" => Self::Marker,
            "underline" => Self::Underline,
            _ => Self::On,
        }
    }

    /// A palavra atual acende inteira (não é varrida).
    fn whole(self) -> bool {
        matches!(
            self,
            Self::Fade | Self::Glow | Self::Marker | Self::Underline
        )
    }
}

/// Como mostrar letras que têm romanização.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Romanization {
    #[default]
    Off,
    /// Original e, embaixo, a romanização menor.
    Both,
    /// Só a romanização.
    Only,
}

impl Romanization {
    pub fn parse(s: &str) -> Self {
        match s {
            "both" => Self::Both,
            "only" => Self::Only,
            _ => Self::Off,
        }
    }
}

/// Texto principal e, abaixo dele, a romanização (conforme o modo).
fn shown_text(line: &sonivitra_lyrics::Line, mode: Romanization) -> (&str, Option<&str>) {
    // Linha vazia (pausa instrumental) vira uma nota.
    let text = if line.text.is_empty() {
        "♪"
    } else {
        line.text.as_str()
    };
    match (mode, line.roman.as_deref()) {
        (Romanization::Both, Some(r)) => (text, Some(r)),
        (Romanization::Only, Some(r)) => (r, None),
        _ => (text, None),
    }
}

/// Duração da rolagem para a próxima linha.
const LYRICS_SCROLL_MS: f32 = 350.0;
/// Opacidade das linhas fora de foco.
const LYRICS_DIM: f32 = 0.38;

/// Ordem das frequências no espectro, da esquerda para a direita.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum BarOrder {
    /// Graves à esquerda, agudos à direita (como um equalizador).
    #[default]
    LowToHigh,
    /// Agudos à esquerda, graves à direita.
    HighToLow,
}

impl BarOrder {
    pub fn parse(s: &str) -> Option<Self> {
        match s {
            "low-high" => Some(Self::LowToHigh),
            "high-low" => Some(Self::HighToLow),
            _ => None,
        }
    }
}

/// Botões de reprodução.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Button {
    Previous,
    PlayPause,
    Next,
    Shuffle,
    Repeat,
}

impl Button {
    pub const ALL: [Button; 5] = [
        Self::Previous,
        Self::PlayPause,
        Self::Next,
        Self::Shuffle,
        Self::Repeat,
    ];

    /// Posição nas listas de [`ControlsView`].
    pub fn index(self) -> usize {
        self as usize
    }

    /// Lugar na fileira dos botões de reprodução, a partir do centro.
    fn slot(self) -> f32 {
        match self {
            Self::Previous => -1.0,
            Self::Next => 1.0,
            _ => 0.0,
        }
    }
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

/// Estado dos botões num quadro. Os valores são contínuos (0..1) para que quem
/// chama possa animar cada transição.
#[derive(Debug, Clone, Copy, Default)]
pub struct ControlsView {
    /// 0 = escondidos, 1 = visíveis.
    pub reveal: f32,
    /// 0 = ícone de tocar, 1 = ícone de pausar; intermediários transformam um no outro.
    pub playing: f32,
    /// Por botão: 1 = o player aceita o comando, 0 = esmaecido.
    pub enabled: [f32; 5],
    /// Por botão: destaque do mouse.
    pub hover: [f32; 5],
    /// Por botão: afundado pelo clique.
    pub press: [f32; 5],
    /// Ordem aleatória ligada (0..1, animado).
    pub shuffle: f32,
    /// Repetição: 0 = não, 1 = a faixa, 2 = a lista.
    pub repeat: u8,
    /// Mouse sobre o widget (mostra o crédito da letra).
    pub pointer: f32,
}

/// Recursos de desenho do widget (estilos de texto) e opções de aparência.
pub struct MediaWidget {
    title: TextStyle,
    artist: TextStyle,
    lyrics: TextStyle,
    /// Romanização embaixo da linha original, menor.
    roman: TextStyle,
    /// Altura de cada linha da letra já medida (para não medir a cada quadro):
    /// letra, largura, tamanho do texto, modo e alturas.
    heights: std::cell::RefCell<(usize, f32, f32, Romanization, Vec<f32>)>,
    /// Partes clicáveis do crédito no último quadro (DIP) e o link de cada.
    credit_links: std::cell::RefCell<Vec<(Rect, String)>>,
    /// Ângulo da capa girando, em graus (quem desenha atualiza).
    pub cover_angle: std::cell::Cell<f32>,
    /// Quanto os botões estão à vista no quadro em desenho (0..1).
    reveal: std::cell::Cell<f32>,
    pointer: std::cell::Cell<f32>,
    /// Aviso da letra mostrado agora e desde quando.
    note_since: std::cell::RefCell<(String, std::time::Instant)>,
    /// Botão "voltar à linha cantada", visível com a letra rolada à mão.
    lyrics_return: std::cell::Cell<Option<Rect>>,
    /// Atribuição do provedor, pequena, no canto da letra.
    credit: TextStyle,
    /// Texto pequeno da ilha recolhida (letra ou nome da música).
    strip: TextStyle,
    /// Romanização embaixo da linha cantada na ilha recolhida.
    strip_small: TextStyle,
    /// Nome mostrado na ilha recolhida e desde quando (para a rolagem).
    strip_since: std::cell::RefCell<(String, std::time::Instant)>,
    /// Posição e estilo de cada elemento.
    design: Design,
    pub bar_order: BarOrder,
    /// Na barra: a linha acende palavra a palavra (com tempos por palavra).
    pub bar_words: bool,
    /// Na barra: título e artista longos rolam para mostrar o resto.
    pub bar_marquee: bool,
    /// Início da rolagem do título e do artista (volta ao começo quando a
    /// música muda).
    marquee: std::cell::RefCell<(String, std::time::Instant)>,
    pub controls: ControlsPlacement,
    /// Posição para a letra no próximo quadro (quem desenha atualiza).
    pub lyrics_at: std::cell::Cell<LyricsFrame>,
    /// Imagem do elemento Imagem (arquivo e quadros) e desde quando anima.
    picture: Option<(String, sonivitra_render::Animation)>,
    picture_start: std::time::Instant,
    /// Margem em volta do widget onde os efeitos podem desenhar (DIP); 0 =
    /// tudo fica dentro das bordas.
    pub overflow: f32,
    /// Volume mudado pela roda do mouse (0 a 1) e quando: uma barra aparece
    /// por um instante embaixo do widget.
    pub volume_hint: std::cell::Cell<Option<(f32, std::time::Instant)>>,
}

/// Quanto tempo a barra do volume fica à vista.
const VOLUME_SECONDS: f32 = 1.4;

fn rect([x, y, w, h]: [f32; 4]) -> Rect {
    Rect::new(x, y, w, h)
}

/// Família escolhida no desenho ou, sem escolha, a do Windows.
fn family(font: &str, display: bool) -> &str {
    match font {
        "" if display => "Segoe UI Variable Display",
        "" => "Segoe UI Variable Text",
        f => f,
    }
}

fn text_style(
    graphics: &Graphics,
    t: &design::Text,
    display: bool,
    font: &str,
) -> windows::core::Result<TextStyle> {
    let family = family(font, display);
    let weight = if t.bold {
        FontWeight::Semibold
    } else {
        FontWeight::Regular
    };
    let align = match t.align.as_str() {
        "center" => Align::Center,
        "right" => Align::Trailing,
        _ => Align::Leading,
    };
    graphics.text_style_with(family, weight, t.size, align, false)
}

fn roman_style(
    graphics: &Graphics,
    t: &design::Text,
    font: &str,
) -> windows::core::Result<TextStyle> {
    let align = match t.align.as_str() {
        "center" => Align::Center,
        "right" => Align::Trailing,
        _ => Align::Leading,
    };
    graphics.text_style_with(
        family(font, false),
        FontWeight::Regular,
        (t.size * 0.72).max(8.0),
        align,
        true,
    )
}

fn lyrics_style(
    graphics: &Graphics,
    t: &design::Text,
    font: &str,
    wrap: bool,
) -> windows::core::Result<TextStyle> {
    let weight = if t.bold {
        FontWeight::Semibold
    } else {
        FontWeight::Regular
    };
    let align = match t.align.as_str() {
        "center" => Align::Center,
        "right" => Align::Trailing,
        _ => Align::Leading,
    };
    // Com quebra de linha: versos longos ocupam duas linhas em vez de cortar.
    // Na barra de tarefas cabe uma linha só, com reticências.
    graphics.text_style_with(family(font, true), weight, t.size, align, wrap)
}

impl MediaWidget {
    pub fn new(graphics: &Graphics, design: &Design) -> windows::core::Result<Self> {
        Ok(Self {
            title: text_style(graphics, &design.title, true, &design.font)?,
            artist: text_style(graphics, &design.artist, false, &design.font)?,
            lyrics: lyrics_style(
                graphics,
                &design.lyrics,
                &design.font,
                design.preset != "taskbar",
            )?,
            roman: roman_style(graphics, &design.lyrics, &design.font)?,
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
            strip_since: std::cell::RefCell::new((String::new(), std::time::Instant::now())),
            design: design.clone(),
            bar_order: BarOrder::default(),
            bar_words: false,
            bar_marquee: false,
            marquee: std::cell::RefCell::new((String::new(), std::time::Instant::now())),
            controls: ControlsPlacement::default(),
            lyrics_at: std::cell::Cell::new(LyricsFrame::default()),
            picture: load_picture(graphics, &design.picture.file),
            picture_start: std::time::Instant::now(),
            volume_hint: std::cell::Cell::new(None),
            overflow: 0.0,
        })
    }

    /// Ilha recolhida: a linha cantada (rolando com o canto quando não cabe)
    /// ou, sem letra, o nome e o artista indo e voltando, em `r`.
    /// Linha cantada agora para a ilha recolhida: texto, romanização (com
    /// a romanização "ambas"), começo e fim. `None` sem letra com tempos ou
    /// num intervalo.
    /// A linha cantada para a faixa: texto, romanização, início, fim e,
    /// se o texto é o da letra (não só a romanização), o trecho cantado.
    #[allow(clippy::type_complexity)]
    fn strip_line(
        &self,
        now: &NowPlaying,
    ) -> Option<(
        String,
        Option<String>,
        i64,
        i64,
        Option<sonivitra_lyrics::Sung>,
    )> {
        let at = self.lyrics_at.get();
        let pos = at.position_ms;
        let l = now
            .lyrics
            .as_deref()
            .filter(|l| l.sync != sonivitra_lyrics::Sync::None)?;
        let i = l.current(pos)?;
        let line = &l.lines[i];
        if line.text.trim().is_empty() || l.gap(pos) > 0.5 {
            return None;
        }
        let (text, roman) = match (at.romanization, line.roman.as_deref()) {
            (Romanization::Only, Some(r)) => (r.to_string(), None),
            (Romanization::Both, Some(r)) => (line.text.clone(), Some(r.to_string())),
            _ => (line.text.clone(), None),
        };
        let start = line.time_ms.unwrap_or(0);
        let end = line
            .end_ms
            .or_else(|| l.lines.get(i + 1).and_then(|n| n.time_ms))
            .unwrap_or(start + 4_000);
        let sung = (at.words != WordSync::Off && text == line.text)
            .then(|| l.sung(i, pos))
            .flatten();
        Some((text, roman, start, end, sung))
    }

    /// A linha cantada agora tem romanização para mostrar embaixo (a ilha
    /// recolhida cresce para ela).
    pub fn strip_has_roman(&self, now: &NowPlaying) -> bool {
        self.strip_line(now).is_some_and(|s| s.1.is_some())
    }

    pub fn paint_strip_text(
        &self,
        frame: &Frame<'_>,
        palette: &Palette,
        now: &NowPlaying,
        r: Rect,
        alpha: f32,
        opts: StripText,
    ) {
        let StripText { center, playing } = opts;
        if alpha <= 0.0 || r.w < 12.0 {
            return;
        }
        let style = &self.strip;
        // Centralizada: o texto que cabe fica no meio; o que não cabe rola.
        let middle = |text: &str, r: Rect| {
            let full = style.measure(text, 100_000.0).0;
            if center && full < r.w {
                Rect::new(r.x + (r.w - full) / 2.0, r.y, full + 2.0, r.h)
            } else {
                r
            }
        };
        let line_h = style.measure("Ág", 1000.0).1;
        let at = self.lyrics_at.get();
        let pos = at.position_ms;
        // Pausada: o nome da música em vez da letra.
        let sung = self.strip_line(now).filter(|_| playing);
        // Com romanização e altura para ela: as duas linhas juntas, no meio.
        let small_h = self.strip_small.measure("Ág", 1000.0).1;
        let two = sung.as_ref().is_some_and(|s| s.1.is_some()) && r.h >= line_h + small_h + 6.0;
        let top = if two {
            r.y + (r.h - line_h - small_h) / 2.0
        } else {
            r.y + (r.h - line_h) / 2.0
        };
        let full_r = r;
        let r = Rect::new(r.x, top, r.w, line_h);
        frame.push_clip(Rect::new(full_r.x, full_r.y, full_r.w, full_r.h));
        match sung {
            Some((text, roman, start, end, sung_part)) => {
                // Rola para a esquerda acompanhando o canto, parada um pouco
                // no começo e no fim da linha.
                let t = ((pos - start) as f32 / (end - start).max(1) as f32 - 0.15) / 0.7;
                let t = t.clamp(0.0, 1.0);
                let ease = if at.still {
                    0.0
                } else {
                    t * t * (3.0 - 2.0 * t)
                };
                let k = ((pos - start) as f32 / 250.0).clamp(0.0, 1.0);
                let draw = |text: &str, style: &TextStyle, r: Rect, c: Color| {
                    let full = style.measure(text, 100_000.0).0;
                    let overflow = full - r.w;
                    let at_x = if overflow > 0.5 {
                        Rect::new(r.x - overflow * ease, r.y, full + 2.0, r.h)
                    } else if center {
                        Rect::new(r.x + (r.w - full) / 2.0, r.y, full + 2.0, r.h)
                    } else {
                        r
                    };
                    frame.text(
                        text,
                        style,
                        at_x,
                        c.with_alpha(c.a * alpha * (0.4 + 0.6 * k)),
                    );
                };
                match sung_part {
                    // Destaque por sílaba, com o efeito escolhido.
                    Some(sg) => {
                        let full = style.measure(&text, 100_000.0).0;
                        let overflow = full - r.w;
                        let tr = if overflow > 0.5 {
                            Rect::new(r.x - overflow * ease, r.y, full + 2.0, r.h)
                        } else if center {
                            Rect::new(r.x + (r.w - full) / 2.0, r.y, full + 2.0, r.h)
                        } else {
                            Rect::new(r.x, r.y, full + 2.0, r.h)
                        };
                        let a = alpha * (0.4 + 0.6 * k);
                        let f = |c: Color| c.with_alpha(c.a * a);
                        let colors = SungColors {
                            dim: f(mix(palette.lyrics_dim, palette.lyrics, 0.35).with_alpha(0.8)),
                            lit: match palette.highlight {
                                Some(h) if at.words != WordSync::Glow => f(h),
                                _ => f(palette.lyrics),
                            },
                            glow: f(palette.highlight.unwrap_or(palette.bar_high)),
                        };
                        self.paint_sung(
                            frame,
                            style,
                            &text,
                            tr,
                            full + 2.0,
                            sg,
                            SungLook {
                                effect: at.words,
                                still: at.still,
                                one_line: true,
                            },
                            colors,
                        );
                    }
                    None => draw(&text, style, r, palette.lyrics),
                }
                if let Some(roman) = roman.filter(|_| two) {
                    let rr = Rect::new(r.x, r.bottom(), r.w, small_h);
                    draw(&roman, &self.strip_small, rr, palette.secondary);
                }
            }
            None => {
                let text = if now.artist.is_empty() {
                    now.title.clone()
                } else {
                    format!("{} · {}", now.title, now.artist)
                };
                let t = {
                    let mut since = self.strip_since.borrow_mut();
                    if since.0 != text {
                        *since = (text.clone(), std::time::Instant::now());
                    }
                    since.1.elapsed().as_secs_f32()
                };
                let c = palette.secondary;
                let color = c.with_alpha(c.a * alpha);
                if at.still {
                    frame.text(&text, style, middle(&text, r), color);
                } else {
                    marquee_text(frame, &text, style, middle(&text, r), color, t);
                }
            }
        }
        frame.pop_clip();
    }

    /// O elemento Imagem é um GIF animado à vista: precisa de quadros.
    pub fn animating(&self) -> bool {
        let gif = self.design.picture.visible
            && self
                .picture
                .as_ref()
                .is_some_and(|(_, a)| a.frames.len() > 1);
        // O aviso da letra ainda vai sumir: continua desenhando até lá.
        let note = {
            let n = self.note_since.borrow();
            !n.0.is_empty() && n.1.elapsed().as_secs_f32() < NOTE_SECONDS + 0.5
        };
        let volume = self
            .volume_hint
            .get()
            .is_some_and(|(_, t)| t.elapsed().as_secs_f32() < VOLUME_SECONDS);
        gif || note || volume
    }

    /// Fração da faixa sob o ponto (DIP) na barra de progresso; `loose`
    /// aceita qualquer altura (arrastando, o mouse pode sair da barra).
    pub fn progress_at(&self, x: f32, y: f32, loose: bool) -> Option<f32> {
        let p = &self.design.progress;
        if !p.visible {
            return None;
        }
        let area = rect(p.rect);
        let bar = if p.times {
            Rect::new(area.x, area.y, area.w, 14.0_f32.min(area.h))
        } else {
            area
        };
        let hit = loose
            || (x >= bar.x - 6.0
                && x <= bar.right() + 6.0
                && y >= bar.y - 8.0
                && y <= bar.bottom() + 8.0);
        (hit && bar.w > 0.0).then(|| ((x - bar.x) / bar.w).clamp(0.0, 1.0))
    }

    /// O ponto (DIP) está sobre a letra?
    pub fn over_lyrics(&self, x: f32, y: f32) -> bool {
        let l = &self.design.lyrics;
        let r = rect(l.rect);
        l.visible && x >= r.x && x <= r.right() && y >= r.y && y <= r.bottom()
    }

    /// Troca o desenho; os estilos de texto só são refeitos se mudaram.
    pub fn set_design(
        &mut self,
        graphics: &Graphics,
        design: &Design,
    ) -> windows::core::Result<()> {
        let font = design.font != self.design.font;
        if font || design.title != self.design.title {
            self.title = text_style(graphics, &design.title, true, &design.font)?;
        }
        if font || design.artist != self.design.artist {
            self.artist = text_style(graphics, &design.artist, false, &design.font)?;
        }
        if font || design.lyrics != self.design.lyrics {
            self.lyrics = lyrics_style(
                graphics,
                &design.lyrics,
                &design.font,
                design.preset != "taskbar",
            )?;
            self.roman = roman_style(graphics, &design.lyrics, &design.font)?;
            *self.heights.borrow_mut() = Default::default();
        }
        if self.picture.as_ref().map(|p| p.0.as_str()) != Some(design.picture.file.as_str()) {
            self.picture = load_picture(graphics, &design.picture.file);
            self.picture_start = std::time::Instant::now();
        }
        self.design = design.clone();
        Ok(())
    }

    pub fn design(&self) -> &Design {
        &self.design
    }

    /// Tamanho do widget, em DIP.
    pub fn size(&self) -> (f32, f32) {
        (self.design.size[0], self.design.size[1])
    }

    /// O ponto (em DIP do conteúdo) está sobre a capa com os botões em cima
    /// dela? Eles só aparecem com o mouse ali.
    pub fn over_cover(&self, x: f32, y: f32) -> bool {
        let r = rect(self.design.cover.rect);
        self.on_cover() && x >= r.x && x <= r.right() && y >= r.y && y <= r.bottom()
    }

    /// Os botões ficam sobre a capa? (Sem capa visível, ficam no lugar fixo.)
    fn on_cover(&self) -> bool {
        self.controls == ControlsPlacement::Cover && self.design.cover.visible
    }

    /// Centro e raio de cada botão, em DIP; `None` sem botões.
    fn button_circle(&self, b: Button) -> Option<(f32, f32, f32)> {
        if matches!(b, Button::Shuffle | Button::Repeat) {
            // Elemento à parte: aleatório na metade esquerda, repetir na direita.
            let e = &self.design.extras;
            if !e.visible || self.controls == ControlsPlacement::None {
                return None;
            }
            let a = rect(e.rect);
            let half = a.w / 2.0;
            let r = (a.h / 2.0).min(half / 2.0) * 0.8;
            let k = if b == Button::Shuffle { 0.5 } else { 1.5 };
            return Some((a.x + half * k, a.y + a.h / 2.0, r));
        }
        let i = b.slot();
        let play = b == Button::PlayPause;
        let bt = &self.design.buttons;
        let part = match b {
            Button::Previous => &bt.previous,
            Button::Next => &bt.next,
            _ => &bt.play,
        };
        if self.controls == ControlsPlacement::None || !part.visible {
            return None;
        }
        let size = bt.size / 100.0;
        if self.on_cover() {
            // Proporcional à capa, como no desenho original (capa de 112), e
            // sempre dentro dela.
            let area = rect(self.design.cover.rect);
            let (cx, cy) = (area.x + area.w / 2.0, area.y + area.h / 2.0);
            let half = area.w.min(area.h) / 2.0;
            let k = (half / 56.0).clamp(0.4, 2.0);
            let side = (15.0 * k * size).min(half * 0.3);
            let r = if play {
                (20.0 * k * size).min(half * 0.42)
            } else {
                side
            };
            let step = (36.0 * k * size).min(half * 0.86 - side).max(r + side);
            Some((cx + i * step, cy, r))
        } else {
            let a = rect(part.rect);
            let max = a.w.min(a.h) / 2.0;
            let r = if play { max } else { max * 0.8 } * size;
            Some((a.x + a.w / 2.0, a.y + a.h / 2.0, r))
        }
    }

    /// Botão sob o ponto `(x, y)` em DIP, se houver.
    pub fn hit_test(&self, x: f32, y: f32) -> Option<Button> {
        Button::ALL.into_iter().find(|&b| {
            self.button_circle(b).is_some_and(|(cx, cy, r)| {
                // Alvo um pouco maior que o desenho, para facilitar o clique.
                (x - cx).powi(2) + (y - cy).powi(2) <= (r + 3.0).powi(2)
            })
        })
    }

    /// Raio dos cantos da capa conforme o formato.
    fn cover_radius(&self) -> f32 {
        let c = &self.design.cover;
        match c.shape.as_str() {
            "square" => 0.0,
            "circle" => c.rect[2].min(c.rect[3]) / 2.0,
            _ => c.radius,
        }
    }

    /// Texto que não passa por baixo dos botões fixos à direita dele.
    fn text_rect(&self, t: &design::Text) -> Rect {
        let mut r = rect(t.rect);
        // Os que só aparecem com o mouse só tiram lugar do texto enquanto
        // estão à vista.
        let in_place = match self.controls {
            ControlsPlacement::Inline => true,
            ControlsPlacement::Hover => self.reveal.get() > 0.0,
            ControlsPlacement::Cover => !self.design.cover.visible && self.reveal.get() > 0.0,
            ControlsPlacement::None => false,
        };
        if in_place {
            let c = rect(self.design.controls.rect);
            let overlaps = c.y < r.bottom() && r.y < c.bottom();
            if overlaps && c.x > r.x && c.x < r.right() {
                r.w = c.x - 4.0 - r.x;
            }
        }
        r
    }

    /// Barra de tarefas: só a linha cantada. Com espaço, ela fica ao lado do
    /// título e do artista; sem espaço, no lugar do artista, que volta sem
    /// letra (ou num trecho sem canto).
    fn paint_lyric_line(
        &self,
        frame: &Frame<'_>,
        palette: &Palette,
        now: &NowPlaying,
        fade: impl Fn(Color) -> Color,
    ) {
        let mut r = self.text_rect(&self.design.lyrics);
        // Ao lado do artista (ele já está à vista) ou no lugar dele.
        let beside = self.design.artist.visible;
        if beside {
            // Centrada no espaço livre de verdade: do fim do título/artista
            // (o espaço deles é reservado, mas o texto costuma ser menor) até
            // o próximo item.
            let d = &self.design;
            let slot = rect(d.title.rect);
            let used = self
                .title
                .measure(&now.title, slot.w)
                .0
                .max(self.artist.measure(&now.artist, slot.w).0)
                .min(slot.w);
            let start = slot.x + used + 12.0;
            if start < r.x {
                r.w += r.x - start;
                r.x = start;
            }
        }
        let style = &self.lyrics;
        let at = self.lyrics_at.get();
        let pos = at.position_ms;
        let line = now
            .lyrics
            .as_deref()
            .filter(|l| l.sync != sonivitra_lyrics::Sync::None)
            .and_then(|l| {
                let i = l.current(pos)?;
                let quiet = at.gaps != Gaps::Off && l.gap(pos) > 0.5;
                let line = &l.lines[i];
                if line.text.trim().is_empty() || quiet {
                    return None;
                }
                let text = match (at.romanization, line.roman.as_deref()) {
                    (Romanization::Only, Some(r)) => r,
                    _ => &line.text,
                };
                Some((l, i, text))
            });
        match line {
            Some((l, i, text)) => {
                let line = &l.lines[i];
                let start = line.time_ms.unwrap_or(0);
                // A linha nova aparece em 250 ms.
                let k = if at.still {
                    1.0
                } else {
                    ((pos - start) as f32 / 250.0).clamp(0.0, 1.0)
                };
                let c = palette.lyrics;
                let color = fade(c.with_alpha(c.a * (0.35 + 0.65 * k)));
                // "Ambas": a romanização embaixo, menor; as duas juntas no
                // meio da altura da linha.
                let roman = match (at.romanization, line.roman.as_deref()) {
                    (Romanization::Both, Some(rt)) => Some(rt),
                    _ => None,
                };
                if let Some(rt) = roman {
                    let h1 = style.measure(text, 100_000.0).1;
                    let (rw, h2) = self.roman.measure(rt, 100_000.0);
                    let top = r.y + (r.h - h1 - 1.0 - h2) / 2.0;
                    let rr = Rect::new(r.x, top + h1 + 1.0, r.w, h2);
                    // Longa demais: rola com o tempo da linha, como o original.
                    let overflow = (rw - r.w).max(0.0);
                    let offset = if overflow > 0.5 && !at.still {
                        let end = line
                            .end_ms
                            .or_else(|| l.lines.get(i + 1).and_then(|n| n.time_ms))
                            .unwrap_or(start + 4_000);
                        let t = ((pos - start) as f32 / (end - start).max(1) as f32 - 0.15) / 0.7;
                        let t = t.clamp(0.0, 1.0);
                        overflow * t * t * (3.0 - 2.0 * t)
                    } else {
                        0.0
                    };
                    let box_w = if overflow > 0.5 { rw + 2.0 } else { rr.w };
                    let dim = palette.lyrics_dim;
                    frame.push_clip(rr);
                    frame.text(
                        rt,
                        &self.roman,
                        Rect::new(rr.x - offset, rr.y, box_w, rr.h),
                        fade(dim.with_alpha(dim.a * (0.35 + 0.65 * k))),
                    );
                    frame.pop_clip();
                    r = Rect::new(r.x, top, r.w, h1);
                }
                // Palavra a palavra, se pedido e se a letra tiver os tempos.
                let sung = (self.bar_words && at.words != WordSync::Off && text == line.text)
                    .then(|| l.sung(i, pos))
                    .flatten();
                let full = style.measure(text, 100_000.0).0;
                let overflow = (full - r.w).max(0.0);
                // Sem animação (ou cabendo), a linha fica parada, com reticências.
                if (overflow <= 0.5 || at.still) && sung.is_none() {
                    frame.text(text, style, r, color);
                    return;
                }
                // Linha que não cabe: rola para a esquerda acompanhando o
                // canto (pela palavra cantada ou, sem ela, pelo tempo da
                // linha), parada um pouco no começo e no fim.
                let box_w = if overflow > 0.5 { full + 2.0 } else { r.w };
                let rects = sung.map(|s| self.sung_rects(style, text, box_w, s, at.still));
                let offset = if overflow > 0.5 {
                    let lead = match &rects {
                        Some(rs) => rs.last().map_or(0.0, |q| q.right()) - r.w * 0.5,
                        None => {
                            let end = line
                                .end_ms
                                .or_else(|| l.lines.get(i + 1).and_then(|n| n.time_ms))
                                .unwrap_or(start + 4_000);
                            let t =
                                ((pos - start) as f32 / (end - start).max(1) as f32 - 0.15) / 0.7;
                            let t = t.clamp(0.0, 1.0);
                            overflow * t * t * (3.0 - 2.0 * t)
                        }
                    };
                    lead.clamp(0.0, overflow)
                } else {
                    0.0
                };
                let tr = Rect::new(r.x - offset, r.y, box_w, r.h);
                frame.push_clip(r);
                match sung {
                    Some(sg) => {
                        let dim = fade(
                            mix(palette.lyrics_dim, palette.lyrics, 0.35)
                                .with_alpha(c.a * 0.8 * (0.35 + 0.65 * k)),
                        );
                        let colors = SungColors {
                            dim,
                            lit: match palette.highlight {
                                Some(h) if at.words != WordSync::Glow => h.with_alpha(color.a),
                                _ => color,
                            },
                            glow: palette
                                .highlight
                                .unwrap_or(palette.bar_high)
                                .with_alpha(color.a),
                        };
                        self.paint_sung(
                            frame,
                            style,
                            text,
                            tr,
                            box_w,
                            sg,
                            SungLook {
                                effect: at.words,
                                still: at.still,
                                one_line: true,
                            },
                            colors,
                        );
                    }
                    None => frame.text(text, style, tr, color),
                }
                frame.pop_clip();
            }
            None => {
                // Trecho sem canto: o mesmo símbolo dos widgets da área de
                // trabalho, no lugar da linha.
                let gap = now
                    .lyrics
                    .as_deref()
                    .filter(|l| l.sync != sonivitra_lyrics::Sync::None)
                    .map(|l| (l.gap(pos), l.gap_progress(pos)))
                    .filter(|&(k, _)| k > 0.0);
                let alpha = fade(Color::rgba(255, 255, 255, 1.0)).a;
                match (at.gaps, gap) {
                    (Gaps::Note | Gaps::Dots, Some((k, _))) => self.paint_gap_note(
                        frame,
                        palette,
                        r,
                        pos,
                        alpha * if at.still { k.round() } else { k },
                        at.still,
                        at.gaps == Gaps::Note,
                    ),
                    (Gaps::Countdown, Some((k, frac))) => {
                        self.paint_gap_countdown(frame, palette, r, frac.unwrap_or(0.0), alpha * k)
                    }
                    _ if !beside && !now.artist.is_empty() => {
                        frame.text(&now.artist, &self.artist, r, fade(palette.secondary));
                    }
                    _ => {}
                }
            }
        }
    }

    /// Letra: a linha cantada em foco, as vizinhas atenuadas, rolando
    /// suavemente para a próxima. Sem tempos, o texto fica parado do começo.
    /// A roda do mouse rola por cima disso ([`LyricsFrame::scroll`]).
    fn paint_lyrics(&self, frame: &Frame<'_>, palette: &Palette, now: &NowPlaying, opacity: f32) {
        let full = rect(self.design.lyrics.rect);
        let fade = |c: Color, a: f32| c.with_alpha(c.a * opacity * a);
        let Some(lyrics) = now.lyrics.as_deref().filter(|l| !l.lines.is_empty()) else {
            if let Some(note) = &now.lyrics_note {
                // Resultado: visível por alguns segundos, depois só com o mouse.
                let k = if now.lyrics_note_brief {
                    let mut since = self.note_since.borrow_mut();
                    let key = format!("{}\u{1}{note}", now.title);
                    if since.0 != key {
                        *since = (key, std::time::Instant::now());
                    }
                    let t = since.1.elapsed().as_secs_f32();
                    let alone = 1.0 - ((t - NOTE_SECONDS) / 0.4).clamp(0.0, 1.0);
                    alone.max(self.pointer.get())
                } else {
                    1.0
                };
                if k > 0.0 {
                    frame.text(note, &self.artist, full, fade(palette.secondary, 0.8 * k));
                }
            }
            return;
        };
        // O rodapé só existe para o crédito que a fonte exige (Unison) e só
        // aparece com o mouse sobre o widget; o nome do provedor fica na
        // página Sobre.
        let credit = full.h >= 40.0 && now.lyrics_credit.is_some() && lyrics.credit.is_some();
        let area = if credit {
            Rect::new(full.x, full.y, full.w, full.h - 12.0)
        } else {
            full
        };
        let at = self.lyrics_at.get();
        let mode = at.romanization;
        let gap = (self.design.lyrics.size * 0.45).max(4.0);
        let heights = self.line_heights(lyrics, area.w, mode);
        let block = |i: usize| heights[i] + gap;

        let pos = at.position_ms;
        // Índice "contínuo": durante a rolagem fica entre a linha anterior e
        // a atual, o que move o texto e o destaque juntos.
        let synced = lyrics.sync != sonivitra_lyrics::Sync::None;
        let current = lyrics.current(pos);
        let (focus, anchor_frac) = match current {
            Some(i) => {
                let start = lyrics.lines[i].time_ms.unwrap_or(0);
                let t = if at.still {
                    1.0
                } else {
                    ((pos - start) as f32 / LYRICS_SCROLL_MS).clamp(0.0, 1.0)
                };
                let eased = 1.0 - (1.0 - t).powi(3);
                // A primeira linha não rola de baixo: já espera na âncora.
                ((i as f32 - 1.0 + eased).max(0.0), LYRICS_ANCHOR)
            }
            // Antes da primeira linha cantada: ela já fica onde vai ser
            // cantada, para a letra não saltar quando a voz começa.
            None if synced => (0.0, LYRICS_ANCHOR),
            // Sem tempos: do começo.
            None => (0.0, 0.0),
        };
        // Só a linha cantada (com tempos): ela no alto, sem as vizinhas nem
        // a rolagem.
        let single = (self.design.lyrics.single && synced).then(|| current.unwrap_or(0));
        // Só a linha cantada numa caixa de uma linha: com a romanização
        // embaixo, a caixa cresce para caber as duas, um terço para cima e o
        // resto para baixo (o que fica em cima é texto, embaixo, a barra).
        let area = match single {
            Some(i) if heights[i] > area.h + 0.5 => {
                let extra = heights[i] - area.h;
                Rect::new(area.x, area.y - extra / 3.0, area.w, heights[i])
            }
            _ => area,
        };
        let (focus, anchor_frac) = match single {
            Some(i) => (i as f32, 0.0),
            None => (focus, anchor_frac),
        };
        let at = if single.is_some() {
            LyricsFrame { scroll: 0.0, ..at }
        } else {
            at
        };
        // Topo da primeira linha, sem a rolagem manual.
        let base = focus.floor().max(0.0) as usize;
        let frac = focus - base as f32;
        let before: f32 = (0..base).map(block).sum();
        let mut top = area.y + area.h * anchor_frac - frac * block(base) - before;
        // Rolagem manual, limitada ao começo e ao fim do texto.
        let total: f32 = (0..lyrics.lines.len()).map(block).sum();
        let auto = area.y - top;
        let scrolled = (auto + at.scroll).clamp(0.0, (total - area.h).max(0.0));
        if at.scroll != 0.0 {
            top = area.y - scrolled;
        }
        // Só a linha cantada: no meio da altura (com a romanização embaixo,
        // as duas juntas).
        if let Some(i) = single {
            top += ((area.h - heights[i]) / 2.0).max(0.0);
        }

        // Intervalo sem canto: a letra esmaece (e o símbolo aparece).
        let mut gap_k = if at.gaps == Gaps::Off || at.scroll != 0.0 {
            0.0
        } else {
            lyrics.gap(pos)
        };
        if at.still {
            gap_k = gap_k.round();
        }
        let shown = if at.gaps == Gaps::Dim {
            1.0 - 0.6 * gap_k
        } else {
            1.0 - gap_k
        };

        frame.push_clip(area);
        let mut y = top;
        for (i, line) in lyrics.lines.iter().enumerate() {
            let h = heights[i];
            if y > area.bottom() {
                break;
            }
            if single.is_some_and(|c| c != i) {
                y += h + gap;
                continue;
            }
            if y + h > area.y {
                let distance = (i as f32 - focus).abs();
                let alpha = shown
                    * if synced && at.scroll == 0.0 {
                        1.0 - distance.min(1.0) * (1.0 - LYRICS_DIM)
                    } else {
                        0.9
                    };
                // Desfoque das vizinhas: cresce com a distância da cantada.
                let blur = if at.blur > 0.0 && synced && at.scroll == 0.0 {
                    2.6 * at.blur * distance.min(1.5)
                } else {
                    0.0
                };
                let text = |t: &str, style: &TextStyle, r: Rect, c: Color| {
                    blurred_text(frame, t, style, r, c, blur)
                };
                let color = fade(mix(palette.lyrics_dim, palette.lyrics, alpha), alpha);
                let (main, roman) = shown_text(line, mode);
                let mh = self.lyrics.measure(main, area.w).1;
                let main_rect = Rect::new(area.x, y, area.w, mh + 2.0);
                // Linha cantada com tempos por palavra: o trecho já cantado
                // acende por cima da linha atenuada.
                // Antes da primeira linha (introdução), ela já espera apagada
                // no modo palavra a palavra: não aparece cheia e depois apaga.
                let waiting = synced && current.is_none() && i == 0;
                let sung =
                    ((current == Some(i) || waiting) && at.scroll == 0.0 && main == line.text)
                        .then(|| match at.words {
                            WordSync::Off => None,
                            _ => lyrics.sung(i, pos),
                        })
                        .flatten();
                match sung {
                    Some(s) => {
                        let effect = at.words;
                        // A cor escolhida pinta o trecho cantado; no brilho,
                        // ela vai no halo e o texto fica na cor da letra.
                        let colors = SungColors {
                            dim: fade(mix(palette.lyrics_dim, palette.lyrics, 0.35), alpha * 0.8),
                            lit: match palette.highlight {
                                Some(c) if effect != WordSync::Glow => fade(c, alpha),
                                _ => fade(palette.lyrics, alpha),
                            },
                            glow: fade(palette.highlight.unwrap_or(palette.bar_high), alpha),
                        };
                        self.paint_sung(
                            frame,
                            &self.lyrics,
                            main,
                            main_rect,
                            area.w,
                            s,
                            SungLook {
                                effect,
                                still: at.still,
                                one_line: false,
                            },
                            colors,
                        );
                    }
                    None => text(main, &self.lyrics, main_rect, color),
                }
                if let Some(r) = roman {
                    text(
                        r,
                        &self.roman,
                        Rect::new(area.x, y + mh + 1.0, area.w, h - mh),
                        fade(palette.lyrics_dim, alpha),
                    );
                }
            }
            y += h + gap;
        }
        if gap_k > 0.0 {
            let alpha = gap_k * opacity;
            match at.gaps {
                Gaps::Note | Gaps::Dots => self.paint_gap_note(
                    frame,
                    palette,
                    area,
                    pos,
                    alpha,
                    at.still,
                    at.gaps == Gaps::Note,
                ),
                Gaps::Countdown => {
                    let frac = lyrics.gap_progress(pos).unwrap_or(0.0);
                    self.paint_gap_countdown(frame, palette, area, frac, alpha);
                }
                _ => {}
            }
        }
        frame.pop_clip();
        // Rolada à mão: botão que volta para a linha cantada, com a seta
        // para o lado onde ela está.
        self.lyrics_return.set(None);
        if synced && at.scroll != 0.0 && area.h >= 40.0 {
            let r = 11.0;
            let (cx, cy) = (area.right() - r - 2.0, area.bottom() - r - 2.0);
            frame.fill_circle(cx, cy, r, palette.button.with_alpha(0.92 * opacity));
            let c = palette.on_button.with_alpha(opacity);
            let d = if at.scroll < 0.0 { 1.0 } else { -1.0 };
            let (w, h) = (4.5, 2.6);
            frame.line((cx - w, cy - h * d), (cx, cy + h * d), 1.8, c);
            frame.line((cx, cy + h * d), (cx + w, cy - h * d), 1.8, c);
            self.lyrics_return
                .set(Some(Rect::new(cx - r, cy - r, r * 2.0, r * 2.0)));
        }
        let mut links = self.credit_links.borrow_mut();
        links.clear();
        let shown = self.pointer.get();
        if credit && shown > 0.0 {
            let row = Rect::new(full.x, full.bottom() - 12.0, full.w, 12.0);
            let dim = fade(palette.secondary, 0.55 * shown);
            if let (Some((from, by)), Some(c)) = (&now.lyrics_credit, &lyrics.credit) {
                {
                    // Da direita para a esquerda: "Letra do X · enviada por Y",
                    // cada parte com o seu link.
                    let link = fade(palette.secondary, 0.8 * shown);
                    let sep = " · ";
                    let w = |t: &str| self.credit.measure(t, 10_000.0).0;
                    let parts: [(&str, Option<&str>); 3] = [
                        (from, Some(c.song_url.as_str())),
                        (sep, None),
                        (by, Some(c.by_url.as_str())),
                    ];
                    let total: f32 = parts.iter().map(|p| w(p.0)).sum();
                    let mut x = (row.right() - total).max(row.x);
                    for (text, url) in parts {
                        let pw = w(text);
                        let r = Rect::new(x, row.y, pw + 0.5, row.h);
                        frame.text(
                            text,
                            &self.credit,
                            r,
                            if url.is_some() { link } else { dim },
                        );
                        if let Some(u) = url
                            && shown > 0.5
                        {
                            links.push((r, u.to_string()));
                        }
                        x += pw;
                    }
                }
            }
        }
    }

    /// Símbolo dos intervalos: ♪ e três pontos que pulsam, onde ficaria a
    /// linha cantada, com o alinhamento da letra.
    #[allow(clippy::too_many_arguments)]
    fn paint_gap_note(
        &self,
        frame: &Frame<'_>,
        palette: &Palette,
        area: Rect,
        pos: i64,
        alpha: f32,
        still: bool,
        with_note: bool,
    ) {
        let size = self.design.lyrics.size;
        let note = "\u{266A}";
        let (mut nw, nh) = self.lyrics.measure(note, 1_000.0);
        if !with_note {
            nw = -6.0;
        }
        let r = size * 0.13;
        let step = r * 3.2;
        let total = nw + 6.0 + 3.0 * step;
        let x0 = match self.design.lyrics.align.as_str() {
            "center" => area.x + (area.w - total) / 2.0,
            "right" => area.right() - total,
            _ => area.x,
        };
        let y = gap_top(area, nh);
        let color = palette.lyrics;
        if with_note {
            frame.text(
                note,
                &self.lyrics,
                Rect::new(x0, y, nw + 2.0, nh + 2.0),
                color.with_alpha(color.a * alpha),
            );
        }
        let cy = y + nh * 0.58;
        let t = pos as f32 / 1000.0;
        for j in 0..3 {
            let pulse = if still {
                0.8
            } else {
                0.35 + 0.65 * (0.5 + 0.5 * (t * std::f32::consts::TAU / 1.4 - j as f32 * 0.9).sin())
            };
            frame.fill_circle(
                x0 + nw + 6.0 + r + j as f32 * step,
                cy,
                r,
                color.with_alpha(color.a * alpha * pulse),
            );
        }
    }

    /// Barra de progresso com bolinha na ponta e/ou o tempo tocado e a
    /// duração embaixo (a barra fica no alto do espaço).
    #[allow(clippy::too_many_arguments)]
    fn paint_progress_full(
        &self,
        frame: &Frame<'_>,
        palette: &Palette,
        area: Rect,
        frac: f32,
        pos_ms: i64,
        duration_ms: i64,
        opacity: f32,
    ) {
        let p = &self.design.progress;
        let knob_r = if p.knob {
            6.0_f32.min(area.h / 2.0 + 2.0)
        } else {
            0.0
        };
        let bar_h = 14.0_f32.min(area.h);
        let bar = if p.times {
            Rect::new(area.x, area.y, area.w, bar_h)
        } else {
            area
        };
        paint_progress_styled(frame, palette, bar, frac, opacity, &p.style, pos_ms);
        if p.knob {
            let cy = bar.y + bar.h / 2.0;
            let cx = bar.x + bar.w * frac;
            frame.fill_circle(cx, cy, knob_r, palette.button.with_alpha(opacity));
        }
        if p.times && duration_ms > 0 {
            let clock = |ms: i64| {
                let s = (ms.max(0) / 1000) as i32;
                format!("{}:{:02}", s / 60, s % 60)
            };
            let style = &self.artist;
            let c = palette.secondary.with_alpha(palette.secondary.a * opacity);
            let y = bar.bottom() + 4.0;
            let th = (area.bottom() - y).max(12.0);
            frame.text(
                &clock(pos_ms),
                style,
                Rect::new(area.x, y, area.w / 2.0, th),
                c,
            );
            let end = clock(duration_ms);
            let ew = style.measure(&end, area.w).0 + 2.0;
            frame.text(&end, style, Rect::new(area.right() - ew, y, ew, th), c);
        }
    }

    /// Barra que enche até a próxima linha cantada.
    fn paint_gap_countdown(
        &self,
        frame: &Frame<'_>,
        palette: &Palette,
        area: Rect,
        frac: f32,
        alpha: f32,
    ) {
        let (_, nh) = self.lyrics.measure("\u{266A}", 1_000.0);
        let w = (area.w * 0.45).clamp(40.0, 180.0).min(area.w);
        let x = match self.design.lyrics.align.as_str() {
            "center" => area.x + (area.w - w) / 2.0,
            "right" => area.right() - w,
            _ => area.x,
        };
        let y = gap_top(area, nh) + nh * 0.58 - 2.0;
        paint_progress(frame, palette, Rect::new(x, y, w, 4.0), frac, alpha);
    }

    /// O botão "voltar à linha cantada" está sob o ponto (DIP)?
    pub fn lyrics_return_at(&self, x: f32, y: f32) -> bool {
        self.lyrics_return.get().is_some_and(|r| {
            x >= r.x - 2.0 && x <= r.right() + 2.0 && y >= r.y - 2.0 && y <= r.bottom() + 2.0
        })
    }

    /// Link do crédito da letra sob o ponto (DIP), se houver.
    pub fn link_at(&self, x: f32, y: f32) -> Option<String> {
        self.credit_links
            .borrow()
            .iter()
            .find(|(r, _)| {
                x >= r.x - 2.0 && x <= r.right() + 2.0 && y >= r.y - 3.0 && y <= r.bottom() + 3.0
            })
            .map(|(_, u)| u.clone())
    }

    /// Retângulos do trecho já cantado: as palavras anteriores inteiras e a
    /// atual até a fração cantada (inteira, sem animações).
    fn sung_rects(
        &self,
        style: &TextStyle,
        text: &str,
        width: f32,
        s: sonivitra_lyrics::Sung,
        still: bool,
    ) -> Vec<Rect> {
        let u16_at = |b: usize| text[..b.min(text.len())].encode_utf16().count() as u32;
        let done = u16_at(s.done);
        let mut rects = style.range_rects(text, width, 0, done);
        let (a, b) = (u16_at(s.word.0), u16_at(s.word.1));
        let frac = if still {
            if s.frac > 0.0 { 1.0 } else { 0.0 }
        } else {
            s.frac
        };
        if frac > 0.0 && b > a {
            let word = style.range_rects(text, width, a, b - a);
            let total: f32 = word.iter().map(|r| r.w).sum();
            let mut left = total * frac;
            for r in word {
                if left <= 0.0 {
                    break;
                }
                let w = r.w.min(left);
                left -= w;
                rects.push(Rect::new(r.x, r.y, w, r.h));
            }
        }
        rects
    }

    /// Alturas das linhas (com a romanização, se for o caso), medidas uma vez
    /// por letra, largura e modo.
    fn line_heights(
        &self,
        lyrics: &sonivitra_lyrics::Lyrics,
        width: f32,
        mode: Romanization,
    ) -> std::cell::Ref<'_, Vec<f32>> {
        let key = lyrics as *const _ as usize;
        let size = self.design.lyrics.size;
        let stale = {
            let c = self.heights.borrow();
            c.0 != key
                || c.1 != width
                || c.2 != size
                || c.3 != mode
                || c.4.len() != lyrics.lines.len()
        };
        if stale {
            let hs = lyrics
                .lines
                .iter()
                .map(|line| {
                    let (main, roman) = shown_text(line, mode);
                    let mut h = self.lyrics.measure(main, width).1;
                    if let Some(r) = roman {
                        h += 1.0 + self.roman.measure(r, width).1;
                    }
                    h
                })
                .collect();
            *self.heights.borrow_mut() = (key, width, size, mode, hs);
        }
        std::cell::Ref::map(self.heights.borrow(), |c| &c.4)
    }

    /// Desenha o widget inteiro. `opacity` (0..1) permite aparecer e sumir suavemente.
    #[allow(clippy::too_many_arguments)]
    pub fn paint(
        &self,
        frame: &Frame<'_>,
        palette: &Palette,
        now: &NowPlaying,
        levels: &[f32],
        peaks: &[f32],
        controls: &ControlsView,
        opacity: f32,
    ) {
        self.reveal.set(controls.reveal);
        self.pointer.set(controls.pointer);
        let d = &self.design;
        let fade = |c: Color| c.with_alpha(c.a * opacity);
        let (w, h) = self.size();
        // Com desfoque, o Windows arredonda a janela (8 px); o tom acompanha.
        let bg_radius = if d.background.blur {
            8.0
        } else {
            d.background.radius
        };
        // Fundo: a transparência vem do desenho, salvo quando a paleta pede
        // fundo sólido (alto contraste, transparência desligada).
        let bg = if d.preset == "taskbar" && palette.outline.a == 0.0 {
            // Na barra, sem fundo: o widget deve parecer parte dela. Um
            // alfa mínimo mantém o mouse chegando à janela.
            palette.background.with_alpha(1.0 / 255.0)
        } else if palette.background.a >= 1.0 {
            palette.background
        } else {
            palette.background.with_alpha(d.background.opacity)
        };
        // Fundo recuado: um cartão menor que o widget; o que fica fora dele
        // (a capa, por exemplo) sai do cartão.
        let [il, it, ir, ib] = d.background.inset;
        let card = Rect::new(il, it, (w - il - ir).max(1.0), (h - it - ib).max(1.0));
        let inset = card.x > 0.0 || card.y > 0.0 || card.w < w || card.h < h;
        // Outros formatos: o fundo e tudo o mais ficam dentro do contorno.
        let shape = (d.preset != "taskbar")
            .then(|| outline(&d.background.shape, card.w, card.h, d.background.radius))
            .flatten()
            .map(|p| {
                p.into_iter()
                    .map(|(x, y)| (x + card.x, y + card.y))
                    .collect::<Vec<_>>()
            });
        let clipped = match &shape {
            Some(points) => {
                frame.fill_polygon(points, fade(bg));
                if palette.outline.a > 0.0 {
                    frame.stroke_polygon(points, 4.0, fade(palette.outline));
                }
                // Efeitos além das bordas (ou fundo recuado): nada de recorte.
                self.overflow <= 0.0 && !inset && frame.push_shape_clip(points)
            }
            None => {
                frame.fill_round_rect(card, bg_radius, fade(bg));
                false
            }
        };
        // O conteúdo encolhe o que for preciso para caber no formato.
        let fit = shape
            .as_ref()
            .filter(|_| !inset)
            .map(|_| self.content_fit());
        let before = fit.map(|(k, cx, cy)| frame.push_scale(k, cx, cy));
        if shape.is_none() && palette.outline.a > 0.0 {
            frame.stroke_round_rect(
                Rect::new(card.x + 1.0, card.y + 1.0, card.w - 2.0, card.h - 2.0),
                (bg_radius - 1.0).max(0.0),
                2.0,
                fade(palette.outline),
            );
        }

        let mut cover = rect(d.cover.rect);
        let mut cover_radius = self.cover_radius();
        let ring = d.cover.ring && d.cover.shape == "circle";
        let mut ring_len = 0.0;
        if ring {
            // A capa encolhe o que for preciso para o anel caber no widget.
            let (cx, cy) = (cover.x + cover.w / 2.0, cover.y + cover.h / 2.0);
            let r = cover.w.min(cover.h) / 2.0;
            let room = cx.min(cy).min(w - cx).min(h - cy) - r - RING_GAP + self.overflow;
            // Com a margem dos efeitos, as barras podem ser mais longas.
            let share = if self.overflow > 0.0 { 0.5 } else { RING_SHARE };
            let small = r.min((room + r) / (1.0 + share)).max(r * 0.6);
            ring_len = (small * share).min(room + r - small).max(4.0);
            cover = Rect::new(cx - small, cy - small, small * 2.0, small * 2.0);
            cover_radius = small;
        }
        if d.cover.visible {
            if d.cover.glow {
                // Brilho: camadas cada vez maiores e mais fracas na cor da capa.
                for i in (1..=6).rev() {
                    let g = i as f32 * 3.0;
                    let r = Rect::new(
                        cover.x - g,
                        cover.y - g,
                        cover.w + 2.0 * g,
                        cover.h + 2.0 * g,
                    );
                    frame.fill_round_rect(
                        r,
                        cover_radius + g,
                        fade(palette.bar_low.with_alpha(0.07)),
                    );
                }
            }
            if ring {
                let gain = d.spectrum.sensitivity;
                paint_cover_ring(frame, palette, cover, ring_len, levels, gain, opacity);
            }
            let draw = || match &now.cover {
                Some(image) => frame.image(image, cover, cover_radius, opacity),
                None => frame.fill_round_rect(cover, cover_radius, fade(palette.placeholder)),
            };
            let angle = self.cover_angle.get();
            if d.cover.spin && angle != 0.0 {
                let (cx, cy) = (cover.x + cover.w / 2.0, cover.y + cover.h / 2.0);
                frame.rotated(angle, cx, cy, draw);
            } else {
                draw();
            }
        }

        let marquee = self.bar_marquee && d.preset == "taskbar" && !self.lyrics_at.get().still;
        let since = if marquee {
            let mut m = self.marquee.borrow_mut();
            let key = format!("{}\u{1}{}", now.title, now.artist);
            if m.0 != key {
                *m = (key, std::time::Instant::now());
            }
            Some(m.1.elapsed().as_secs_f32())
        } else {
            None
        };
        let text_line = |text: &str, style: &TextStyle, r: Rect, color: Color| match since {
            Some(t) => marquee_text(frame, text, style, r, color, t),
            None => frame.text(text, style, r, color),
        };
        if d.title.visible && !now.title.is_empty() {
            text_line(
                &now.title,
                &self.title,
                self.text_rect(&d.title),
                fade(palette.text),
            );
        }
        if d.artist.visible && !now.artist.is_empty() {
            let mut r = self.text_rect(&d.artist);
            // Sem título, o artista sobe para o lugar dele.
            if d.title.visible && now.title.is_empty() {
                r.y = d.title.rect[1];
            }
            text_line(&now.artist, &self.artist, r, fade(palette.secondary));
        }

        if d.lyrics.visible && d.preset == "taskbar" {
            self.paint_lyric_line(frame, palette, now, fade);
        } else if d.lyrics.visible {
            self.paint_lyrics(frame, palette, now, opacity);
        }

        if d.spectrum.visible {
            let area = rect(d.spectrum.rect);
            // Além das bordas: com sensibilidade alta, os picos crescem para
            // fora do espaço do espectro (e do widget, se ele estiver na borda).
            let gain = d.spectrum.sensitivity;
            let limit = if self.overflow > 0.0 {
                1.0 + self.overflow * 0.8 / area.h.max(1.0)
            } else {
                1.0
            };
            let boost = |v: Vec<f32>| -> Vec<f32> {
                if gain == 1.0 && limit == 1.0 {
                    v
                } else {
                    v.into_iter().map(|x| (x * gain).min(limit)).collect()
                }
            };
            let shown = boost(regroup(levels, d.spectrum.bands as usize));
            let shown_peaks = if d.spectrum.peaks {
                boost(regroup(peaks, d.spectrum.bands as usize))
            } else {
                Vec::new()
            };
            match d.spectrum.style.as_str() {
                "mirrored" => paint_mirrored(
                    frame,
                    palette,
                    area,
                    &shown,
                    d.spectrum.gap,
                    self.bar_order,
                    opacity,
                ),
                "curve" => paint_curve(frame, palette, area, &shown, self.bar_order, opacity),
                "blocks" => paint_blocks(
                    frame,
                    palette,
                    area,
                    &shown,
                    d.spectrum.gap,
                    self.bar_order,
                    opacity,
                ),
                "dots" => paint_dots(frame, palette, area, &shown, self.bar_order, opacity),
                "wave" => paint_wave(frame, palette, area, &shown, self.bar_order, opacity),
                "line" => paint_line(frame, palette, area, &shown, self.bar_order, opacity),
                _ => paint_bars(
                    frame,
                    palette,
                    area,
                    &shown,
                    &shown_peaks,
                    d.spectrum.gap,
                    self.bar_order,
                    opacity,
                ),
            }
        }

        if d.picture.visible
            && let Some((_, anim)) = &self.picture
        {
            let still = self.lyrics_at.get().still;
            let ms = if still {
                0
            } else {
                self.picture_start.elapsed().as_millis() as u64
            };
            if let Some(image) = anim.frame_at(ms) {
                let area = rect(d.picture.rect);
                let r = if d.picture.fit == "cover" {
                    area
                } else {
                    // Inteira, centrada, sem distorcer.
                    let k = (area.w / image.width as f32).min(area.h / image.height as f32);
                    let (iw, ih) = (image.width as f32 * k, image.height as f32 * k);
                    Rect::new(
                        area.x + (area.w - iw) / 2.0,
                        area.y + (area.h - ih) / 2.0,
                        iw,
                        ih,
                    )
                };
                frame.image(image, r, d.picture.radius, opacity);
            }
        }

        if d.progress.visible {
            let at = self.lyrics_at.get();
            let frac = if at.duration_ms > 0 {
                (at.position_ms as f32 / at.duration_ms as f32).clamp(0.0, 1.0)
            } else {
                0.0
            };
            let area = rect(d.progress.rect);
            if d.progress.times || d.progress.knob {
                self.paint_progress_full(
                    frame,
                    palette,
                    area,
                    frac,
                    at.position_ms,
                    at.duration_ms,
                    opacity,
                );
            } else {
                paint_progress_styled(
                    frame,
                    palette,
                    area,
                    frac,
                    opacity,
                    &d.progress.style,
                    at.position_ms,
                );
            }
        }

        if controls.reveal > 0.0 {
            if self.on_cover() {
                let a = controls.reveal * opacity;
                frame.fill_round_rect(cover, cover_radius, Color::rgba(0, 0, 0, 0.5 * a));
            }
            for b in Button::ALL {
                if let Some(circle) = self.button_circle(b) {
                    paint_button(
                        frame,
                        palette,
                        b,
                        circle,
                        controls,
                        opacity,
                        ButtonStyle::of(&self.design.buttons.style),
                    );
                }
            }
        }
        if let Some((level, since)) = self.volume_hint.get() {
            let t = since.elapsed().as_secs_f32();
            if t < VOLUME_SECONDS {
                let a = ((VOLUME_SECONDS - t) / 0.4).min(1.0) * opacity;
                // No meio do fundo (que pode ser menor que o widget), por cima
                // do resto, como o aviso de volume do Windows.
                let bw = (card.w * 0.45).clamp(40.0, 160.0);
                let r = Rect::new(
                    card.x + (card.w - bw) / 2.0,
                    card.y + card.h / 2.0 - 2.0,
                    bw,
                    4.0,
                );
                frame.fill_round_rect(
                    Rect::new(r.x - 12.0, r.y - 10.0, r.w + 24.0, r.h + 20.0),
                    12.0,
                    Color::rgba(0, 0, 0, 0.75 * a),
                );
                paint_progress(frame, palette, r, level, a);
            }
        }
        if let Some(t) = before {
            frame.restore(t);
        }
        if clipped {
            frame.pop_shape_clip();
        }
    }

    /// Escala (e centro) que põe os elementos visíveis dentro do formato do
    /// fundo; `(1, ..)` quando já cabem ou o formato é o retângulo.
    fn content_fit(&self) -> (f32, f32, f32) {
        let d = &self.design;
        let (w, h) = self.size();
        let (cx, cy) = (w / 2.0, h / 2.0);
        let Some(poly) = (d.preset != "taskbar")
            .then(|| outline(&d.background.shape, w, h, d.background.radius))
            .flatten()
        else {
            return (1.0, cx, cy);
        };
        let mut samples = Vec::new();
        for part in sonivitra_storage::design::PartId::ALL {
            if !d.visible(part) {
                continue;
            }
            let [x, y, pw, ph] = d.rect(part);
            for (u, v) in [
                (0.0, 0.0),
                (1.0, 0.0),
                (0.0, 1.0),
                (1.0, 1.0),
                (0.5, 0.0),
                (0.5, 1.0),
                (0.0, 0.5),
                (1.0, 0.5),
            ] {
                samples.push((x + u * pw, y + v * ph));
            }
        }
        // Margem de 4 DIP até a borda do formato.
        let margin = 4.0;
        let inside = |k: f32| {
            samples.iter().all(|&(x, y)| {
                let p = (cx + (x - cx) * k, cy + (y - cy) * k);
                let (dx, dy) = (p.0 - cx, p.1 - cy);
                let len = (dx * dx + dy * dy).sqrt().max(1e-3);
                let q = (p.0 + dx / len * margin, p.1 + dy / len * margin);
                point_in(&poly, q)
            })
        };
        if inside(1.0) {
            return (1.0, cx, cy);
        }
        let (mut lo, mut hi) = (0.4f32, 1.0f32);
        for _ in 0..16 {
            let mid = (lo + hi) / 2.0;
            if inside(mid) {
                lo = mid;
            } else {
                hi = mid;
            }
        }
        (lo, cx, cy)
    }

    /// Ponto do mouse (DIP da janela) nas coordenadas do desenho, desfazendo
    /// a escala do formato.
    pub fn to_content(&self, x: f32, y: f32) -> (f32, f32) {
        let (k, cx, cy) = self.content_fit();
        (cx + (x - cx) / k, cy + (y - cy) / k)
    }
}

/// O ponto está dentro do polígono (regra par-ímpar)?
fn point_in(poly: &[(f32, f32)], (x, y): (f32, f32)) -> bool {
    let mut inside = false;
    let mut j = poly.len() - 1;
    for i in 0..poly.len() {
        let (xi, yi) = poly[i];
        let (xj, yj) = poly[j];
        if (yi > y) != (yj > y) && x < (xj - xi) * (y - yi) / (yj - yi) + xi {
            inside = !inside;
        }
        j = i;
    }
    inside
}

/// Lê a imagem `file` da pasta de imagens; `None` sem arquivo ou ilegível.
fn load_picture(graphics: &Graphics, file: &str) -> Option<(String, sonivitra_render::Animation)> {
    if file.is_empty() {
        return None;
    }
    let path = sonivitra_storage::pictures_dir().join(file);
    let bytes = std::fs::read(&path).ok()?;
    match graphics.animation(&bytes) {
        Ok(a) => Some((file.to_string(), a)),
        Err(e) => {
            eprintln!("imagem ilegível ({file}): {e}");
            None
        }
    }
}

/// Contorno do widget `w × h` num formato além do retângulo arredondado
/// (`None` para ele). Usado no desenho e na área que recebe cliques.
pub fn outline(shape: &str, w: f32, h: f32, radius: f32) -> Option<Vec<(f32, f32)>> {
    use std::f32::consts::TAU;
    let m = w.min(h);
    let ring = |n: usize, f: &dyn Fn(f32) -> (f32, f32)| -> Vec<(f32, f32)> {
        (0..n).map(|i| f(i as f32 * TAU / n as f32)).collect()
    };
    let (cx, cy, a, b) = (w / 2.0, h / 2.0, w / 2.0, h / 2.0);
    Some(match shape {
        "pill" => corners(w, h, [m / 2.0; 4]),
        "leaf" => {
            let big = m * 0.45;
            let small = radius.clamp(0.0, m * 0.2);
            corners(w, h, [big, small, big, small])
        }
        "squircle" => ring(128, &|t| {
            // Superelipse de expoente 4: lados retos e cantos bem suaves.
            let (c, s) = (t.cos(), t.sin());
            (
                cx + a * c.signum() * c.abs().sqrt(),
                cy + b * s.signum() * s.abs().sqrt(),
            )
        }),
        "hexagon" => {
            let k = (h * 0.29).min(w * 0.25);
            vec![
                (k, 0.0),
                (w - k, 0.0),
                (w, h / 2.0),
                (w - k, h),
                (k, h),
                (0.0, h / 2.0),
            ]
        }
        _ => return None,
    })
}

/// Contorno do retângulo arredondado de sempre.
pub fn rounded_outline(w: f32, h: f32, radius: f32) -> Vec<(f32, f32)> {
    corners(w, h, [radius; 4])
}

/// Retângulo `w × h` com raio próprio em cada canto (superior esquerdo,
/// superior direito, inferior direito, inferior esquerdo).
fn corners(w: f32, h: f32, r: [f32; 4]) -> Vec<(f32, f32)> {
    use std::f32::consts::FRAC_PI_2;
    let lim = w.min(h) / 2.0;
    let r = r.map(|v| v.clamp(0.0, lim));
    // Centro de cada arco e o ângulo onde ele começa (sentido horário).
    let arcs = [
        (r[0], r[0], 2.0 * FRAC_PI_2, r[0]),
        (w - r[1], r[1], 3.0 * FRAC_PI_2, r[1]),
        (w - r[2], h - r[2], 0.0, r[2]),
        (r[3], h - r[3], FRAC_PI_2, r[3]),
    ];
    let mut points = Vec::new();
    for (cx, cy, start, radius) in arcs {
        let n = if radius > 0.0 { 16 } else { 1 };
        for i in 0..n {
            let t = start + FRAC_PI_2 * i as f32 / (n - 1).max(1) as f32;
            points.push((cx + radius * t.cos(), cy + radius * t.sin()));
        }
    }
    points
}

/// Altura (fração da área) onde fica a linha cantada.
const LYRICS_ANCHOR: f32 = 0.3;

/// Barra de progresso: trilho fino e a parte tocada, centrados na altura.
fn paint_progress(frame: &Frame<'_>, palette: &Palette, area: Rect, frac: f32, opacity: f32) {
    let h = area.h.clamp(2.0, 4.0);
    let track = Rect::new(area.x, area.y + (area.h - h) / 2.0, area.w, h);
    let c = palette.secondary;
    frame.fill_round_rect(track, h / 2.0, c.with_alpha(c.a * 0.25 * opacity));
    if frac > 0.0 {
        let done = Rect::new(track.x, track.y, (track.w * frac).max(h), h);
        let f = palette.bar_high;
        frame.fill_round_rect(done, h / 2.0, f.with_alpha(f.a * opacity));
    }
}

/// Cores do destaque por sílaba (já com a transparência do quadro).
#[derive(Clone, Copy)]
struct SungColors {
    /// O que falta cantar.
    dim: Color,
    /// O trecho cantado.
    lit: Color,
    /// O halo do brilho.
    glow: Color,
}

/// Como desenhar o destaque por sílaba.
#[derive(Clone, Copy)]
struct SungLook {
    effect: WordSync,
    /// Sem animações (efeitos do Windows desligados).
    still: bool,
    /// Faixa de uma linha só (barra, ilha): vale só a posição na horizontal
    /// dos trechos (a medida centra na vertical numa caixa alta).
    one_line: bool,
}

impl MediaWidget {
    /// Destaque por sílaba de `text`, desenhado em `tr` (quebrando em
    /// `wrap`), com o efeito escolhido: varredura, palavra acendendo,
    /// brilho ou subindo.
    #[allow(clippy::too_many_arguments)]
    fn paint_sung(
        &self,
        frame: &Frame<'_>,
        style: &TextStyle,
        text: &str,
        tr: Rect,
        wrap: f32,
        s: sonivitra_lyrics::Sung,
        look: SungLook,
        c: SungColors,
    ) {
        let SungLook {
            effect,
            still,
            one_line,
        } = look;
        let row = |r: Rect| {
            if one_line {
                (tr.y, tr.h)
            } else {
                (tr.y + r.y, r.h)
            }
        };
        let whole = effect.whole();
        // Brilho: o texto apagado só no que falta cantar (por baixo do
        // cantado ele apareceria dobrado).
        if effect == WordSync::Glow && !still {
            let u16_at = |b: usize| text[..b.min(text.len())].encode_utf16().count() as u32;
            let from = if s.frac > 0.0 {
                u16_at(s.word.1)
            } else {
                u16_at(s.done)
            };
            let total = text.encode_utf16().count() as u32;
            for r in style.range_rects(text, wrap, from, total.saturating_sub(from)) {
                let (y, h) = row(r);
                frame.push_clip(Rect::new(tr.x + r.x, y - 2.0, r.w + 4.0, h + 4.0));
                frame.text(text, style, tr, c.dim);
                frame.pop_clip();
            }
        } else {
            frame.text(text, style, tr, c.dim);
        }
        let rects = self.sung_rects(style, text, wrap, s, still || whole);
        // Só as palavras já cantadas: a atual vem por cima, aos poucos.
        let done = if whole {
            self.sung_rects(
                style,
                text,
                wrap,
                sonivitra_lyrics::Sung { frac: 0.0, ..s },
                true,
            )
            .len()
        } else {
            rects.len()
        };
        let ease = |t: f32| {
            let t = t.clamp(0.0, 1.0);
            t * t * (3.0 - 2.0 * t)
        };
        // Realce e sublinhado: desliza da palavra anterior para a atual logo
        // no começo dela (ou fica na última cantada, entre as palavras).
        if matches!(effect, WordSync::Marker | WordSync::Underline) {
            let current = rects.get(done).copied();
            let previous = done.checked_sub(1).and_then(|i| rects.get(i)).copied();
            let at = match (current, previous) {
                (Some(cur), Some(prev)) if !still && (prev.y - cur.y).abs() < 1.0 => {
                    let k = ease(s.frac * 4.0);
                    Some(Rect::new(
                        prev.x + (cur.x - prev.x) * k,
                        cur.y,
                        prev.w + (cur.w - prev.w) * k,
                        cur.h,
                    ))
                }
                (Some(cur), _) => Some(cur),
                (None, prev) => prev,
            };
            if let Some(r) = at {
                let (y, h) = row(r);
                if effect == WordSync::Marker {
                    frame.fill_round_rect(
                        Rect::new(tr.x + r.x - 4.0, y - 1.0, r.w + 8.0, h + 2.0),
                        (h * 0.3).min(8.0),
                        c.lit.with_alpha(c.lit.a * 0.2),
                    );
                } else {
                    let line_h = (h * 0.08).clamp(2.0, 3.0);
                    frame.fill_round_rect(
                        Rect::new(tr.x + r.x, y + h - line_h * 0.5, r.w, line_h),
                        line_h / 2.0,
                        c.lit.with_alpha(c.lit.a * 0.9),
                    );
                }
            }
        }
        for (k, r) in rects.iter().enumerate() {
            let (y, h) = row(*r);
            let clip = Rect::new(tr.x + r.x, y - 1.0, r.w, h + 2.0);
            let a = match k {
                _ if k < done => 1.0,
                // Realce e sublinhado: a palavra acende junto com o realce.
                _ if matches!(effect, WordSync::Marker | WordSync::Underline) => ease(s.frac * 4.0),
                _ => s.frac.clamp(0.0, 1.0),
            };
            if effect == WordSync::Glow && !still {
                // A palavra atual troca da apagada para a acesa.
                if k >= done {
                    frame.push_clip(Rect::new(tr.x + r.x, y - 1.0, r.w, h + 2.0));
                    frame.text(text, style, tr, c.dim.with_alpha(c.dim.a * (1.0 - a)));
                    frame.pop_clip();
                }
                frame.push_clip(Rect::new(
                    clip.x - 4.0,
                    clip.y - 4.0,
                    clip.w + 8.0,
                    clip.h + 8.0,
                ));
                blurred_text(
                    frame,
                    text,
                    style,
                    tr,
                    c.glow.with_alpha(c.glow.a * 0.45 * a),
                    2.0,
                );
                frame.pop_clip();
            }
            frame.push_clip(clip);
            frame.text(text, style, tr, c.lit.with_alpha(c.lit.a * a));
            frame.pop_clip();
        }
        // Borda suave na frente do destaque, em vez de um corte.
        if let Some(r) = rects.last().filter(|_| !still && !whole && s.frac < 1.0) {
            let (y, h) = row(*r);
            for (k, a) in [0.55, 0.3, 0.12].into_iter().enumerate() {
                frame.push_clip(Rect::new(
                    tr.x + r.right() + k as f32 * 2.5,
                    y - 1.0,
                    2.5,
                    h + 2.0,
                ));
                frame.text(text, style, tr, c.lit.with_alpha(c.lit.a * a));
                frame.pop_clip();
            }
        }
    }
}

/// Barra de progresso com o desenho escolhido (`style`, um de
/// `PROGRESS_STYLES`). `pos_ms` anda a onda do estilo ondulado.
fn paint_progress_styled(
    frame: &Frame<'_>,
    palette: &Palette,
    area: Rect,
    frac: f32,
    opacity: f32,
    style: &str,
    pos_ms: i64,
) {
    let frac = frac.clamp(0.0, 1.0);
    let rest = palette.secondary;
    let rest = rest.with_alpha(rest.a * 0.25 * opacity);
    let on = palette.bar_high.with_alpha(palette.bar_high.a * opacity);
    let mid = area.y + area.h / 2.0;
    match style {
        "wavy" => {
            // Como no Material You: o trecho tocado ondula, o resto é reto.
            let amp = (area.h / 2.0 - 1.5).clamp(1.0, 3.0);
            let width = 3.0;
            let end = area.x + area.w * frac;
            let gap = 4.0;
            if end + gap < area.right() {
                frame.fill_round_rect(
                    Rect::new(end + gap, mid - 1.5, area.right() - end - gap, 3.0),
                    1.5,
                    rest,
                );
            }
            if frac <= 0.0 {
                return;
            }
            let wave = 18.0;
            let phase = (pos_ms as f32 / 1000.0) * std::f32::consts::TAU * 0.6;
            let y =
                |x: f32| mid + amp * ((x - area.x) / wave * std::f32::consts::TAU - phase).sin();
            let mut x = area.x;
            let mut last = (x, y(x));
            while x < end {
                x = (x + 2.0).min(end);
                let next = (x, y(x));
                frame.line(last, next, width, on);
                last = next;
            }
            frame.fill_circle(area.x, y(area.x), width / 2.0, on);
            frame.fill_circle(last.0, last.1, width / 2.0, on);
        }
        "thick" => {
            // Grossa, com um vão entre o tocado e o resto e um ponto no fim
            // (como a barra do Material 3).
            let h = area.h.clamp(4.0, 8.0);
            let top = mid - h / 2.0;
            let gap = 4.0;
            let end = area.x + area.w * frac;
            if end > area.x {
                frame.fill_round_rect(
                    Rect::new(area.x, top, (end - area.x).max(h), h),
                    h / 2.0,
                    on,
                );
            }
            let start = (end + gap).max(area.x);
            if start < area.right() {
                frame.fill_round_rect(
                    Rect::new(start, top, area.right() - start, h),
                    h / 2.0,
                    rest,
                );
                frame.fill_circle(area.right() - h / 2.0, mid, h / 4.0, on);
            }
        }
        "segments" => {
            let (seg, gap) = (10.0, 3.0);
            let n = ((area.w + gap) / (seg + gap)).floor().max(1.0) as usize;
            let seg = (area.w - gap * (n as f32 - 1.0)) / n as f32;
            let h = area.h.clamp(2.0, 4.0);
            let filled = frac * n as f32;
            for i in 0..n {
                let r = Rect::new(area.x + i as f32 * (seg + gap), mid - h / 2.0, seg, h);
                frame.fill_round_rect(r, h / 2.0, rest);
                let part = (filled - i as f32).clamp(0.0, 1.0);
                if part > 0.0 {
                    frame.fill_round_rect(Rect::new(r.x, r.y, r.w * part, h), h / 2.0, on);
                }
            }
        }
        "dots" => {
            let step = 8.0;
            let n = (area.w / step).floor().max(1.0) as usize;
            let step = area.w / n as f32;
            let now = (frac * n as f32).floor() as usize;
            for i in 0..=n {
                let x = area.x + i as f32 * step;
                let (r, c) = if i == now {
                    (3.0, on)
                } else if i < now {
                    (2.0, on)
                } else {
                    (1.5, rest)
                };
                frame.fill_circle(x, mid, r, c);
            }
        }
        "gradient" => {
            // Do tom das barras baixas ao das altas, mais grossa.
            let h = area.h.clamp(3.0, 6.0);
            let track = Rect::new(area.x, mid - h / 2.0, area.w, h);
            frame.fill_round_rect(track, h / 2.0, rest);
            let done = Rect::new(track.x, track.y, (track.w * frac).max(h), h);
            if frac <= 0.0 {
                return;
            }
            let outline: Vec<(f32, f32)> = rounded_outline(done.w, done.h, h / 2.0)
                .into_iter()
                .map(|(x, y)| (x + done.x, y + done.y))
                .collect();
            let clipped = frame.push_shape_clip(&outline);
            let slices = 32;
            let sw = track.w / slices as f32;
            for i in 0..slices {
                let x = track.x + i as f32 * sw;
                if x > done.right() {
                    break;
                }
                let c = mix(
                    palette.bar_low,
                    palette.bar_high,
                    i as f32 / (slices - 1) as f32,
                );
                frame.fill_rect(
                    Rect::new(x, done.y, sw + 0.5, h),
                    c.with_alpha(c.a * opacity),
                );
            }
            if clipped {
                frame.pop_shape_clip();
            }
        }
        _ => paint_progress(frame, palette, area, frac, opacity),
    }
}

/// Por quanto tempo o aviso da letra (não encontrada…) fica sem o mouse.
const NOTE_SECONDS: f32 = 5.0;

/// Espaço entre a capa e o anel, e o comprimento máximo das barras em
/// relação ao raio da capa.
const RING_GAP: f32 = 3.0;
const RING_SHARE: f32 = 0.3;

/// Barras do espectro em círculo, saindo da borda da capa redonda. Metade de
/// um lado e o espelho do outro, com os graves embaixo.
pub(crate) fn paint_cover_ring(
    frame: &Frame<'_>,
    palette: &Palette,
    cover: Rect,
    len: f32,
    levels: &[f32],
    gain: f32,
    opacity: f32,
) {
    let (cx, cy) = (cover.x + cover.w / 2.0, cover.y + cover.h / 2.0);
    let r = cover.w.min(cover.h) / 2.0;
    const HALF: usize = 32;
    let shown = regroup(levels, HALF);
    let step = std::f32::consts::PI / HALF as f32;
    let width = (r * step * 0.55).clamp(1.5, 4.0);
    for (i, &v) in shown.iter().enumerate() {
        let v = (v * gain).clamp(0.0, 1.0);
        let l = 1.5 + v * (len - 1.5).max(0.0);
        let color = mix(palette.bar_low, palette.bar_high, v);
        let color = color.with_alpha(color.a * opacity);
        // De baixo (graves) para cima, dos dois lados.
        let a = (i as f32 + 0.5) * step;
        for side in [-1.0f32, 1.0] {
            let (dx, dy) = (side * a.sin(), a.cos());
            let r0 = r + RING_GAP;
            frame.line(
                (cx + dx * r0, cy + dy * r0),
                (cx + dx * (r0 + l), cy + dy * (r0 + l)),
                width,
                color,
            );
        }
    }
}

/// Texto com um desfoque simples: cópias deslocadas em círculo, mais fracas.
/// Sem camadas nem efeitos, então funciona dentro de recortes e prévias.
fn blurred_text(frame: &Frame<'_>, text: &str, style: &TextStyle, r: Rect, c: Color, radius: f32) {
    if radius < 0.3 {
        frame.text(text, style, r, c);
        return;
    }
    const N: usize = 8;
    let each = c.with_alpha(c.a * 0.24);
    for k in 0..N {
        let a = k as f32 * std::f32::consts::TAU / N as f32;
        let (dx, dy) = (a.cos() * radius, a.sin() * radius);
        frame.text(text, style, Rect::new(r.x + dx, r.y + dy, r.w, r.h), each);
    }
}

/// Reagrupa as bandas da análise em `n` barras (o máximo de cada grupo; com
/// mais barras que bandas, repete as vizinhas).
pub(crate) fn regroup(levels: &[f32], n: usize) -> Vec<f32> {
    let m = levels.len();
    if m == 0 || n == 0 {
        return Vec::new();
    }
    (0..n)
        .map(|j| {
            let a = j * m / n;
            let b = ((j + 1) * m / n).max(a + 1).min(m);
            levels[a..b].iter().copied().fold(0.0, f32::max)
        })
        .collect()
}

fn paint_button(
    frame: &Frame<'_>,
    palette: &Palette,
    b: Button,
    (cx, cy, r): (f32, f32, f32),
    view: &ControlsView,
    opacity: f32,
    style: ButtonStyle,
) {
    let i = b.index();
    let enabled = view.enabled[i];
    let alpha = view.reveal * opacity * (0.35 + 0.65 * enabled);
    let hover = view.hover[i] * enabled;
    let press = view.press[i];
    let play = b == Button::PlayPause;
    let ink = palette.button;
    // Fundo de cada estilo; devolve a cor do ícone e o tamanho dele.
    let (icon_color, s) = match style {
        ButtonStyle::Fluent => {
            // Como o painel de mídia do Windows 11: o principal num círculo
            // cheio; os outros só com o ícone e um quadrado suave no mouse.
            let r = r * (1.0 + 0.04 * hover - 0.08 * press);
            if play {
                frame.fill_circle(cx, cy, r, ink.with_alpha((0.9 + 0.1 * hover) * alpha));
                (palette.on_button.with_alpha(alpha), r * 0.8)
            } else {
                if hover > 0.0 {
                    let side = r * 1.7;
                    frame.fill_round_rect(
                        Rect::new(cx - side / 2.0, cy - side / 2.0, side, side),
                        side * 0.22,
                        ink.with_alpha(0.13 * hover * alpha),
                    );
                }
                (ink.with_alpha(alpha), r * 0.78)
            }
        }
        ButtonStyle::Glass => {
            // Vidro: todos em círculos translúcidos com borda fina.
            let r = r * (1.0 + 0.05 * hover - 0.08 * press);
            let fill = if play { 0.26 } else { 0.14 } + 0.12 * hover;
            frame.fill_circle(cx, cy, r, ink.with_alpha(fill * alpha));
            frame.stroke_round_rect(
                Rect::new(cx - r, cy - r, r * 2.0, r * 2.0),
                r,
                1.0,
                ink.with_alpha((0.35 + 0.25 * hover) * alpha),
            );
            (ink.with_alpha(alpha), r * 0.74)
        }
        ButtonStyle::Outline => {
            // Contorno: o círculo enche com o mouse.
            let r = r * (1.0 - 0.08 * press);
            let w = (r * if play { 0.1 } else { 0.07 }).max(1.2);
            if hover > 0.0 {
                frame.fill_circle(cx, cy, r, ink.with_alpha(0.9 * hover * alpha));
            }
            frame.stroke_round_rect(
                Rect::new(cx - r + w / 2.0, cy - r + w / 2.0, r * 2.0 - w, r * 2.0 - w),
                r,
                w,
                ink.with_alpha(0.75 * alpha),
            );
            let c = mix(ink, palette.on_button, hover);
            (c.with_alpha(alpha), r * 0.72)
        }
        ButtonStyle::Minimal => {
            // Só os ícones; o do mouse cresce e acende.
            let grow = 1.0 + 0.12 * hover - 0.1 * press;
            let a = (0.78 + 0.22 * hover) * alpha;
            (ink.with_alpha(a), r * if play { 1.05 } else { 0.85 } * grow)
        }
        ButtonStyle::Capsule => {
            // Pílulas lado a lado; a do meio cheia.
            let k = 1.0 - 0.06 * press;
            let (w, h) = (r * 2.0 * k, r * 1.5 * k);
            let pill = Rect::new(cx - w / 2.0, cy - h / 2.0, w, h);
            if play {
                frame.fill_round_rect(pill, h / 2.0, ink.with_alpha((0.9 + 0.1 * hover) * alpha));
                (palette.on_button.with_alpha(alpha), r * 0.72)
            } else {
                frame.fill_round_rect(pill, h / 2.0, ink.with_alpha((0.12 + 0.14 * hover) * alpha));
                (ink.with_alpha(alpha), r * 0.68)
            }
        }
        ButtonStyle::Terminal => {
            paint_terminal_button(frame, palette, b, (cx, cy, r), view, hover, press, alpha);
            return;
        }
    };
    match b {
        Button::PlayPause => paint_play_pause(frame, cx, cy, s, view.playing, icon_color),
        Button::Shuffle => {
            let c = if view.shuffle > 0.5 {
                palette.bar_high.with_alpha(alpha)
            } else {
                icon_color.with_alpha(icon_color.a * 0.75)
            };
            paint_shuffle(frame, cx, cy, s * 1.5, c);
        }
        Button::Repeat => {
            let c = if view.repeat > 0 {
                palette.bar_high.with_alpha(alpha)
            } else {
                icon_color.with_alpha(icon_color.a * 0.75)
            };
            paint_repeat(frame, cx, cy, s * 1.5, view.repeat == 1, c);
        }
        Button::Next | Button::Previous => {
            // Desenhado como "próxima"; "anterior" é o espelho.
            let d = if b == Button::Next { 1.0 } else { -1.0 };
            frame.fill_polygon(
                &[
                    (cx - d * s * 0.42, cy - s * 0.45),
                    (cx - d * s * 0.42, cy + s * 0.45),
                    (cx + d * s * 0.28, cy),
                ],
                icon_color,
            );
            let bw = s * 0.16;
            let bx = cx + d * (s * 0.28 + bw / 2.0) - bw / 2.0;
            frame.fill_round_rect(Rect::new(bx, cy - s * 0.45, bw, s * 0.9), 1.0, icon_color);
        }
    }
}

/// Visual dos botões de reprodução.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ButtonStyle {
    Fluent,
    Glass,
    Outline,
    Minimal,
    Capsule,
    Terminal,
}

impl ButtonStyle {
    pub fn of(name: &str) -> Self {
        match name {
            "glass" => Self::Glass,
            "outline" => Self::Outline,
            "minimal" => Self::Minimal,
            "capsule" => Self::Capsule,
            "terminal" => Self::Terminal,
            _ => Self::Fluent,
        }
    }
}

/// Estilo terminal: colchetes e ícones em pixels, como num shell com fonte
/// de programador; o mouse vira um cursor em bloco.
#[allow(clippy::too_many_arguments)]
fn paint_terminal_button(
    frame: &Frame<'_>,
    palette: &Palette,
    b: Button,
    (cx, cy, r): (f32, f32, f32),
    view: &ControlsView,
    hover: f32,
    press: f32,
    alpha: f32,
) {
    let ink = palette.button;
    let (w, h) = (r * 1.8, r * 1.55);
    let bx = Rect::new(cx - w / 2.0, cy - h / 2.0, w, h);
    let line = (r * 0.09).max(1.0);
    // Cursor em bloco no mouse; afunda um pouco no clique.
    let block = (hover * 0.92 + press * 0.08).min(1.0);
    if block > 0.0 {
        frame.fill_rect(bx, ink.with_alpha(block * alpha));
    }
    let c = mix(ink, palette.on_button, block).with_alpha(alpha);
    // Colchetes [ ].
    let arm = w * 0.14;
    for (x, d) in [(bx.x, 1.0), (bx.right() - line, -1.0)] {
        frame.fill_rect(Rect::new(x, bx.y, line, h), c);
        let ax = if d > 0.0 { x } else { x + line - arm };
        frame.fill_rect(Rect::new(ax, bx.y, arm, line), c);
        frame.fill_rect(Rect::new(ax, bx.bottom() - line, arm, line), c);
    }
    // Ícones numa grade de pixels.
    let u = (r * 0.13).max(1.0);
    let px = |x: f32, y: f32, pw: f32, ph: f32| {
        frame.fill_rect(Rect::new(cx + x * u, cy + y * u, pw * u, ph * u), c);
    };
    // Triângulo em degraus apontando para a direita, a partir de `x0`.
    let steps = |x0: f32, dir: f32| {
        for i in 0..4 {
            let hgt = 7.0 - 2.0 * i as f32;
            let x = if dir > 0.0 {
                x0 + i as f32
            } else {
                x0 - i as f32 - 1.0
            };
            px(x, -hgt / 2.0, 1.0, hgt);
        }
    };
    match b {
        Button::PlayPause if view.playing > 0.5 => {
            px(-2.5, -3.5, 2.0, 7.0);
            px(0.5, -3.5, 2.0, 7.0);
        }
        Button::PlayPause => steps(-1.5, 1.0),
        Button::Next => {
            steps(-2.5, 1.0);
            px(1.5, -3.5, 1.0, 7.0);
        }
        Button::Previous => {
            steps(2.5, -1.0);
            px(-2.5, -3.5, 1.0, 7.0);
        }
        Button::Shuffle | Button::Repeat => {
            let on = if b == Button::Shuffle {
                view.shuffle > 0.5
            } else {
                view.repeat > 0
            };
            let glyph = if on {
                palette.bar_high.with_alpha(alpha)
            } else {
                c
            };
            if b == Button::Shuffle {
                paint_shuffle(frame, cx, cy, r * 1.1, glyph);
            } else {
                paint_repeat(frame, cx, cy, r * 1.1, view.repeat == 1, glyph);
            }
        }
    }
}

/// Ícone que se transforma de "tocar" (`t` = 0) em "pausar" (`t` = 1).
///
/// O triângulo é cortado ao meio em dois quadriláteros; cada um vira uma das
/// barras do "pausar", interpolando vértice a vértice.
fn paint_play_pause(frame: &Frame<'_>, cx: f32, cy: f32, s: f32, t: f32, color: Color) {
    let t = smoothstep(t);
    let h = s * 0.46;
    // Tocar: triângulo de (-l, ±h) até (r, 0), deslocado para parecer centrado.
    let (l, r) = (s * 0.32, s * 0.52);
    let m = (r - l) / 2.0;
    let play = [
        [(-l, -h), (m, -h / 2.0), (m, h / 2.0), (-l, h)],
        [(m, -h / 2.0), (r, 0.0), (r, 0.0), (m, h / 2.0)],
    ];
    // Pausar: duas barras.
    let (a, bw) = (s * 0.36, s * 0.26);
    let pause = [
        [(-a, -h), (-a + bw, -h), (-a + bw, h), (-a, h)],
        [(a - bw, -h), (a, -h), (a, h), (a - bw, h)],
    ];
    // Parado em "tocar": um triângulo só, sem a emenda das duas metades.
    if t <= 0.0 {
        frame.fill_polygon(&[(cx - l, cy - h), (cx + r, cy), (cx - l, cy + h)], color);
        return;
    }
    // Na transição, a primeira metade passa um pouco da segunda para a
    // suavização das bordas não deixar uma linha clara entre elas.
    let overlap = 0.75 * (1.0 - t);
    for (n, (p, q)) in play.iter().zip(&pause).enumerate() {
        let mut pts = [(0.0, 0.0); 4];
        for (k, pt) in pts.iter_mut().enumerate() {
            *pt = (
                cx + p[k].0 + (q[k].0 - p[k].0) * t,
                cy + p[k].1 + (q[k].1 - p[k].1) * t,
            );
        }
        if n == 0 {
            pts[1].0 += overlap;
            pts[2].0 += overlap;
        }
        frame.fill_polygon(&pts, color);
    }
}

fn smoothstep(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// Posição da barra `i` (banda 0 = a mais grave) conforme a ordem.
fn slot(i: usize, n: usize, order: BarOrder) -> usize {
    match order {
        BarOrder::LowToHigh => i,
        BarOrder::HighToLow => n - 1 - i,
    }
}

/// Barras de baixo para cima, clareando nas mais altas.
#[allow(clippy::too_many_arguments)]
fn paint_bars(
    frame: &Frame<'_>,
    palette: &Palette,
    area: Rect,
    levels: &[f32],
    peaks: &[f32],
    gap: f32,
    order: BarOrder,
    opacity: f32,
) {
    let n = levels.len();
    if n == 0 {
        return;
    }
    let bar_w = ((area.w - gap * (n - 1) as f32) / n as f32).max(1.0);
    for (i, &level) in levels.iter().enumerate() {
        let x = area.x + slot(i, n, order) as f32 * (bar_w + gap);
        // Um traço mínimo mantém o espectro visível no silêncio.
        let bar_h = (level.max(0.0) * area.h).max(2.0);
        let color = mix(palette.bar_low, palette.bar_high, level);
        frame.fill_round_rect(
            Rect::new(x, area.bottom() - bar_h, bar_w, bar_h),
            (bar_w / 2.0).min(2.0),
            color.with_alpha(opacity),
        );
        if let Some(&peak) = peaks.get(i)
            && peak > 0.02
        {
            let y = area.bottom() - peak.max(0.0) * area.h - 2.0;
            frame.fill_rect(
                Rect::new(x, y, bar_w, 1.5),
                palette.peak.with_alpha(palette.peak.a * opacity),
            );
        }
    }
}

/// Barras espelhadas, crescendo do meio para cima e para baixo.
fn paint_mirrored(
    frame: &Frame<'_>,
    palette: &Palette,
    area: Rect,
    levels: &[f32],
    gap: f32,
    order: BarOrder,
    opacity: f32,
) {
    let n = levels.len();
    if n == 0 {
        return;
    }
    let bar_w = ((area.w - gap * (n - 1) as f32) / n as f32).max(1.0);
    let mid = area.y + area.h / 2.0;
    for (i, &level) in levels.iter().enumerate() {
        let x = area.x + slot(i, n, order) as f32 * (bar_w + gap);
        let bar_h = (level.max(0.0) * area.h).max(2.0);
        let color = mix(palette.bar_low, palette.bar_high, level);
        frame.fill_round_rect(
            Rect::new(x, mid - bar_h / 2.0, bar_w, bar_h),
            (bar_w / 2.0).min(2.0),
            color.with_alpha(opacity),
        );
    }
}

/// Barras em blocos, como um medidor de LED.
fn paint_blocks(
    frame: &Frame<'_>,
    palette: &Palette,
    area: Rect,
    levels: &[f32],
    gap: f32,
    order: BarOrder,
    opacity: f32,
) {
    let n = levels.len();
    if n == 0 {
        return;
    }
    let bar_w = ((area.w - gap * (n - 1) as f32) / n as f32).max(1.0);
    // Blocos quase quadrados, separados por uma fresta.
    let seg_gap = (bar_w * 0.25).clamp(1.0, 2.0);
    let rows = ((area.h + seg_gap) / (bar_w * 0.6 + seg_gap))
        .floor()
        .clamp(3.0, 24.0) as usize;
    let seg_h = (area.h - seg_gap * (rows - 1) as f32) / rows as f32;
    for (i, &level) in levels.iter().enumerate() {
        let x = area.x + slot(i, n, order) as f32 * (bar_w + gap);
        let lit = (level.clamp(0.0, 1.0) * rows as f32).ceil() as usize;
        for r in 0..rows {
            let y = area.bottom() - (r + 1) as f32 * seg_h - r as f32 * seg_gap;
            let k = r as f32 / (rows - 1).max(1) as f32;
            let color = mix(palette.bar_low, palette.bar_high, k);
            let a = if r < lit { opacity } else { 0.12 * opacity };
            frame.fill_round_rect(Rect::new(x, y, bar_w, seg_h), 1.0, color.with_alpha(a));
        }
    }
}

/// Um ponto por banda, na altura do nível, sobre uma trilha discreta.
fn paint_dots(
    frame: &Frame<'_>,
    palette: &Palette,
    area: Rect,
    levels: &[f32],
    order: BarOrder,
    opacity: f32,
) {
    let n = levels.len();
    if n == 0 {
        return;
    }
    let step = area.w / n as f32;
    let r = (step * 0.32).clamp(1.0, area.h / 4.0);
    for (i, &level) in levels.iter().enumerate() {
        let cx = area.x + (slot(i, n, order) as f32 + 0.5) * step;
        let v = level.max(0.0);
        let cy = area.bottom() - r - v * (area.h - 2.0 * r);
        frame.fill_circle(
            cx,
            area.bottom() - r,
            r * 0.45,
            palette.bar_low.with_alpha(0.25 * opacity),
        );
        frame.fill_circle(
            cx,
            cy,
            r,
            mix(palette.bar_low, palette.bar_high, v).with_alpha(opacity),
        );
    }
}

/// Pontos da curva suave (Catmull-Rom, 4 segmentos por intervalo): `(x, nível)`.
fn smooth(levels: &[f32], order: BarOrder, area: Rect) -> Vec<(f32, f32)> {
    let n = levels.len();
    let mut ordered = vec![0.0; n];
    for (i, &l) in levels.iter().enumerate() {
        ordered[slot(i, n, order)] = l.max(0.0);
    }
    let at = |i: isize| ordered[i.clamp(0, n as isize - 1) as usize];
    let step = area.w / (n - 1) as f32;
    let mut out = Vec::with_capacity(n * 4 + 1);
    for i in 0..n as isize - 1 {
        let (p0, p1, p2, p3) = (at(i - 1), at(i), at(i + 1), at(i + 2));
        for k in 0..4 {
            let t = k as f32 / 4.0;
            let (t2, t3) = (t * t, t * t * t);
            let v = 0.5
                * (2.0 * p1
                    + (-p0 + p2) * t
                    + (2.0 * p0 - 5.0 * p1 + 4.0 * p2 - p3) * t2
                    + (-p0 + 3.0 * p1 - 3.0 * p2 + p3) * t3);
            out.push((area.x + (i as f32 + t) * step, v.max(0.0)));
        }
    }
    out.push((area.right(), at(n as isize - 1)));
    out
}

/// Onda espelhada em volta do meio, preenchida, com contorno claro.
fn paint_wave(
    frame: &Frame<'_>,
    palette: &Palette,
    area: Rect,
    levels: &[f32],
    order: BarOrder,
    opacity: f32,
) {
    if levels.len() < 2 {
        return;
    }
    let mid = area.y + area.h / 2.0;
    let pts = smooth(levels, order, area);
    let half = |v: f32| (v * area.h / 2.0).max(0.75);
    let top: Vec<(f32, f32)> = pts.iter().map(|&(x, v)| (x, mid - half(v))).collect();
    let mut shape = top.clone();
    shape.extend(pts.iter().rev().map(|&(x, v)| (x, mid + half(v))));
    frame.fill_polygon(&shape, palette.bar_low.with_alpha(0.6 * opacity));
    for pair in top.windows(2) {
        frame.line(pair[0], pair[1], 1.5, palette.bar_high.with_alpha(opacity));
    }
    for pair in shape[top.len()..].windows(2) {
        frame.line(
            pair[0],
            pair[1],
            1.5,
            palette.bar_high.with_alpha(0.7 * opacity),
        );
    }
}

/// Só a linha da curva, fina, sem preenchimento.
fn paint_line(
    frame: &Frame<'_>,
    palette: &Palette,
    area: Rect,
    levels: &[f32],
    order: BarOrder,
    opacity: f32,
) {
    if levels.len() < 2 {
        return;
    }
    let pts = smooth(levels, order, area);
    let y = |v: f32| area.bottom() - 1.0 - v * (area.h - 2.0);
    for pair in pts.windows(2) {
        let (a, b) = (pair[0], pair[1]);
        let color = mix(palette.bar_low, palette.bar_high, (a.1 + b.1) / 2.0);
        frame.line((a.0, y(a.1)), (b.0, y(b.1)), 2.0, color.with_alpha(opacity));
    }
}

/// Curva suave sobre as bandas, preenchida até a base.
fn paint_curve(
    frame: &Frame<'_>,
    palette: &Palette,
    area: Rect,
    levels: &[f32],
    order: BarOrder,
    opacity: f32,
) {
    let n = levels.len();
    if n < 2 {
        return;
    }
    let mut ordered = vec![0.0; n];
    for (i, &l) in levels.iter().enumerate() {
        ordered[slot(i, n, order)] = l.max(0.0);
    }
    // Catmull-Rom entre os pontos, 4 segmentos por intervalo.
    let at = |i: isize| ordered[i.clamp(0, n as isize - 1) as usize];
    let y = |v: f32| area.bottom() - (v * area.h).max(1.5);
    let step = area.w / (n - 1) as f32;
    let mut top = Vec::with_capacity(n * 4 + 1);
    for i in 0..n as isize - 1 {
        let (p0, p1, p2, p3) = (at(i - 1), at(i), at(i + 1), at(i + 2));
        for k in 0..4 {
            let t = k as f32 / 4.0;
            let (t2, t3) = (t * t, t * t * t);
            let v = 0.5
                * (2.0 * p1
                    + (-p0 + p2) * t
                    + (2.0 * p0 - 5.0 * p1 + 4.0 * p2 - p3) * t2
                    + (-p0 + 3.0 * p1 - 3.0 * p2 + p3) * t3);
            top.push((area.x + (i as f32 + t) * step, y(v.max(0.0))));
        }
    }
    top.push((area.right(), y(at(n as isize - 1))));
    let mut shape = top.clone();
    shape.push((area.right(), area.bottom()));
    shape.push((area.x, area.bottom()));
    frame.fill_polygon(&shape, palette.bar_low.with_alpha(0.55 * opacity));
    for pair in top.windows(2) {
        frame.line(pair[0], pair[1], 2.0, palette.bar_high.with_alpha(opacity));
    }
}

/// Texto numa linha que, sem caber, vai e volta devagar para mostrar o resto:
/// parado 2 s no começo, anda até o fim, parado 2 s e volta. `t` é o tempo
/// desde que o texto apareceu, em segundos.
fn marquee_text(frame: &Frame<'_>, text: &str, style: &TextStyle, r: Rect, color: Color, t: f32) {
    const PAUSE: f32 = 2.0;
    const SPEED: f32 = 30.0;
    let full = style.measure(text, 100_000.0).0;
    let overflow = full - r.w;
    if overflow <= 0.5 {
        frame.text(text, style, r, color);
        return;
    }
    let travel = overflow / SPEED;
    let period = 2.0 * (PAUSE + travel);
    let p = t % period;
    let k = if p < PAUSE {
        0.0
    } else if p < PAUSE + travel {
        (p - PAUSE) / travel
    } else if p < 2.0 * PAUSE + travel {
        1.0
    } else {
        1.0 - (p - 2.0 * PAUSE - travel) / travel
    };
    let k = k * k * (3.0 - 2.0 * k);
    frame.push_clip(r);
    frame.text(
        text,
        style,
        Rect::new(r.x - overflow * k, r.y, full + 2.0, r.h),
        color,
    );
    frame.pop_clip();
}

/// Altura do símbolo de intervalo: num espaço baixo (a barra), centrado; num
/// alto, perto do lugar da linha cantada.
fn gap_top(area: Rect, line_h: f32) -> f32 {
    if area.h < line_h * 2.0 {
        area.y + (area.h - line_h) / 2.0
    } else {
        area.y + area.h * 0.3
    }
}

/// Ícone de ordem aleatória: duas setas que se cruzam.
fn paint_shuffle(frame: &Frame<'_>, cx: f32, cy: f32, s: f32, c: Color) {
    let (x0, x1) = (cx - s * 0.5, cx + s * 0.42);
    let (ya, yb) = (cy - s * 0.3, cy + s * 0.3);
    let w = (s * 0.11).max(1.4);
    frame.line((x0, yb), (cx - s * 0.1, yb), w, c);
    frame.line((cx - s * 0.1, yb), (cx + s * 0.15, ya), w, c);
    frame.line((cx + s * 0.15, ya), (x1, ya), w, c);
    frame.line((x0, ya), (cx - s * 0.1, ya), w, c);
    frame.line((cx - s * 0.1, ya), (cx + s * 0.15, yb), w, c);
    frame.line((cx + s * 0.15, yb), (x1, yb), w, c);
    for y in [ya, yb] {
        let a = s * 0.16;
        frame.fill_polygon(
            &[
                (x1 + a * 0.9, y),
                (x1 - a * 0.2, y - a),
                (x1 - a * 0.2, y + a),
            ],
            c,
        );
    }
}

/// Ícone de repetir: um laço com seta; `one` marca "repetir a faixa".
fn paint_repeat(frame: &Frame<'_>, cx: f32, cy: f32, s: f32, one: bool, c: Color) {
    let w = (s * 0.11).max(1.4);
    let r = Rect::new(cx - s * 0.45, cy - s * 0.3, s * 0.9, s * 0.6);
    frame.stroke_round_rect(r, s * 0.18, w, c);
    // Seta no alto, apontando para a direita, sobre o laço.
    let (ax, ay) = (cx + s * 0.12, r.y);
    let a = s * 0.17;
    frame.fill_polygon(
        &[(ax + a, ay), (ax - a * 0.3, ay - a), (ax - a * 0.3, ay + a)],
        c,
    );
    if one {
        frame.fill_circle(cx, cy, s * 0.12, c);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reagrupa_bandas() {
        let l: Vec<f32> = (0..32).map(|i| i as f32 / 31.0).collect();
        let g = regroup(&l, 8);
        assert_eq!(g.len(), 8);
        assert_eq!(g[7], 1.0);
        assert!(g.windows(2).all(|p| p[0] <= p[1]));
        assert_eq!(regroup(&l, 64).len(), 64);
        assert!(regroup(&[], 8).is_empty());
    }
}
