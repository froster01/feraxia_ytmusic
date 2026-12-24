//! What Dart may ask for.
//!
//! The catalogue answers as JSON, in the shapes `model.rs` writes and the
//! desktop renderer already reads, so one wire format serves both apps. A
//! refusal arrives as an exception carrying the member's own words, never a
//! parser name or an address.

use crate::{music, Browse};
use flutter_rust_bridge::frb;
use std::sync::OnceLock;
use tokio::runtime::Runtime;
use ytmusic::SearchFilter;

/// The bytes one answer carries, matching the desktop's `PART`. A player that
/// asks for the whole file still gets it a part at a time.
const PART: u64 = 1024 * 1024;

/// One runtime for the process. `flutter_rust_bridge` runs these functions on
/// its own worker threads, which are not a Tokio runtime, so every request
/// would otherwise fail for want of a reactor. More than one worker, because a
/// read waits on a request the same runtime has to drive.
fn runtime() -> &'static Runtime {
    static RUNTIME: OnceLock<Runtime> = OnceLock::new();
    RUNTIME
        .get_or_init(|| Runtime::new().expect("a music runtime is required for the whole process"))
}

fn fail(message: String) -> anyhow::Error {
    anyhow::Error::msg(message)
}

/// Serialization cannot fail for these shapes, and a member has no use for the
/// reason if it ever does.
fn finish<T: serde::Serialize>(result: Result<T, String>) -> anyhow::Result<String> {
    let value = result.map_err(fail)?;
    serde_json::to_string(&value).map_err(|_| fail(crate::FAILED.into()))
}

/// Which kind of result a search asks for. `Filter` on the desktop.
pub enum SearchKind {
    Songs,
    Albums,
    Artists,
    Playlists,
}

impl From<SearchKind> for SearchFilter {
    fn from(kind: SearchKind) -> Self {
        match kind {
            SearchKind::Songs => Self::Songs,
            SearchKind::Albums => Self::Albums,
            SearchKind::Artists => Self::Artists,
            SearchKind::Playlists => Self::CommunityPlaylists,
        }
    }
}

/// What a song's audio turned out to be. The address is not in it.
pub struct AudioFile {
    pub mime: String,
    pub length: u64,
}

#[frb(sync)]
pub fn part_size() -> u64 {
    PART
}

pub fn home(next: Option<String>) -> anyhow::Result<String> {
    finish(runtime().block_on(music().home(next)))
}

pub fn browse(browse_id: String, params: Option<String>) -> anyhow::Result<String> {
    let target = Browse { browse_id, params };
    finish(runtime().block_on(music().browse(target)))
}

pub fn browse_next(next: String) -> anyhow::Result<String> {
    finish(runtime().block_on(music().browse_next(next)))
}

pub fn moods() -> anyhow::Result<String> {
    finish(runtime().block_on(music().moods()))
}

pub fn top_artists() -> anyhow::Result<String> {
    finish(runtime().block_on(music().top_artists()))
}

pub fn search_all(query: String) -> anyhow::Result<String> {
    finish(runtime().block_on(music().search_all(query)))
}

pub fn search(query: String, kind: SearchKind, next: Option<String>) -> anyhow::Result<String> {
    finish(runtime().block_on(music().search(query, kind.into(), next)))
}

pub fn album(id: String) -> anyhow::Result<String> {
    finish(runtime().block_on(music().album(id)))
}

pub fn artist(id: String) -> anyhow::Result<String> {
    finish(runtime().block_on(music().artist(id)))
}

pub fn playlist(id: String) -> anyhow::Result<String> {
    finish(runtime().block_on(music().playlist(id)))
}

pub fn playlist_next(next: String) -> anyhow::Result<String> {
    finish(runtime().block_on(music().playlist_next(next)))
}

pub fn radio(id: String, next: Option<String>) -> anyhow::Result<String> {
    finish(runtime().block_on(music().radio(id, next)))
}

/// `null` when YouTube Music and LRCLIB both have nothing.
pub fn lyrics(
    id: String,
    title: String,
    artist: String,
    duration: Option<f64>,
) -> anyhow::Result<String> {
    finish(runtime().block_on(music().lyrics(id, title, artist, duration)))
}

/// Finds the audio file before the player asks for it, so a refusal has a
/// reason to show. Opening the same song again costs nothing.
pub fn open(id: String) -> anyhow::Result<AudioFile> {
    let file = runtime().block_on(music().file(&id)).map_err(fail)?;
    Ok(AudioFile {
        mime: file.mime().to_owned(),
        length: file.len(),
    })
}

/// One part of the file, `start` included and `end` excluded. A request past
/// the end, or one the wrong way round, is empty rather than an error: the
/// player is allowed to ask.
pub fn read(id: String, start: u64, end: u64) -> anyhow::Result<Vec<u8>> {
    let file = runtime().block_on(music().file(&id)).map_err(fail)?;
    let end = end.min(file.len()).min(start.saturating_add(PART));
    if start >= end {
        return Ok(Vec::new());
    }
    runtime().block_on(file.read(start..end)).map_err(fail)
}

/// Drops every open song. Sign-out calls this, so nothing of the last viewer
/// is left to read.
pub fn forget() -> anyhow::Result<()> {
    music().forget();
    Ok(())
}
