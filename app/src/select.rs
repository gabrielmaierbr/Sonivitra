//! Qual aplicativo cada widget segue agora.
//!
//! Três modos:
//! - **fixo:** sempre o mesmo aplicativo; se ele fechar, o widget some, e
//!   nenhum outro toma o lugar;
//! - **filtrado:** qualquer um dos aplicativos escolhidos, sem ordem de
//!   prioridade. Fica no atual enquanto ele toca; se parar, passa ao permitido
//!   que começou a tocar por último. Nunca cai para um aplicativo fora da lista;
//! - **geral:** a sessão que o Windows indica como atual.

use std::time::Instant;

use sonivitra_storage::Source as SourceConfig;

/// Modo de um widget, com os identificadores já em minúsculas.
#[derive(Debug, Clone, PartialEq)]
pub enum Mode {
    Fixed(String),
    Filtered(Vec<String>),
    General,
}

impl Mode {
    pub fn from_config(source: &SourceConfig) -> Self {
        match source {
            SourceConfig::Fixed { app } => Self::Fixed(app.to_lowercase()),
            SourceConfig::Filtered { apps } => {
                Self::Filtered(apps.iter().map(|a| a.to_lowercase()).collect())
            }
            SourceConfig::General => Self::General,
        }
    }

    fn allows(&self, key: &str) -> bool {
        match self {
            Self::Fixed(app) => app == key,
            Self::Filtered(apps) => apps.iter().any(|a| a == key),
            Self::General => true,
        }
    }

    /// Para exibir no terminal.
    pub fn describe(&self) -> String {
        match self {
            Self::Fixed(app) => app.clone(),
            Self::Filtered(apps) => format!("um de [{}]", apps.join(", ")),
            Self::General => "sessão atual do Windows".into(),
        }
    }
}

/// O que se sabe de uma sessão de mídia para escolher entre elas.
#[derive(Debug, Clone, Copy)]
pub struct Candidate<'a> {
    pub key: &'a str,
    /// A sessão existe agora.
    pub present: bool,
    pub playing: bool,
    /// Quando começou a tocar pela última vez.
    pub started: Option<Instant>,
}

/// Escolhe a fonte de um widget. `current` é a que ele segue agora;
/// `windows_current`, a sessão atual do Windows (minúsculas).
pub fn choose(
    mode: &Mode,
    current: Option<&str>,
    candidates: &[Candidate],
    windows_current: Option<&str>,
) -> Option<String> {
    let allowed: Vec<&Candidate> = candidates
        .iter()
        .filter(|c| c.present && mode.allows(c.key))
        .collect();
    let find = |key: Option<&str>| key.and_then(|k| allowed.iter().find(|c| c.key == k).copied());
    // Empates (nunca tocaram) resolvidos pelo nome, para a escolha não variar.
    let latest = |playing_only: bool| {
        allowed
            .iter()
            .filter(|c| c.playing || !playing_only)
            .max_by(|a, b| a.started.cmp(&b.started).then(b.key.cmp(a.key)))
            .copied()
    };
    let key = |c: &Candidate| c.key.to_string();
    match mode {
        // A chave fica mesmo sem sessão: o widget espera o aplicativo voltar.
        Mode::Fixed(app) => Some(app.clone()),
        Mode::Filtered(_) => {
            let now = find(current);
            if let Some(c) = now.filter(|c| c.playing) {
                return Some(key(c));
            }
            // Nada tocando: fica onde está; sem fonte, a que tocou por último;
            // sem histórico, a atual do Windows (se permitida).
            latest(true)
                .or(now)
                .or_else(|| latest(false).filter(|c| c.started.is_some()))
                .or_else(|| find(windows_current))
                .or_else(|| latest(false))
                .map(key)
        }
        Mode::General => find(windows_current)
            .or_else(|| find(current))
            .or_else(|| latest(true))
            .map(key),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Duration;

    fn at(s: u64, t0: Instant) -> Option<Instant> {
        Some(t0 + Duration::from_secs(s))
    }

    fn c(key: &str, playing: bool, started: Option<Instant>) -> Candidate<'_> {
        Candidate {
            key,
            present: true,
            playing,
            started,
        }
    }

    fn filtered() -> Mode {
        Mode::Filtered(vec!["spotify.exe".into(), "chrome".into()])
    }

    #[test]
    fn fixo_nunca_troca() {
        let t0 = Instant::now();
        let all = [c("chrome", true, at(5, t0))];
        let m = Mode::Fixed("spotify.exe".into());
        assert_eq!(
            choose(&m, None, &all, Some("chrome")).as_deref(),
            Some("spotify.exe")
        );
    }

    #[test]
    fn filtrado_fica_no_atual_enquanto_toca() {
        let t0 = Instant::now();
        let all = [
            c("spotify.exe", true, at(1, t0)),
            c("chrome", true, at(9, t0)),
        ];
        let got = choose(&filtered(), Some("spotify.exe"), &all, Some("chrome"));
        assert_eq!(got.as_deref(), Some("spotify.exe"));
    }

    #[test]
    fn filtrado_passa_ao_que_comecou_por_ultimo() {
        let t0 = Instant::now();
        let all = [
            c("spotify.exe", false, at(1, t0)),
            c("chrome", true, at(5, t0)),
            c("vlc.exe", true, at(9, t0)),
        ];
        let got = choose(&filtered(), Some("spotify.exe"), &all, None);
        assert_eq!(got.as_deref(), Some("chrome"));
    }

    #[test]
    fn filtrado_pausado_sem_alternativa_fica() {
        let t0 = Instant::now();
        let all = [
            c("spotify.exe", false, at(1, t0)),
            c("chrome", false, at(5, t0)),
        ];
        let got = choose(&filtered(), Some("spotify.exe"), &all, None);
        assert_eq!(got.as_deref(), Some("spotify.exe"));
    }

    #[test]
    fn filtrado_sem_historico_prefere_o_atual_do_windows() {
        let all = [c("chrome", false, None), c("spotify.exe", false, None)];
        let got = choose(&filtered(), None, &all, Some("spotify.exe"));
        assert_eq!(got.as_deref(), Some("spotify.exe"));
        // Sem nada do Windows, a escolha é sempre a mesma.
        assert_eq!(
            choose(&filtered(), None, &all, None).as_deref(),
            Some("chrome")
        );
    }

    #[test]
    fn filtrado_nunca_cai_para_fora_da_lista() {
        let t0 = Instant::now();
        let all = [c("vlc.exe", true, at(9, t0))];
        assert_eq!(
            choose(&filtered(), Some("spotify.exe"), &all, Some("vlc.exe")),
            None
        );
    }

    #[test]
    fn geral_segue_o_windows() {
        let t0 = Instant::now();
        let all = [c("spotify.exe", true, at(1, t0)), c("vlc.exe", false, None)];
        let got = choose(&Mode::General, Some("spotify.exe"), &all, Some("vlc.exe"));
        assert_eq!(got.as_deref(), Some("vlc.exe"));
        // Sem sessão atual no Windows, mantém a que tinha.
        let got = choose(&Mode::General, Some("spotify.exe"), &all, None);
        assert_eq!(got.as_deref(), Some("spotify.exe"));
    }
}
