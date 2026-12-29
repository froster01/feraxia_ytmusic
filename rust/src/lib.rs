//! YouTube Music for Feraxia on Android.
//!
//! This is the desktop app's `src-tauri/src/music` module with Tauri taken out:
//! the same `ytmusic` client, the same shapes and the same words for a refusal,
//! so a song reads the same on a phone as it does on the PC. Keep the two
//! diffable — a change to either belongs in both.
//!
//! The catalogue crosses to Dart as JSON, as it already crosses the Tauri
//! boundary on the desktop. Audio does not cross as a link: Dart asks for byte
//! ranges and the address of the file stays in this crate.

pub mod api;
mod model;
mod source;
#[cfg(test)]
mod tests;
mod timed;

/// Written by `flutter_rust_bridge_codegen generate`. It has to be declared
/// here, and it has to stand after the doc comment above rather than before it.
mod frb_generated;

use model::{Artist, Collection, ItemPage, Lyrics, Moods, SearchAll, Shelves, TopArtists, Tracks};
use serde::{Deserialize, Serialize};
use std::sync::OnceLock;
use ytmusic::{
    model::{BrowseTarget, Continuation},
    AlbumId, ChannelId, Error, PlaylistId, SearchFilter, VideoId, WatchTarget, YtMusic,
};

const FAILED: &str = "Music is unavailable right now. Try again.";
/// Songs one radio answer tries to carry, so a queue of similar songs does not run dry.
const RADIO_ENOUGH: usize = 10;
/// How many further parts one radio answer may ask for. Each one is another request.
const RADIO_PARTS: usize = 3;

/// One client and one set of open songs for the whole process, as the desktop
/// app keeps one for the whole run.
fn music() -> &'static Music {
    static MUSIC: OnceLock<Music> = OnceLock::new();
    MUSIC.get_or_init(Music::default)
}

#[derive(Default)]
struct Music {
    client: OnceLock<YtMusic>,
    open: source::OpenFiles,
}

impl Music {
    /// One client for the whole run. It keeps the pace that YouTube Music allows.
    fn client(&self) -> Result<&YtMusic, String> {
        if let Some(client) = self.client.get() {
            return Ok(client);
        }
        let client = YtMusic::new().map_err(explain)?;
        Ok(self.client.get_or_init(|| client))
    }
}

/// The texts reach the member, so none of them holds an address or a parser name.
fn explain(error: Error) -> String {
    match error {
        Error::Network(_) | Error::Timeout => {
            "Couldn't reach YouTube Music. Check your connection and try again.".into()
        }
        Error::RateLimited { .. } => {
            "YouTube Music is limiting this connection. Wait a few minutes, then try again.".into()
        }
        Error::Unplayable { reason } => format!("This song can't be played: {reason}."),
        Error::NotFound | Error::InvalidId { .. } => {
            "This is no longer available on YouTube Music.".into()
        }
        Error::SignInRequired => "This needs a YouTube Music account.".into(),
        Error::Shape(_) => {
            "YouTube Music changed and Feraxia can't read it yet. Check for a Feraxia update."
                .into()
        }
        _ => FAILED.into(),
    }
}

/// What a shelf's "more" button opens.
#[derive(Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(crate) struct Browse {
    browse_id: String,
    params: Option<String>,
}

impl Music {
    async fn home(&self, next: Option<String>) -> Result<Shelves, String> {
        let client = self.client()?;
        let page = match next {
            Some(token) => client.home_next(&Continuation::from_token(token)).await,
            None => client.home().await.map(|home| home.shelves),
        };
        Ok(Shelves::new(None, page.map_err(explain)?))
    }

    async fn browse(&self, target: Browse) -> Result<Shelves, String> {
        let target = BrowseTarget {
            browse_id: target.browse_id,
            params: target.params,
        };
        let page = self.client()?.browse(&target).await.map_err(explain)?;
        Ok(Shelves::new(page.title, page.shelves))
    }

