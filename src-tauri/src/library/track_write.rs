use crate::types::{FileEntry, TrackId, TrackMetadata};

/// One pending change to the `tracks` table, applied together with others in a transaction.
#[derive(Debug, Clone)]
pub enum TrackWrite {
    Insert {
        entry: FileEntry,
        fingerprint: String,
        meta: TrackMetadata,
    },
    Update {
        id: TrackId,
        entry: FileEntry,
        fingerprint: String,
        meta: TrackMetadata,
    },
    /// Gives a missing track's path up (to a placeholder) so another file can take it.
    ReleasePath { id: TrackId, new_path: String },
    /// Clears `missing_since` and points the track at this file.
    Restore { id: TrackId, entry: FileEntry },
}
