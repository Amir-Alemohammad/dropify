/// One artist name in [`super::KnownArtists`]: its normalized form for matching and the
/// spelling shown to the user.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct KnownArtist {
    pub normalized: String,
    pub display: String,
}
