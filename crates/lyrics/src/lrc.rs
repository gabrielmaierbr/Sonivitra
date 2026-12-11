//! Letras: texto por linha, com ou sem o tempo de cada linha (formato LRC).

/// Uma linha da letra. `time_ms` ausente = letra sem sincronia.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Line {
    pub time_ms: Option<i64>,
    pub text: String,
    /// Romanização (japonês, chinês, coreano), quando dá para fazer.
    pub roman: Option<String>,
    /// Início de cada palavra (ou sílaba), em ordem. Vazio se não há tempos
    /// por palavra.
    pub words: Vec<Word>,
    /// Quando a linha termina de ser cantada, se a letra disser.
    pub end_ms: Option<i64>,
}

/// Uma palavra com tempo: começa no byte `start` de [`Line::text`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Word {
    pub time_ms: i64,
    /// Fim da sílaba, quando a letra diz: nota longa se estica até aqui, e
    /// depois dele (pausa) o destaque espera a próxima.
    pub end_ms: Option<i64>,
    pub start: usize,
}

/// Quanto de uma linha já foi cantado.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Sung {
    /// Bytes de [`Line::text`] já cantados por inteiro.
    pub done: usize,
    /// Palavra sendo cantada (bytes), e quanto dela já foi (0 a 1).
    pub word: (usize, usize),
    pub frac: f32,
}

/// Precisão do tempo que o provedor entregou.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Sync {
    /// Sem tempos: só o texto.
    #[default]
    None,
    /// Um tempo por linha.
    Line,
    /// Tempos por palavra (LRC estendido).
    Word,
}

#[derive(Debug, Clone, PartialEq, Default)]
pub struct Lyrics {
    pub lines: Vec<Line>,
    pub sync: Sync,
    /// Faixa instrumental (o provedor confirmou que não há letra).
    pub instrumental: bool,
    /// Nome do provedor, para a atribuição.
    pub provider: &'static str,
    /// Crédito a quem enviou a letra, quando o provedor exige.
    pub credit: Option<crate::Credit>,
    /// Geração da romanização usada (`romanize::generation`).
    pub roman_gen: u64,
}

impl Lyrics {
    /// Romaniza as linhas com as línguas ligadas agora.
    pub fn romanize(&mut self) {
        self.roman_gen = crate::romanize::generation();
        crate::romanize::fill(&mut self.lines);
    }

    /// A romanização foi feita com outras línguas ligadas.
    pub fn roman_stale(&self) -> bool {
        self.roman_gen != crate::romanize::generation()
    }

    /// Linha cantada agora (a última cujo tempo já passou).
    pub fn current(&self, position_ms: i64) -> Option<usize> {
        if self.sync == Sync::None {
            return None;
        }
        let i = self
            .lines
            .partition_point(|l| l.time_ms.is_some_and(|t| t <= position_ms));
        i.checked_sub(1)
    }

    /// Texto simples, uma linha por linha não vazia de `text`.
    pub fn plain(text: &str, provider: &'static str) -> Self {
        let mut lyrics = Self {
            lines: text
                .lines()
                .map(|l| Line {
                    text: l.trim().to_string(),
                    ..Default::default()
                })
                .collect(),
            provider,
            ..Default::default()
        };
        lyrics.romanize();
        lyrics
    }

    /// Lê LRC: `[mm:ss.xx]texto`, várias marcas por linha, `[offset:±ms]`.
    /// Outras etiquetas (`[ar:…]`, `[ti:…]`) e marcas por palavra (`<mm:ss.xx>`)
    /// são ignoradas. Devolve `None` se não houver nenhuma linha com tempo.
    pub fn parse_lrc(text: &str, provider: &'static str) -> Option<Self> {
        let mut offset = 0i64;
        let mut lines = Vec::new();
        for raw in text.lines() {
            let mut rest = raw.trim();
            let mut times = Vec::new();
            while let Some(stripped) = rest.strip_prefix('[') {
                let Some(end) = stripped.find(']') else { break };
                let tag = &stripped[..end];
                rest = &stripped[end + 1..];
                if let Some(t) = parse_time(tag) {
                    times.push(t);
                } else if let Some(v) = tag.strip_prefix("offset:") {
                    offset = v.trim().parse().unwrap_or(0);
                }
            }
            if times.is_empty() {
                continue;
            }
            let (text, words, end) = parse_words(rest);
            let (text, words) = finish_line(text, words);
            for t in times {
                lines.push(Line {
                    time_ms: Some(t),
                    text: text.clone(),
                    words: words.clone(),
                    end_ms: end,
                    ..Default::default()
                });
            }
        }
        if lines.is_empty() {
            return None;
        }
        // Offset positivo adianta a letra.
        for l in &mut lines {
            l.time_ms = l.time_ms.map(|t| (t - offset).max(0));
            l.end_ms = l.end_ms.map(|t| (t - offset).max(0));
            for w in &mut l.words {
                w.time_ms = (w.time_ms - offset).max(0);
            }
        }
        Some(Self::from_timed(lines, provider))
    }

