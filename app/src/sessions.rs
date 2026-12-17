//! As sessões de mídia vistas pelos widgets: que fonte cada widget segue, que
//! player os atalhos controlam e a letra das faixas mostradas.

use std::collections::HashMap;
use std::time::{Duration, Instant};

use crate::i18n::Strings;
use crate::instance::Instance;
use crate::select::{Candidate, Mode};
use crate::source::Source;
use sonivitra_storage::Config;

/// Player que os atalhos de música controlam: o atual do Windows; senão,
/// algum que esteja tocando; senão, qualquer um aberto.
pub(crate) fn media_target<'a>(
    sources: &'a HashMap<String, Source>,
    windows_current: Option<&str>,
) -> Option<&'a Source> {
    let open = || sources.values().filter(|s| s.present && !s.is_demo());
    windows_current
        .and_then(|k| sources.get(k))
        .filter(|s| s.present)
        .or_else(|| open().find(|s| s.state == sonivitra_media::PlaybackState::Playing))
        .or_else(|| open().next())
}

/// Aplicativos com sessão de mídia agora, em ordem alfabética.
pub(crate) fn known_apps(sources: &HashMap<String, Source>) -> Vec<String> {
    let mut apps: Vec<String> = sources
        .values()
        .filter(|s| s.present)
        .map(|s| s.app_id().to_string())
        .collect();
    apps.sort_by_key(|a| a.to_lowercase());
    apps
}

/// Busca a letra das faixas que algum widget mostra e entrega as respostas.
pub(crate) fn update_lyrics(
    fetcher: &mut Option<sonivitra_lyrics::Fetcher>,
    config: &Config,
    strings: &Strings,
    sources: &mut HashMap<String, Source>,
    widgets: &mut [Instance],
) {
    use sonivitra_lyrics::Error;
    let wanted = |key: &str| {
        widgets
            .iter()
            .any(|w| w.shows_lyrics() && w.source_key.as_deref() == Some(key))
    };
    let mut changed: Vec<String> = Vec::new();
    for (key, s) in sources.iter_mut() {
        if !wanted(key) || s.is_demo() {
            continue;
        }
        if !config.lyrics.enabled {
            let note = Some(strings.get("lyrics.off").to_string());
            if s.now.lyrics.is_some() || s.now.lyrics_note != note {
                s.now.lyrics = None;
                s.now.lyrics_note = note;
                s.now.lyrics_note_brief = false;
                s.lyrics_query = None;
                changed.push(key.clone());
            }
            continue;
        }
        // Tempos por palavra quando algum widget acende as sílabas.
        let prefer_words = config.widgets.iter().any(|w| {
            let l = config.lyrics_of(w);
            l.word_sync != "off" || l.line_words() != "off"
        });
        let q = s.lyrics_query().map(|q| sonivitra_lyrics::Query {
            prefer_words,
            only: sonivitra_lyrics::Provider::parse(&config.lyrics.source),
            ..q
        });
        let retry = s.lyrics_retry.is_some_and(|t| Instant::now() >= t);
        if q == s.lyrics_query && !retry {
            continue;
        }
        s.lyrics_query = q.clone();
        s.lyrics_retry = None;
        s.now.lyrics = None;
        s.now.lyrics_note = None;
        changed.push(key.clone());
        let Some(q) = q else { continue };
        let f = fetcher.get_or_insert_with(|| {
            sonivitra_lyrics::Fetcher::start(format!("Sonivitra v{}", env!("CARGO_PKG_VERSION")))
        });
        match f.get(&q) {
            Some(outcome) => apply_lyrics(s, outcome, strings),
            None => {
                s.now.lyrics_note = Some(strings.get("lyrics.searching").to_string());
                s.now.lyrics_note_brief = false;
            }
        }
    }
    if let Some(f) = fetcher {
        for (q, outcome) in f.take() {
            if matches!(&outcome, Err(Error::Unavailable(m)) if m == "substituído") {
                continue;
            }
            for (key, s) in sources.iter_mut() {
                if s.lyrics_query.as_ref() == Some(&q) {
                    match &outcome {
                        Ok(l) => println!(
                            "letra de \"{}\": {} linhas ({:?}) · {}",
                            q.title,
                            l.lines.len(),
                            l.sync,
                            l.provider
                        ),
                        Err(e) => println!(
                            "letra de \"{}\" ({} · {} · {} s): {e:?}",
                            q.title, q.artist, q.album, q.duration_s
                        ),
                    }
                    apply_lyrics(s, outcome.clone(), strings);
                    changed.push(key.clone());
                }
            }
        }
    }
    for w in widgets.iter_mut() {
        if w.source_key.as_ref().is_some_and(|k| changed.contains(k)) {
            w.invalidate();
        }
    }
}

pub(crate) fn apply_lyrics(s: &mut Source, outcome: sonivitra_lyrics::Outcome, strings: &Strings) {
    use sonivitra_lyrics::Error;
    let note = |k: &str| Some(strings.get(k).to_string());
    s.now.lyrics_note_brief = true;
    match outcome {
        Ok(l) if l.instrumental => {
            s.now.lyrics = None;
            s.now.lyrics_note = note("lyrics.instrumental");
        }
        Ok(l) => {
            s.now.lyrics_credit = l.credit.as_ref().map(|c| {
                (
                    strings.fmt("lyrics.credit_from", &[("provider", l.provider)]),
                    strings.fmt("lyrics.credit_by", &[("name", c.by.as_str())]),
                )
            });
            s.now.lyrics = Some(l);
            s.now.lyrics_note = None;
        }
        Err(Error::NotFound) => {
            s.now.lyrics = None;
            s.now.lyrics_note = note("lyrics.not_found");
        }
        Err(Error::RateLimited(secs)) => {
            s.now.lyrics_note = note("lyrics.unavailable");
            s.lyrics_retry = Some(Instant::now() + Duration::from_secs(secs.max(5)));
        }
        Err(Error::Unavailable(_)) => {
            s.now.lyrics_note = note("lyrics.unavailable");
            s.lyrics_retry = Some(Instant::now() + Duration::from_secs(30));
        }
    }
}

/// Escolhe a fonte de cada widget e liga a captura só das fontes seguidas.
pub(crate) fn pick_sources(
    widgets: &mut [Instance],
    sources: &mut HashMap<String, Source>,
    windows_current: Option<&str>,
) {
    let candidates: Vec<Candidate> = sources
        .iter()
        .map(|(key, s)| Candidate {
            key,
            present: s.present,
            playing: s.state == sonivitra_media::PlaybackState::Playing,
            started: s.started,
        })
        .collect();
    let picks: Vec<Option<String>> = widgets
        .iter()
        .map(|w| {
            crate::select::choose(
                &w.mode,
                w.source_key.as_deref(),
                &candidates,
                windows_current,
            )
        })
        .collect();
    drop(candidates);
    for (w, pick) in widgets.iter_mut().zip(picks) {
        if w.source_key != pick {
            if !matches!(w.mode, Mode::Fixed(_)) {
                println!(
                    "\"{}\" agora segue {}",
                    w.name,
                    pick.as_deref().unwrap_or("nenhuma fonte")
                );
            }
            w.source_key = pick;
            w.invalidate();
        }
    }
    for (key, s) in sources.iter_mut() {
        s.set_wanted(
            widgets
                .iter()
                .any(|w| w.consumes() && w.source_key.as_ref() == Some(key)),
        );
    }
}
