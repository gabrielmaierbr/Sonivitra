//! Fonte de mídia: a sessão de um aplicativo e o áudio do processo dele.
//!
//! Há uma fonte para cada aplicativo com sessão de mídia. Os widgets que
//! seguem o mesmo aplicativo compartilham uma captura e uma análise; uma fonte
//! que nenhum widget segue não captura nada.

use std::sync::{Arc, Mutex};
use std::time::Instant;

use sonivitra_audio::Capture;
use sonivitra_media::{Controls, MediaEvent, PlaybackState, SessionSnapshot};
use sonivitra_platform::process::{list_processes, roots_for_aumid, tree_of};
use sonivitra_spectrum::{Analyzer, Config};
use sonivitra_widgets::widget::NowPlaying;

/// O que mudou para os widgets depois de um evento de mídia.
pub enum Change {
    None,
    /// Nova faixa; a capa vem ainda codificada (quem chama decodifica e põe em
    /// `now.cover`).
    Track {
        session: SessionSnapshot,
        thumbnail: Option<Vec<u8>>,
    },
    /// Começou ou parou de tocar.
    Playing,
    /// A sessão do aplicativo terminou.
    Gone,
    /// A posição pulou (a letra precisa acompanhar).
    Seek,
}

/// Captura muda por este tempo com a música tocando: tenta outro processo.
const MUTE_SWITCH: std::time::Duration = std::time::Duration::from_secs(4);

pub struct Source {
    /// Identificador do aplicativo (ex.: `Spotify.exe`).
    app_id: String,
    pub state: PlaybackState,
    /// Comandos que o player aceita agora.
    pub controls: Controls,
    pub present: bool,
    /// Faixa atual: título, artista e capa.
    pub now: NowPlaying,
    /// Quando começou a tocar pela última vez (escolha no modo filtrado).
    pub started: Option<Instant>,
    /// Algum widget segue esta fonte: só então há captura.
    wanted: bool,
    capture: Option<Capture>,
    /// Processos já tentados sem som enquanto a música tocava (a próxima
    /// tentativa pula eles) e desde quando a captura atual está muda.
    tried: Vec<u32>,
    mute_since: Option<Instant>,
    /// Já avisou que não achou o processo.
    missing: bool,
    analyzer: Arc<Mutex<Analyzer>>,
    /// Barras e picos do quadro atual, copiados da análise em [`Source::tick`].
    pub levels: Vec<f32>,
    pub peaks: Vec<f32>,
    /// Todas as barras em zero.
    pub idle: bool,
    /// Álbum e duração da faixa (para buscar a letra).
    pub album: String,
    pub duration_ms: i64,
    /// Posição informada pelo player e quando chegou.
    position: (i64, Instant),
    /// Letra pedida para a faixa atual, e quando tentar de novo se falhou.
    pub lyrics_query: Option<sonivitra_lyrics::Query>,
    pub lyrics_retry: Option<Instant>,
    /// Fonte de demonstração: espectro gerado, faixa repetindo sem fim.
    demo: Option<crate::demo::Spectrum>,
    /// Demonstração parada no tempo: tocando, mas sempre no mesmo ponto
    /// (capturas da tela comparáveis entre versões).
    pub frozen: bool,
    demo_volume: f32,
}

impl Source {
    pub fn new(app_id: &str) -> Self {
        let config = Config::default();
        Self {
            app_id: app_id.to_string(),
            state: PlaybackState::Unknown,
            controls: Controls::default(),
            present: false,
            now: NowPlaying::default(),
            started: None,
            wanted: false,
            capture: None,
            tried: Vec::new(),
            mute_since: None,
            missing: false,
            analyzer: Arc::new(Mutex::new(Analyzer::new(
                sonivitra_audio::SAMPLE_RATE,
                config,
            ))),
            levels: vec![0.0; config.bands],
            peaks: vec![0.0; config.bands],
            idle: true,
            album: String::new(),
            duration_ms: 0,
            position: (0, Instant::now()),
            lyrics_query: None,
            lyrics_retry: None,
            demo: None,
            frozen: false,
            demo_volume: 0.7,
        }
    }

    /// Fonte de demonstração: tocando desde já, com a faixa e a letra dadas.
    pub fn demo(now: NowPlaying, duration_ms: i64) -> Self {
        let mut s = Self::new(crate::demo::KEY);
        s.present = true;
        s.state = PlaybackState::Playing;
        s.started = Some(Instant::now());
        s.now = now;
        s.duration_ms = duration_ms;
        s.demo = Some(crate::demo::Spectrum::new());
        s.controls = sonivitra_media::Controls {
            seek: true,
            ..s.controls
        };
        s
    }

    pub fn is_demo(&self) -> bool {
        self.demo.is_some()
    }

