//! Reaches YouTube Music for real, so these stay out of an ordinary run:
//! `cargo test -- --ignored`.
//!
//! They answer the only question that matters before any of the Android work:
//! whether the desktop's client, carried over whole, still finds a song and
//! hands back its audio from this process.

use feraxia_ytmusic::api::music::{self, SearchKind};
use serde_json::Value;

/// The first song in anything the answer holds.
fn first_track(found: &Value) -> Option<&Value> {
    let top = Some(&found["top"]).filter(|top| top["kind"] == "track");
    top.or_else(|| {
        found["shelves"].as_array()?.iter().find_map(|shelf| {
            shelf["items"]
                .as_array()?
                .iter()
                .find(|item| item["kind"] == "track")
        })
    })
}

#[test]
#[ignore = "reaches YouTube Music"]
fn a_search_finds_songs() {
    let answer = music::search_all("sheila on 7 dan".into()).expect("search");
    let found: Value = serde_json::from_str(&answer).expect("search answers JSON");
    let track = first_track(&found).expect("a search for a song finds a song");
    assert!(track["id"].as_str().is_some_and(|id| !id.is_empty()));
    assert!(track["title"].as_str().is_some_and(|t| !t.is_empty()));
}

#[test]
#[ignore = "reaches YouTube Music"]
fn a_filtered_search_pages_songs() {
    let answer = music::search("raisa".into(), SearchKind::Songs, None).expect("search");
    let page: Value = serde_json::from_str(&answer).expect("search answers JSON");
    let items = page["items"].as_array().expect("a page of items");
    assert!(!items.is_empty(), "a filtered search finds something");
    assert!(items.iter().all(|item| item["kind"] == "track"));
}

#[test]
#[ignore = "reaches YouTube Music"]
fn a_song_opens_and_reads_its_first_part() {
    let answer = music::search("sheila on 7 dan".into(), SearchKind::Songs, None).expect("search");
    let page: Value = serde_json::from_str(&answer).expect("search answers JSON");
    let id = page["items"][0]["id"]
        .as_str()
        .expect("a song to open")
        .to_owned();

    let file = music::open(id.clone()).expect("the song opens");
    assert!(file.length > 0, "a song has a length");
    assert!(
        file.mime.starts_with("audio/"),
        "the audio is audio, got {}",
        file.mime
    );

    let bytes = music::read(id.clone(), 0, 64 * 1024).expect("the first part reads");
    assert_eq!(bytes.len(), 64 * 1024, "a part of the asked-for size");

    // Opening the same song again costs no second request, and the part after
    // the first one continues rather than starting over.
    let next = music::read(id.clone(), 64 * 1024, 96 * 1024).expect("the second part reads");
    assert_eq!(next.len(), 32 * 1024);
    assert_ne!(next, bytes[..32 * 1024], "parts are not the same bytes");

    // A player is allowed to ask past the end.
    let past = music::read(id, file.length + 1, file.length + 100).expect("asking past the end");
    assert!(past.is_empty());
}

#[test]
#[ignore = "reaches YouTube Music"]
fn home_has_shelves_without_an_account() {
    let answer = music::home(None).expect("home");
    let page: Value = serde_json::from_str(&answer).expect("home answers JSON");
    let shelves = page["shelves"].as_array().expect("shelves");
    assert!(!shelves.is_empty(), "home is not empty without an account");
}
