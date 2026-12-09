//! Fonte de mídia: a sessão de um aplicativo e o áudio do processo dele.
//!
//! Há uma fonte para cada aplicativo com sessão de mídia. Os widgets que
//! seguem o mesmo aplicativo compartilham uma captura e uma análise; uma fonte
//! que nenhum widget segue não captura nada.

use std::sync::{Arc, Mutex};
use std::time::Instant;

use sonivitra_audio::Capture;
use sonivitra_media::{Controls, MediaEvent, PlaybackState, SessionSnapshot};
use sonivitra_platform::process::{list_processes, roots_for_aumid};
use sonivitra_spectrum::{Analyzer, Config};
use sonivitra_widgets::media::NowPlaying;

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
}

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
    analyzer: Arc<Mutex<Analyzer>>,
    /// Barras e picos do quadro atual, copiados da análise em [`Source::tick`].
    pub levels: Vec<f32>,
    pub peaks: Vec<f32>,
    /// Todas as barras em zero.
    pub idle: bool,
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
            analyzer: Arc::new(Mutex::new(Analyzer::new(
                sonivitra_audio::SAMPLE_RATE,
                config,
            ))),
            levels: vec![0.0; config.bands],
            peaks: vec![0.0; config.bands],
            idle: true,
        }
    }

    pub fn app_id(&self) -> &str {
        &self.app_id
    }

    pub fn is_capturing(&self) -> bool {
        self.capture.as_ref().is_some_and(Capture::is_running)
    }

    /// Avança a animação do espectro (uma vez por volta do laço principal).
    pub fn tick(&mut self, dt: f32) {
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
                }
                Change::Track { session, thumbnail }
            }
            MediaEvent::State {
                state, controls, ..
            } => {
                self.controls = controls;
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

    /// Reinicia a captura se ela terminou (o processo do player pode ter mudado).
    pub fn keep_capturing(&mut self) {
        if self.present && self.wanted && !self.is_capturing() {
            self.start_capture();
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

    fn start_capture(&mut self) {
        let procs = list_processes();
        let Some((process, _)) = roots_for_aumid(&self.app_id, &procs).into_iter().next() else {
            eprintln!(
                "processo de {} não encontrado; espectro desligado",
                self.app_id
            );
            return;
        };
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
