use super::known_artist::KnownArtist;
use crate::search::TextNormalizer;
use std::collections::HashSet;
use std::sync::RwLock;

/// Artists already in the library; the parser uses them to split names
/// that have no " - " separator.
#[derive(Debug, Default)]
pub struct KnownArtists {
    entries: RwLock<Vec<KnownArtist>>,
}

impl KnownArtists {
    pub fn new(names: Vec<String>) -> Self {
        Self {
            entries: RwLock::new(Self::build(names)),
        }
    }

    /// Swaps the whole list, for example after a scan. True when the list changed.
    pub fn replace(&self, names: Vec<String>) -> bool {
        let entries = Self::build(names);
        let mut current = self
            .entries
            .write()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        if *current == entries {
            return false;
        }
        *current = entries;
        true
    }

    /// The display spelling of the longest known artist that `name` starts
    /// with, ending at a word boundary (a space follows, or the name ends).
    pub fn match_prefix(&self, name: &str) -> Option<String> {
        let normalized = TextNormalizer::normalize(name);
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
        let mut seen = HashSet::new();
        names
            .into_iter()
            .map(|display| KnownArtist {
                normalized: TextNormalizer::normalize(&display),
                display,
            })
            .filter(|a| !a.normalized.is_empty() && seen.insert(a.normalized.clone()))
            .collect()
    }
}
