//! Lyrics with times from LRCLIB, for songs where YouTube Music has only the words.
//!
//! LRCLIB is an open database without accounts. It gets the title and the artist of the song.

use super::model::{LyricLine, Lyrics};
use serde::Deserialize;
use std::{sync::OnceLock, time::Duration};

const SEARCH: &str = "https://lrclib.net/api/search";
/// The words are already there, so the times may not hold them up for long.
const PATIENCE: Duration = Duration::from_secs(6);
/// Another recording of a song has other times. Seconds.
const CLOSE_ENOUGH: f64 = 3.;

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct Entry {
    artist_name: String,
    duration: Option<f64>,
    synced_lyrics: Option<String>,
}

/// Letters and digits only, so "Aufahanie - Topic" still holds "aufahanie".
fn plain(text: &str) -> String {
    text.chars()
        .filter(|c| c.is_alphanumeric())
        .flat_map(char::to_lowercase)
        .collect()
}

/// The title without "(Official Music Video)", "[Lirik]" or "(feat. ...)".
pub(super) fn bare_title(title: &str) -> &str {
    let end = title.find(['(', '[']).unwrap_or(title.len());
    let bare = title[..end].trim();
    if bare.is_empty() {
        title.trim()
    } else {
        bare
    }
}

/// `[01:02.50] words`. A line that is sung more than once can carry several times.
pub(super) fn parse(text: &str) -> Vec<LyricLine> {
    let mut lines = Vec::new();
    for row in text.lines() {
        let mut rest = row.trim();
        let mut starts = Vec::new();
        while let Some((stamp, after)) = rest
            .strip_prefix('[')
            .and_then(|inner| inner.split_once(']'))
        {
            let time = stamp.split_once(':').and_then(|(minutes, seconds)| {
                let minutes = minutes.parse::<u32>().ok()?;
                let seconds = seconds.parse::<f64>().ok()?;
                (0. ..60.)
                    .contains(&seconds)
                    .then(|| f64::from(minutes) * 60. + seconds)
            });
            // Anything else in brackets is a tag such as [ar:...], or part of the words.
            let Some(time) = time else { break };
            starts.push(time);
            rest = after.trim_start();
        }
        lines.extend(starts.into_iter().map(|start| LyricLine {
            start: Some(start),
            text: rest.to_owned(),
        }));
    }
    lines.sort_by(|a, b| {
        a.start
            .partial_cmp(&b.start)
            .unwrap_or(std::cmp::Ordering::Equal)
    });
    lines
}

/// The entry by the same artist whose length is the closest to the song that plays.
pub(super) fn choose(entries: Vec<Entry>, artist: &str, duration: f64) -> Option<Lyrics> {
    let artist = plain(artist);
    let distance = |entry: &Entry| entry.duration.map(|length| (length - duration).abs());
    let best = entries
        .into_iter()
        .filter(|entry| {
            let by = plain(&entry.artist_name);
            !by.is_empty() && !artist.is_empty() && (by.contains(&artist) || artist.contains(&by))
        })
        .filter(|entry| entry.synced_lyrics.is_some())
        .filter(|entry| distance(entry).is_some_and(|off| off <= CLOSE_ENOUGH))
        .min_by(|a, b| {
            distance(a)
                .partial_cmp(&distance(b))
                .unwrap_or(std::cmp::Ordering::Equal)
        })?;
    let lines = parse(&best.synced_lyrics?);
    (lines.len() > 1).then(|| Lyrics {
        synced: true,
        source: Some("Source: LRCLIB".into()),
        lines,
    })
}

fn client() -> Option<&'static reqwest::Client> {
    static CLIENT: OnceLock<Option<reqwest::Client>> = OnceLock::new();
    CLIENT
        .get_or_init(|| {
            reqwest::Client::builder()
                .redirect(reqwest::redirect::Policy::none())
                .timeout(PATIENCE)
                .user_agent("desktop-music-player")
                .build()
                .ok()
        })
        .as_ref()
}

/// `None` also when LRCLIB does not answer: the words without times are still good.
pub(super) async fn find(title: &str, artist: &str, duration: f64) -> Option<Lyrics> {
    let query = [("track_name", bare_title(title)), ("artist_name", artist)];
    let url = reqwest::Url::parse_with_params(SEARCH, query).ok()?;
    let mut answer = client()?
        .get(url)
        .send()
        .await
        .ok()?
        .error_for_status()
        .ok()?;
    let mut body = Vec::new();
    while let Some(chunk) = answer.chunk().await.ok()? {
        if body.len() + chunk.len() > 2 * 1024 * 1024 {
            return None;
        }
        body.extend_from_slice(&chunk);
    }
    let entries = serde_json::from_slice(&body).ok()?;
    choose(entries, artist, duration)
}
