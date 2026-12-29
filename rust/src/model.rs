//! The shapes the renderer gets. Mirrored in `src/features/music/types.ts`.

use super::Browse;
use serde::Serialize;
use ytmusic::{
    model, AlbumPage, ArtistPage, Charts, MoodGroup, PlaylistId, PlaylistPage, SearchOverview,
};

/// Large enough for a page header; the image host scales it.
const COVER: u32 = 480;

#[derive(Clone, Serialize)]
pub(crate) struct Named {
    name: String,
    id: Option<String>,
}

#[derive(Clone, Serialize)]
pub(crate) struct Track {
    id: String,
    title: String,
    artists: Vec<Named>,
    album: Option<Named>,
    /// Seconds.
    duration: Option<f64>,
    cover: Option<String>,
    explicit: bool,
    available: bool,
}

#[derive(Serialize)]
pub(crate) struct Card {
    id: String,
    title: String,
    subtitle: String,
    cover: Option<String>,
}

#[derive(Serialize)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub(crate) enum Item {
    Track(Track),
    Album(Card),
    Artist(Card),
    Playlist(Card),
}

#[derive(Serialize)]
pub(crate) struct Shelf {
    title: String,
    items: Vec<Item>,
    more: Option<Browse>,
}

#[derive(Serialize)]
pub(crate) struct Shelves {
    title: Option<String>,
    shelves: Vec<Shelf>,
    next: Option<String>,
}

#[derive(Serialize)]
pub(crate) struct ItemPage {
    items: Vec<Item>,
    next: Option<String>,
}

#[derive(Serialize)]
pub(crate) struct Mood {
    title: String,
    target: Browse,
}

#[derive(Serialize)]
pub(crate) struct Moods {
    moods: Vec<Mood>,
    genres: Vec<Mood>,
}

#[derive(Serialize)]
pub(crate) struct TopArtists {
    /// Two letters, or `ZZ` for the whole world.
    country: Option<String>,
    artists: Vec<Item>,
}

#[derive(Serialize)]
pub(crate) struct Tracks {
    tracks: Vec<Track>,
    next: Option<String>,
}

#[derive(Serialize)]
pub(crate) struct SearchAll {
    top: Option<Item>,
    shelves: Vec<Shelf>,
}

/// An album or a playlist.
#[derive(Serialize)]
pub(crate) struct Collection {
    id: String,
    title: String,
    artists: Vec<Named>,
    detail: Option<String>,
    description: Option<String>,
    cover: Option<String>,
    tracks: Vec<Track>,
    next: Option<String>,
}

#[derive(Serialize)]
pub(crate) struct Artist {
    id: String,
    name: String,
    audience: Option<String>,
    description: Option<String>,
    cover: Option<String>,
    shelves: Vec<Shelf>,
}

#[derive(Serialize)]
pub(crate) struct LyricLine {
    /// Seconds. Missing in lyrics without times.
    pub(super) start: Option<f64>,
    pub(super) text: String,
}

#[derive(Serialize)]
pub(crate) struct Lyrics {
    pub(super) synced: bool,
    pub(super) source: Option<String>,
    pub(super) lines: Vec<LyricLine>,
}

fn cover(thumbnails: &[model::Thumbnail]) -> Option<String> {
    model::thumbnail_at_least(thumbnails, COVER).map(|image| image.at_size(COVER))
}

fn token(next: Option<model::Continuation>) -> Option<String> {
    next.map(|next| next.as_str().to_owned())
}

fn artists(list: Vec<model::ArtistRef>) -> Vec<Named> {
    list.into_iter()
        .map(|artist| Named {
            name: artist.name,
            id: artist.id.map(Into::into),
        })
        .collect()
}

fn names(list: &[model::ArtistRef]) -> String {
    let names: Vec<_> = list.iter().map(|artist| artist.name.as_str()).collect();
    names.join(", ")
}

