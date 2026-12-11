//! Dados de romanização de cada língua: baixados quando o usuário pede, numa thread;
//! o laço principal só lê o resultado e liga as línguas na romanização.

use std::path::PathBuf;
use std::sync::mpsc::{Receiver, Sender, channel};
use std::time::{Duration, Instant};

use sonivitra_storage::Config;
use sonivitra_update::packs::{self, Pack};

/// Situação de um dicionário, para a central.
#[derive(Debug, Clone, PartialEq)]
pub enum State {
    Missing,
    /// Baixando: fração, se o tamanho é conhecido.
    Downloading(Option<f32>),
    Installed,
    Failed(String),
}

enum Msg {
    Progress(usize, u64, Option<u64>),
    Done(usize, Result<(), String>),
}

pub struct Packs {
    pub dir: PathBuf,
    pub states: [State; 4],
    tx: Sender<Msg>,
    rx: Receiver<Msg>,
    user_agent: String,
}

/// Índices em `states` (na ordem de `packs::ALL`).
pub const JAPANESE: usize = 0;
pub const CHINESE: usize = 1;
pub const KOREAN: usize = 2;
pub const CYRILLIC: usize = 3;

impl Packs {
    pub fn new() -> Self {
        let dir = std::env::current_exe()
            .ok()
            .and_then(|e| e.parent().map(sonivitra_storage::data_dir))
            .map(|d| packs::dir(&d))
            .unwrap_or_default();
        let state = |p: &Pack| {
            if p.installed(&dir) {
                State::Installed
            } else {
                State::Missing
            }
        };
        let states = packs::ALL.map(|p| state(&p));
        let (tx, rx) = channel();
        Self {
            dir,
            states,
            tx,
            rx,
            user_agent: format!("Sonivitra/{}", env!("CARGO_PKG_VERSION")),
        }
    }

    pub fn installed(&self, i: usize) -> bool {
        self.states[i] == State::Installed
    }

    /// Começa a baixar o dicionário `i`.
    pub fn download(&mut self, i: usize) {
        if matches!(self.states[i], State::Downloading(_) | State::Installed) {
            return;
        }
        self.states[i] = State::Downloading(None);
        let pack = packs::ALL[i];
        let dir = self.dir.clone();
        let tx = self.tx.clone();
        let ua = self.user_agent.clone();
        let _ = std::thread::Builder::new()
            .name("dicionario".into())
            .spawn(move || {
                let progress_tx = tx.clone();
                let mut last = Instant::now();
                let r = pack.install(&ua, &dir, &mut |done, total| {
                    if last.elapsed() > Duration::from_millis(200) {
                        last = Instant::now();
                        let _ = progress_tx.send(Msg::Progress(i, done, total));
                    }
                });
                let _ = tx.send(Msg::Done(i, r));
            });
    }

    /// Esquece o dicionário `i` (some das línguas ligadas). Depois de
    /// `apply` soltar os arquivos, `delete` apaga a pasta.
    pub fn forget(&mut self, i: usize) {
        if self.installed(i) {
            self.states[i] = State::Missing;
        }
    }

    pub fn delete(&mut self, i: usize) {
        if let Err(e) = packs::ALL[i].remove(&self.dir) {
            eprintln!("não foi possível apagar o dicionário: {e}");
        }
    }

    /// Lê o andamento dos downloads; `true` se algo mudou.
    pub fn tick(&mut self) -> bool {
        let mut changed = false;
        while let Ok(msg) = self.rx.try_recv() {
            changed = true;
            match msg {
                Msg::Progress(i, done, total) => {
                    if matches!(self.states[i], State::Downloading(_)) {
                        let frac = total
                            .filter(|t| *t > 0)
                            .map(|t| (done as f32 / t as f32).clamp(0.0, 1.0));
                        self.states[i] = State::Downloading(frac);
                    }
                }
                Msg::Done(i, Ok(())) => self.states[i] = State::Installed,
                Msg::Done(i, Err(e)) => {
                    eprintln!("dicionário {}: {e}", packs::ALL[i].key);
                    self.states[i] = State::Failed(e);
                }
            }
        }
        changed
    }

    /// Liga na romanização as línguas escolhidas que estão prontas.
    pub fn apply(&self, config: &Config) {
        let l = &config.lyrics;
        sonivitra_lyrics::romanize::configure(sonivitra_lyrics::romanize::Settings {
            dir: Some(self.dir.clone()),
            japanese: l.roman_japanese && self.installed(JAPANESE),
            chinese: l.roman_chinese && self.installed(CHINESE),
            korean: l.roman_korean && self.installed(KOREAN),
            cyrillic: l.roman_cyrillic && self.installed(CYRILLIC),
        });
    }
}
