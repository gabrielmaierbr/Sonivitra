//! Letras opcionais: busca em provedores públicos, numa thread própria.
//!
//! Só metadados saem do computador (título, artista, álbum, duração); áudio
//! nunca. As letras ficam só na memória, enquanto o programa está aberto:
//! nada é gravado em disco nem redistribuído.

use sonivitra_platform::http;
pub mod betterlyrics;
pub mod lrc;
pub mod lrclib;
pub mod romanize;
pub mod unison;

use std::collections::{HashMap, VecDeque};
use std::sync::Arc;
use std::sync::mpsc::{Receiver, Sender, channel};
use std::time::Duration;

pub use lrc::{Line, Lyrics, Sung, Sync, Word};

/// O que se pergunta ao provedor.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Default)]
pub struct Query {
    pub title: String,
    pub artist: String,
    pub album: String,
    /// Duração em segundos (0 = desconhecida).
    pub duration_s: u32,
    /// Preferir letras com o tempo de cada palavra (destaque por palavra
    /// ligado): consulta o Unison antes do LRCLIB.
    pub prefer_words: bool,
    /// Fonte usada: todas na ordem automática ou só uma.
    pub only: Provider,
}

/// Título sem os complementos que mudam de um álbum para outro ("- Ao Vivo",
/// "(Live)", "[Remastered]", "(feat. ...)"), se houver algum.
pub fn bare_title(title: &str) -> Option<String> {
    let mut out = String::new();
    let mut depth = 0i32;
    for c in title.chars() {
        match c {
            '(' | '[' => depth += 1,
            ')' | ']' => depth = (depth - 1).max(0),
            _ if depth == 0 => out.push(c),
            _ => {}
        }
    }
    // Complemento depois de " - " (o título em si raramente tem um).
    if let Some(i) = out.find(" - ") {
        out.truncate(i);
    }
    let bare = out.split_whitespace().collect::<Vec<_>>().join(" ");
    (!bare.is_empty() && bare != title.trim()).then_some(bare)
}

/// Fonte das letras escolhida pelo usuário.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum Provider {
    /// Todas, na ordem de [`Query::prefer_words`].
    #[default]
    Auto,
    BetterLyrics,
    Unison,
    Lrclib,
}

impl Provider {
    /// Valores da configuração: `auto`, `betterlyrics`, `unison`, `lrclib`.
    pub const KEYS: [&str; 4] = ["auto", "betterlyrics", "unison", "lrclib"];

    pub fn parse(s: &str) -> Self {
        match s {
            "betterlyrics" => Self::BetterLyrics,
            "unison" => Self::Unison,
            "lrclib" => Self::Lrclib,
            _ => Self::Auto,
        }
    }
}

/// Crédito exigido pelo provedor: quem enviou a letra, com links para a
/// página da letra e para a de quem enviou.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Credit {
    pub by: String,
    pub song_url: String,
    pub by_url: String,
}

/// Por que não há letra.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Error {
    /// O provedor não tem esta faixa.
    NotFound,
    /// Pedidos demais: esperar estes segundos.
    RateLimited(u64),
    /// Sem rede, provedor fora do ar ou resposta inesperada.
    Unavailable(String),
}

pub type Outcome = Result<Arc<Lyrics>, Error>;

/// Quantas respostas guardar na memória.
const CACHE: usize = 64;

/// Busca letras em segundo plano, uma de cada vez, respeitando os limites
/// do provedor. As respostas ficam guardadas na memória.
pub struct Fetcher {
    requests: Sender<Query>,
    results: Receiver<(Query, Outcome)>,
    cache: HashMap<Query, Outcome>,
    order: VecDeque<Query>,
    pending: Vec<Query>,
}

impl Fetcher {
    /// `user_agent` identifica o programa para o provedor (nome e versão).
    pub fn start(user_agent: String) -> Self {
        let (requests, inbox) = channel::<Query>();
        let (outbox, results) = channel();
        std::thread::Builder::new()
            .name("letras".into())
            .spawn(move || worker(user_agent, inbox, outbox))
            .expect("thread de letras");
        Self {
            requests,
            results,
            cache: HashMap::new(),
            order: VecDeque::new(),
            pending: Vec::new(),
        }
    }

    /// Resposta já conhecida; senão pede (uma vez) e devolve `None`.
    pub fn get(&mut self, q: &Query) -> Option<Outcome> {
        if let Some(o) = self.cache.get(q) {
            return Some(o.clone());
        }
        if !self.pending.contains(q) {
            self.pending.push(q.clone());
            let _ = self.requests.send(q.clone());
        }
        None
    }

