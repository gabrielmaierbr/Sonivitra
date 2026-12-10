//! Unison (unison.betterlyrics.org): banco comunitário de letras, gratuito,
//! sem conta nem chave. Muitas letras têm o tempo de cada palavra ou sílaba
//! (TTML). Quem mostra uma letra do Unison precisa dar o crédito ao Unison e
//! a quem a enviou, com links ([`Credit`]).

use serde::Deserialize;

use crate::lrc::{Line, Lyrics, Word, finish_line, parse_clock};
use crate::{Credit, Error, Query, http};

pub const NAME: &str = "Unison";
const HOST: &str = "unison.betterlyrics.org";

#[derive(Deserialize)]
struct Envelope {
    #[serde(default)]
    data: Option<Record>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Record {
    #[serde(default)]
    video_id: String,
    #[serde(default)]
    format: String,
    #[serde(default)]
    lyrics: String,
    #[serde(default)]
    hidden: bool,
    #[serde(default)]
    submitter: Option<Submitter>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Submitter {
    #[serde(default)]
    display_name: String,
    #[serde(default)]
    key_id: String,
}

/// O Unison procura por um só nome de artista: usa o primeiro creditado.
fn first_artist(artist: &str) -> &str {
    let mut end = artist.len();
    for sep in [",", " & ", ";", " feat", " ft.", " x ", " / "] {
        if let Some(i) = artist.to_lowercase().find(sep) {
            end = end.min(i);
        }
    }
    artist[..end].trim()
}

/// Letra da faixa pelo título e artista (e duração, que precisa bater com
/// ±2 s).
pub fn get(user_agent: &str, q: &Query) -> Result<Lyrics, Error> {
    let mut path = format!(
        "/lyrics?song={}&artist={}",
        http::encode(&q.title),
        http::encode(first_artist(&q.artist))
    );
    if q.duration_s > 0 {
        path.push_str(&format!("&duration={}", q.duration_s));
    }
    let r = http::get(user_agent, HOST, &path).map_err(|e| Error::Unavailable(e.to_string()))?;
    match r.status {
        200 => {}
        404 => return Err(Error::NotFound),
        429 => return Err(Error::RateLimited(r.retry_after.unwrap_or(60))),
        s => return Err(Error::Unavailable(format!("HTTP {s}"))),
    }
    let env: Envelope =
        serde_json::from_slice(&r.body).map_err(|e| Error::Unavailable(e.to_string()))?;
    let rec = env.data.ok_or(Error::NotFound)?;
    if rec.hidden || rec.lyrics.trim().is_empty() {
        return Err(Error::NotFound);
    }
    let mut lyrics = match rec.format.as_str() {
        "ttml" => parse_ttml(&rec.lyrics, NAME).ok_or(Error::NotFound)?,
        "lrc" => Lyrics::parse_lrc(&rec.lyrics, NAME).ok_or(Error::NotFound)?,
        _ => Lyrics::plain(&rec.lyrics, NAME),
    };
    let by = rec.submitter.unwrap_or(Submitter {
        display_name: String::new(),
        key_id: String::new(),
    });
    lyrics.credit = Some(Credit {
        by: by.display_name,
        song_url: format!("https://{HOST}/song/{}", rec.video_id),
        by_url: format!("https://{HOST}/curator/{}", by.key_id),
    });
    Ok(lyrics)
}

/// Lê o TTML usado pelo Unison: um `<p begin end>` por linha e, na sincronia
/// por palavra, um `<span begin>` por palavra ou sílaba. Vocais de fundo,
/// traduções e transliterações embutidas ficam de fora.
pub fn parse_ttml(doc: &str, provider: &'static str) -> Option<Lyrics> {
    let body = &doc[doc.find("<body")?..];
    let mut lines = Vec::new();
    let mut rest = body;
    while let Some(i) = find_tag(rest, "p") {
        let open_end = i + rest[i..].find('>')?;
        let attrs = &rest[i + 2..open_end];
        let close = open_end + rest[open_end..].find("</p>")?;
        let inner = &rest[open_end + 1..close];
        rest = &rest[close + 4..];
        let Some(begin) = attr(attrs, "begin").and_then(parse_clock) else {
            continue;
        };
        let end = attr(attrs, "end").and_then(parse_clock);
        let (text, words) = spans(inner);
        let (text, words) = finish_line(text, words);
        if text.is_empty() {
            continue;
        }
        lines.push(Line {
            time_ms: Some(begin),
            text,
            words,
            end_ms: end,
            ..Default::default()
        });
    }
    if lines.is_empty() {
        return None;
    }
    Some(Lyrics::from_timed(lines, provider))
}

/// Posição de `<tag ` ou `<tag>` em `s`.
fn find_tag(s: &str, tag: &str) -> Option<usize> {
    let pat = format!("<{tag}");
    let mut from = 0;
    while let Some(i) = s[from..].find(&pat) {
        let at = from + i;
        match s[at + pat.len()..].chars().next() {
            Some(' ' | '>' | '\n' | '\t' | '/') => return Some(at),
            _ => from = at + pat.len(),
        }
    }
    None
}

fn attr<'a>(attrs: &'a str, name: &str) -> Option<&'a str> {
    let mut from = 0;
    while let Some(i) = attrs[from..].find(name) {
        let at = from + i;
        let before_ok = at == 0 || attrs.as_bytes()[at - 1].is_ascii_whitespace();
        let rest = &attrs[at + name.len()..];
        if before_ok && let Some(v) = rest.strip_prefix("=\"") {
            return v.find('"').map(|e| &v[..e]);
        }
        from = at + name.len();
    }
    None
}