    /// Letra com tempos por linha (e talvez por palavra): ordena, marca a
    /// precisão e romaniza. Sem tempos por palavra, a linha acende inteira:
    /// nada é estimado.
    pub(crate) fn from_timed(mut lines: Vec<Line>, provider: &'static str) -> Self {
        lines.sort_by_key(|l| l.time_ms);
        let sync = if lines.iter().any(|l| !l.words.is_empty()) {
            Sync::Word
        } else {
            Sync::Line
        };
        let mut lyrics = Self {
            lines,
            sync,
            provider,
            ..Default::default()
        };
        lyrics.romanize();
        lyrics
    }
}

impl Lyrics {
    /// Quanto da linha `i` já foi cantado na posição `pos_ms`, pelos tempos
    /// por palavra (reais ou estimados). `None` se a linha não tem tempos.
    pub fn sung(&self, i: usize, pos_ms: i64) -> Option<Sung> {
        let line = self.lines.get(i)?;
        let first = line.words.first()?;
        let end = line
            .end_ms
            .or_else(|| self.lines.get(i + 1).and_then(|n| n.time_ms))
            .unwrap_or(line.words.last()?.time_ms + 1000);
        if pos_ms < first.time_ms {
            let word = (first.start, word_end(line, 0));
            return Some(Sung {
                done: first.start,
                word,
                frac: 0.0,
            });
        }
        let k = line.words.iter().rposition(|w| w.time_ms <= pos_ms)?;
        let w = line.words[k];
        let t1 = w
            .end_ms
            .unwrap_or_else(|| line.words.get(k + 1).map_or(end, |n| n.time_ms))
            .max(w.time_ms + 1);
        let frac = ((pos_ms - w.time_ms) as f32 / (t1 - w.time_ms) as f32).clamp(0.0, 1.0);
        Some(Sung {
            done: w.start,
            word: (w.start, word_end(line, k)),
            frac,
        })
    }
}

impl Lyrics {
    /// Quanto o momento `pos_ms` está num trecho sem canto (introdução,
    /// linha vazia, solo depois de uma linha): 0 = cantando, 1 = intervalo.
    /// Sobe e desce aos poucos e volta a 0 um pouco antes da próxima linha,
    /// para dar tempo de ler.
    pub fn gap(&self, pos_ms: i64) -> f32 {
        const IN: f32 = 400.0;
        const OUT: f32 = 600.0;
        let Some((a, b)) = self.gap_span(pos_ms) else {
            return 0.0;
        };
        let up = ((pos_ms - a) as f32 / IN).min(1.0);
        let down = ((b - pos_ms) as f32 / OUT).min(1.0);
        let k = up.min(down);
        k * k * (3.0 - 2.0 * k)
    }

    /// Quanto do trecho sem canto atual já passou (0..1), se houver um com
    /// fim conhecido.
    pub fn gap_progress(&self, pos_ms: i64) -> Option<f32> {
        let (a, b) = self.gap_span(pos_ms)?;
        (b < i64::MAX / 8).then(|| ((pos_ms - a) as f32 / (b - a) as f32).clamp(0.0, 1.0))
    }

