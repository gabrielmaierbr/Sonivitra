//! Modo de demonstração (`--demo`): uma faixa fictícia, com capa, letra e
//! espectro gerados aqui, no lugar da música que estiver tocando. Serve para
//! capturas de tela e apresentações sem mostrar obras de terceiros.

use std::time::Instant;

use sonivitra_lyrics::Lyrics;

/// Chave da fonte de demonstração (nenhum aplicativo real usa este nome).
pub const KEY: &str = "sonivitra-demo";

/// Tempo de cada linha da letra.
const LINE_MS: i64 = 3600;

/// Letra com tempo por palavra, montada a partir das linhas (separadas por
/// `|`). A faixa dura o tempo da letra mais uma pausa no fim.
pub fn lyrics(text: &str) -> (Lyrics, i64) {
    let mut lrc = String::new();
    let lines: Vec<&str> = text.split('|').map(str::trim).collect();
    for (i, line) in lines.iter().enumerate() {
        let start = 1500 + i as i64 * LINE_MS;
        let words: Vec<&str> = line.split_whitespace().collect();
        let step = (LINE_MS - 800) / words.len().max(1) as i64;
        lrc.push_str(&stamp('[', ']', start));
        for (k, w) in words.iter().enumerate() {
            lrc.push_str(&stamp('<', '>', start + k as i64 * step));
            lrc.push_str(w);
            lrc.push(' ');
        }
        lrc.push_str(&stamp('<', '>', start + words.len() as i64 * step));
        lrc.push('\n');
    }
    let duration = 1500 + lines.len() as i64 * LINE_MS + 2500;
    let lyrics = Lyrics::parse_lrc(&lrc, "Sonivitra").unwrap_or_default();
    (lyrics, duration)
}

fn stamp(open: char, close: char, ms: i64) -> String {
    format!(
        "{open}{:02}:{:02}.{:02}{close}",
        ms / 60_000,
        ms / 1000 % 60,
        ms % 1000 / 10
    )
}

/// O "aplicativo" da demonstração e das prévias: o próprio programa.
pub const APP_ICON: &[u8] = include_bytes!("../../assets/symbol.png");

/// Capa: um degradê violeta com um disco claro e um anel, codificada como BMP para
/// passar pelo mesmo decodificador das capas reais.
pub fn cover() -> Vec<u8> {
    const SIDE: usize = 256;
    let row = SIDE * 3;
    let size = 54 + row * SIDE;
    let mut b = Vec::with_capacity(size);
    b.extend_from_slice(b"BM");
    b.extend_from_slice(&(size as u32).to_le_bytes());
    b.extend_from_slice(&[0; 4]);
    b.extend_from_slice(&54u32.to_le_bytes());
    b.extend_from_slice(&40u32.to_le_bytes());
    b.extend_from_slice(&(SIDE as i32).to_le_bytes());
    b.extend_from_slice(&(SIDE as i32).to_le_bytes());
    b.extend_from_slice(&1u16.to_le_bytes());
    b.extend_from_slice(&24u16.to_le_bytes());
    b.extend_from_slice(&[0; 24]);
    let mix = |a: f32, b: f32, t: f32| a + (b - a) * t;
    // Linhas de baixo para cima, como o BMP guarda.
    for y in (0..SIDE).rev() {
        for x in 0..SIDE {
            let (fx, fy) = (x as f32 / SIDE as f32, y as f32 / SIDE as f32);
            let t = (fx + fy) / 2.0;
            // Violeta da marca para um rosa e um azul profundos.
            let mut r = mix(0.42, 0.95, t * t);
            let mut g = mix(0.25, 0.35, t);
            let mut bl = mix(0.98, 0.62, t);
            // Disco claro com borda suave, um pouco acima do centro.
            let d = ((fx - 0.42).powi(2) + (fy - 0.4).powi(2)).sqrt();
            let glow = (1.0 - (d - 0.2).max(0.0) / 0.08).clamp(0.0, 1.0);
            r = mix(r, 1.0, glow * 0.85);
            g = mix(g, 0.86, glow * 0.85);
            bl = mix(bl, 0.95, glow * 0.85);
            // Um segundo disco, menor e mais fraco, embaixo à direita.
            let d2 = ((fx - 0.74).powi(2) + (fy - 0.74).powi(2)).sqrt();
            let ring = (1.0 - ((d2 - 0.12).abs() / 0.012)).clamp(0.0, 1.0) * 0.5;
            r = mix(r, 1.0, ring);
            g = mix(g, 0.9, ring);
            bl = mix(bl, 1.0, ring);
            b.push((bl * 255.0) as u8);
            b.push((g * 255.0) as u8);
            b.push((r * 255.0) as u8);
        }
    }
    b
}

/// Espectro animado: graves com pulso de batida, médios ondulando e agudos
/// mais baixos, sem áudio de verdade.
pub struct Spectrum {
    start: Instant,
}

impl Spectrum {
    pub fn new() -> Self {
        Self {
            start: Instant::now(),
        }
    }

    /// Preenche as barras; com `at`, num instante fixo (demonstração
    /// parada no tempo).
    pub fn fill(&self, levels: &mut [f32], peaks: &mut [f32], dt: f32, at: Option<f32>) {
        let t = at.unwrap_or_else(|| self.start.elapsed().as_secs_f32());
        let n = levels.len().max(1) as f32;
        // Batida a 120 por minuto.
        let beat = (-(t % 0.5) * 7.0).exp();
        for (i, (l, p)) in levels.iter_mut().zip(peaks.iter_mut()).enumerate() {
            let x = i as f32 / n;
            let shape = 0.8 * (1.0 - x).powf(0.5) + 0.2;
            let wobble = 0.5
                + 0.25 * (t * 2.3 + x * 11.0).sin()
                + 0.15 * (t * 5.1 - x * 23.0).sin()
                + 0.1 * (t * 9.7 + x * 47.0).sin();
            let kick = beat * (1.0 - x * 3.0).max(0.0) * 0.45;
            let v = (shape * wobble + kick).clamp(0.0, 1.0);
            *l = v;
            *p = if v >= *p { v } else { (*p - dt * 0.6).max(v) };
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn letra_com_tempo_por_palavra() {
        let (l, duration) = lyrics("um dois três|quatro cinco");
        assert_eq!(l.lines.len(), 2);
        assert_eq!(l.sync, sonivitra_lyrics::Sync::Word);
        assert_eq!(l.lines[0].words.len(), 3);
        assert_eq!(l.lines[1].time_ms, Some(1500 + LINE_MS));
        assert!(duration > l.lines[1].time_ms.unwrap());
    }

    #[test]
    fn capa_bmp_completa() {
        let c = cover();
        assert_eq!(&c[..2], b"BM");
        assert_eq!(c.len(), 54 + 256 * 256 * 3);
    }

    #[test]
    fn espectro_entre_zero_e_um() {
        let s = Spectrum::new();
        let (mut l, mut p) = (vec![0.0; 128], vec![0.0; 128]);
        s.fill(&mut l, &mut p, 0.016, None);
        assert!(l.iter().all(|v| (0.0..=1.0).contains(v)));
        assert!(p.iter().zip(&l).all(|(p, l)| p >= l));
    }
}
