//! Espectro de áudio: FFT, bandas logarítmicas, suavização e picos.
//!
//! Uso típico: a thread de captura chama [`Analyzer::push`] com as amostras
//! intercaladas e a thread de desenho chama [`Analyzer::update`] uma vez por
//! quadro, lendo [`Analyzer::levels`] e [`Analyzer::peaks`] (valores de 0 a 1).
//!
//! Todos os buffers são alocados em [`Analyzer::new`]; `push` e `update` não
//! alocam memória.

use std::sync::Arc;

use rustfft::num_complex::Complex32;
use rustfft::{Fft, FftPlanner};

/// Parâmetros do analisador. Os valores padrão servem para um widget de música.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Config {
    /// Número de barras.
    pub bands: usize,
    /// Tamanho da FFT (potência de 2). 2048 a 48 kHz ≈ 23 Hz por posição.
    pub fft_size: usize,
    /// Faixa de frequências mostrada.
    pub min_hz: f32,
    pub max_hz: f32,
    /// Nível (dBFS) que corresponde à barra vazia e à barra cheia.
    pub floor_db: f32,
    pub ceiling_db: f32,
    /// Tempo para a barra subir até o alvo (segundos, aproximado).
    pub attack: f32,
    /// Velocidade de queda da barra, em fração da altura por segundo.
    pub fall_per_second: f32,
    /// Quanto tempo o pico fica parado antes de cair (segundos).
    pub peak_hold: f32,
    /// Velocidade de queda do pico, em fração da altura por segundo.
    pub peak_fall_per_second: f32,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            // O widget reagrupa para quantas barras quiser (até 128).
            bands: 128,
            fft_size: 2048,
            min_hz: 40.0,
            max_hz: 16_000.0,
            floor_db: -70.0,
            ceiling_db: -10.0,
            attack: 0.03,
            fall_per_second: 1.6,
            peak_hold: 0.5,
            peak_fall_per_second: 0.8,
        }
    }
}

/// Analisador de espectro com estado de suavização.
pub struct Analyzer {
    config: Config,
    fft: Arc<dyn Fft<f32>>,
    /// Janela de Hann pré-calculada.
    window: Vec<f32>,
    /// Últimas `fft_size` amostras mono, em anel.
    ring: Vec<f32>,
    ring_pos: usize,
    /// Amostras novas desde o último `update`.
    fresh: usize,
    buffer: Vec<Complex32>,
    scratch: Vec<Complex32>,
    /// Para cada banda, o intervalo de posições da FFT `[início, fim)`.
    band_bins: Vec<(usize, usize)>,
    targets: Vec<f32>,
    levels: Vec<f32>,
    peaks: Vec<f32>,
    peak_age: Vec<f32>,
    /// Ganho que leva uma senoide de amplitude 1 a 0 dBFS (janela + FFT).
    norm: f32,
}

impl Analyzer {
    pub fn new(sample_rate: u32, config: Config) -> Self {
        assert!(config.fft_size.is_power_of_two() && config.fft_size >= 64);
        assert!(config.bands > 0);
        let n = config.fft_size;
        let fft = FftPlanner::new().plan_fft_forward(n);
        let window: Vec<f32> = (0..n)
            .map(|i| 0.5 - 0.5 * (2.0 * std::f32::consts::PI * i as f32 / n as f32).cos())
            .collect();
        let window_sum: f32 = window.iter().sum();
        let scratch = vec![Complex32::default(); fft.get_inplace_scratch_len()];
        Self {
            band_bins: band_bins(sample_rate, &config),
            fft,
            window,
            ring: vec![0.0; n],
            ring_pos: 0,
            fresh: 0,
            buffer: vec![Complex32::default(); n],
            scratch,
            targets: vec![0.0; config.bands],
            levels: vec![0.0; config.bands],
            peaks: vec![0.0; config.bands],
            peak_age: vec![0.0; config.bands],
            norm: 2.0 / window_sum,
            config,
        }
    }

    pub fn config(&self) -> &Config {
        &self.config
    }

    /// Acrescenta amostras intercaladas (`channels` canais), misturadas em mono.
    pub fn push(&mut self, samples: &[f32], channels: usize) {
        let channels = channels.max(1);
        let scale = 1.0 / channels as f32;
        for frame in samples.chunks_exact(channels) {
            self.ring[self.ring_pos] = frame.iter().sum::<f32>() * scale;
            self.ring_pos = (self.ring_pos + 1) % self.ring.len();
        }
        self.fresh += samples.len() / channels;
    }

    /// Registra silêncio: as barras passam a cair até zero.
    pub fn push_silence(&mut self) {
        self.ring.fill(0.0);
        self.fresh = self.ring.len();
    }

    /// Avança a animação em `dt` segundos. Recalcula a FFT só se chegou áudio novo.
    pub fn update(&mut self, dt: f32) {
        if self.fresh > 0 {
            self.fresh = 0;
            self.analyze();
        }
        let c = self.config;
        let attack = if c.attack <= 0.0 {
            1.0
        } else {
            (dt / c.attack).min(1.0)
        };
        for i in 0..self.levels.len() {
            let target = self.targets[i];
            let level = &mut self.levels[i];
            if target > *level {
                *level += (target - *level) * attack;
            } else {
                *level = (*level - c.fall_per_second * dt).max(target);
            }

            if *level >= self.peaks[i] {
                self.peaks[i] = *level;
                self.peak_age[i] = 0.0;
            } else {
                self.peak_age[i] += dt;
                if self.peak_age[i] > c.peak_hold {
                    self.peaks[i] = (self.peaks[i] - c.peak_fall_per_second * dt).max(*level);
                }
            }
        }
    }

    /// Altura de cada barra, de 0 a 1.
    pub fn levels(&self) -> &[f32] {
        &self.levels
    }