    /// O que perguntar ao provedor de letras sobre a faixa atual.
    pub fn lyrics_query(&self) -> Option<sonivitra_lyrics::Query> {
        if self.now.title.is_empty() || self.now.artist.is_empty() {
            return None;
        }
        Some(sonivitra_lyrics::Query {
            title: self.now.title.clone(),
            artist: self.now.artist.clone(),
            album: self.album.clone(),
            duration_s: (self.duration_ms / 1000).clamp(0, 3600) as u32,
            ..Default::default()
        })
    }

    /// Posição na faixa agora, andando sozinha enquanto toca.
    pub fn position_ms(&self) -> i64 {
        let (pos, at) = self.position;
        let mut p = pos;
        if self.state == PlaybackState::Playing && !self.frozen {
            p += at.elapsed().as_millis() as i64;
        }
        if self.duration_ms > 0 {
            p = p.min(self.duration_ms);
        }
        p
    }

    /// Posição pedida ao player (arrastando o progresso): vale já, sem
    /// esperar o player confirmar.
    pub fn seek_to(&mut self, position_ms: i64) {
        self.set_position(position_ms);
    }

    /// Muda o volume do aplicativo no mixer do Windows; devolve o novo (0 a 1).
    pub fn change_volume(&mut self, delta: f32) -> Option<f32> {
        if self.demo.is_some() {
            self.demo_volume = (self.demo_volume + delta).clamp(0.0, 1.0);
            return Some(self.demo_volume);
        }
        let procs = list_processes();
        let pids: Vec<u32> = roots_for_aumid(&self.app_id, &procs)
            .into_iter()
            .flat_map(|(p, _)| tree_of(p.pid, &procs))
            .collect();
        sonivitra_audio::volume::change_app_volume(&pids, delta)
    }

    /// Ancora a posição informada pelo player, preservando o andamento
    /// enquanto ele não muda de estado.
    fn set_position(&mut self, position_ms: i64) {
        self.position = (position_ms.max(0), Instant::now());
    }

    pub fn app_id(&self) -> &str {
        &self.app_id
    }

    pub fn is_capturing(&self) -> bool {
        self.capture.as_ref().is_some_and(Capture::is_running)
    }

    /// Avança a animação do espectro (uma vez por volta do laço principal).
    pub fn tick(&mut self, dt: f32) {
        if let Some(d) = &self.demo {
            d.fill(
                &mut self.levels,
                &mut self.peaks,
                dt,
                self.frozen.then_some(1.3),
            );
            self.idle = false;
            if self.position_ms() >= self.duration_ms {
                self.set_position(0);
            }
            return;
        }
        if let Ok(mut a) = self.analyzer.lock() {
            a.update(dt);
            self.levels.copy_from_slice(a.levels());
            self.peaks.copy_from_slice(a.peaks());
            self.idle = a.is_idle();
        }
    }

    /// Aplica um evento deste aplicativo.
    pub fn handle(&mut self, event: MediaEvent) -> Change {
        match event {
            MediaEvent::Added(s) => {
                self.present = true;
                self.controls = s.controls;
                self.set_position(s.position_ms);
                self.set_state(s.state);
                if self.wanted {
                    self.start_capture();
                }
                Change::Playing
            }
            MediaEvent::Track { session, thumbnail } => {
                self.controls = session.controls;
                let was = self.set_state(session.state);
                // Campos vazios durante a troca de faixa são ignorados para não
                // piscar; a capa anterior fica até a nova chegar.
                if session.title.is_empty() && thumbnail.is_none() {
                    return if was { Change::Playing } else { Change::None };
                }
                if !session.title.is_empty() {
                    self.now.title = session.title.clone();
                    self.now.artist = session.artist.clone();
                    self.album = session.album.clone();
                    self.duration_ms = session.duration_ms;
                }
                self.set_position(session.position_ms);
                Change::Track { session, thumbnail }
            }
            MediaEvent::State {
                state,
                controls,
                position_ms,
                ..
            } => {
                self.controls = controls;
                self.set_position(position_ms);
                if self.set_state(state) {
                    Change::Playing
                } else {
                    Change::None
                }
            }
            MediaEvent::Removed { .. } => {
                self.present = false;
                self.state = PlaybackState::Closed;
                self.stop_capture();
                Change::Gone
            }
            MediaEvent::Position { position_ms, .. } => {
                self.set_position(position_ms);
                Change::Seek
            }
            MediaEvent::Current(_) => Change::None,
        }
    }

    /// Atualiza o estado; devolve `true` se começou ou parou de tocar.
    fn set_state(&mut self, state: PlaybackState) -> bool {
        let was = self.state == PlaybackState::Playing;
        let is = state == PlaybackState::Playing;
        self.state = state;
        if is && !was {
            self.started = Some(Instant::now());
        }
        is != was
    }

