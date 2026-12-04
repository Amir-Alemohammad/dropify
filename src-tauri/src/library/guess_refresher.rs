use std::sync::Arc;

use super::{TrackRepository, TrackRow};
use crate::errors::AppError;
use crate::metadata::{KnownArtists, NameParser};
use crate::types::{GuessedName, TrackId};

/// Re-guesses names from file names after the known artists change, so a file scanned
/// before its artist was known still gets the known-artist split (FR-003-4). Uses only the
/// stored paths: no audio file is read.
pub struct GuessRefresher {
    repo: TrackRepository,
    parser: NameParser,
}

impl GuessRefresher {
    pub fn new(repo: TrackRepository, known_artists: Arc<KnownArtists>) -> Self {
        Self {
            repo,
            parser: NameParser::new(known_artists),
        }
    }

    /// Re-parses present tracks without a tag artist (the only ones the split can change)
    /// and stores the guesses that differ. Returns those tracks' ids.
    pub fn refresh(&self) -> Result<Vec<TrackId>, AppError> {
        let changed: Vec<(TrackId, GuessedName)> = self
            .repo
            .list_present()?
            .iter()
            .filter(|row| Self::lacks_tag_artist(row))
            .filter_map(|row| self.changed_guess(row))
            .collect();
        self.repo.update_guesses(&changed)?;
        Ok(changed.into_iter().map(|(id, _)| id).collect())
    }

    fn changed_guess(&self, row: &TrackRow) -> Option<(TrackId, GuessedName)> {
        let guess = self.parser.parse(row.file_name());
        let stored = (&row.guessed_title, &row.guessed_artist);
        (stored != (&guess.title, &guess.artist)).then_some((row.id, guess))
    }

    fn lacks_tag_artist(row: &TrackRow) -> bool {
        row.tag_artist
            .as_deref()
            .is_none_or(|artist| artist.trim().is_empty())
    }
}
