//! Sessões GSMTC, metadados, capa, posição e controles suportados.

use windows::Media::Control::{
    GlobalSystemMediaTransportControlsSession as Session,
    GlobalSystemMediaTransportControlsSessionManager as Manager,
    GlobalSystemMediaTransportControlsSessionPlaybackStatus as Status,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PlaybackState {
    Closed,
    Opened,
    Changing,
    Stopped,
    Playing,
    Paused,
    Unknown,
}

impl From<Status> for PlaybackState {
    fn from(s: Status) -> Self {
        match s {
            Status::Closed => Self::Closed,
            Status::Opened => Self::Opened,
            Status::Changing => Self::Changing,
            Status::Stopped => Self::Stopped,
            Status::Playing => Self::Playing,
            Status::Paused => Self::Paused,
            _ => Self::Unknown,
        }
    }
}

/// Controles de transporte suportados pela sessão.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Control {
    Play,
    Pause,
    Next,
    Previous,
    /// Liga ou desliga a ordem aleatória.
    Shuffle(bool),
    /// Repetir: 0 = não, 1 = a faixa, 2 = a lista.
    Repeat(u8),
    /// Vai para esta posição da faixa, em ms.
    Seek(i64),
}

/// Comandos que o player aceita agora (variam por player e por faixa).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Controls {
    pub play: bool,
    pub pause: bool,
    pub next: bool,
    pub previous: bool,
    /// O player aceita mudar a ordem aleatória / a repetição.
    pub shuffle: bool,
    pub repeat: bool,
    /// O player aceita mudar a posição da faixa.
    pub seek: bool,
    /// Ordem aleatória ligada agora.
    pub shuffle_on: bool,
    /// Repetição agora: 0 = não, 1 = a faixa, 2 = a lista.
    pub repeat_mode: u8,
}

/// Retrato de uma sessão de mídia num instante.
#[derive(Debug, Clone)]
pub struct SessionSnapshot {
    /// Identificador do aplicativo (ex.: `Spotify.exe`, `AppleInc.AppleMusicWin_...!App`).
    pub app_id: String,
    pub title: String,
    pub artist: String,
    pub album: String,
    pub has_thumbnail: bool,
    pub state: PlaybackState,
    pub controls: Controls,
    pub position_ms: i64,
    pub duration_ms: i64,
    /// Sessão que o Windows considera atual (modo "automática geral").
    pub is_current: bool,
}

/// Acesso às sessões de mídia do Windows.
pub struct MediaSessions {
    manager: Manager,
}

impl MediaSessions {
    pub fn new() -> windows::core::Result<Self> {
        Ok(Self {
            manager: Manager::RequestAsync()?.join()?,
        })
    }

    /// Envia um comando à sessão do aplicativo. Retorna `false` se o player recusou
    /// ou se não há sessão com esse identificador.
    pub fn control(&self, app_id: &str, action: Control) -> windows::core::Result<bool> {
        for s in self.manager.GetSessions()? {
            if hs(&s.SourceAppUserModelId()?).eq_ignore_ascii_case(app_id) {
                let op = match action {
                    Control::Play => s.TryPlayAsync()?,
                    Control::Pause => s.TryPauseAsync()?,
                    Control::Next => s.TrySkipNextAsync()?,
                    Control::Previous => s.TrySkipPreviousAsync()?,
                    Control::Shuffle(on) => s.TryChangeShuffleActiveAsync(on)?,
                    Control::Repeat(m) => {
                        use windows::Media::MediaPlaybackAutoRepeatMode as M;
                        s.TryChangeAutoRepeatModeAsync(match m {
                            1 => M::Track,
                            2 => M::List,
                            _ => M::None,
                        })?
                    }
                    // Em unidades de 100 ns.
                    Control::Seek(ms) => s.TryChangePlaybackPositionAsync(ms.max(0) * 10_000)?,
                };
                return op.join();
            }
        }
        Ok(false)
    }

    pub fn snapshot(&self) -> windows::core::Result<Vec<SessionSnapshot>> {
        let current_id = self
            .manager
            .GetCurrentSession()
            .and_then(|s| s.SourceAppUserModelId())
            .map(|h| hs(&h))
            .ok();
        let sessions = self.manager.GetSessions()?;
        let mut out = Vec::new();
        for s in sessions {
            out.push(read_session(&s, current_id.as_deref())?);
        }
        Ok(out)
    }
}

