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
    let state = s
        .GetPlaybackInfo()
        .and_then(|i| i.PlaybackStatus())
        .map(PlaybackState::from)
        .unwrap_or(PlaybackState::Unknown);
    let (position_ms, duration_ms) = s
        .GetTimelineProperties()
        .map(|t| {
            let pos = t.Position().map(|d| d.duration / 10_000).unwrap_or(0);
            let end = t.EndTime().map(|d| d.duration / 10_000).unwrap_or(0);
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
        position_ms,
        duration_ms,
    })
}

fn hs(h: &windows::core::HSTRING) -> String {
    String::from_utf16_lossy(h)
}
