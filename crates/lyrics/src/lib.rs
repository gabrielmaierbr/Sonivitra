//! Letras opcionais: busca em provedores públicos, numa thread própria.
//!
//! Só metadados saem do computador (título, artista, álbum, duração); áudio
//! nunca. As letras ficam só na memória, enquanto o programa está aberto:
//! nada é gravado em disco nem redistribuído.

mod http;
pub mod lrc;
pub mod lrclib;
pub mod romanize;

use std::collections::{HashMap, VecDeque};
use std::sync::Arc;
use std::sync::mpsc::{Receiver, Sender, channel};
use std::time::Duration;

pub use lrc::{Line, Lyrics, Sung, Sync, Word};

/// O que se pergunta ao provedor.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Query {
    pub title: String,
    pub artist: String,
    pub album: String,
    /// Duração em segundos (0 = desconhecida).
    pub duration_s: u32,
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

fn worker(user_agent: String, inbox: Receiver<Query>, outbox: Sender<(Query, Outcome)>) {
    while let Ok(mut q) = inbox.recv() {
        // Pedidos acumulados (faixas trocadas rápido): só o último importa,
        // os outros voltam como indisponíveis e são pedidos de novo se preciso.
        while let Ok(newer) = inbox.try_recv() {
            let _ = outbox.send((q, Err(Error::Unavailable("substituído".into()))));
            q = newer;
        }
        let result = lrclib::get(&user_agent, &q).map(Arc::new);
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
    #[ignore]
    fn consulta_real() {
        let q = Query {
            title: "Don't Cry".into(),
            artist: "Guns N' Roses".into(),
            album: String::new(),
            duration_s: 0,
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
                album: String::new(),
                duration_s: 0,
            },
        );
        assert_eq!(none.err(), Some(Error::NotFound));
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
                album: String::new(),
                duration_s: 0,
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
