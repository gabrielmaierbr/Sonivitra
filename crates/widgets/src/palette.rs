//! Cores do widget: as da marca, as tiradas da capa do álbum ou as do tema de
//! alto contraste.
//!
//! A paleta da capa é calculada uma vez quando a capa muda (nada de trabalho
//! contínuo com imagem parada) e sempre passa pelas mesmas garantias de
//! contraste: texto ≥ 4,5:1 e barras ≥ 3:1 sobre o fundo.

use sonivitra_render::Color;

pub type Rgb = (u8, u8, u8);

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Palette {
    pub background: Color,
    pub text: Color,
    pub secondary: Color,
    /// Barras baixas e altas do espectro (interpoladas pela altura).
    pub bar_low: Color,
    pub bar_high: Color,
    pub peak: Color,
    /// Círculo do botão tocar/pausar e o ícone sobre ele.
    pub button: Color,
    pub on_button: Color,
    /// Fundo da capa quando ainda não há imagem.
    pub placeholder: Color,
    /// Contorno do widget (alto contraste: separa-o do papel de parede).
    pub outline: Color,
    /// Linha da letra em foco e as vizinhas.
    pub lyrics: Color,
    pub lyrics_dim: Color,
    /// Cor escolhida para o destaque por sílaba (o trecho cantado ou, no
    /// brilho, o halo); `None` = automática.
    pub highlight: Option<Color>,
    /// Cor escolhida para a linha romanizada; `None` = a de cada lugar (a
    /// letra apagada ou a secundária).
    pub roman: Option<Color>,
    /// Cor escolhida para o que aparece num trecho sem canto e para o nome
    /// (ou o aviso) de uma música sem letra; `None` = a de sempre.
    pub gap: Option<Color>,
    /// Cor escolhida para a linha cantada de uma letra sem tempo por palavra;
    /// `None` = a da letra.
    pub plain: Option<Color>,
    pub no_lyrics: Option<Color>,
}

const BACKGROUND_ALPHA: f32 = 0.86;

impl Palette {
    /// Cores da marca Sonivitra.
    pub fn brand() -> Self {
        let background = Color::rgba(0x1C, 0x1C, 0x22, BACKGROUND_ALPHA);
        Self {
            background,
            text: Color::WHITE,
            secondary: Color::rgba(0xFF, 0xFF, 0xFF, 0.68),
            bar_low: Color::rgba(0x5B, 0x3C, 0xF0, 1.0),
            bar_high: Color::rgba(0x9A, 0x86, 0xFF, 1.0),
            peak: Color::rgba(0xFF, 0xFF, 0xFF, 0.55),
            button: Color::WHITE,
            on_button: background.with_alpha(1.0),
            placeholder: Color::rgba(0x5B, 0x3C, 0xF0, 0.35),
            outline: Color::TRANSPARENT,
            lyrics: Color::WHITE,
            lyrics_dim: Color::rgba(0xFF, 0xFF, 0xFF, 0.68),
            highlight: None,
            roman: None,
            gap: None,
            plain: None,
            no_lyrics: None,
        }
    }

    /// Cores do tema de alto contraste: opacas, sem tons intermediários.
    pub fn high_contrast(window: Rgb, text: Rgb, highlight: Rgb) -> Self {
        let c = |(r, g, b): Rgb| Color::rgba(r, g, b, 1.0);
        Self {
            background: c(window),
            text: c(text),
            secondary: c(text),
            bar_low: c(highlight),
            bar_high: c(highlight),
            peak: c(text),
            button: c(text),
            on_button: c(window),
            placeholder: c(highlight),
            outline: c(text),
            lyrics: c(text),
            lyrics_dim: c(text),
            highlight: None,
            roman: None,
            gap: None,
            plain: None,
            no_lyrics: None,
        }
    }