    /// Posição do pico de cada barra, de 0 a 1.
    pub fn peaks(&self) -> &[f32] {
        &self.peaks
    }

    /// Todas as barras e picos já chegaram a zero (pode parar de desenhar).
    pub fn is_idle(&self) -> bool {
        self.levels
            .iter()
            .chain(self.peaks.iter())
            .all(|&v| v <= 0.0005)
    }

    fn analyze(&mut self) {
        let n = self.ring.len();
        for i in 0..n {
            let s = self.ring[(self.ring_pos + i) % n];
            self.buffer[i] = Complex32::new(s * self.window[i], 0.0);
        }
        self.fft
            .process_with_scratch(&mut self.buffer, &mut self.scratch);

        let c = self.config;
        let range = c.ceiling_db - c.floor_db;
        for (b, &(lo, hi)) in self.band_bins.iter().enumerate() {
            // A banda mostra a posição mais forte dentro dela.
            let peak = self.buffer[lo..hi]
                .iter()
                .map(|z| z.norm_sqr())
                .fold(0.0f32, f32::max);
            let amplitude = peak.sqrt() * self.norm;
            let db = 20.0 * amplitude.max(1e-9).log10();
            self.targets[b] = ((db - c.floor_db) / range).clamp(0.0, 1.0);
        }
    }
}

/// Divide `[min_hz, max_hz]` em bandas de largura logarítmica igual.
/// Cada banda tem pelo menos uma posição da FFT.
fn band_bins(sample_rate: u32, c: &Config) -> Vec<(usize, usize)> {
    let n = c.fft_size;
    let hz_per_bin = sample_rate as f32 / n as f32;
    let nyquist_bin = n / 2;
    let max_hz = c.max_hz.min(sample_rate as f32 / 2.0);
    let min_hz = c.min_hz.clamp(hz_per_bin, max_hz);
    let ratio = (max_hz / min_hz).powf(1.0 / c.bands as f32);
    let mut bins = Vec::with_capacity(c.bands);
    let mut prev_end = (min_hz / hz_per_bin).floor() as usize;
    for b in 0..c.bands {
        let hi_hz = min_hz * ratio.powi(b as i32 + 1);
        let start = prev_end.min(nyquist_bin - 1);
        let end = ((hi_hz / hz_per_bin).ceil() as usize).clamp(start + 1, nyquist_bin);
        bins.push((start, end));
        prev_end = end;
    }
    bins
}

#[cfg(test)]
mod tests {
    use super::*;

    const RATE: u32 = 48_000;

    fn sine(freq: f32, amplitude: f32, frames: usize) -> Vec<f32> {
        // Estéreo intercalado, os dois canais iguais.
        (0..frames)
            .flat_map(|i| {
                let v =
                    amplitude * (2.0 * std::f32::consts::PI * freq * i as f32 / RATE as f32).sin();
                [v, v]
            })
            .collect()
    }

    fn settled(analyzer: &mut Analyzer) {
        for _ in 0..30 {
            analyzer.update(1.0 / 60.0);
        }
    }

    fn band_of(analyzer: &Analyzer, hz: f32) -> usize {
        let bin = (hz / (RATE as f32 / analyzer.config.fft_size as f32)).round() as usize;
        analyzer
            .band_bins
            .iter()
            .position(|&(lo, hi)| bin >= lo && bin < hi)
            .expect("frequência fora das bandas")
    }

    #[test]
    fn bandas_cobrem_a_faixa_sem_buracos() {
        let a = Analyzer::new(RATE, Config::default());
        assert_eq!(a.band_bins.len(), 128);
        for w in a.band_bins.windows(2) {
            assert_eq!(w[0].1, w[1].0, "bandas devem ser contíguas");
        }
        assert!(a.band_bins.iter().all(|&(lo, hi)| hi > lo));
    }

    #[test]
    fn senoide_acende_a_banda_certa() {
        let mut a = Analyzer::new(RATE, Config::default());
        a.push(&sine(1000.0, 0.5, 4096), 2);
        settled(&mut a);
        let band = band_of(&a, 1000.0);
        let loudest = a
            .levels()
            .iter()
            .enumerate()
            .max_by(|x, y| x.1.total_cmp(y.1))
            .unwrap()
            .0;
        assert_eq!(loudest, band);
        // -6 dBFS fica perto do topo da escala (-70..-10 dB).
        assert!(a.levels()[band] > 0.9, "nível {}", a.levels()[band]);
        // Bandas longe da senoide ficam baixas.
        assert!(a.levels()[0] < 0.3);
    }

    #[test]
    fn silencio_faz_as_barras_cairem_suavemente() {
        let mut a = Analyzer::new(RATE, Config::default());
        a.push(&sine(500.0, 0.5, 4096), 2);
        settled(&mut a);
        let band = band_of(&a, 500.0);
        let before = a.levels()[band];

        a.push_silence();
        a.update(1.0 / 60.0);
        let one_frame = a.levels()[band];
        assert!(
            one_frame < before && one_frame > before - 0.05,
            "queda deve ser gradual"
        );

        for _ in 0..120 {
            a.update(1.0 / 60.0);
        }
        assert!(a.is_idle());
    }

    #[test]
    fn pico_segura_antes_de_cair() {
        let mut a = Analyzer::new(RATE, Config::default());
        a.push(&sine(2000.0, 0.5, 4096), 2);
        settled(&mut a);
        let band = band_of(&a, 2000.0);
        let peak = a.peaks()[band];
        a.push_silence();
        for _ in 0..12 {
            a.update(1.0 / 60.0); // 0,2 s: ainda dentro do tempo de espera
        }
        assert_eq!(a.peaks()[band], peak);
        assert!(a.levels()[band] < peak);
    }
}
