//! Better Lyrics (api.betterlyrics.org): letras com o tempo de cada sílaba
//! (TTML), gratuitas e sem conta. Músicas que ainda não estão no cache do
//! serviço pedem uma chave que ele não distribui: nesse caso a resposta é
//! "não encontrada" e as outras fontes entram. O serviço pede um link para
//! o Better Lyrics, que fica na página Sobre.

use serde::Deserialize;

use crate::lrc::{Line, Word, finish_line};
use crate::{Error, Lyrics, Query, http, unison};

pub const NAME: &str = "Better Lyrics";
const HOST: &str = "api.betterlyrics.org";

#[derive(Deserialize)]
struct Reply {
    #[serde(default)]
    ttml: String,
}

/// Resposta do provedor QQ: QRC (tempo por palavra) ou LRC.
#[derive(Deserialize)]
struct QqReply {
    #[serde(default)]
    lyrics: String,
}

/// Esperas antes de perguntar de novo por uma música fora do cache.
const RETRY_AFTER_MS: [u64; 2] = [2_500, 5_000];

fn fetch(user_agent: &str, path: &str) -> Result<http::Response, Error> {
    http::get(user_agent, HOST, path).map_err(|e| Error::Unavailable(e.to_string()))
}

/// Letra pelo título, artista, álbum e duração, como o player informa (o
/// cache do serviço usa esses valores).
pub fn get(user_agent: &str, q: &Query) -> Result<Lyrics, Error> {
    let path = params(q);
    // 401: fora do cache (pediria chave). Players com chave (o próprio
    // Better Lyrics, por exemplo) põem a música no cache logo que ela começa,
    // às vezes um instante depois da nossa consulta: pergunta de novo antes
    // de desistir.
    let mut r = fetch(user_agent, &format!("/getLyrics{path}"))?;
    for wait in RETRY_AFTER_MS {
        if r.status != 401 {
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(wait));
        r = fetch(user_agent, &format!("/getLyrics{path}"))?;
    }
    match r.status {
        200 => {}
        401 | 404 => return fallback(user_agent, q),
        429 => return Err(Error::RateLimited(r.retry_after.unwrap_or(60))),
        s => return Err(Error::Unavailable(format!("HTTP {s}"))),
    }
    let reply: Reply =
        serde_json::from_slice(&r.body).map_err(|e| Error::Unavailable(e.to_string()))?;
    if reply.ttml.trim().is_empty() {
        return Err(Error::NotFound);
    }
    unison::parse_ttml(&reply.ttml, NAME).ok_or(Error::NotFound)
}

/// `?s=...&a=...&al=...&d=...`
fn params(q: &Query) -> String {
    let mut path = format!(
        "?s={}&a={}",
        http::encode(&q.title),
        http::encode(&q.artist)
    );
    if !q.album.is_empty() {
        path.push_str(&format!("&al={}", http::encode(&q.album)));
    }
    if q.duration_s > 0 {
        path.push_str(&format!("&d={}", q.duration_s));
    }
    path
}

/// Fora do cache: o título sem complementos ("- Ao Vivo", "(Live)"...) e o
/// cache do provedor QQ do mesmo serviço, com os dois títulos.
fn fallback(user_agent: &str, q: &Query) -> Result<Lyrics, Error> {
    let bare = crate::bare_title(&q.title).map(|t| Query {
        title: t,
        ..q.clone()
    });
    if let Some(b) = &bare {
        let r = fetch(user_agent, &format!("/getLyrics{}", params(b)))?;
        if r.status == 200
            && let Ok(reply) = serde_json::from_slice::<Reply>(&r.body)
            && let Some(l) = unison::parse_ttml(&reply.ttml, NAME)
        {
            return Ok(l);
        }
    }
    match (qq(user_agent, &params(q), q), &bare) {
        (Err(Error::NotFound), Some(b)) => qq(user_agent, &params(b), b),
        (other, _) => other,
    }
}

/// Letra pelo provedor QQ do Better Lyrics (também só o que está no cache dele), conferindo se é a
/// música pedida.
fn qq(user_agent: &str, path: &str, q: &Query) -> Result<Lyrics, Error> {
    let r = fetch(user_agent, &format!("/qq/getLyrics{path}"))?;
    match r.status {
        200 => {}
        401 | 404 => return Err(Error::NotFound),
        429 => return Err(Error::RateLimited(r.retry_after.unwrap_or(60))),
        s => return Err(Error::Unavailable(format!("HTTP {s}"))),
    }
    let reply: QqReply =
        serde_json::from_slice(&r.body).map_err(|e| Error::Unavailable(e.to_string()))?;
    let lyrics = if reply.lyrics.contains("<QrcInfos") {
        parse_qrc(&reply.lyrics, &q.title, &q.artist)
    } else {
        same_song(&reply.lyrics, &q.title)
            .then(|| Lyrics::parse_lrc(&reply.lyrics, NAME))
            .flatten()
    };
    lyrics.ok_or(Error::NotFound)
}