    /// Paleta tirada dos pixels da capa (uma miniatura basta). `None` quando a
    /// capa não tem cor marcante (preto e branco, cinzas): fica a da marca.
    pub fn from_cover(pixels: &[Rgb]) -> Option<Self> {
        let (h, s) = dominant_hue(pixels)?;
        // Fundo escuro levemente tingido; o texto branco precisa de 4,5:1.
        let mut bg = hsl(h, s.min(0.35), 0.13);
        while contrast(bg, (1.0, 1.0, 1.0)) < 4.5 {
            bg = darken(bg, 0.9);
        }
        // Barras: a cor da capa, clareada até 3:1 sobre o fundo.
        let sat = s.clamp(0.45, 0.9);
        let mut l = 0.5;
        let mut low = hsl(h, sat, l);
        while contrast(low, bg) < 3.0 && l < 0.95 {
            l += 0.03;
            low = hsl(h, sat, l);
        }
        let high = hsl(h, sat * 0.75, (l + 0.2).min(0.9));
        let color = |(r, g, b): (f32, f32, f32), a: f32| Color { r, g, b, a };
        let background = color(bg, BACKGROUND_ALPHA);
        Some(Self {
            background,
            text: Color::WHITE,
            secondary: Color::rgba(0xFF, 0xFF, 0xFF, 0.7),
            bar_low: color(low, 1.0),
            bar_high: color(high, 1.0),
            peak: Color::rgba(0xFF, 0xFF, 0xFF, 0.55),
            button: Color::WHITE,
            on_button: color(bg, 1.0),
            placeholder: color(low, 0.35),
            outline: Color::TRANSPARENT,
            lyrics: Color::WHITE,
            lyrics_dim: Color::rgba(0xFF, 0xFF, 0xFF, 0.7),
            highlight: None,
            roman: None,
            gap: None,
            plain: None,
            no_lyrics: None,
        })
    }

    /// Paleta a partir de uma cor só (destaque do Windows, papel de parede).
    /// `None` para cores neutras: fica a da marca.
    pub fn from_color(rgb: Rgb) -> Option<Self> {
        Self::from_cover(&[rgb])
    }

    /// Paleta inteira no tom do papel de parede: fundo, textos de apoio,
    /// botões, espectro, destaque da letra e linha romanizada. Sem cor
    /// marcante (`None` ou cinza), a mesma paleta em cinza.
    pub fn from_wallpaper(rgb: Option<Rgb>) -> Self {
        let hue = rgb.and_then(|c| dominant_hue(&[c]));
        let (h, s) = hue.unwrap_or((0.0, 0.0));
        let color = |s: f32, l: f32| {
            let (r, g, b) = hsl(h, s, l);
            Color { r, g, b, a: 1.0 }
        };
        let base = rgb.and_then(Self::from_color).unwrap_or_else(|| {
            let mut p = Self::brand();
            (p.bar_low, p.bar_high) = (color(0.0, 0.62), color(0.0, 0.85));
            p.placeholder = p.bar_low.with_alpha(0.35);
            p
        });
        // Vivo o bastante para se notar a cor, sem estourar.
        let k = if hue.is_some() {
            s.clamp(0.45, 0.8)
        } else {
            0.0
        };
        let background = color(s.min(0.42), 0.14);
        Self {
            background: background.with_alpha(BACKGROUND_ALPHA),
            secondary: color(k * 0.6, 0.8),
            peak: color(k * 0.8, 0.85).with_alpha(0.7),
            button: color(k, 0.84),
            on_button: background,
            lyrics_dim: color(k * 0.6, 0.8).with_alpha(0.75),
            highlight: Some(color(k, 0.74)),
            roman: Some(color(k * 0.8, 0.78)),
            gap: None,
            plain: None,
            no_lyrics: None,
            ..base
        }
    }

    /// Cor marcante de uma imagem (miniatura), se houver.
    pub fn dominant_color(pixels: &[Rgb]) -> Option<Rgb> {
        let (h, s) = dominant_hue(pixels)?;
        let (r, g, b) = hsl(h, s, 0.5);
        let u = |v: f32| (v * 255.0).round().clamp(0.0, 255.0) as u8;
        Some((u(r), u(g), u(b)))
    }

    /// Cor marcante de um papel de parede (miniatura); `None` se ele é
    /// praticamente cinza. Diferente da capa, ele é visto de longe: contam
    /// as cores que ocupam espaço e as que saltam à vista, medidas como o
    /// olho as vê, e não as sombras quase pretas tingidas.
    pub fn wallpaper_color(pixels: &[Rgb]) -> Option<Rgb> {
        let (r, g, b) = salient(pixels)?;
        let (h, s, _) = to_hsl((r, g, b));
        let (r, g, b) = hsl(h, s, 0.5);
        let u = |v: f32| (v * 255.0).round().clamp(0.0, 255.0) as u8;
        Some((u(r), u(g), u(b)))
    }

