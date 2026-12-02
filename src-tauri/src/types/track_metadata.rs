/// Tag and guessed values read for one file, ready to store.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct TrackMetadata {
    pub title: Option<String>,
    pub artist: Option<String>,
    pub album: Option<String>,
    pub duration_ms: u64,
    pub bitrate: Option<u32>,
    pub has_cover: bool,
    pub guessed_title: Option<String>,
    pub guessed_artist: Option<String>,
}
