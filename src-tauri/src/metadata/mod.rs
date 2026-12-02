//! Audio tag and cover art reading.

mod known_artists;
mod name_parser;
mod name_patterns;

pub use known_artists::KnownArtists;
pub use name_parser::NameParser;
pub(crate) use name_patterns::NamePatterns;
