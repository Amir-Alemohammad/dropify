use crate::search::TextNormalizer;
use std::sync::RwLock;

/// Artists already in the library; the parser uses them to split names
/// that have no " - " separator.
#[derive(Debug, Default)]
pub struct KnownArtists {
    entries: RwLock<Vec<KnownArtist>>,
}

#[derive(Debug)]
struct KnownArtist {
    normalized: String,
    display: String,
}

impl KnownArtists {
    pub fn new(names: Vec<String>) -> Self {
        Self {
            entries: RwLock::new(Self::build(names)),
        }
    }

    /// Swaps the whole list, for example after a scan.
    pub fn replace(&self, names: Vec<String>) {
        let entries = Self::build(names);
        *self
            .entries
            .write()
            .unwrap_or_else(|poisoned| poisoned.into_inner()) = entries;
    }

    /// The display spelling of the longest known artist that `name` starts
    /// with, ending at a word boundary (a space follows, or the name ends).
    pub fn match_prefix(&self, name: &str) -> Option<String> {
        let normalized = TextNormalizer.normalize(name);
        let entries = self
            .entries
            .read()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        entries
            .iter()
            .filter(|artist| Self::ends_at_word_boundary(&normalized, &artist.normalized))
            .max_by_key(|artist| artist.normalized.len())
            .map(|artist| artist.display.clone())
    }

    fn ends_at_word_boundary(name: &str, artist: &str) -> bool {
        name.strip_prefix(artist)
            .is_some_and(|rest| rest.is_empty() || rest.starts_with(' '))
    }

    fn build(names: Vec<String>) -> Vec<KnownArtist> {
        let mut entries: Vec<KnownArtist> = Vec::new();
        for display in names {
            let normalized = TextNormalizer.normalize(&display);
            if !normalized.is_empty() && entries.iter().all(|e| e.normalized != normalized) {
                entries.push(KnownArtist {
                    normalized,
                    display,
                });
            }
        }
        entries
    }
}
