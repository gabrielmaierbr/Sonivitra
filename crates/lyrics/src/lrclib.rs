//! LRCLIB (<https://lrclib.net>): banco aberto e gratuito de letras, mantido
//! pela comunidade. Sem conta nem chave. Recebe título, artista, álbum e
//! duração da faixa; nunca áudio.

use serde::Deserialize;

use crate::http;
use crate::lrc::{Lyrics, Sync};
use crate::{Error, Query};

pub const NAME: &str = "LRCLIB";
const HOST: &str = "lrclib.net";

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Record {
    #[serde(default)]
    instrumental: bool,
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
        404 => return Err(Error::NotFound),
        429 => return Err(Error::RateLimited(r.retry_after.unwrap_or(60))),
        s => return Err(Error::Unavailable(format!("HTTP {s}"))),
    }
    let rec: Record =
        serde_json::from_slice(&r.body).map_err(|e| Error::Unavailable(e.to_string()))?;
    if rec.instrumental {
        return Ok(Lyrics {
            lines: Vec::new(),
            sync: Sync::None,
            instrumental: true,
            provider: NAME,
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
