use crate::types::TrackMetadata;

/// A file prepared for writing: its fingerprint and tag values.
pub struct ReadFile {
    pub fingerprint: String,
    pub meta: TrackMetadata,
}
