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
    let r = http::get(user_agent, HOST, &path).map_err(|e| Error::Unavailable(e.to_string()))?;
    match r.status {
        200 => {}
        // 401: fora do cache (pediria chave). Para nós, não há.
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