    /// Fundo sem transparência (efeitos de transparência desligados).
    pub fn opaque(mut self) -> Self {
        let bg = self.background;
        // Como ficaria sobre um papel de parede escuro, mas sólido.
        self.background = Color {
            r: bg.r * bg.a,
            g: bg.g * bg.a,
            b: bg.b * bg.a,
            a: 1.0,
        };
        self
    }

    /// Ilha com a cor de destaque ou do papel de parede: o fundo é a
    /// própria cor, escurecida só o bastante para o texto claro ser lido. O
    /// que é do mesmo tom clareia até se destacar dele.
    pub fn with_island_fill(mut self, rgb: Rgb) -> Self {
        let c = |v: u8| v as f32 / 255.0;
        let (r, g, b) = (c(rgb.0), c(rgb.1), c(rgb.2));
        let lum = 0.2126 * r + 0.7152 * g + 0.0722 * b;
        let k = if lum > 0.32 { 0.32 / lum } else { 1.0 };
        self.background = Color {
            r: r * k,
            g: g * k,
            b: b * k,
            a: 1.0,
        };
        let back = self.background;
        let over = |c: Color, least: f32| {
            (0..=20)
                .map(|i| mix(c, Color::WHITE.with_alpha(c.a), i as f32 / 20.0))
                .find(|c| contrast((c.r, c.g, c.b), (back.r, back.g, back.b)) >= least)
                .unwrap_or(Color::WHITE)
        };
        self.bar_low = over(self.bar_low, 3.0);
        self.bar_high = over(self.bar_high, 4.0);
        self.highlight = self.highlight.map(|c| over(c, 4.5));
        self.roman = self.roman.map(|c| over(c, 4.5));
        self
    }

    /// Versão clara da paleta (modo claro do Windows): fundo claro no tom do
    /// escuro, texto e botões escuros, barras escurecidas até 3:1.
    pub fn light(self) -> Self {
        let bg = self.background;
        let (h, s, _) = to_hsl((bg.r, bg.g, bg.b));
        let back = hsl(h, s.min(0.3), 0.94);
        let ink = Color::rgba(0x1B, 0x1B, 0x1F, 1.0);
        let ink_of = |c: Color, least: f32| {
            let mut v = (c.r, c.g, c.b);
            for _ in 0..60 {
                if contrast(v, back) >= least {
                    break;
                }
                v = darken(v, 0.93);
            }
            Color {
                r: v.0,
                g: v.1,
                b: v.2,
                a: c.a,
            }
        };
        let bar = |c: Color| ink_of(c, 3.0);
        let low = bar(self.bar_low);
        // Uma paleta com destaque próprio (a do papel de parede) tem os
        // botões e a letra no tom dela também aqui.
        let tone = self.highlight.map(|_| ink_of(self.bar_low, 4.5));
        let background = Color {
            r: back.0,
            g: back.1,
            b: back.2,
            a: bg.a,
        };
        Self {
            background,
            text: ink,
            secondary: ink.with_alpha(0.68),
            bar_low: low,
            bar_high: bar(self.bar_high),
            peak: ink.with_alpha(0.45),
            button: tone.unwrap_or(ink),
            on_button: background.with_alpha(1.0),
            placeholder: low.with_alpha(0.3),
            outline: self.outline,
            lyrics: ink,
            lyrics_dim: ink.with_alpha(0.62),
            highlight: tone,
            roman: tone,
            gap: None,
            plain: None,
            no_lyrics: None,
        }
    }

    /// Troca as cores dos elementos que o usuário escolheu.
    /// Ilha em preto puro (bom em telas OLED): o fundo vira preto opaco.
    pub fn with_island_black(mut self, on: bool) -> Self {
        if on {
            self.background = Color::rgba(0, 0, 0, 1.0);
        }
        self
    }

    /// Uma cor só (`c`) no que os trechos sem canto usam.
    pub fn in_one_color(mut self, c: Color) -> Self {
        self.lyrics = c;
        self.lyrics_dim = c.with_alpha(c.a * 0.6);
        self.secondary = c;
        self.bar_low = c;
        self.bar_high = c;
        self.highlight = Some(c);
        self
    }

