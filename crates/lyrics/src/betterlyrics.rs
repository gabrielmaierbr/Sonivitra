//! Better Lyrics (api.betterlyrics.org): letras com o tempo de cada sílaba
//! (TTML), gratuitas e sem conta. Músicas que ainda não estão no cache do
//! serviço pedem uma chave que ele não distribui: nesse caso a resposta é
//! "não encontrada" e as outras fontes entram. O serviço pede um link para
//! o Better Lyrics, que fica na página Sobre.

use serde::Deserialize;

use crate::{Error, Lyrics, Query, http, unison};

pub const NAME: &str = "Better Lyrics";
const HOST: &str = "api.betterlyrics.org";

#[derive(Deserialize)]
struct Reply {
    #[serde(default)]
    ttml: String,
}

/// Esperas antes de perguntar de novo por uma música fora do cache.
const RETRY_AFTER_MS: [u64; 2] = [2_500, 5_000];

fn fetch(user_agent: &str, path: &str) -> Result<http::Response, Error> {
    http::get(user_agent, HOST, path).map_err(|e| Error::Unavailable(e.to_string()))
}

/// Letra pelo título, artista, álbum e duração, como o player informa (o
/// cache do serviço usa esses valores).
pub fn get(user_agent: &str, q: &Query) -> Result<Lyrics, Error> {
    let mut path = format!(
        "/getLyrics?s={}&a={}",
        http::encode(&q.title),
        http::encode(&q.artist)
    );
    if !q.album.is_empty() {
        path.push_str(&format!("&al={}", http::encode(&q.album)));
    }
    if q.duration_s > 0 {
        path.push_str(&format!("&d={}", q.duration_s));
    }
    // 401: fora do cache (pediria chave). Players com chave (o próprio
    // Better Lyrics, por exemplo) põem a música no cache logo que ela começa,
    // às vezes um instante depois da nossa consulta: pergunta de novo antes
    // de desistir.
    let mut r = fetch(user_agent, &path)?;
    for wait in RETRY_AFTER_MS {
        if r.status != 401 {
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(wait));
        r = fetch(user_agent, &path)?;
    }
    match r.status {
        200 => {}
        401 | 404 => return Err(Error::NotFound),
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
