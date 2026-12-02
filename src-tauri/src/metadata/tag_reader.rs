use std::borrow::Cow;
use std::path::Path;
use std::sync::Arc;

use lofty::config::{ParseOptions, ParsingMode};
use lofty::file::{AudioFile, TaggedFile, TaggedFileExt};
use lofty::probe::Probe;
use lofty::tag::{Accessor, Tag};

use super::{DurationProbe, JunkTagFilter, KnownArtists, NameParser};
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
    /// example invalid text in a frame) retries for properties only, so the
    /// bad values count as missing instead of failing the whole file.
    fn open(abs_path: &Path) -> Result<TaggedFile, AppError> {
        Self::parse(
            abs_path,
            ParseOptions::new().parsing_mode(ParsingMode::Relaxed),
        )
        .or_else(|_| Self::parse(abs_path, ParseOptions::new().read_tags(false)))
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

    /// Tag text that decoded cleanly, or `None`.
    fn readable(text: Option<Cow<'_, str>>) -> Option<String> {
        text.filter(|value| !value.contains(REPLACEMENT_CHAR))
            .map(Cow::into_owned)
    }

    fn tag_title(tag: Option<&Tag>, file_stem: &str) -> Option<String> {
        let title = Self::readable(tag?.title())?;
        JunkTagFilter::clean_title(&title, file_stem)
    }

    fn tag_artist(tag: Option<&Tag>) -> Option<String> {
        let artist = Self::readable(tag?.artist())?;
        JunkTagFilter::clean_artist(&artist)
    }

    fn tag_album(tag: Option<&Tag>) -> Option<String> {
        let album = Self::readable(tag?.album())?;
        JunkTagFilter::clean_artist(&album)
    }
}

impl TrackMetadataSource for TagReader {
    fn read(&self, abs_path: &Path, file_name: &str) -> Result<TrackMetadata, AppError> {
        let tagged = Self::open(abs_path)?;
        let tag = tagged.primary_tag().or_else(|| tagged.first_tag());
        let properties = tagged.properties();
        let from_tags = u64::try_from(properties.duration().as_millis()).unwrap_or(0);
        let duration_ms = match from_tags {
            0 => DurationProbe::probe(abs_path).unwrap_or(0),
            known => known,
        };
        let guessed = self.name_parser.parse(file_name);
        Ok(TrackMetadata {
            title: Self::tag_title(tag, Self::file_stem(file_name)),
            artist: Self::tag_artist(tag),
            album: Self::tag_album(tag),
            duration_ms,
            bitrate: properties.audio_bitrate(),
            has_cover: tag.is_some_and(|t| t.picture_count() > 0),
            guessed_title: guessed.title,
            guessed_artist: guessed.artist,
        })
    }
}
