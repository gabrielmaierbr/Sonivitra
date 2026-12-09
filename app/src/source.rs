//! A fonte de um widget: a sessão de mídia de um aplicativo e o áudio do processo dele.

use std::sync::{Arc, Mutex};

use sonivitra_audio::Capture;
use sonivitra_media::{MediaEvent, PlaybackState, SessionSnapshot};
use sonivitra_platform::process::{list_processes, roots_for_aumid};
use sonivitra_spectrum::{Analyzer, Config};

/// O que mudou para o widget depois de um evento de mídia.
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
    pub present: bool,
    capture: Option<Capture>,
    pub analyzer: Arc<Mutex<Analyzer>>,
}

impl Source {
    pub fn new(app_id: &str) -> Self {
        Self {
            app_id: app_id.to_string(),
            state: PlaybackState::Unknown,
            present: false,
            capture: None,
            analyzer: Arc::new(Mutex::new(Analyzer::new(
                sonivitra_audio::SAMPLE_RATE,
                Config::default(),
            ))),
        }
    }

    fn is_mine(&self, app_id: &str) -> bool {
        app_id.eq_ignore_ascii_case(&self.app_id)
    }

    pub fn handle(&mut self, event: MediaEvent) -> Change {
        match event {
            MediaEvent::Added(s) if self.is_mine(&s.app_id) => {
                self.present = true;
                self.state = s.state;
                self.start_capture();
                Change::None
            }
            MediaEvent::Track { session, thumbnail } if self.is_mine(&session.app_id) => {
                self.state = session.state;
                Change::Track { session, thumbnail }
            }
            MediaEvent::State { app_id, state, .. } if self.is_mine(&app_id) => {
                self.state = state;
                Change::None
            }
            MediaEvent::Removed { app_id } if self.is_mine(&app_id) => {
                self.present = false;
                self.capture = None;
                if let Ok(mut a) = self.analyzer.lock() {
                    a.push_silence();
                }
                Change::Gone
            }
            _ => Change::None,
        }
    }

    /// Reinicia a captura se ela terminou (o processo do player pode ter mudado).
    pub fn keep_capturing(&mut self) {
        if self.present && !self.capture.as_ref().is_some_and(Capture::is_running) {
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