/// A deleted entry has no id and cannot be shown or played.
fn track(track: model::Track) -> Option<Track> {
    Some(Track {
        id: track.video_id?.into(),
        cover: cover(&track.thumbnails),
        title: track.title,
        artists: artists(track.artists),
        album: track.album.map(|album| Named {
            name: album.title,
            id: album.id.map(Into::into),
        }),
        duration: track.duration.map(|length| length.as_secs_f64()),
        explicit: track.explicit,
        available: track.available,
    })
}

/// Music mode plays songs. A music video, a video of a member and a podcast episode are left out,
/// because the sound of a video is not the recording the song is.
fn is_song(track: &model::Track) -> bool {
    !matches!(
        track.kind,
        model::TrackKind::Episode | model::TrackKind::Video
    )
}

fn tracks(list: Vec<model::Track>) -> Vec<Track> {
    list.into_iter().filter(is_song).filter_map(track).collect()
}

fn album(album: model::Album) -> Card {
    let kind = match album.kind {
        model::AlbumKind::Single => "Single",
        model::AlbumKind::Ep => "EP",
        model::AlbumKind::Audiobook => "Audiobook",
        _ => "Album",
    };
    let mut facts = vec![kind.to_owned(), names(&album.artists)];
    facts.extend(album.year);
    facts.retain(|fact| !fact.is_empty());
    Card {
        id: album.id.into(),
        title: album.title,
        subtitle: facts.join(" · "),
        cover: cover(&album.thumbnails),
    }
}

/// Every list of Music mode shows songs only, so a playlist or a queue can have fewer rows than
/// YouTube Music shows for it.
fn item(item: model::Item) -> Option<Item> {
    Some(match item {
        model::Item::Track(row) if is_song(&row) => Item::Track(track(row)?),
        model::Item::Album(row) => Item::Album(album(row)),
        model::Item::Artist(row) => Item::Artist(Card {
            id: row.id.into(),
            title: row.name,
            subtitle: row.audience.unwrap_or_else(|| "Artist".into()),
            cover: cover(&row.thumbnails),
        }),
        model::Item::Playlist(row) => Item::Playlist(Card {
            id: row.id.into(),
            title: row.title,
            subtitle: row
                .description
                .or(row.author.map(|author| author.name))
                .unwrap_or_else(|| "Playlist".into()),
            cover: cover(&row.thumbnails),
        }),
        // Podcasts are not part of Music mode.
        _ => return None,
    })
}

fn items(list: Vec<model::Item>) -> Vec<Item> {
    list.into_iter().filter_map(item).collect()
}

fn browse(target: model::BrowseTarget) -> Browse {
    Browse {
        browse_id: target.browse_id,
        params: target.params,
    }
}

fn shelves(list: impl IntoIterator<Item = model::Shelf>) -> Vec<Shelf> {
    list.into_iter()
        .map(|shelf| Shelf {
            title: shelf.title,
            items: items(shelf.items),
            more: shelf.more.map(browse),
        })
        .filter(|shelf| !shelf.items.is_empty())
        .collect()
}

impl Shelves {
    pub(super) fn new(title: Option<String>, page: model::Page<model::Shelf>) -> Self {
        Self {
            title,
            shelves: shelves(page.items),
            next: token(page.next),
        }
    }
}

impl From<model::Page<model::Item>> for ItemPage {
    fn from(page: model::Page<model::Item>) -> Self {
        Self {
            items: items(page.items),
            next: token(page.next),
        }
    }
}

impl From<model::Page<model::Track>> for Tracks {
    fn from(page: model::Page<model::Track>) -> Self {
        Self {
            tracks: tracks(page.items),
            next: token(page.next),
        }
    }
}

