//! Opens the audio of a song and hands out one part of it at a time.
//!
//! The signed address of the file stays in this crate. Dart only ever knows the
//! song's id, as the desktop renderer does: there the bytes go out over a
//! private URI scheme, here they go out over the bridge.

use super::{explain, Music};
use std::{ops::Range, sync::Mutex};
use ytmusic::{playback::StreamReader, VideoId};

/// The song that plays, the one after it and a few to go back to.
const KEPT: usize = 6;

#[derive(Clone)]
pub(crate) struct File {
    reader: StreamReader,
    mime: String,
}

impl File {
    pub(crate) fn mime(&self) -> &str {
        &self.mime
    }
    pub(crate) fn len(&self) -> u64 {
        self.reader.len()
    }
    pub(crate) async fn read(&self, part: Range<u64>) -> Result<Vec<u8>, String> {
        let bytes = self.reader.read_all(part).await.map_err(explain)?;
        Ok(bytes.to_vec())
    }
}

/// Recently opened songs, newest last.
#[derive(Default)]
pub(crate) struct OpenFiles(Mutex<Vec<(String, File)>>);

impl OpenFiles {
    fn get(&self, id: &str) -> Option<File> {
        let files = self.0.lock().ok()?;
        let found = files.iter().find(|(known, _)| known == id)?;
        Some(found.1.clone())
    }
    fn keep(&self, id: &str, file: File) {
        if let Ok(mut files) = self.0.lock() {
            files.retain(|(known, _)| known != id);
            files.push((id.to_owned(), file));
            if files.len() > KEPT {
                files.remove(0);
            }
        }
    }
    fn forget(&self) {
        if let Ok(mut files) = self.0.lock() {
            files.clear();
        }
    }
}

impl Music {
    pub(crate) async fn file(&self, id: &str) -> Result<File, String> {
        if let Some(file) = self.open.get(id) {
            return Ok(file);
        }
        let client = self.client()?;
        let video = VideoId::new(id).map_err(explain)?;
        let playback = client.playback(&video).await.map_err(explain)?;
        let format = playback
            .best_aac(None)
            .or(playback.audio.first())
            .ok_or("This song has no audio Feraxia can play.")?;
        let file = File {
            reader: client.stream(&video, format),
            mime: format.mime_type.clone(),
        };
        self.open.keep(id, file.clone());
        Ok(file)
    }

    /// Signing out drops what was open, so nothing of the last viewer is left
    /// to read.
    pub(crate) fn forget(&self) {
        self.open.forget();
    }
}
