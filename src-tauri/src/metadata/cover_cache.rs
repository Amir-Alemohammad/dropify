use std::fs::{self, File};
use std::io::{BufWriter, Write};
use std::path::{Path, PathBuf};

use image::codecs::jpeg::JpegEncoder;
use image::DynamicImage;
use lofty::config::ParseOptions;
use lofty::file::TaggedFileExt;
use lofty::picture::{Picture, PictureType};
use lofty::probe::Probe;

use crate::constants::limits::{COVER_JPEG_QUALITY, COVER_SIZE_PX};
use crate::constants::paths::{COVERS_DIR_NAME, COVER_EXTENSION, COVER_TEMP_EXTENSION};
use crate::errors::AppError;

/// Disk cache of embedded cover art, one small JPEG per track fingerprint
/// (spec 003 FR-003-11). Nothing is kept in memory between calls.
pub struct CoverCache {
    dir: PathBuf,
}

impl CoverCache {
    /// `cache_dir` is the app cache directory; covers go in its `covers` folder.
    pub fn new(cache_dir: &Path) -> Self {
        Self {
            dir: cache_dir.join(COVERS_DIR_NAME),
        }
    }

    /// Where the cover for `fingerprint` is (or would be) stored.
    pub fn path_for(&self, fingerprint: &str) -> PathBuf {
        self.dir.join(fingerprint).with_extension(COVER_EXTENSION)
    }

    /// The cached cover file when it exists; never reads the audio file.
    pub fn existing(&self, fingerprint: &str) -> Option<PathBuf> {
        Some(self.path_for(fingerprint)).filter(|path| path.is_file())
    }

    /// Makes sure the cover is cached. `Ok(None)` when the file has no
    /// picture or the picture cannot be decoded.
    pub fn ensure(&self, fingerprint: &str, abs_path: &Path) -> Result<Option<PathBuf>, AppError> {
        if let Some(path) = self.existing(fingerprint) {
            return Ok(Some(path));
        }
        let Some(picture) = Self::read_picture(abs_path)? else {
            return Ok(None);
        };
        let target = self.path_for(fingerprint);
        match Self::thumbnail(&picture) {
            Ok(image) => {
                drop(picture);
                self.write_atomically(&target, &image)?;
                Ok(Some(target))
            }
            Err(error) => {
                tracing::warn!(path = %abs_path.display(), %error, "cover picture unreadable, skipped");
                Ok(None)
            }
        }
    }

    /// Reads only the pictures (no audio properties); front cover first,
    /// else the first picture of the first tag that has one.
    fn read_picture(abs_path: &Path) -> Result<Option<Picture>, AppError> {
        let options = ParseOptions::new().read_properties(false);
        let tagged = Probe::open(abs_path)
            .and_then(|probe| probe.options(options).read())
            .map_err(|e| AppError::Decode(e.to_string()))?;
        let pictures: Vec<&Picture> = tagged
            .tags()
            .iter()
            .flat_map(|tag| tag.pictures())
            .collect();
        let front = pictures
            .iter()
            .find(|picture| picture.pic_type() == PictureType::CoverFront);
        Ok(front.or(pictures.first()).map(|picture| (*picture).clone()))
    }

    /// Decodes once and fits the image within the cover size, never upscaling.
    fn thumbnail(picture: &Picture) -> Result<DynamicImage, image::ImageError> {
        let decoded = image::load_from_memory(picture.data())?;
        if decoded.width() <= COVER_SIZE_PX && decoded.height() <= COVER_SIZE_PX {
            return Ok(decoded);
        }
        Ok(decoded.thumbnail(COVER_SIZE_PX, COVER_SIZE_PX))
    }

    /// Writes a temp file next to the target, then renames it into place.
    fn write_atomically(&self, target: &Path, image: &DynamicImage) -> Result<(), AppError> {
        fs::create_dir_all(&self.dir)?;
        let temp = target.with_extension(COVER_TEMP_EXTENSION);
        Self::encode_to(&temp, image)
            .and_then(|()| fs::rename(&temp, target).map_err(AppError::from))
            .inspect_err(|_| {
                let _ = fs::remove_file(&temp);
            })
    }

    fn encode_to(path: &Path, image: &DynamicImage) -> Result<(), AppError> {
        let mut writer = BufWriter::new(File::create(path)?);
        JpegEncoder::new_with_quality(&mut writer, COVER_JPEG_QUALITY)
            .encode_image(&image.to_rgb8())
            .map_err(|e| AppError::Decode(e.to_string()))?;
        writer.flush()?;
        Ok(())
    }
}