    /// Respostas que chegaram desde a última chamada.
    pub fn take(&mut self) -> Vec<(Query, Outcome)> {
        let mut out = Vec::new();
        while let Ok((q, o)) = self.results.try_recv() {
            self.pending.retain(|p| p != &q);
            // Falha de rede não fica guardada: tenta de novo na próxima vez.
            if !matches!(o, Err(Error::Unavailable(_) | Error::RateLimited(_))) {
                if self.cache.insert(q.clone(), o.clone()).is_none() {
                    self.order.push_back(q.clone());
                }
                while self.order.len() > CACHE {
                    if let Some(old) = self.order.pop_front() {
                        self.cache.remove(&old);
                    }
                }
            }
            out.push((q, o));
        }
        out
    }
}

/// Consulta as fontes na ordem certa: o Better Lyrics sempre primeiro (a
/// letra dele, com ou sem tempo por palavra, é a preferida). Sem ela, com
/// `prefer_words`, o Unison com tempo por sílaba e então o LRCLIB (por
/// linha), com o Unison por linha de reserva; sem `prefer_words`, o LRCLIB
/// e o Unison de reserva.
fn lookup(user_agent: &str, q: &Query) -> Result<Lyrics, Error> {
    // Entre dois erros, o mais útil: "tente de novo" vence "não existe".
    fn worst(a: Error, b: Error) -> Error {
        match (a, b) {
            (Error::NotFound, e) | (e, Error::NotFound) => e,
            (e, _) => e,
        }
    }
    let pause = || std::thread::sleep(Duration::from_millis(150));
    match q.only {
        Provider::BetterLyrics => return betterlyrics::get(user_agent, q),
        Provider::Unison => return unison::get(user_agent, q),
        Provider::Lrclib => return lrclib::get(user_agent, q),
        Provider::Auto => {}
    }
    if let Ok(l) = betterlyrics::get(user_agent, q)
        && l.sync != Sync::None
    {
        return Ok(l);
    }
    pause();
    if q.prefer_words {
        let first = unison::get(user_agent, q);
        if let Ok(l) = &first
            && l.sync == Sync::Word
        {
            return first;
        }
        pause();
        match (lrclib::get(user_agent, q), first) {
            (Ok(l), _) => Ok(l),
            (Err(_), Ok(u)) => Ok(u),
            (Err(a), Err(b)) => Err(worst(a, b)),
        }
    } else {
        match lrclib::get(user_agent, q) {
            Ok(l) => Ok(l),
            Err(a) => {
                pause();
                unison::get(user_agent, q).map_err(|b| worst(b, a))
            }
        }
    }
}

