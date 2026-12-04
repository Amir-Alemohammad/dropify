use std::borrow::Cow;
use std::path::Path;
use std::sync::Arc;

use lofty::config::{ParseOptions, ParsingMode};
use lofty::file::{AudioFile, TaggedFile, TaggedFileExt};
use lofty::probe::Probe;
use lofty::tag::{Accessor, Tag};

use super::{DurationProbe, JunkTagFilter, KnownArtists, LegacyTextRepair, NameParser};
use crate::errors::AppError;
use crate::library::TrackMetadataSource;
use crate::types::TrackMetadata;

/// Replacement character that lossy text decoding leaves behind.
const REPLACEMENT_CHAR: char = '\u{FFFD}';

/// Production `TrackMetadataSource`: tags through lofty, duration fallback
/// through `DurationProbe`, guessed names through `NameParser`
/// (spec 003 FR-003-1, FR-003-2, FR-003-12).
pub struct TagReader {
    name_parser: NameParser,
}

impl TagReader {
    pub fn new(known_artists: Arc<KnownArtists>) -> Self {
        Self {
            name_parser: NameParser::new(known_artists),
        }
    }

    /// Parses tags and properties; when the tags cannot be decoded (for
    /// example invalid text in a frame) logs the first error and retries for
    /// properties only, so the bad values count as missing.
    pub(super) fn open(abs_path: &Path, file_name: &str) -> Result<TaggedFile, AppError> {
        Self::parse(
            abs_path,
            ParseOptions::new().parsing_mode(ParsingMode::Relaxed),
        )
        .or_else(|error| {
            tracing::debug!(file = file_name, %error, "tags unreadable, reading properties only");
            Self::parse(abs_path, ParseOptions::new().read_tags(false))
        })
    }

    fn parse(abs_path: &Path, options: ParseOptions) -> Result<TaggedFile, AppError> {
        Probe::open(abs_path)
            .and_then(|probe| probe.options(options).read())
            .map_err(|e| AppError::Decode(e.to_string()))
    }

    fn file_stem(file_name: &str) -> &str {
        Path::new(file_name)
            .file_stem()
            .and_then(|stem| stem.to_str())
            .unwrap_or(file_name)
    }

    /// Tag text that decoded cleanly (cp1256 mojibake repaired), or `None`.
    fn readable(text: Option<Cow<'_, str>>) -> Option<String> {
        text.filter(|value| !value.contains(REPLACEMENT_CHAR))
            .map(|value| LegacyTextRepair::repair(&value))
    }

    /// The first non-empty cleaned value of a field across all tags of the
    /// file, primary tag first.
    fn first_field(
        tagged: &TaggedFile,
        read: impl Fn(&Tag) -> Option<Cow<'_, str>>,
        clean: impl Fn(&str) -> Option<String>,
    ) -> Option<String> {
        Self::tags_in_order(tagged)
            .find_map(|tag| Self::readable(read(tag)).and_then(|text| clean(&text)))
    }

    fn tags_in_order(tagged: &TaggedFile) -> impl Iterator<Item = &Tag> {
        tagged
            .primary_tag()
            .into_iter()
            .chain(tagged.tags().iter().filter(|tag| {
                tagged
                    .primary_tag()
                    .is_none_or(|primary| primary.tag_type() != tag.tag_type())
            }))
    }
}

impl TrackMetadataSource for TagReader {
    fn read(&self, abs_path: &Path, file_name: &str) -> Result<TrackMetadata, AppError> {
        let tagged = Self::open(abs_path, file_name)?;
        let stem = Self::file_stem(file_name);
        let properties = tagged.properties();
        let from_tags = u64::try_from(properties.duration().as_millis()).unwrap_or(0);
        let duration_ms = match from_tags {
            0 => DurationProbe::probe(abs_path).unwrap_or(0),
            known => known,
        };
        let guessed = self.name_parser.parse(file_name);
        Ok(TrackMetadata {
            title: Self::first_field(
                &tagged,
                |t| t.title(),
                |v| JunkTagFilter::clean_title(v, stem),
            ),
            artist: Self::first_field(&tagged, |t| t.artist(), JunkTagFilter::clean_artist),
            album: Self::first_field(&tagged, |t| t.album(), JunkTagFilter::clean_text),
            duration_ms,
            bitrate: properties.audio_bitrate(),
            has_cover: tagged.tags().iter().any(|t| t.picture_count() > 0),
            guessed_title: guessed.title,
            guessed_artist: guessed.artist,
        })
    }
}