    pub fn with_custom(mut self, c: &sonivitra_storage::ElementColors) -> Self {
        let pick =
            |v: &str| sonivitra_storage::parse_hex(v).map(|(r, g, b)| Color::rgba(r, g, b, 1.0));
        if let Some(c) = pick(&c.background) {
            self.background = c.with_alpha(self.background.a);
            self.on_button = c;
        }
        if let Some(c) = pick(&c.text) {
            self.text = c;
            self.secondary = c.with_alpha(0.7);
            self.lyrics = c;
            self.lyrics_dim = c.with_alpha(0.6);
        }
        if let Some(c) = pick(&c.highlight) {
            self.highlight = Some(c);
        }
        if let Some(c) = pick(&c.roman) {
            self.roman = Some(c);
        }
        self.gap = pick(&c.gap).or(self.gap);
        self.plain = pick(&c.plain).or(self.plain);
        self.no_lyrics = pick(&c.no_lyrics).or(self.no_lyrics);
        if let Some(c) = pick(&c.title) {
            self.text = c;
        }
        if let Some(c) = pick(&c.artist) {
            self.secondary = c;
        }
        if let Some(c) = pick(&c.lyrics) {
            self.lyrics = c;
            self.lyrics_dim = c.with_alpha(0.6);
        }
        if let Some(c) = pick(&c.spectrum) {
            self.bar_low = c;
            self.bar_high = mix(c, Color::WHITE, 0.35);
            self.placeholder = c.with_alpha(0.35);
        }
        if let Some(c) = pick(&c.buttons) {
            self.button = c;
            // Ícone sobre o botão: preto ou branco, o que contrastar mais.
            let lum = 0.2126 * c.r + 0.7152 * c.g + 0.0722 * c.b;
            self.on_button = if lum > 0.55 {
                Color::rgba(0, 0, 0, 1.0)
            } else {
                Color::WHITE
            };
        }
        self
    }

    /// Passo de `self` em direção a `to` (0 = nada, 1 = chega).
    pub fn mix(&self, to: &Self, t: f32) -> Self {
        let m = |a: Color, b: Color| mix(a, b, t);
        Self {
            background: m(self.background, to.background),
            text: m(self.text, to.text),
            secondary: m(self.secondary, to.secondary),
            bar_low: m(self.bar_low, to.bar_low),
            bar_high: m(self.bar_high, to.bar_high),
            peak: m(self.peak, to.peak),
            button: m(self.button, to.button),
            on_button: m(self.on_button, to.on_button),
            placeholder: m(self.placeholder, to.placeholder),
            outline: m(self.outline, to.outline),
            lyrics: m(self.lyrics, to.lyrics),
            lyrics_dim: m(self.lyrics_dim, to.lyrics_dim),
            highlight: to.highlight,
            roman: to.roman,
            gap: to.gap,
            plain: to.plain,
            no_lyrics: to.no_lyrics,
        }
    }

    /// Diferença máxima entre componentes (para saber se a transição acabou).
    pub fn distance(&self, other: &Self) -> f32 {
        let d = |a: Color, b: Color| {
            (a.r - b.r)
                .abs()
                .max((a.g - b.g).abs())
                .max((a.b - b.b).abs())
                .max((a.a - b.a).abs())
        };
        [
            d(self.background, other.background),
            d(self.text, other.text),
            d(self.secondary, other.secondary),
            d(self.bar_low, other.bar_low),
            d(self.bar_high, other.bar_high),
            d(self.peak, other.peak),
            d(self.button, other.button),
            d(self.on_button, other.on_button),
            d(self.lyrics, other.lyrics),
            d(self.lyrics_dim, other.lyrics_dim),
            d(self.placeholder, other.placeholder),
            d(self.outline, other.outline),
        ]
        .into_iter()
        .fold(0.0, f32::max)
    }
}

pub fn mix(a: Color, b: Color, t: f32) -> Color {
    let t = t.clamp(0.0, 1.0);
    Color {
        r: a.r + (b.r - a.r) * t,
        g: a.g + (b.g - a.g) * t,
        b: a.b + (b.b - a.b) * t,
        a: a.a + (b.a - a.a) * t,
    }
}