    /// Começo e fim do trecho sem canto que contém `pos_ms`.
    fn gap_span(&self, pos_ms: i64) -> Option<(i64, i64)> {
        if self.sync == Sync::None {
            return None;
        }
        const MIN: i64 = 3_000;
        const EARLY: i64 = 700;
        let interval = match self.current(pos_ms) {
            None => {
                let first = self.lines.iter().find_map(|l| l.time_ms);
                first.map(|f| (0, f))
            }
            Some(i) => {
                let line = &self.lines[i];
                let next = self.lines[i + 1..].iter().find_map(|l| l.time_ms);
                let start = line.time_ms.unwrap_or(0);
                match next {
                    _ if line.text.trim().is_empty() => next.map(|n| (start, n)),
                    Some(n) => {
                        // Depois do fim cantado, se a letra disser quando é.
                        let end = line.end_ms.unwrap_or(n);
                        (n - end >= MIN + 600).then_some((end + 600, n))
                    }
                    None => line.end_ms.map(|e| (e + 1_500, i64::MAX / 4)),
                }
            }
        };
        let (a, b) = interval?;
        let b = b - EARLY;
        (b - a >= MIN && pos_ms >= a && pos_ms < b).then_some((a, b))
    }
}

/// Fim (em bytes) da palavra `k`, sem o espaço que a separa da próxima.
fn word_end(line: &Line, k: usize) -> usize {
    let end = line.words.get(k + 1).map_or(line.text.len(), |n| n.start);
    let start = line.words[k].start.min(end);
    start + line.text[start..end].trim_end().len()
}

/// Texto de uma linha LRC estendida (`<mm:ss.xx>palavra <mm:ss.xx>outra`) e
/// o tempo de cada palavra. Uma marca no fim, sem texto depois, é o fim da
/// linha.
fn parse_words(s: &str) -> (String, Vec<Word>, Option<i64>) {
    let mut text = String::with_capacity(s.len());
    let mut words = Vec::new();
    let mut end = None;
    let mut rest = s;
    while let Some(a) = rest.find('<') {
        match rest[a..].find('>') {
            Some(b) if parse_time(&rest[a + 1..a + b]).is_some() => {
                text.push_str(&rest[..a]);
                let t = parse_time(&rest[a + 1..a + b]).unwrap_or(0);
                rest = &rest[a + b + 1..];
                if rest.trim().is_empty() && !words.is_empty() {
                    end = Some(t);
                } else {
                    words.push(Word {
                        time_ms: t,
                        end_ms: None,
                        start: text.len(),
                    });
                }
            }
            _ => {
                text.push_str(&rest[..=a]);
                rest = &rest[a + 1..];
            }
        }
    }
    text.push_str(rest);
    (text, words, end)
}

/// Tira os espaços das pontas (e os repetidos não importam), acertando os
/// inícios das palavras.
pub(crate) fn finish_line(text: String, words: Vec<Word>) -> (String, Vec<Word>) {
    let lead = text.len() - text.trim_start().len();
    let trimmed = text.trim().to_string();
    let mut words: Vec<Word> = words
        .into_iter()
        .map(|w| {
            let mut start = w.start.saturating_sub(lead).min(trimmed.len());
            // A marca pode vir antes do espaço: começa na palavra.
            while trimmed[start..].starts_with(' ') {
                start += 1;
            }
            Word { start, ..w }
        })
        .filter(|w| w.start < trimmed.len())
        .collect();
    words.dedup_by_key(|w| w.start);
    (trimmed, words)
}

/// `[[h:]m:]s[.fff][s]` (tempos do TTML) → milissegundos.
pub(crate) fn parse_clock(s: &str) -> Option<i64> {
    let s = s.trim().trim_end_matches('s');
    let mut total = 0.0f64;
    for part in s.split(':') {
        total = total * 60.0 + part.parse::<f64>().ok()?;
    }
    (total >= 0.0).then(|| (total * 1000.0).round() as i64)
}

