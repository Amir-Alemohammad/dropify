//! Audio tag and cover art reading.

mod container_opener;
mod cover_cache;
mod duration_probe;
mod first_packet_decoder;
mod junk_patterns;
mod junk_tag_filter;
mod known_artist;
mod known_artists;
mod legacy_text_repair;
mod name_parser;
mod name_patterns;
mod read_back_verifier;
mod tag_backup;
mod tag_backup_orphans;
mod tag_field_writer;
mod tag_reader;
mod tag_writer;
mod trimmed_file;
mod write_verifier;

pub(crate) use container_opener::ContainerOpener;
pub use cover_cache::CoverCache;
pub use duration_probe::DurationProbe;
pub(crate) use first_packet_decoder::FirstPacketDecoder;
pub use junk_tag_filter::JunkTagFilter;
pub use known_artists::KnownArtists;
pub use legacy_text_repair::LegacyTextRepair;
pub use name_parser::NameParser;
pub(crate) use name_patterns::NamePatterns;
pub use read_back_verifier::ReadBackVerifier;
pub(crate) use tag_backup::TagBackup;
pub use tag_backup_orphans::TagBackupOrphans;
pub(crate) use tag_field_writer::TagFieldWriter;
pub use tag_reader::TagReader;
pub use tag_writer::TagWriter;
pub(crate) use trimmed_file::TrimmedFile;
pub use write_verifier::WriteVerifier;
