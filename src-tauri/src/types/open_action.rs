use std::path::PathBuf;

use super::{PlayContext, TrackId};

/// What to do with the files a launch asked to open (FR-010-3).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum OpenAction {
    /// The file is a library track: play it within the tracks of its own folder.
    PlayInFolder {
        context: PlayContext,
        start: TrackId,
    },
    /// The file is outside the library: play it alone, never adding it to the library.
    PlayExternal { path: PathBuf },
    /// No supported, existing audio file was asked for.
    Ignore,
}