/// Matiz (0..1) e saturação da cor mais marcante. As cores são agrupadas em
/// 24 faixas de matiz, pesadas pelo croma (quão colorido é o pixel: cinzas,
/// quase pretos e quase brancos pesam pouco); cada faixa soma as vizinhas,
/// para um tom na divisa entre duas não se dividir.
fn dominant_hue(pixels: &[Rgb]) -> Option<(f32, f32)> {
    const BUCKETS: usize = 24;
    let mut weight = [0.0f32; BUCKETS];
    let mut sum = [(0.0f32, 0.0f32, 0.0f32); BUCKETS];
    for &(r, g, b) in pixels {
        let rgb = (r as f32 / 255.0, g as f32 / 255.0, b as f32 / 255.0);
        let chroma = rgb.0.max(rgb.1).max(rgb.2) - rgb.0.min(rgb.1).min(rgb.2);
        if chroma < 0.1 {
            continue;
        }
        let (h, _, _) = to_hsl(rgb);
        let i = ((h * BUCKETS as f32) as usize).min(BUCKETS - 1);
        weight[i] += chroma;
        sum[i].0 += rgb.0 * chroma;
        sum[i].1 += rgb.1 * chroma;
        sum[i].2 += rgb.2 * chroma;
    }
    let around = |i: usize| [(i + BUCKETS - 1) % BUCKETS, i, (i + 1) % BUCKETS];
    let best = (0..BUCKETS).max_by(|&a, &b| {
        let w = |i| around(i).iter().map(|&j| weight[j]).sum::<f32>();
        w(a).total_cmp(&w(b))
    })?;
    let (mut w, mut c) = (0.0, (0.0, 0.0, 0.0));
    for j in around(best) {
        w += weight[j];
        c.0 += sum[j].0;
        c.1 += sum[j].1;
        c.2 += sum[j].2;
    }
    // Pouca cor no total: capa praticamente neutra.
    if pixels.is_empty() || w / (pixels.len() as f32) < 0.02 {
        return None;
    }
    let (h, s, _) = to_hsl((c.0 / w, c.1 / w, c.2 / w));
    Some((h, s))
}

/// sRGB (0..1) → OKLab: luminosidade e os dois eixos de cor, em que a mesma
/// distância parece a mesma diferença.
fn oklab((r, g, b): (f32, f32, f32)) -> (f32, f32, f32) {
    let lin = |v: f32| {
        if v <= 0.04045 {
            v / 12.92
        } else {
            ((v + 0.055) / 1.055).powf(2.4)
        }
    };
    let (r, g, b) = (lin(r), lin(g), lin(b));
    let l = (0.412_221_46 * r + 0.536_332_55 * g + 0.051_445_995 * b).cbrt();
    let m = (0.211_903_5 * r + 0.680_699_5 * g + 0.107_396_96 * b).cbrt();
    let s = (0.088_302_46 * r + 0.281_718_85 * g + 0.629_978_7 * b).cbrt();
    (
        0.210_454_26 * l + 0.793_617_8 * m - 0.004_072_047 * s,
        1.977_998_5 * l - 2.428_592_2 * m + 0.450_593_7 * s,
        0.025_904_037 * l + 0.782_771_77 * m - 0.808_675_77 * s,
    )
}