/// Início e fim (se houver) de um `<span>`, em ms.
type Timing = (i64, Option<i64>);

/// Texto de um `<p>` e o início (tempo, byte) de cada `<span>` com tempo.
fn spans(inner: &str) -> (String, Vec<Word>) {
    let mut text = String::new();
    let mut words = Vec::new();
    // Pilha de spans abertos: (início e fim ainda não usados, conteúdo
    // ignorado).
    let mut stack: Vec<(Option<Timing>, bool)> = Vec::new();
    let mut rest = inner;
    while !rest.is_empty() {
        if let Some(stripped) = rest.strip_prefix('<') {
            let Some(e) = stripped.find('>') else { break };
            let tag = &stripped[..e];
            rest = &stripped[e + 1..];
            if tag.starts_with("/span") {
                stack.pop();
            } else if let Some(attrs) = tag.strip_prefix("span") {
                let skip = stack.last().is_some_and(|s| s.1)
                    || attr(attrs, "ttm:role").is_some_and(|r| {
                        matches!(
                            r,
                            "x-bg" | "x-translation" | "x-roman" | "x-transliteration"
                        )
                    });
                let time = attr(attrs, "begin")
                    .and_then(parse_clock)
                    .map(|b| (b, attr(attrs, "end").and_then(parse_clock)));
                if !tag.ends_with('/') {
                    stack.push((time, skip));
                }
            } else if tag.starts_with("br") {
                text.push(' ');
            }
            continue;
        }
        let end = rest.find('<').unwrap_or(rest.len());
        let chunk = decode(&rest[..end]);
        rest = &rest[end..];
        if stack.last().is_some_and(|s| s.1) {
            continue;
        }
        if !chunk.trim().is_empty()
            && let Some(top) = stack.last_mut()
            && let Some((t, end)) = top.0.take()
        {
            let lead = chunk.len() - chunk.trim_start().len();
            words.push(Word {
                time_ms: t,
                end_ms: end,
                start: text.len() + lead,
            });
        }
        // Quebras de linha do XML viram espaço.
        let chunk = chunk.replace(['\n', '\r', '\t'], " ");
        text.push_str(&chunk);
    }
    (text, words)
}

fn decode(s: &str) -> String {
    if !s.contains('&') {
        return s.to_string();
    }
    s.replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&quot;", "\"")
        .replace("&apos;", "'")
        .replace("&#39;", "'")
        .replace("&amp;", "&")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Sync;

    #[test]
    fn ttml_por_palavra() {
        let doc = r#"<tt><head><metadata/></head><body dur="1:00.000"><div>
<p begin="0:10.000" end="0:12.000"><span begin="0:10.000" end="0:10.500">Step</span> <span begin="0:10.500" end="0:11.000">out</span> <span begin="0:11.000" end="0:12.000">now</span><span ttm:role="x-bg"><span begin="0:11.5">(ooh)</span></span></p>
<p begin="0:14.000" end="0:15.500"><span begin="0:14.000">No</span><span begin="0:14.400">thing</span> <span begin="0:15.000">&amp; more</span></p>
</div></body></tt>"#;
        let l = parse_ttml(doc, NAME).unwrap();
        assert_eq!(l.sync, Sync::Word);
        assert_eq!(l.lines[0].text, "Step out now");
        assert_eq!(
            l.lines[0]
                .words
                .iter()
                .map(|w| (w.time_ms, w.start))
                .collect::<Vec<_>>(),
            vec![(10_000, 0), (10_500, 5), (11_000, 9)]
        );
        assert_eq!(l.lines[0].end_ms, Some(12_000));
        assert_eq!(l.lines[1].text, "Nothing & more");
        assert_eq!(l.lines[1].words.len(), 3);
        assert_eq!(l.lines[1].words[1].start, 2);
    }

    #[test]
    fn ttml_por_linha() {
        let doc = r#"<tt><body><div><p begin="00:01.000" end="00:03.000">Hello world</p><p begin="1:02:03.5">Late</p></div></body></tt>"#;
        let l = parse_ttml(doc, NAME).unwrap();
        assert_eq!(l.sync, Sync::Line);
        assert_eq!(l.lines[1].time_ms, Some(3_723_500));
        assert!(l.lines[0].words.is_empty());
    }

    #[test]
    fn primeiro_artista() {
        assert_eq!(first_artist("Justice, Connan Mockasin"), "Justice");
        assert_eq!(first_artist("Simon & Garfunkel"), "Simon");
        assert_eq!(first_artist("Adele"), "Adele");
    }
}
