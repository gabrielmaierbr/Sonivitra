//! Atualizações: procura (com permissão), oferece e instala quando pedido.
//! O trabalho de rede roda em threads; o laço principal só lê o resultado.

use std::path::PathBuf;
use std::sync::mpsc::{Receiver, Sender, channel};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use sonivitra_storage::Config;
use sonivitra_update::Release;

/// Intervalo entre procuras automáticas.
const EVERY: u64 = 24 * 60 * 60;
/// Depois de uma falha, tenta de novo mais cedo.
const RETRY: u64 = 60 * 60;
/// Espera depois de abrir o programa antes da procura (toda abertura).
const AFTER_START: Duration = Duration::from_secs(8);

/// O que a central mostra.
#[derive(Debug, Clone, PartialEq)]
pub enum Status {
    /// Nada procurado nesta execução.
    Idle,
    Checking,
    UpToDate,
    Available(Release),
    /// Baixando o ZIP: fração (se o tamanho é conhecido).
    Downloading(Release, Option<f32>),
    /// Conferindo e trocando os arquivos.
    Installing(Release),
    /// Pronto: o programa reinicia em seguida.
    Installed(Release),
    Failed(String),
}

enum Msg {
    Found(Box<Result<Option<Release>, String>>),
    Progress(u64, Option<u64>),
    Installing,
    Installed,
    Failed(String),
}

pub struct Updater {
    pub status: Status,
    tx: Sender<Msg>,
    rx: Receiver<Msg>,
    started: Instant,
    busy: bool,
    user_agent: String,
    /// Já procurou nesta execução (a cada abertura procura uma vez).
    checked: bool,
    /// Versão já avisada por notificação nesta execução.
    pub notified: Option<String>,
}

fn now_unix() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| d.as_secs())
}

impl Updater {
    pub fn new() -> Self {
        let (tx, rx) = channel();
        // Apaga o que sobrou da última atualização (os `.old`).
        if let Some(dir) = std::env::current_exe()
            .ok()
            .and_then(|e| e.parent().map(PathBuf::from))
        {
            sonivitra_update::cleanup(&dir);
        }
        Self {
            status: Status::Idle,
            tx,
            rx,
            started: Instant::now(),
            busy: false,
            user_agent: format!("Sonivitra/{}", env!("CARGO_PKG_VERSION")),
            checked: false,
            notified: None,
        }
    }

    /// Procura agora (pedido do usuário, ou a vez da procura automática).
    pub fn check(&mut self, config: &mut Config) {
        if self.busy {
            return;
        }
        self.busy = true;
        self.checked = true;
        self.status = Status::Checking;
        config.updates.last_check = now_unix();
        let tx = self.tx.clone();
        let ua = self.user_agent.clone();
        let _ = std::thread::Builder::new()
            .name("atualizacao".into())
            .spawn(move || {
                let _ = tx.send(Msg::Found(Box::new(sonivitra_update::latest(&ua))));
            });
    }

    /// Baixa, confere e instala a versão oferecida.
    pub fn install(&mut self) {
        let Status::Available(release) = &self.status else {
            return;
        };
        if self.busy || !release.installable() {
            return;
        }
        let release = release.clone();
        let Ok(exe) = std::env::current_exe() else {
            self.status = Status::Failed("executável não encontrado".into());
            return;
        };
        let Some(work) = exe
            .parent()
            .map(|d| sonivitra_storage::data_dir(d).join("update"))
        else {
            return;
        };
        self.busy = true;
        self.status = Status::Downloading(release.clone(), None);
        let tx = self.tx.clone();
        let ua = self.user_agent.clone();
        let _ = std::thread::Builder::new()
            .name("atualizacao".into())
            .spawn(move || {
                let progress_tx = tx.clone();
                let mut last = Instant::now();
                let result =
                    sonivitra_update::download(&ua, &release, &work, &mut |done, total| {
                        if last.elapsed() > Duration::from_millis(200) {
                            last = Instant::now();
                            let _ = progress_tx.send(Msg::Progress(done, total));
                        }
                    })
                    .and_then(|zip| {
                        let _ = tx.send(Msg::Installing);
                        let r = sonivitra_update::install(&zip, &exe, &work);
                        let _ = std::fs::remove_file(&zip);
                        r
                    });
                let _ = tx.send(match result {
                    Ok(()) => Msg::Installed,
                    Err(e) => Msg::Failed(e),
                });
            });
    }