/// O cabeçalho `[ti:...]` bate com o título pedido (sem acentos de caixa,
/// pontuação ou espaços)? Sem cabeçalho, confia na busca do serviço.
fn same_song(text: &str, title: &str) -> bool {
    let Some(i) = text.find("[ti:") else {
        return true;
    };
    let ti = &text[i + 4..];
    let ti = &ti[..ti.find(']').unwrap_or(ti.len())];
    let norm = |s: &str| -> String {
        s.chars()
            .filter(|c| c.is_alphanumeric())
            .flat_map(char::to_lowercase)
            .collect()
    };
    let (a, b) = (norm(ti), norm(title));
    !a.is_empty() && !b.is_empty() && (a.contains(&b) || b.contains(&a))
}

/// QRC: `[início,duração]palavra(início,duração)palavra(início,duração)...`
/// dentro do atributo `LyricContent` de um XML.
fn parse_qrc(doc: &str, title: &str, artist: &str) -> Option<Lyrics> {
    let at = doc.find("LyricContent=\"")? + "LyricContent=\"".len();
    let content = xml_decode(&doc[at..at + doc[at..].find('"')?]);
    if !same_song(&content, title) {
        return None;
    }
    let artist = artist.to_lowercase();
    let mut lines = Vec::new();
    for raw in content.lines() {
        let raw = raw.trim();
        let Some(rest) = raw.strip_prefix('[') else {
            continue;
        };
        let Some(close) = rest.find(']') else {
            continue;
        };
        let mut head = rest[..close].split(',');
        let (Some(Ok(begin)), Some(Ok(dur))) = (
            head.next().map(|v| v.trim().parse::<i64>()),
            head.next().map(|v| v.trim().parse::<i64>()),
        ) else {
            continue; // [ti:], [ar:] e afins
        };
        let (text, words) = qrc_words(&rest[close + 1..]);
        let (text, words) = finish_line(text, words);
        let lower = text.to_lowercase();
        // Créditos no começo ("Título - Artista", "Written by...").
        let credit = lines.len() < 3
            && ((!artist.is_empty() && lower.contains(&artist) && lower.contains(" - "))
                || lower.contains("written by")
                || lower.contains("composed by")
                || lower.contains("lyrics by")
                || text.contains('：'));
        if text.is_empty() || credit {
            continue;
        }
        lines.push(Line {
            time_ms: Some(begin),
            text,
            words,
            end_ms: Some(begin + dur),
            ..Default::default()
        });
    }
    (!lines.is_empty()).then(|| Lyrics::from_timed(lines, NAME))
}

/// Texto de uma linha QRC e o início de cada palavra.
fn qrc_words(mut rest: &str) -> (String, Vec<Word>) {
    let mut text = String::new();
    let mut words = Vec::new();
    while !rest.is_empty() {
        // Próximo `(início,duração)` de verdade (a letra pode ter parênteses).
        let mut found = None;
        let mut from = 0;
        while let Some(i) = rest[from..].find('(') {
            let open = from + i;
            if let Some(len) = rest[open..].find(')') {
                let inner = &rest[open + 1..open + len];
                let mut parts = inner.split(',');
                if let (Some(Ok(t)), Some(Ok(d)), None) = (
                    parts.next().map(|v| v.parse::<i64>()),
                    parts.next().map(|v| v.parse::<i64>()),
                    parts.next(),
                ) {
                    found = Some((open, open + len + 1, t, d));
                    break;
                }
            }
            from = open + 1;
        }
        let Some((open, after, t, d)) = found else {
            text.push_str(rest);
            break;
        };
        let token = &rest[..open];
        if !token.trim().is_empty() {
            words.push(Word {
                time_ms: t,
                end_ms: Some(t + d),
                start: text.len(),
            });
        }
        text.push_str(token);
        rest = &rest[after..];
    }
    (text, words)
}

fn xml_decode(s: &str) -> String {
    s.replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&quot;", "\"")
        .replace("&apos;", "'")
        .replace("&amp;", "&")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn qrc_com_creditos_e_palavras() {
        let doc = "<QrcInfos><Lyric_1 LyricContent=\"[ti:Tem Que Ser Você]\n[ar:Victor &amp; Leo]\n\
                   [0,7610]Tem(0,507) (507,507)Que(1014,507) (1521,507)Ser(2028,507) (2535,507)Você(3042,507) (3549,507)-(4056,507) (4563,507)Victor(5070,507) (5577,507)&amp;(6084,507) (6591,507)Leo(7098,507)\n\
                   [7610,7610]Written(7610,1087) (8697,1087)by(9784,1087)：(10871,1087)Victor(11958,1087)\n\
                   [15229,5606]Um (15229,215)dia (15444,390)seus (15834,431)p(16265,327)é(16592,263)s (16855,1815)\"/></QrcInfos>";
        let l = parse_qrc(doc, "Tem Que Ser Você", "Victor & Leo").expect("letra");
        assert_eq!(l.lines.len(), 1);
        let line = &l.lines[0];
        assert_eq!(line.text, "Um dia seus pés");
        assert_eq!(line.time_ms, Some(15229));
        let starts: Vec<usize> = line.words.iter().map(|w| w.start).collect();
        assert_eq!(starts, vec![0, 3, 7, 12, 13, 15]);
        assert_eq!(line.words[4].time_ms, 16592);
        assert!(parse_qrc(doc, "Outra Música", "Victor & Leo").is_none());
    }
}
