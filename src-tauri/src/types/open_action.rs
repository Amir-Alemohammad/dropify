use std::path::PathBuf;

use super::{PlayContext, TrackId};

/// Why a launch has nothing to play.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OpenRefusal {
    /// The files named are not audio formats Dropify plays.
    Unsupported,
    /// A supported audio file was named, but it does not exist.
    Missing,
}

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
    /// Nothing can be played; the user is told why.
    Ignore(OpenRefusal),
}