impl Tracks {
    /// The rows the renderer gets. A part of a queue can hold mostly videos and carry few.
    pub(super) fn songs(&self) -> usize {
        self.tracks.len()
    }
    /// Where the next part of the same queue starts.
    pub(super) fn more(&self) -> Option<model::Continuation> {
        self.next.clone().map(model::Continuation::from_token)
    }
    /// Keeps these rows and continues where the newer part ends.
    pub(super) fn add(&mut self, part: Self) {
        self.tracks.extend(part.tracks);
        self.next = part.next;
    }
}

impl From<SearchOverview> for SearchAll {
    fn from(found: SearchOverview) -> Self {
        Self {
            top: found.top.and_then(item),
            shelves: shelves(found.shelves),
        }
    }
}

impl From<Vec<MoodGroup>> for Moods {
    fn from(groups: Vec<MoodGroup>) -> Self {
        let mut found = Self {
            moods: Vec::new(),
            genres: Vec::new(),
        };
        for group in groups {
            let list = if group.title.starts_with("Mood") {
                &mut found.moods
            } else {
                &mut found.genres
            };
            list.extend(group.moods.into_iter().map(|mood| Mood {
                title: mood.title,
                target: browse(mood.target),
            }));
        }
        found
    }
}

impl From<Charts> for TopArtists {
    fn from(charts: Charts) -> Self {
        let artists = charts.shelves.into_iter().flat_map(|shelf| shelf.items);
        Self {
            country: charts
                .countries
                .into_iter()
                .find(|country| country.selected)
                .map(|country| country.code),
            artists: artists
                .filter(|item| matches!(item, model::Item::Artist(_)))
                .filter_map(item)
                .collect(),
        }
    }
}

impl From<AlbumPage> for Collection {
    fn from(page: AlbumPage) -> Self {
        let art = cover(&page.album.thumbnails);
        let named = Named {
            name: page.album.title.clone(),
            id: Some(page.album.id.as_str().to_owned()),
        };
        let by = artists(page.album.artists);
        // The rows of an album page leave out what the header already says.
        let mut rows = tracks(page.tracks);
        for row in &mut rows {
            row.cover = art.clone();
            row.album = Some(named.clone());
            if row.artists.is_empty() {
                row.artists = by.clone();
            }
        }
        Self {
            id: page.album.id.into(),
            title: page.album.title,
            artists: by,
            detail: page.album.year,
            description: page.description,
            cover: art,
            tracks: rows,
            next: None,
        }
    }
}

impl From<PlaylistPage> for Collection {
    fn from(page: PlaylistPage) -> Self {
        Self {
            id: page.playlist.id.into(),
            title: page.playlist.title,
            artists: Vec::new(),
            detail: page.playlist.author.map(|author| author.name),
            description: page.playlist.description,
            cover: cover(&page.playlist.thumbnails),
            tracks: tracks(page.tracks.items),
            next: token(page.tracks.next),
        }
    }
}

impl Collection {
    pub(super) fn mix(id: PlaylistId, list: Vec<model::Track>) -> Self {
        let tracks = tracks(list);
        Self {
            id: id.into(),
            title: "Mix".into(),
            artists: Vec::new(),
            detail: None,
            description: None,
            cover: tracks.first().and_then(|track| track.cover.clone()),
            tracks,
            next: None,
        }
    }
}

impl From<ArtistPage> for Artist {
    fn from(page: ArtistPage) -> Self {
        Self {
            id: page.artist.id.into(),
            name: page.artist.name,
            audience: page.artist.audience,
            description: page.description,
            cover: cover(&page.artist.thumbnails),
            shelves: shelves(page.shelves.into_iter().map(|entry| entry.shelf)),
        }
    }
}

impl From<ytmusic::Lyrics> for Lyrics {
    fn from(lyrics: ytmusic::Lyrics) -> Self {
        Self {
            synced: lyrics.is_synced(),
            source: lyrics.source,
            lines: lyrics
                .lines
                .into_iter()
                .map(|line| LyricLine {
                    start: line.start.map(|start| start.as_secs_f64()),
                    text: line.text,
                })
                .collect(),
        }
    }
}