fn read_session(s: &Session, current_id: Option<&str>) -> windows::core::Result<SessionSnapshot> {
    let app_id = hs(&s.SourceAppUserModelId()?);
    let (title, artist, album, has_thumbnail) =
        match s.TryGetMediaPropertiesAsync().and_then(|op| op.join()) {
            Ok(p) => (
                p.Title().map(|h| hs(&h)).unwrap_or_default(),
                p.Artist().map(|h| hs(&h)).unwrap_or_default(),
                p.AlbumTitle().map(|h| hs(&h)).unwrap_or_default(),
                p.Thumbnail().is_ok(),
            ),
            // Metadados ausentes não derrubam a sessão (estado "Sem metadados").
            Err(_) => Default::default(),
        };
    let info = s.GetPlaybackInfo().ok();
    let state = info
        .as_ref()
        .and_then(|i| i.PlaybackStatus().ok())
        .map(PlaybackState::from)
        .unwrap_or(PlaybackState::Unknown);
    let controls = info
        .as_ref()
        .and_then(|i| i.Controls().ok())
        .map(|c| Controls {
            play: c.IsPlayEnabled().unwrap_or(false),
            pause: c.IsPauseEnabled().unwrap_or(false),
            next: c.IsNextEnabled().unwrap_or(false),
            previous: c.IsPreviousEnabled().unwrap_or(false),
            shuffle: c.IsShuffleEnabled().unwrap_or(false),
            repeat: c.IsRepeatEnabled().unwrap_or(false),
            seek: c.IsPlaybackPositionEnabled().unwrap_or(false),
            ..Default::default()
        })
        .map(|mut c| {
            if let Some(i) = &info {
                c.shuffle_on = i.IsShuffleActive().and_then(|r| r.Value()).unwrap_or(false);
                c.repeat_mode = match i.AutoRepeatMode().and_then(|r| r.Value()) {
                    Ok(windows::Media::MediaPlaybackAutoRepeatMode::Track) => 1,
                    Ok(windows::Media::MediaPlaybackAutoRepeatMode::List) => 2,
                    _ => 0,
                };
            }
            c
        })
        .unwrap_or_default();
    let (position_ms, duration_ms) = s
        .GetTimelineProperties()
        .map(|t| {
            let mut pos = t.Position().map(|d| d.duration / 10_000).unwrap_or(0);
            let end = t.EndTime().map(|d| d.duration / 10_000).unwrap_or(0);
            // A posição é a do último aviso do player; tocando, ela andou desde então.
            if state == PlaybackState::Playing
                && let Ok(updated) = t.LastUpdatedTime()
                && updated.universal_time > 0
            {
                let elapsed = (now_filetime() - updated.universal_time) / 10_000;
                if (0..6 * 3_600_000).contains(&elapsed) {
                    pos += elapsed;
                }
            }
            if end > 0 {
                pos = pos.min(end);
            }
            (pos, end)
        })
        .unwrap_or((0, 0));
    Ok(SessionSnapshot {
        is_current: current_id == Some(app_id.as_str()),
        app_id,
        title,
        artist,
        album,
        has_thumbnail,
        state,
        controls,
        position_ms,
        duration_ms,
    })
}

/// Agora, em intervalos de 100 ns desde 1601 (o relógio do `DateTime` do WinRT).
fn now_filetime() -> i64 {
    const UNIX_TO_1601_S: i64 = 11_644_473_600;
    let unix = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_nanos() as i64 / 100)
        .unwrap_or(0);
    unix + UNIX_TO_1601_S * 10_000_000
}

fn hs(h: &windows::core::HSTRING) -> String {
    String::from_utf16_lossy(h)
}

impl MediaSessions {
    /// Imagem da capa da faixa atual (PNG ou JPEG, como o player entregou).
    pub fn thumbnail(&self, app_id: &str) -> windows::core::Result<Option<Vec<u8>>> {
        for s in self.manager.GetSessions()? {
            if hs(&s.SourceAppUserModelId()?).eq_ignore_ascii_case(app_id) {
                return read_thumbnail(&s);
            }
        }
        Ok(None)
    }
}

fn read_thumbnail(s: &Session) -> windows::core::Result<Option<Vec<u8>>> {
    use windows::Storage::Streams::DataReader;
    let Ok(props) = s.TryGetMediaPropertiesAsync().and_then(|op| op.join()) else {
        return Ok(None);
    };
    let Ok(reference) = props.Thumbnail() else {
        return Ok(None);
    };
    let stream = reference.OpenReadAsync()?.join()?;
    let size = stream.Size()? as u32;
    if size == 0 {
        return Ok(None);
    }
    let reader = DataReader::CreateDataReader(&stream)?;
    reader.LoadAsync(size)?.join()?;
    let mut bytes = vec![0u8; size as usize];
    reader.ReadBytes(&mut bytes)?;
    Ok(Some(bytes))
}