/// A cor (sRGB) do tom que mais chama a atenção. Cada pixel vota no tom dele
/// com o peso do croma visto; tons vizinhos se somam, e um tom vivo que ocupa
/// pouco ganha de um lavado que ocupa um tanto mais.
fn salient(pixels: &[Rgb]) -> Option<(f32, f32, f32)> {
    const BINS: usize = 36;
    /// Abaixo disto a cor passa por cinza.
    const GRAY: f32 = 0.025;
    #[derive(Clone, Copy, Default)]
    struct Bin {
        weight: f32,
        /// Soma do croma ao quadrado: quanto mais vivo, mais conta na cor final.
        vivid: f32,
        rgb: (f32, f32, f32),
    }
    let mut bins = [Bin::default(); BINS];
    for &(r, g, b) in pixels {
        let rgb = (r as f32 / 255.0, g as f32 / 255.0, b as f32 / 255.0);
        let (l, a, b) = oklab(rgb);
        let c = a.hypot(b);
        if c < GRAY {
            continue;
        }
        // Quase preto ou quase branco: a cor mal se vê.
        let seen = ((l - 0.12) / 0.2).clamp(0.0, 1.0) * ((1.0 - l) / 0.06).clamp(0.0, 1.0);
        let turn = (b.atan2(a) / std::f32::consts::TAU).rem_euclid(1.0);
        let bin = &mut bins[((turn * BINS as f32) as usize).min(BINS - 1)];
        let v = c * c * seen;
        bin.weight += c * seen;
        bin.vivid += v;
        bin.rgb.0 += rgb.0 * v;
        bin.rgb.1 += rgb.1 * v;
        bin.rgb.2 += rgb.2 * v;
    }
    // O tom e os vizinhos, que contam menos quanto mais longe.
    const NEAR: [(usize, f32); 5] = [
        (BINS - 2, 0.4),
        (BINS - 1, 0.8),
        (0, 1.0),
        (1, 0.8),
        (2, 0.4),
    ];
    let around = |i: usize| NEAR.iter().map(move |&(d, k)| ((i + d) % BINS, k));
    let total =
        |i: usize, get: fn(&Bin) -> f32| -> f32 { around(i).map(|(j, k)| get(&bins[j]) * k).sum() };
    let score = |i: usize| {
        let weight = total(i, |b| b.weight);
        // Croma médio do tom: de lavado (0,05) a vivo (0,2).
        let mean = total(i, |b| b.vivid) / weight.max(1e-6);
        weight * (0.4 + (mean / 0.2).min(1.2))
    };
    let best = (0..BINS).max_by(|&a, &b| score(a).total_cmp(&score(b)))?;
    let weight = total(best, |b| b.weight);
    if pixels.is_empty() || weight / (pixels.len() as f32) < 0.004 {
        return None;
    }
    let v = total(best, |b| b.vivid);
    Some((
        total(best, |b| b.rgb.0) / v,
        total(best, |b| b.rgb.1) / v,
        total(best, |b| b.rgb.2) / v,
    ))
}

fn to_hsl((r, g, b): (f32, f32, f32)) -> (f32, f32, f32) {
    let max = r.max(g).max(b);
    let min = r.min(g).min(b);
    let l = (max + min) / 2.0;
    let d = max - min;
    if d < 1e-6 {
        return (0.0, 0.0, l);
    }
    let s = d / (1.0 - (2.0 * l - 1.0).abs());
    let h = if max == r {
        ((g - b) / d).rem_euclid(6.0)
    } else if max == g {
        (b - r) / d + 2.0
    } else {
        (r - g) / d + 4.0
    } / 6.0;
    (h, s.min(1.0), l)
}

fn hsl(h: f32, s: f32, l: f32) -> (f32, f32, f32) {
    let c = (1.0 - (2.0 * l - 1.0).abs()) * s;
    let hp = h * 6.0;
    let x = c * (1.0 - (hp.rem_euclid(2.0) - 1.0).abs());
    let (r, g, b) = match hp as u32 {
        0 => (c, x, 0.0),
        1 => (x, c, 0.0),
        2 => (0.0, c, x),
        3 => (0.0, x, c),
        4 => (x, 0.0, c),
        _ => (c, 0.0, x),
    };
    let m = l - c / 2.0;
    (r + m, g + m, b + m)
}

fn darken((r, g, b): (f32, f32, f32), k: f32) -> (f32, f32, f32) {
    (r * k, g * k, b * k)
}

/// Luminância relativa (WCAG).
fn luminance((r, g, b): (f32, f32, f32)) -> f32 {
    let lin = |c: f32| {
        if c <= 0.03928 {
            c / 12.92
        } else {
            ((c + 0.055) / 1.055).powf(2.4)
        }
    };
    0.2126 * lin(r) + 0.7152 * lin(g) + 0.0722 * lin(b)
}

