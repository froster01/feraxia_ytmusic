//! What `model.rs` decides, checked without the network.
//!
//! The desktop keeps the same two tests in `src-tauri/src/music/tests/mod.rs`,
//! so the rule about videos cannot drift between the phone and the PC.

use super::*;
use serde_json::{json, to_value};
use ytmusic::{model as source, ChannelId};

fn row(id: Option<&str>) -> source::Track {
    let mut track = source::Track::default();
    track.video_id = id.map(|id| VideoId::new(id).unwrap());
    track.title = "Lullabies".into();
    track.available = true;
    track.duration = Some(std::time::Duration::from_millis(245_500));
    track.artists = vec![source::ArtistRef {
        name: "Yuna".into(),
        id: Some(ChannelId::new("UC123").unwrap()),
    }];
    track
}

#[test]
fn videos_and_episodes_are_left_out_of_shelves_and_of_queues() {
    let mut video = row(Some("abc-123"));
    video.kind = source::TrackKind::Video;
    let mut episode = row(Some("ghi-789"));
    episode.kind = source::TrackKind::Episode;
    let mut shelf = source::Shelf::default();
    shelf.items = vec![source::Item::Track(video.clone())];
    let page = source::Page {
        items: vec![shelf],
        next: None,
    };
    let value = to_value(Shelves::new(None, page)).unwrap();
    assert_eq!(value["shelves"], json!([]));
    let page = source::Page {
        items: vec![video, episode, row(Some("def-456"))],
        next: None,
    };
    let value = to_value(Tracks::from(page)).unwrap();
    assert_eq!(value["tracks"].as_array().unwrap().len(), 1);
    assert_eq!(value["tracks"][0]["id"], "def-456");
}

#[test]
fn a_thin_part_of_a_queue_keeps_its_songs_and_takes_the_newer_token() {
    let part = |id, token: Option<&str>| {
        Tracks::from(source::Page {
            items: vec![row(Some(id))],
            next: token.map(Continuation::from_token),
        })
    };
    let mut queue = part("abc-123", Some("more"));
    assert_eq!(queue.songs(), 1);
    assert_eq!(
        queue.more().as_ref().map(Continuation::as_str),
        Some("more")
    );
    queue.add(part("def-456", None));
    assert_eq!(queue.songs(), 2);
    assert!(queue.more().is_none());
    let value = to_value(queue).unwrap();
    assert_eq!(value["tracks"][1]["id"], "def-456");
    assert_eq!(value["next"], json!(null));
}