/// `mm:ss`, `mm:ss.x`, `mm:ss.xx` ou `mm:ss.xxx` → milissegundos.
fn parse_time(tag: &str) -> Option<i64> {
    let (m, s) = tag.split_once(':')?;
    let m: i64 = m.trim().parse().ok()?;
    let (sec, frac) = match s.split_once(['.', ':']) {
        Some((a, b)) => (a, b),
        None => (s, ""),
    };
    let sec: i64 = sec.trim().parse().ok()?;
    if !(0..60).contains(&sec) || !frac.chars().all(|c| c.is_ascii_digit()) {
        return None;
    }
    let ms = match frac.len() {
        0 => 0,
        1 => frac.parse::<i64>().ok()? * 100,
        2 => frac.parse::<i64>().ok()? * 10,
        _ => frac[..3].parse::<i64>().ok()?,
    };
    Some(m * 60_000 + sec * 1000 + ms)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn progresso_do_trecho_sem_canto() {
        // Linha vazia de 10 s a 20 s: o trecho vai até 700 ms antes da próxima.
        let l = Lyrics::parse_lrc("[00:05.00]Um\n[00:10.00]\n[00:20.00]Dois\n", "teste").unwrap();
        assert_eq!(l.gap_progress(8_000), None);
        assert_eq!(l.gap_progress(10_000), Some(0.0));
        let meio = l.gap_progress(14_650).unwrap();
        assert!((meio - 0.5).abs() < 0.01, "{meio}");
        assert_eq!(l.gap_progress(19_500), None);
    }

    #[test]
    fn le_lrc() {
        let l = Lyrics::parse_lrc(
            "[ar:Alguém]\n[00:01.50]Primeira\n[00:10.00][01:00.00]Refrão\n[00:05.123]<00:05.20>Pa<00:05.50>lavra\n[00:20.00]\n",
            "teste",
        )
        .unwrap();
        let t: Vec<_> = l
            .lines
            .iter()
            .map(|l| (l.time_ms.unwrap(), l.text.as_str()))
            .collect();
        assert_eq!(
            t,
            [
                (1500, "Primeira"),
                (5123, "Palavra"),
                (10000, "Refrão"),
                (20000, ""),
                (60000, "Refrão")
            ]
        );
        assert_eq!(l.current(0), None);
        assert_eq!(l.current(1500), Some(0));
        assert_eq!(l.current(9999), Some(1));
        assert_eq!(l.current(99_000), Some(4));
    }

    #[test]
    fn offset_e_sem_tempo() {
        let l = Lyrics::parse_lrc("[offset:+500]\n[00:02.00]A", "t").unwrap();
        assert_eq!(l.lines[0].time_ms, Some(1500));
        assert!(Lyrics::parse_lrc("só texto\nsem tempo", "t").is_none());
        assert_eq!(Lyrics::plain("a\nb", "t").current(5000), None);
    }

    #[test]
    fn palavras_reais() {
        let l = Lyrics::parse_lrc(
            "[00:10.00]<00:10.00>Hello <00:10.50>dark <00:11.00>world<00:12.00>\n[00:13.00]Next",
            "t",
        )
        .unwrap();
        assert_eq!(l.sync, Sync::Word);
        let line = &l.lines[0];
        assert_eq!(line.text, "Hello dark world");
        assert_eq!(
            line.words.iter().map(|w| w.start).collect::<Vec<_>>(),
            vec![0, 6, 11]
        );
        assert_eq!(line.end_ms, Some(12_000));
        let s = l.sung(0, 10_750).unwrap();
        assert_eq!(s.word, (6, 10));
        assert!((s.frac - 0.5).abs() < 0.01);
        let s = l.sung(0, 12_500).unwrap();
        assert_eq!(s.word, (11, 16));
        assert_eq!(s.frac, 1.0);
    }

    #[test]
    fn intervalos_sem_canto() {
        let l = Lyrics::parse_lrc(
            "[00:08.00]Primeira linha\n[00:11.00]\n[00:20.00]Volta\n[00:22.00]Fim",
            "t",
        )
        .unwrap();
        // Introdução de 8 s: intervalo no meio, cantando na linha.
        assert_eq!(l.gap(4_000), 1.0);
        assert_eq!(l.gap(8_500), 0.0);
        // Linha vazia de 11 a 20 s: some, e volta antes da linha seguinte.
        assert_eq!(l.gap(15_000), 1.0);
        assert_eq!(l.gap(19_500), 0.0);
        // Linhas seguidas: nunca.
        assert_eq!(l.gap(20_500), 0.0);
    }
}
