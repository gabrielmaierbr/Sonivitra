//! LRCLIB (<https://lrclib.net>): banco aberto e gratuito de letras, mantido
//! pela comunidade. Sem conta nem chave. Recebe título, artista, álbum e
//! duração da faixa; nunca áudio.

use serde::Deserialize;

use crate::http;
use crate::lrc::Lyrics;
use crate::{Error, Query};

pub const NAME: &str = "LRCLIB";
const HOST: &str = "lrclib.net";

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Record {
    #[serde(default)]
    instrumental: bool,
    #[serde(default)]
    duration: f64,
    plain_lyrics: Option<String>,
    synced_lyrics: Option<String>,
}

/// Busca exata: o LRCLIB só responde se a duração bater (±2 s).
pub fn get(user_agent: &str, q: &Query) -> Result<Lyrics, Error> {
    let mut path = format!(
        "/api/get?track_name={}&artist_name={}",
        http::encode(&q.title),
        http::encode(&q.artist)
    );
    if !q.album.is_empty() {
        path.push_str(&format!("&album_name={}", http::encode(&q.album)));
    }
    if q.duration_s > 0 {
        path.push_str(&format!("&duration={}", q.duration_s));
    }
    let r = http::get(user_agent, HOST, &path).map_err(|e| Error::Unavailable(e.to_string()))?;
    match r.status {
        200 => {}
        // Sem a versão exata: busca pelo nome e fica com a de duração mais
        // próxima (ao vivo, remasterizada e afins mudam o título ou o álbum).
        404 => return search(user_agent, q),
        429 => return Err(Error::RateLimited(r.retry_after.unwrap_or(60))),
        s => return Err(Error::Unavailable(format!("HTTP {s}"))),
    }
    let rec: Record =
        serde_json::from_slice(&r.body).map_err(|e| Error::Unavailable(e.to_string()))?;
    lyrics_of(rec)
}

/// Busca pelo título (sem complementos) e artista; aceita só letras
/// sincronizadas com duração até 4 s da faixa (ou a primeira, sem duração).
fn search(user_agent: &str, q: &Query) -> Result<Lyrics, Error> {
    let title = crate::bare_title(&q.title).unwrap_or_else(|| q.title.clone());
    let path = format!(
        "/api/search?track_name={}&artist_name={}",
        http::encode(&title),
        http::encode(&q.artist)
    );
    let r = http::get(user_agent, HOST, &path).map_err(|e| Error::Unavailable(e.to_string()))?;
    match r.status {
        200 => {}
        429 => return Err(Error::RateLimited(r.retry_after.unwrap_or(60))),
        404 => return Err(Error::NotFound),
        s => return Err(Error::Unavailable(format!("HTTP {s}"))),
    }
    let list: Vec<Record> =
        serde_json::from_slice(&r.body).map_err(|e| Error::Unavailable(e.to_string()))?;
    let d = q.duration_s as f64;
    let best = list
        .into_iter()
        .filter(|rec| {
            rec.synced_lyrics
                .as_deref()
                .is_some_and(|t| !t.trim().is_empty())
        })
        .filter(|rec| d <= 0.0 || (rec.duration - d).abs() <= 4.0)
        .min_by(|a, b| {
            let (da, db) = ((a.duration - d).abs(), (b.duration - d).abs());
            da.total_cmp(&db)
        })
        .ok_or(Error::NotFound)?;
    lyrics_of(best)
}

fn lyrics_of(rec: Record) -> Result<Lyrics, Error> {
    if rec.instrumental {
        return Ok(Lyrics {
            instrumental: true,
            provider: NAME,
            ..Default::default()
        });
    }
    if let Some(l) = rec
        .synced_lyrics
        .as_deref()
        .and_then(|t| Lyrics::parse_lrc(t, NAME))
    {
        return Ok(l);
    }
    match rec.plain_lyrics.filter(|t| !t.trim().is_empty()) {
        Some(t) => Ok(Lyrics::plain(&t, NAME)),
        None => Err(Error::NotFound),
    }
}