    /// Lê os resultados e dispara a procura automática quando é a hora.
    /// Devolve `true` se a configuração mudou (data da última procura).
    pub fn tick(&mut self, config: &mut Config) -> bool {
        let mut changed = false;
        let every = match self.status {
            Status::Failed(_) => RETRY,
            _ => EVERY,
        };
        if config.updates.check == "on"
            && !self.busy
            && matches!(
                self.status,
                Status::Idle | Status::UpToDate | Status::Failed(_)
            )
            && self.started.elapsed() >= AFTER_START
            && (!self.checked || now_unix().saturating_sub(config.updates.last_check) >= every)
        {
            self.check(config);
            changed = true;
        }
        while let Ok(msg) = self.rx.try_recv() {
            match msg {
                Msg::Found(r) => {
                    self.busy = false;
                    self.status = match *r {
                        Ok(Some(rel))
                            if sonivitra_update::is_newer(
                                env!("CARGO_PKG_VERSION"),
                                &rel.version,
                            ) =>
                        {
                            println!("atualização disponível: {}", rel.version);
                            Status::Available(rel)
                        }
                        Ok(_) => Status::UpToDate,
                        Err(e) => {
                            println!("não foi possível procurar atualizações: {e}");
                            Status::Failed(e)
                        }
                    };
                }
                Msg::Progress(done, total) => {
                    if let Status::Downloading(r, _) = &self.status {
                        let frac = total.filter(|&t| t > 0).map(|t| done as f32 / t as f32);
                        self.status = Status::Downloading(r.clone(), frac);
                    }
                }
                Msg::Installing => {
                    if let Status::Downloading(r, _) = &self.status {
                        self.status = Status::Installing(r.clone());
                    }
                }
                Msg::Installed => {
                    self.busy = false;
                    if let Status::Downloading(r, _) | Status::Installing(r) = &self.status {
                        println!("atualizado para {}", r.version);
                        self.status = Status::Installed(r.clone());
                    }
                }
                Msg::Failed(e) => {
                    self.busy = false;
                    println!("a atualização falhou: {e}");
                    self.status = Status::Failed(e);
                }
            }
        }
        changed
    }

    /// Versão nova disponível que o usuário não mandou ignorar.
    pub fn offer<'a>(&'a self, config: &Config) -> Option<&'a Release> {
        match &self.status {
            Status::Available(r) if r.version != config.updates.skip => Some(r),
            _ => None,
        }
    }

    pub fn installed(&self) -> bool {
        matches!(self.status, Status::Installed(_))
    }
}

/// Reabre o programa depois de atualizar: a nova cópia espera esta terminar.
pub fn restart() {
    let Ok(exe) = std::env::current_exe() else {
        return;
    };
    // Os mesmos argumentos, sem um `--after-update <pid>` anterior.
    let mut args = Vec::new();
    let mut it = std::env::args().skip(1);
    while let Some(a) = it.next() {
        if a == "--after-update" {
            it.next();
            continue;
        }
        args.push(a);
    }
    let _ = std::process::Command::new(exe)
        .args(args)
        .arg("--after-update")
        .arg(std::process::id().to_string())
        .spawn();
}

/// Na cópia nova: espera a anterior fechar (até 15 s).
pub fn wait_for(pid: u32) {
    use windows::Win32::Foundation::CloseHandle;
    use windows::Win32::System::Threading::{
        OpenProcess, PROCESS_SYNCHRONIZE, WaitForSingleObject,
    };
    unsafe {
        if let Ok(h) = OpenProcess(PROCESS_SYNCHRONIZE, false, pid) {
            let _ = WaitForSingleObject(h, 15_000);
            let _ = CloseHandle(h);
        }
    }
}
