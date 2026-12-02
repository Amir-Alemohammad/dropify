//! Audio tag and cover art reading.

mod junk_patterns;
mod junk_tag_filter;
mod known_artists;
mod name_parser;
mod name_patterns;

pub use junk_tag_filter::JunkTagFilter;
pub use known_artists::KnownArtists;
pub use name_parser::NameParser;
pub(crate) use name_patterns::NamePatterns;
