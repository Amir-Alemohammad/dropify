//! Audio tag and cover art reading.

mod cover_cache;
mod duration_probe;
mod junk_patterns;
mod junk_tag_filter;
mod known_artists;
mod legacy_text_repair;
mod name_parser;
mod name_patterns;
mod tag_reader;

pub use cover_cache::CoverCache;
pub use duration_probe::DurationProbe;
pub use junk_tag_filter::JunkTagFilter;
pub use known_artists::KnownArtists;
pub use legacy_text_repair::LegacyTextRepair;
pub use name_parser::NameParser;
pub(crate) use name_patterns::NamePatterns;
pub use tag_reader::TagReader;