fn worker(user_agent: String, inbox: Receiver<Query>, outbox: Sender<(Query, Outcome)>) {
    while let Ok(mut q) = inbox.recv() {
        // Pedidos acumulados (faixas trocadas rápido): só o último importa,
        // os outros voltam como indisponíveis e são pedidos de novo se preciso.
        while let Ok(newer) = inbox.try_recv() {
            let _ = outbox.send((q, Err(Error::Unavailable("substituído".into()))));
            q = newer;
        }
        let result = lookup(&user_agent, &q).map(Arc::new);
        let wait = match &result {
            Err(Error::RateLimited(s)) => Duration::from_secs((*s).clamp(1, 600)),
            // Intervalo recomendado entre pedidos.
            _ => Duration::from_millis(300),
        };
        if outbox.send((q, result)).is_err() {
            break;
        }
        std::thread::sleep(wait);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Consulta real ao LRCLIB (precisa de internet): `cargo test -- --ignored`.
    #[test]
    fn titulo_sem_complementos() {
        assert_eq!(
            bare_title("Acima do Sol - Ao Vivo").as_deref(),
            Some("Acima do Sol")
        );
        assert_eq!(
            bare_title("Danza Kuduro (feat. Lucenzo)").as_deref(),
            Some("Danza Kuduro")
        );
        assert_eq!(
            bare_title("Heaven [Remastered 2009] - Live").as_deref(),
            Some("Heaven")
        );
        assert_eq!(bare_title("Borboletas"), None);
        assert_eq!(bare_title("(Intro)"), None);
    }

    #[test]
    #[ignore]
    fn lrclib_por_busca_real() {
        let q = Query {
            title: "Acima do Sol - Ao Vivo".into(),
            artist: "Skank".into(),
            album: "MTV Ao Vivo".into(),
            duration_s: 246,
            ..Default::default()
        };
        let l = lrclib::get("Sonivitra (teste)", &q).expect("letra");
        assert_eq!(l.sync, Sync::Line);
        println!("{} linhas", l.lines.len());
    }

    #[test]
    #[ignore]
    fn consulta_real() {
        let q = Query {
            title: "Don't Cry".into(),
            artist: "Guns N' Roses".into(),
            ..Default::default()
        };
        let l = lrclib::get("Sonivitra (teste)", &q).expect("letra");
        println!(
            "{:?}, {} linhas, primeira: {:?}",
            l.sync,
            l.lines.len(),
            l.lines.first()
        );
        assert!(!l.lines.is_empty());
        let none = lrclib::get(
            "Sonivitra (teste)",
            &Query {
                title: "zzzz nao existe qqq".into(),
                artist: "ninguem xyz".into(),
                ..Default::default()
            },
        );
        assert_eq!(none.err(), Some(Error::NotFound));
    }

    /// Consulta real ao Unison (precisa de internet): `cargo test -- --ignored`.
    #[test]
    #[ignore]
    fn unison_real() {
        let q = Query {
            title: "Explorer".into(),
            artist: "Justice, Connan Mockasin".into(),
            ..Default::default()
        };
        let l = unison::get("Sonivitra (teste)", &q).expect("letra");
        let c = l.credit.clone().expect("crédito");
        println!(
            "{:?}, {} linhas, por {} ({})",
            l.sync,
            l.lines.len(),
            c.by,
            c.song_url
        );
        assert_eq!(l.sync, Sync::Word);
        assert!(!c.by.is_empty());
        let first = &l.lines[0];
        println!(
            "{} · {:?}",
            first.text,
            first.words.iter().take(4).collect::<Vec<_>>()
        );
        let ordem = lookup(
            "Sonivitra (teste)",
            &Query {
                prefer_words: true,
                ..q
            },
        );
        assert_eq!(ordem.map(|l| l.provider).ok(), Some(unison::NAME));
    }

    /// Consulta real ao Better Lyrics (precisa de internet): sílabas com
    /// início e fim. `cargo test -- --ignored`.
    #[test]
    #[ignore]
    fn better_lyrics_qq_real() {
        // Fora do cache do provedor principal, mas no do QQ: vem pela reserva.
        let q = Query {
            title: "Tem Que Ser Você".into(),
            artist: "Victor & Leo".into(),
            album: "Borboletas".into(),
            duration_s: 187,
            prefer_words: true,
            ..Default::default()
        };
        let l = betterlyrics::get("Sonivitra (teste)", &q).expect("letra");
        assert_eq!(l.sync, Sync::Word);
        println!(
            "{} linhas; {:?}",
            l.lines.len(),
            l.lines.first().map(|x| &x.text)
        );
        // A reserva também só tem o que já está no cache dela.
        let b = Query {
            title: "Borboletas".into(),
            duration_s: 201,
            ..q
        };
        let l = betterlyrics::get("Sonivitra (teste)", &b).expect("Borboletas");
        assert_eq!(l.sync, Sync::Word);
    }

    #[test]
    #[ignore]
    fn better_lyrics_real() {
        let q = Query {
            title: "Danza Kuduro (feat. Lucenzo)".into(),
            artist: "Don Omar".into(),
            album: "Meet The Orphans".into(),
            duration_s: 198,
            prefer_words: true,
            ..Default::default()
        };
        let l = betterlyrics::get("Sonivitra (teste)", &q).expect("letra");
        assert_eq!(l.sync, Sync::Word);
        let line = l.lines.iter().find(|x| x.words.len() > 2).unwrap();
        println!("{} · {:?}", line.text, &line.words[..3]);
        assert!(line.words.iter().all(|w| w.end_ms.is_some()));
    }

    /// Letras reais em japonês, chinês e coreano: toda linha que não está em
    /// alfabeto latino ganha romanização. `cargo test -- --ignored`.
    #[test]
    #[ignore]
    fn romanizacao_real() {
        for (title, artist) in [
            ("promise", "Kohmi Hirose"),
            ("月亮代表我的心", "鄧麗君"),
            ("봄날", "BTS"),
        ] {
            let q = Query {
                title: title.into(),
                artist: artist.into(),
                ..Default::default()
            };
            let l = match lrclib::get("Sonivitra (teste)", &q) {
                Ok(l) => l,
                Err(e) => {
                    println!("{title}: {e:?}");
                    continue;
                }
            };
            let foreign: Vec<_> = l
                .lines
                .iter()
                .filter(|x| x.text.chars().any(|c| c as u32 >= 0x3040))
                .collect();
            let missing = foreign.iter().filter(|x| x.roman.is_none()).count();
            println!(
                "{title}: {} linhas, {} sem romanização",
                foreign.len(),
                missing
            );
            for x in foreign.iter().take(3) {
                println!("   {} → {:?}", x.text, x.roman);
            }
            assert_eq!(missing, 0);
        }
    }
}
