use std::fs::File;
use std::io::{Read, Seek};
use std::path::Path;

use lofty::config::{ParseOptions, ParsingMode, WriteOptions};
use lofty::file::{AudioFile, FileType};
use lofty::flac::FlacFile;
use lofty::id3::v2::{Id3v2Tag, Id3v2Version};
use lofty::iff::wav::WavFile;
use lofty::mp4::{Ilst, Mp4File};
use lofty::mpeg::MpegFile;
use lofty::ogg::tag::VorbisComments;
use lofty::ogg::{OggPictureStorage, OpusFile, VorbisFile};
use lofty::probe::Probe;
use lofty::tag::{Accessor, TagExt};

use super::TrimmedFile;
use crate::constants::tag_writing::{
    TAG_WRITE_UNREADABLE_TAGS_REASON, TAG_WRITE_UNSUPPORTED_REASON,
};
use crate::errors::AppError;

/// Sets the title and artist in a file's own tag (created when missing), keeping every other
/// field and the audio data. Each format writes only its concrete tag: ID3v2 for MP3 and WAV
/// (an existing v2.3 stays v2.3; ID3v2.2 is written as v2.4, which lofty cannot write as
/// v2.2), `ilst` for M4A, Vorbis comments for FLAC and Ogg. Other tags in the file are not
/// touched. A format with no such path is refused.
pub struct TagFieldWriter;

impl TagFieldWriter {
    pub fn write(path: &Path, title: Option<&str>, artist: Option<&str>) -> Result<(), AppError> {
        match Self::file_type(path)? {
            FileType::Mpeg => {
                let mut mpeg =
                    Self::read_strictly::<MpegFile>(path, &mut TrimmedFile::without_id3v1(path)?)?;
                Self::save_id3v2(path, mpeg.remove_id3v2(), title, artist)
            }
            FileType::Wav => {
                let mut wav = Self::parse::<WavFile>(path)?;
                Self::save_id3v2(path, wav.remove_id3v2(), title, artist)
            }
            FileType::Mp4 => Self::write_ilst(path, title, artist),
            FileType::Flac => {
                let comments = Self::flac_comments(Self::parse::<FlacFile>(path)?)?;
                Self::save_vorbis(path, Some(comments), title, artist)
            }
            FileType::Vorbis => {
                let mut vorbis = Self::parse::<VorbisFile>(path)?;
                Self::save_vorbis(path, Some(vorbis.remove_vorbis_comments()), title, artist)
            }
            FileType::Opus => {
                let mut opus = Self::parse::<OpusFile>(path)?;
                Self::save_vorbis(path, Some(opus.remove_vorbis_comments()), title, artist)
            }
            other => {
                tracing::warn!(file_type = ?other, "no tag write path for this file type");
                Err(AppError::tag_write(TAG_WRITE_UNSUPPORTED_REASON))
            }
        }
    }

    fn file_type(path: &Path) -> Result<FileType, AppError> {
        let probe = Probe::open(path)
            .map_err(Self::decode_error)?
            .guess_file_type()
            .map_err(AppError::Io)?;
        probe
            .file_type()
            .ok_or_else(|| AppError::Decode("unknown audio format".to_owned()))
    }

    fn parse<F: AudioFile>(path: &Path) -> Result<F, AppError>
    where
        F::Properties: Sized,
    {
        Self::read_strictly(path, &mut File::open(path)?)
    }

    /// Reads the tags strictly: a lenient read drops a field it cannot parse, and rewriting
    /// the tag would then lose it. A file that does not read completely is refused untouched.
    /// Audio properties are not read; the writer does not need them.
    fn read_strictly<F: AudioFile>(
        path: &Path,
        reader: &mut (impl Read + Seek),
    ) -> Result<F, AppError>
    where
        F::Properties: Sized,
    {
        let options = ParseOptions::new()
            .read_properties(false)
            .parsing_mode(ParsingMode::Strict);
        F::read_from(reader, options).map_err(|error| {
            tracing::warn!(file = %path.display(), %error, "tags not readable strictly");
            AppError::tag_write(TAG_WRITE_UNREADABLE_TAGS_REASON)
        })
    }

    /// FLAC keeps its pictures beside the comments; saving the comments alone would drop
    /// them, so they travel with the tag.
    fn flac_comments(mut flac: FlacFile) -> Result<VorbisComments, AppError> {
        let pictures = flac.pictures().to_vec();
        let mut comments = flac.remove_vorbis_comments().unwrap_or_default();
        for (picture, information) in pictures {
            comments
                .insert_picture(picture, Some(information))
                .map_err(Self::decode_error)?;
        }
        Ok(comments)
    }

    fn save_id3v2(
        path: &Path,
        existing: Option<Id3v2Tag>,
        title: Option<&str>,
        artist: Option<&str>,
    ) -> Result<(), AppError> {
        let mut tag = existing.unwrap_or_default();
        Self::set_fields(&mut tag, title, artist);
        let keep_v23 = tag.original_version() == Id3v2Version::V3;
        tag.save_to_path(path, WriteOptions::default().use_id3v23(keep_v23))
            .map_err(Self::write_error)
    }

    fn save_vorbis(
        path: &Path,
        existing: Option<VorbisComments>,
        title: Option<&str>,
        artist: Option<&str>,
    ) -> Result<(), AppError> {
        let mut tag = existing.unwrap_or_default();
        Self::set_fields(&mut tag, title, artist);
        tag.save_to_path(path, WriteOptions::default())
            .map_err(Self::write_error)
    }

    fn write_ilst(path: &Path, title: Option<&str>, artist: Option<&str>) -> Result<(), AppError> {
        let mut mp4 = Self::parse::<Mp4File>(path)?;
        let mut ilst: Ilst = mp4.remove_ilst().unwrap_or_default();
        Self::set_fields(&mut ilst, title, artist);
        ilst.save_to_path(path, WriteOptions::default())
            .map_err(Self::write_error)
    }

    fn set_fields(tag: &mut impl Accessor, title: Option<&str>, artist: Option<&str>) {
        if let Some(title) = title {
            tag.set_title(title.to_owned());
        }
        if let Some(artist) = artist {
            tag.set_artist(artist.to_owned());
        }
    }

    fn decode_error(error: impl std::fmt::Display) -> AppError {
        AppError::Decode(error.to_string())
    }

    fn write_error(error: impl std::fmt::Display) -> AppError {
        AppError::tag_write(error.to_string())
    }
}
