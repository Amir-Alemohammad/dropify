use std::path::Path;

use lofty::config::WriteOptions;
use lofty::file::{AudioFile, TaggedFile, TaggedFileExt};
use lofty::tag::{Accessor, Tag};

use crate::errors::AppError;

/// Sets the title and artist in a file's primary tag (created when missing), keeping every
/// other field and the audio data.
pub struct TagFieldWriter;

impl TagFieldWriter {
    pub fn write(path: &Path, title: Option<&str>, artist: Option<&str>) -> Result<(), AppError> {
        let mut tagged =
            lofty::read_from_path(path).map_err(|e| AppError::Decode(e.to_string()))?;
        let tag = Self::primary_tag(&mut tagged);
        if let Some(title) = title {
            tag.set_title(title.to_owned());
        }
        if let Some(artist) = artist {
            tag.set_artist(artist.to_owned());
        }
        tagged
            .save_to_path(path, WriteOptions::default())
            .map_err(|e| AppError::TagWrite(e.to_string()))
    }

    fn primary_tag(tagged: &mut TaggedFile) -> &mut Tag {
        if tagged.primary_tag().is_none() {
            tagged.insert_tag(Tag::new(tagged.primary_tag_type()));
        }
        tagged
            .primary_tag_mut()
            .expect("primary tag was just inserted")
    }
}
