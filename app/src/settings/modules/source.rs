//! Nome da fonte de mídia de um widget (o aplicativo ou "geral").

use sonivitra_storage::Source as SourceConfig;

use crate::i18n::Strings;

/// Nome curto de um aplicativo: `Spotify.exe` → `Spotify`;
/// `AppleInc.AppleMusicWin_xxx!App` → `AppleMusicWin`.
pub fn app_label(app_id: &str) -> String {
    let base = app_id.split('!').next().unwrap_or(app_id);
    let base = if app_id.contains('!') {
        let family = base.split('_').next().unwrap_or(base);
        family.rsplit('.').next().unwrap_or(family)
    } else {
        base
    };
    let base = base
        .strip_suffix(".exe")
        .or_else(|| base.strip_suffix(".EXE"))
        .unwrap_or(base);
    base.to_string()
}

pub(crate) fn source_summary(source: &SourceConfig, s: &Strings) -> String {
    match source {
        SourceConfig::Fixed { app } => s.fmt("source.summary.fixed", &[("app", &app_label(app))]),
        SourceConfig::Filtered { apps } if apps.is_empty() => {
            s.get("source.summary.filtered_empty").to_string()
        }
        SourceConfig::Filtered { apps } => {
            let list: Vec<String> = apps.iter().map(|a| app_label(a)).collect();
            s.fmt("source.summary.filtered", &[("apps", &list.join(", "))])
        }
        SourceConfig::General => s.get("source.summary.general").to_string(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nome_curto_do_aplicativo() {
        assert_eq!(app_label("Spotify.exe"), "Spotify");
        assert_eq!(
            app_label("AppleInc.AppleMusicWin_nzyj5cx40ttqa!App"),
            "AppleMusicWin"
        );
        assert_eq!(app_label("Chrome"), "Chrome");
    }
}
