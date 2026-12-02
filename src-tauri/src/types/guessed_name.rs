/// Title and artist guessed from a file name (internal, not sent to the UI).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct GuessedName {
    pub title: Option<String>,
    pub artist: Option<String>,
}
