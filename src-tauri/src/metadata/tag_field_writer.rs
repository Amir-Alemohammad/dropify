use std::fs::File;
use std::path::Path;

use lofty::config::{ParseOptions, WriteOptions};
use lofty::file::{AudioFile, FileType, TaggedFile, TaggedFileExt};
use lofty::id3::v2::Id3v2Version;
use lofty::mp4::{Ilst, Mp4File};
use lofty::mpeg::MpegFile;
use lofty::probe::Probe;
use lofty::tag::{Accessor, Tag, TagExt};

use crate::errors::AppError;

/// Sets the title and artist in a file's primary tag (created when missing), keeping every
/// other field and the audio data. MP3 and M4A write only their own tag through its concrete
/// type, so an existing ID3v2 version stays and ID3v1 and APE tags are not touched; other
/// formats go through the generic tag of the file.
pub struct TagFieldWriter;

impl TagFieldWriter {
    pub fn write(path: &Path, title: Option<&str>, artist: Option<&str>) -> Result<(), AppError> {
        match Self::file_type(path)? {
            FileType::Mpeg => Self::write_id3v2(path, title, artist),
            FileType::Mp4 => Self::write_ilst(path, title, artist),
            _ => Self::write_generic(path, title, artist),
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

    fn write_id3v2(path: &Path, title: Option<&str>, artist: Option<&str>) -> Result<(), AppError> {
        let mut file = File::open(path)?;
        let mut mpeg =
            MpegFile::read_from(&mut file, ParseOptions::new()).map_err(Self::decode_error)?;
        let mut tag = mpeg.remove_id3v2().unwrap_or_default();
        Self::set_fields(&mut tag, title, artist);
        let keep_v23 = tag.original_version() == Id3v2Version::V3;
        tag.save_to_path(path, WriteOptions::default().use_id3v23(keep_v23))
            .map_err(Self::write_error)
    }

    fn write_ilst(path: &Path, title: Option<&str>, artist: Option<&str>) -> Result<(), AppError> {
        let mut file = File::open(path)?;
        let mut mp4 =
            Mp4File::read_from(&mut file, ParseOptions::new()).map_err(Self::decode_error)?;
        let mut ilst: Ilst = mp4.remove_ilst().unwrap_or_default();
        Self::set_fields(&mut ilst, title, artist);
        ilst.save_to_path(path, WriteOptions::default())
            .map_err(Self::write_error)
    }

    fn write_generic(
        path: &Path,
        title: Option<&str>,
        artist: Option<&str>,
    ) -> Result<(), AppError> {
        let mut tagged = lofty::read_from_path(path).map_err(Self::decode_error)?;
        Self::set_fields(Self::primary_tag(&mut tagged), title, artist);
        tagged
            .save_to_path(path, WriteOptions::default())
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

    fn primary_tag(tagged: &mut TaggedFile) -> &mut Tag {
        if tagged.primary_tag().is_none() {
            tagged.insert_tag(Tag::new(tagged.primary_tag_type()));
        }
        tagged
            .primary_tag_mut()
            .expect("primary tag was just inserted")
    }

    fn decode_error(error: impl std::fmt::Display) -> AppError {
        AppError::Decode(error.to_string())
    }

    fn write_error(error: impl std::fmt::Display) -> AppError {
        AppError::TagWrite(error.to_string())
    }
}