    async fn browse_next(&self, next: String) -> Result<Shelves, String> {
        let next = Continuation::from_token(next);
        let page = self.client()?.browse_next(&next).await.map_err(explain)?;
        Ok(Shelves::new(None, page))
    }

    async fn moods(&self) -> Result<Moods, String> {
        Ok(self.client()?.moods().await.map_err(explain)?.into())
    }

    /// The artists people play most in the country of this connection.
    async fn top_artists(&self) -> Result<TopArtists, String> {
        Ok(self.client()?.charts(None).await.map_err(explain)?.into())
    }

    async fn search_all(&self, query: String) -> Result<SearchAll, String> {
        let found = self.client()?.search_all(&query).await.map_err(explain)?;
        Ok(found.into())
    }

    async fn search(
        &self,
        query: String,
        filter: SearchFilter,
        next: Option<String>,
    ) -> Result<ItemPage, String> {
        let client = self.client()?;
        let page = match next {
            Some(token) => client.search_next(&Continuation::from_token(token)).await,
            None => client.search(&query, filter).await,
        };
        Ok(page.map_err(explain)?.into())
    }

    async fn album(&self, id: String) -> Result<Collection, String> {
        let id = AlbumId::new(id).map_err(explain)?;
        Ok(self.client()?.album(&id).await.map_err(explain)?.into())
    }

    async fn artist(&self, id: String) -> Result<Artist, String> {
        let id = ChannelId::new(id).map_err(explain)?;
        Ok(self.client()?.artist(&id).await.map_err(explain)?.into())
    }

    async fn playlist(&self, id: String) -> Result<Collection, String> {
        let client = self.client()?;
        let id = PlaylistId::new(id).map_err(explain)?;
        // A mix has no page of its own, only a queue.
        if id.is_generated() {
            let target = WatchTarget {
                playlist_id: Some(id.clone()),
                ..Default::default()
            };
            let queue = client.watch(&target).await.map_err(explain)?;
            return Ok(Collection::mix(id, queue.tracks.items));
        }
        Ok(client.playlist(&id).await.map_err(explain)?.into())
    }

    async fn playlist_next(&self, next: String) -> Result<Tracks, String> {
        let next = Continuation::from_token(next);
        let page = self.client()?.playlist_next(&next).await;
        Ok(page.map_err(explain)?.into())
    }

    /// Songs that go with one song. The first row is the song itself.
    ///
    /// A radio is often mostly music videos, which Music leaves out, so a thin
    /// part asks for the next one.
    async fn radio(&self, id: String, next: Option<String>) -> Result<Tracks, String> {
        let client = self.client()?;
        let page = match next {
            Some(token) => client.watch_next(&Continuation::from_token(token)).await,
            None => {
                let id = VideoId::new(id).map_err(explain)?;
                let queue = client.watch(&WatchTarget::song_radio(&id)).await;
                queue.map(|queue| queue.tracks)
            }
        };
        let mut queue = Tracks::from(page.map_err(explain)?);
        for _ in 0..RADIO_PARTS {
            if queue.songs() >= RADIO_ENOUGH {
                break;
            }
            let Some(token) = queue.more() else { break };
            // The songs already found are worth more than the error of one further part.
            let Ok(part) = client.watch_next(&token).await else {
                break;
            };
            queue.add(part.into());
        }
        Ok(queue)
    }

    async fn lyrics(
        &self,
        id: String,
        title: String,
        artist: String,
        duration: Option<f64>,
    ) -> Result<Option<Lyrics>, String> {
        let id = VideoId::new(id).map_err(explain)?;
        let found = self.client()?.lyrics(&id).await;
        let found = found.map(|lyrics| lyrics.map(Lyrics::from));
        if matches!(&found, Ok(Some(lyrics)) if lyrics.synced) {
            return Ok(found.unwrap_or_default());
        }
        if let Some(length) = duration {
            if let Some(timed) = timed::find(&title, &artist, length).await {
                return Ok(Some(timed));
            }
        }
        found.map_err(explain)
    }
}