    /// Liga ou desliga a captura conforme algum widget siga esta fonte.
    pub fn set_wanted(&mut self, wanted: bool) {
        if wanted == self.wanted {
            return;
        }
        self.wanted = wanted;
        if wanted && self.present {
            self.start_capture();
        } else if !wanted {
            self.stop_capture();
        }
    }

    /// Reinicia a captura se ela terminou (o processo do player pode ter
    /// mudado) e troca de processo se ela fica muda com a música tocando
    /// (o som pode sair de outro processo do aplicativo).
    pub fn keep_capturing(&mut self) {
        if !self.present || !self.wanted {
            return;
        }
        if !self.is_capturing() {
            self.start_capture();
            return;
        }
        let playing = self.state == PlaybackState::Playing;
        if !playing || !self.idle {
            self.mute_since = None;
            if !self.idle {
                self.tried.clear();
            }
            return;
        }
        let since = *self.mute_since.get_or_insert_with(Instant::now);
        if since.elapsed() < MUTE_SWITCH {
            return;
        }
        self.mute_since = None;
        if let Some(pid) = self.capture.as_ref().map(Capture::pid) {
            self.tried.push(pid);
        }
        let next = self.pick_process();
        if next.is_some_and(|pid| Some(pid) != self.capture.as_ref().map(Capture::pid)) {
            self.stop_capture();
            self.start_capture();
        } else {
            // Nada novo para tentar: começa de novo na próxima vez.
            self.tried.clear();
        }
    }

    fn stop_capture(&mut self) {
        if self.capture.take().is_some() {
            println!("captura de {} encerrada", self.app_id);
        }
        if let Ok(mut a) = self.analyzer.lock() {
            a.push_silence();
        }
    }

    /// Processo a capturar: entre os do aplicativo (pelo nome ou AUMID),
    /// o que tem som saindo agora; sem nenhum assim, um processo com som que
    /// pareça ser dele; e, se só um aplicativo está tocando som, ele. Pula
    /// os já tentados sem som.
    fn pick_process(&self) -> Option<u32> {
        let procs = list_processes();
        let active: Vec<u32> = sonivitra_audio::volume::active_audio_pids()
            .into_iter()
            .filter(|pid| *pid != std::process::id() && !self.tried.contains(pid))
            .collect();
        let roots: Vec<u32> = roots_for_aumid(&self.app_id, &procs)
            .into_iter()
            .map(|(p, _)| p.pid)
            .collect();
        // Um processo do aplicativo cuja árvore está tocando som.
        let sounding = roots
            .iter()
            .copied()
            .filter(|r| !self.tried.contains(r))
            .find(|r| tree_of(*r, &procs).iter().any(|p| active.contains(p)));
        // Um processo com som cujo executável aparece no AUMID (aplicativos
        // web instalados, como `msedge.exe` em `MSEdge._crx_…`).
        let id = self.app_id.to_ascii_lowercase();
        let named = || {
            active.iter().copied().find(|pid| {
                procs.iter().any(|p| {
                    p.pid == *pid && {
                        let stem = p.exe.to_ascii_lowercase();
                        let stem = stem.trim_end_matches(".exe");
                        stem.len() >= 3 && id.contains(stem)
                    }
                })
            })
        };
        // Só um aplicativo com som: é ele.
        let only = || (active.len() == 1).then(|| active[0]);
        let first = || roots.iter().copied().find(|r| !self.tried.contains(r));
        // Os palpites só valem com a música tocando (pausada, o som que
        // sai é de outro aplicativo).
        let playing = self.state == PlaybackState::Playing;
        let guess = || if playing { named().or_else(only) } else { None };
        sounding
            .or_else(guess)
            .or_else(first)
            .or_else(|| roots.first().copied())
    }

    fn start_capture(&mut self) {
        let procs = list_processes();
        let Some(process) = self
            .pick_process()
            .and_then(|pid| procs.into_iter().find(|p| p.pid == pid))
        else {
            // Tenta de novo a cada segundo; o aviso sai uma vez só.
            if !self.missing {
                self.missing = true;
                eprintln!(
                    "processo de {} não encontrado; espectro desligado",
                    self.app_id
                );
            }
            return;
        };
        self.missing = false;
        let analyzer = self.analyzer.clone();
        match Capture::start(process.pid, move |block| {
            if let Ok(mut a) = analyzer.lock() {
                if block.samples.is_empty() {
                    a.push_silence();
                } else {
                    a.push(block.samples, sonivitra_audio::CHANNELS as usize);
                }
            }
        }) {
            Ok(c) => {
                println!(
                    "capturando o áudio de {} (PID {})",
                    process.exe, process.pid
                );
                self.capture = Some(c);
            }
            Err(e) => eprintln!("falha ao capturar o PID {}: {e}", process.pid),
        }
    }
}
