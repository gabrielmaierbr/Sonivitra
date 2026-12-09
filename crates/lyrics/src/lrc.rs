//! Letras: texto por linha, com ou sem o tempo de cada linha (formato LRC).

/// Uma linha da letra. `time_ms` ausente = letra sem sincronia.
#[derive(Debug, Clone, PartialEq)]
pub struct Line {
    pub time_ms: Option<i64>,
    pub text: String,
    /// Romanização (coreano, japonês em kana), quando dá para fazer.
    pub roman: Option<String>,
}

/// Precisão do tempo que o provedor entregou.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Sync {
    /// Sem tempos: só o texto.
    None,
    /// Um tempo por linha.
    Line,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Lyrics {
    pub lines: Vec<Line>,
    pub sync: Sync,
    /// Faixa instrumental (o provedor confirmou que não há letra).
    pub instrumental: bool,
    /// Nome do provedor, para a atribuição.
    pub provider: &'static str,
}

impl Lyrics {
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
                    time_ms: None,
                    roman: None,
                    text: l.trim().to_string(),
                })
                .collect(),
            sync: Sync::None,
            instrumental: false,
            provider,
        };
        crate::romanize::fill(&mut lyrics.lines);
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
            let text = strip_word_times(rest).trim().to_string();
            for t in times {
                lines.push(Line {
                    time_ms: Some(t),
                    text: text.clone(),
                    roman: None,
                });
            }
        }
        if lines.is_empty() {
            return None;
        }
        // Offset positivo adianta a letra.
        for l in &mut lines {
            l.time_ms = l.time_ms.map(|t| (t - offset).max(0));
        }
        lines.sort_by_key(|l| l.time_ms);
        crate::romanize::fill(&mut lines);
        Some(Self {
            lines,
            sync: Sync::Line,
            instrumental: false,
            provider,
        })
    }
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

fn strip_word_times(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let mut rest = s;
    while let Some(a) = rest.find('<') {
        match rest[a..].find('>') {
            Some(b) if parse_time(&rest[a + 1..a + b]).is_some() => {
                out.push_str(&rest[..a]);
                rest = &rest[a + b + 1..];
            }
            _ => {
                out.push_str(&rest[..=a]);
                rest = &rest[a + 1..];
            }
        }
    }
    out.push_str(rest);
    out
}

#[cfg(test)]
mod tests {
    use super::*;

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
}