/// Mudança observada nas sessões de mídia.
#[derive(Debug, Clone)]
pub enum MediaEvent {
    /// Um player abriu uma sessão.
    Added(SessionSnapshot),
    /// A sessão terminou (player fechado ou parou de publicar).
    Removed { app_id: String },
    /// Título, artista, álbum ou capa mudaram. `thumbnail` traz a capa, se houver.
    Track {
        session: SessionSnapshot,
        thumbnail: Option<Vec<u8>>,
    },
    /// Reproduzindo, pausado etc., ou mudaram os comandos aceitos.
    State {
        app_id: String,
        state: PlaybackState,
        controls: Controls,
        position_ms: i64,
    },
    /// Mudou a sessão que o Windows considera atual (`None` = nenhuma).
    Current(Option<String>),
    /// A posição pulou (o usuário avançou ou voltou a faixa). Também chega
    /// junto de `Track` e `State`, via `SessionSnapshot` e `position_ms`.
    Position { app_id: String, position_ms: i64 },
}

/// Observa as sessões de mídia numa thread própria e entrega [`MediaEvent`]s.
///
/// Reage aos eventos do Windows e, como segurança, relê tudo a cada 2 s.
/// Ao iniciar, emite `Added` e `Track` para as sessões já abertas.
pub struct MediaWatcher {
    events: std::sync::mpsc::Receiver<MediaEvent>,
    commands: std::sync::mpsc::Sender<(String, Control)>,
    stop: std::sync::Arc<std::sync::atomic::AtomicBool>,
    wake: std::sync::mpsc::Sender<()>,
    thread: Option<std::thread::JoinHandle<()>>,
}

impl MediaWatcher {
    pub fn start() -> windows::core::Result<Self> {
        use std::sync::atomic::AtomicBool;
        use std::sync::{Arc, mpsc};
        let (tx, events) = mpsc::channel();
        let (wake, wake_rx) = mpsc::channel::<()>();
        let (commands, commands_rx) = mpsc::channel::<(String, Control)>();
        let (ready_tx, ready_rx) = mpsc::channel();
        let stop = Arc::new(AtomicBool::new(false));
        let flag = stop.clone();
        let waker = wake.clone();
        let thread = std::thread::Builder::new()
            .name("sessoes-de-midia".into())
            .spawn(move || match MediaSessions::new() {
                Ok(sessions) => {
                    let _ = ready_tx.send(Ok(()));
                    watch(sessions, tx, wake_rx, commands_rx, waker, flag);
                }
                Err(e) => {
                    let _ = ready_tx.send(Err(e));
                }
            })
            .map_err(|e| windows::core::Error::new(windows::core::HRESULT(-1), e.to_string()))?;
        ready_rx.recv().unwrap_or_else(|_| {
            Err(windows::core::Error::new(
                windows::core::HRESULT(-1),
                "thread de mídia encerrou",
            ))
        })?;
        Ok(Self {
            events,
            commands,
            stop,
            wake,
            thread: Some(thread),
        })
    }

    /// Envia um comando ao player sem bloquear quem chama; o resultado aparece
    /// como evento quando o player reagir.
    pub fn control(&self, app_id: &str, action: Control) {
        let _ = self.commands.send((app_id.to_string(), action));
        let _ = self.wake.send(());
    }

    /// Próximo evento, sem bloquear.
    pub fn try_next(&self) -> Option<MediaEvent> {
        self.events.try_recv().ok()
    }

    /// Próximo evento, esperando até `timeout`.
    pub fn next_timeout(&self, timeout: std::time::Duration) -> Option<MediaEvent> {
        self.events.recv_timeout(timeout).ok()
    }
}

impl Drop for MediaWatcher {
    fn drop(&mut self) {
        self.stop.store(true, std::sync::atomic::Ordering::Relaxed);
        let _ = self.wake.send(());
        if let Some(t) = self.thread.take() {
            let _ = t.join();
        }
    }
}

/// Estado conhecido de uma sessão, para detectar o que mudou.
struct Known {
    track: (String, String, String, bool),
    state: PlaybackState,
    controls: Controls,
    /// Última posição vista e quando, para notar pulos.
    position: (i64, std::time::Instant),
}

fn track_key(s: &SessionSnapshot) -> (String, String, String, bool) {
    (
        s.title.clone(),
        s.artist.clone(),
        s.album.clone(),
        s.has_thumbnail,
    )
}

