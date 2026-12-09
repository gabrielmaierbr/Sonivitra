//! Fonte de mídia: a sessão de um aplicativo e o áudio do processo dele.
//!
//! Uma fonte é compartilhada por todos os widgets que seguem o mesmo
//! aplicativo: uma captura e uma análise só.

use std::sync::{Arc, Mutex};

use sonivitra_audio::Capture;
use sonivitra_media::{Controls, MediaEvent, PlaybackState, SessionSnapshot};
use sonivitra_platform::process::{list_processes, roots_for_aumid};
use sonivitra_spectrum::{Analyzer, Config};

/// O que mudou para os widgets depois de um evento de mídia.
pub enum Change {
    None,
    /// Nova faixa: título, artista e a capa ainda codificada.
    Track {
        session: SessionSnapshot,
        thumbnail: Option<Vec<u8>>,
    },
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
                self.state = s.state;
                self.controls = s.controls;
                self.start_capture();
                Change::None
            }
            MediaEvent::Track { session, thumbnail } => {
                self.state = session.state;
                self.controls = session.controls;
                Change::Track { session, thumbnail }
            }
            MediaEvent::State {
                state, controls, ..
            } => {
                self.state = state;
                self.controls = controls;
                Change::None
            }
            MediaEvent::Removed { .. } => {
                self.present = false;
                self.capture = None;
                if let Ok(mut a) = self.analyzer.lock() {
                    a.push_silence();
                }
                Change::Gone
            }
        }
    }

    /// Reinicia a captura se ela terminou (o processo do player pode ter mudado).
    pub fn keep_capturing(&mut self) {
        if self.present && !self.is_capturing() {
            self.start_capture();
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