/// Razão de contraste WCAG entre duas cores (1..21).
pub fn contrast(a: (f32, f32, f32), b: (f32, f32, f32)) -> f32 {
    let (la, lb) = (luminance(a), luminance(b));
    (la.max(lb) + 0.05) / (la.min(lb) + 0.05)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rgb(c: Color) -> (f32, f32, f32) {
        (c.r, c.g, c.b)
    }

    #[test]
    fn papel_de_parede_da_a_paleta_inteira_e_legivel() {
        let rgb = |c: Color| (c.r, c.g, c.b);
        let walls = [
            Some((20, 90, 200)),
            Some((230, 200, 40)),
            Some((40, 160, 80)),
            Some((210, 40, 60)),
            Some((128, 128, 128)),
            None,
        ];
        for w in walls {
            let dark = Palette::from_wallpaper(w);
            let filled = w.map(|c| dark.with_island_fill(c));
            for p in [Some(dark), Some(dark.light()), filled]
                .into_iter()
                .flatten()
            {
                let bg = rgb(p.background);
                let over = |c: Color| contrast(rgb(c), bg);
                assert!(over(p.text) >= 4.5, "{w:?} texto");
                assert!(over(p.highlight.unwrap()) >= 4.4, "{w:?} destaque");
                assert!(over(p.roman.unwrap()) >= 4.4, "{w:?} romanizada");
                assert!(over(p.bar_low) >= 2.9, "{w:?} espectro");
                assert!(over(p.button) >= 3.0, "{w:?} botões");
                assert!(contrast(rgb(p.on_button), rgb(p.button)) >= 3.0, "{w:?}");
            }
            // Cinza de verdade, não o roxo da marca.
            if w.is_none_or(|c| c.0 == c.1) {
                let b = dark.bar_low;
                assert!((b.r - b.b).abs() < 0.01);
            }
        }
    }

    #[test]
    fn capa_neutra_fica_com_a_marca() {
        let gray: Vec<Rgb> = (0..=255u8).map(|v| (v, v, v)).collect();
        assert!(Palette::from_cover(&gray).is_none());
        assert!(Palette::from_cover(&[]).is_none());
    }

    #[test]
    fn matiz_da_cor_dominante() {
        // Muito vermelho, um pouco de azul, fundo preto.
        let mut px = vec![(200u8, 30u8, 40u8); 300];
        px.extend(vec![(30, 40, 200); 60]);
        px.extend(vec![(0, 0, 0); 400]);
        let p = Palette::from_cover(&px).unwrap();
        let (h, _, _) = to_hsl(rgb(p.bar_low));
        assert!(!(0.05..0.95).contains(&h), "matiz {h}");
    }

    #[test]
    fn contraste_garantido_em_todas_as_cores() {
        for i in 0..72 {
            for (s, l) in [(1.0, 0.5), (0.6, 0.3), (0.5, 0.8), (0.9, 0.15)] {
                let (r, g, b) = hsl(i as f32 / 72.0, s, l);
                let px = vec![((r * 255.0) as u8, (g * 255.0) as u8, (b * 255.0) as u8); 50];
                let Some(p) = Palette::from_cover(&px) else {
                    continue;
                };
                let bg = rgb(p.background);
                assert!(contrast(rgb(p.text), bg) >= 4.5, "texto em {i}/{s}/{l}");
                assert!(contrast(rgb(p.bar_low), bg) >= 3.0, "barra em {i}/{s}/{l}");
                assert!(
                    contrast(rgb(p.bar_high), bg) >= 3.0,
                    "barra alta em {i}/{s}/{l}"
                );
            }
        }
    }

    #[test]
    fn hsl_ida_e_volta() {
        for &(r, g, b) in &[
            (0.8, 0.2, 0.1),
            (0.1, 0.7, 0.3),
            (0.2, 0.3, 0.9),
            (0.5, 0.5, 0.5),
        ] {
            let (h, s, l) = to_hsl((r, g, b));
            let (r2, g2, b2) = hsl(h, s, l);
            assert!((r - r2).abs() + (g - g2).abs() + (b - b2).abs() < 0.01);
        }
    }

    #[test]
    fn transicao_chega_ao_destino() {
        let a = Palette::brand();
        let b = Palette::high_contrast((0, 0, 0), (255, 255, 255), (0, 255, 255));
        assert_eq!(a.mix(&b, 1.0).distance(&b), 0.0);
        assert!(a.mix(&b, 0.5).distance(&b) > 0.1);
        assert_eq!(a.opaque().background.a, 1.0);
    }
}