fn watch(
    sessions: MediaSessions,
    tx: std::sync::mpsc::Sender<MediaEvent>,
    wake_rx: std::sync::mpsc::Receiver<()>,
    commands: std::sync::mpsc::Receiver<(String, Control)>,
    waker: std::sync::mpsc::Sender<()>,
    stop: std::sync::Arc<std::sync::atomic::AtomicBool>,
) {
    use std::collections::{HashMap, HashSet};
    use std::sync::atomic::Ordering;
    use std::time::Duration;
    use windows::Foundation::TypedEventHandler;

    let ping = {
        let w = waker.clone();
        move || {
            let _ = w.send(());
        }
    };
    {
        let p = ping.clone();
        let _ = sessions
            .manager
            .SessionsChanged(&TypedEventHandler::new(move |_, _| {
                p();
                Ok(())
            }));
    }

    let mut known: HashMap<String, Known> = HashMap::new();
    // Sessões cujos eventos já assinamos (as assinaturas vivem enquanto a sessão existir).
    let mut subscribed: HashSet<String> = HashSet::new();
    // Sessão atual já anunciada (`Some(None)` = anunciado que não há nenhuma).
    let mut announced_current: Option<Option<String>> = None;
    while !stop.load(Ordering::Relaxed) {
        while let Ok((app_id, action)) = commands.try_recv() {
            if let Err(e) = sessions.control(&app_id, action) {
                eprintln!("comando {action:?} para {app_id} falhou: {e}");
            }
        }
        if let Ok(list) = sessions.manager.GetSessions() {
            let current_id = sessions
                .manager
                .GetCurrentSession()
                .and_then(|s| s.SourceAppUserModelId())
                .map(|h| hs(&h))
                .ok();
            let mut seen = HashSet::new();
            for s in list {
                let Ok(snap) = read_session(&s, current_id.as_deref()) else {
                    continue;
                };
                let id = snap.app_id.clone();
                seen.insert(id.clone());
                if subscribed.insert(id.clone()) {
                    let p1 = ping.clone();
                    let p2 = ping.clone();
                    let _ = s.MediaPropertiesChanged(&TypedEventHandler::new(move |_, _| {
                        p1();
                        Ok(())
                    }));
                    let _ = s.PlaybackInfoChanged(&TypedEventHandler::new(move |_, _| {
                        p2();
                        Ok(())
                    }));
                    let p3 = ping.clone();
                    let _ = s.TimelinePropertiesChanged(&TypedEventHandler::new(move |_, _| {
                        p3();
                        Ok(())
                    }));
                }
                let key = track_key(&snap);
                match known.get_mut(&id) {
                    None => {
                        let thumbnail = read_thumbnail(&s).ok().flatten();
                        known.insert(
                            id.clone(),
                            Known {
                                track: key,
                                state: snap.state,
                                controls: snap.controls,
                                position: (snap.position_ms, std::time::Instant::now()),
                            },
                        );
                        let _ = tx.send(MediaEvent::Added(snap.clone()));
                        let _ = tx.send(MediaEvent::Track {
                            session: snap,
                            thumbnail,
                        });
                    }
                    Some(k) => {
                        // Onde a faixa deveria estar se nada tivesse pulado.
                        let (last, at) = k.position;
                        let expected = if k.state == PlaybackState::Playing {
                            last + at.elapsed().as_millis() as i64
                        } else {
                            last
                        };
                        k.position = (snap.position_ms, std::time::Instant::now());
                        let jumped = (snap.position_ms - expected).abs() > 1500;
                        if k.track != key {
                            k.track = key;
                            let thumbnail = read_thumbnail(&s).ok().flatten();
                            let _ = tx.send(MediaEvent::Track {
                                session: snap.clone(),
                                thumbnail,
                            });
                        }
                        if k.state != snap.state || k.controls != snap.controls {
                            k.state = snap.state;
                            k.controls = snap.controls;
                            let _ = tx.send(MediaEvent::State {
                                app_id: id,
                                state: snap.state,
                                controls: snap.controls,
                                position_ms: snap.position_ms,
                            });
                        } else if jumped {
                            let _ = tx.send(MediaEvent::Position {
                                app_id: id,
                                position_ms: snap.position_ms,
                            });
                        }
                    }
                }
            }
            known.retain(|id, _| {
                let alive = seen.contains(id);
                if !alive {
                    let _ = tx.send(MediaEvent::Removed { app_id: id.clone() });
                }
                alive
            });
            subscribed.retain(|id| seen.contains(id));
            // Depois de `Added`, para a sessão anunciada já existir para quem recebe.
            if announced_current.as_ref() != Some(&current_id) {
                announced_current = Some(current_id.clone());
                let _ = tx.send(MediaEvent::Current(current_id));
            }
        }
        // Espera um evento do Windows ou 2 s; agrupa rajadas de eventos.
        if wake_rx.recv_timeout(Duration::from_secs(2)).is_ok() {
            std::thread::sleep(Duration::from_millis(30));
            while wake_rx.try_recv().is_ok() {}
        }
    }
}

impl MediaEvent {
    /// Aplicativo a que o evento se refere (`None` para [`MediaEvent::Current`]).
    pub fn app_id(&self) -> Option<&str> {
        match self {
            Self::Added(s) => Some(&s.app_id),
            Self::Removed { app_id }
            | Self::State { app_id, .. }
            | Self::Position { app_id, .. } => Some(app_id),
            Self::Track { session, .. } => Some(&session.app_id),
            Self::Current(_) => None,
        }
    }
}
