use std::fs::{self, File};
use std::io::{BufWriter, Write};
use std::path::{Path, PathBuf};

use image::codecs::jpeg::JpegEncoder;
use image::{DynamicImage, RgbImage};
use lofty::config::ParseOptions;
use lofty::file::TaggedFileExt;
use lofty::picture::{Picture, PictureType};
use lofty::probe::Probe;
use lofty::tag::TagType;
use tracing::warn;

use crate::constants::limits::{COVER_BACKGROUND_RGB, COVER_JPEG_QUALITY, COVER_SIZE_PX};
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
    /// `fingerprint` must already be valid (see [`Self::is_valid_fingerprint`]).
    pub fn path_for(&self, fingerprint: &str) -> PathBuf {
        self.dir.join(format!("{fingerprint}.{COVER_EXTENSION}"))
    }

    /// The cached cover file when it exists; never reads the audio file.
    /// `None` for an invalid fingerprint.
    pub fn existing(&self, fingerprint: &str) -> Option<PathBuf> {
        Some(fingerprint)
            .filter(|fp| Self::is_valid_fingerprint(fp))
            .map(|fp| self.path_for(fp))
            .filter(|path| path.is_file())
    }

    /// Fingerprints are lowercase hex and dashes; anything else could escape the cache folder.
    pub fn is_valid_fingerprint(fingerprint: &str) -> bool {
        !fingerprint.is_empty()
            && fingerprint
                .chars()
                .all(|c| c.is_ascii_digit() || ('a'..='f').contains(&c) || c == '-')
    }

    /// Makes sure the cover is cached. `Ok(None)` when the file has no
    /// picture or the picture cannot be decoded.
    pub fn ensure(&self, fingerprint: &str, abs_path: &Path) -> Result<Option<PathBuf>, AppError> {
        if !Self::is_valid_fingerprint(fingerprint) {
            return Err(AppError::InvalidInput(format!(
                "invalid cover fingerprint: {fingerprint}"
            )));
        }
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
                warn!(path = %abs_path.display(), %error, "cover picture unreadable, skipped");
                Ok(None)
            }
        }
    }

    /// [`Self::ensure`] for callers that go on either way: a failure is only logged.
    pub fn ensure_or_warn(&self, fingerprint: &str, abs_path: &Path) {
        if let Err(error) = self.ensure(fingerprint, abs_path) {
            warn!(path = %abs_path.display(), %error, "could not cache cover");
        }
    }

    /// Reads only the pictures (no audio properties); front cover first,
    /// else the first picture of the first tag that has one.
    fn read_picture(abs_path: &Path) -> Result<Option<Picture>, AppError> {
        let options = ParseOptions::new().read_properties(false);
        let mut tagged = Probe::open(abs_path)
            .and_then(|probe| probe.options(options).read())
            .map_err(|e| AppError::Decode(e.to_string()))?;
        let Some((tag_type, index)) = Self::chosen_picture(&tagged) else {
            return Ok(None);
        };
        // `remove` hands over the whole tag, so the picture moves out without a copy.
        Ok(tagged
            .remove(tag_type)
            .map(|mut tag| tag.remove_picture(index)))
    }

    /// Position of the front cover, else of the first picture of the first tag that has one.
    fn chosen_picture(tagged: &impl TaggedFileExt) -> Option<(TagType, usize)> {
        let positions: Vec<(TagType, usize, PictureType)> = tagged
            .tags()
            .iter()
            .flat_map(|tag| {
                tag.pictures()
                    .iter()
                    .enumerate()
                    .map(|(index, picture)| (tag.tag_type(), index, picture.pic_type()))
            })
            .collect();
        let front = positions
            .iter()
            .find(|(_, _, kind)| *kind == PictureType::CoverFront);
        front
            .or(positions.first())
            .map(|(tag_type, index, _)| (*tag_type, *index))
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
        let temp = Self::temp_path(target);
        Self::encode_to(&temp, image)
            .and_then(|()| fs::rename(&temp, target).map_err(AppError::from))
            .inspect_err(|_| {
                let _ = fs::remove_file(&temp);
            })
    }

    /// `<name>.jpg.<pid>.tmp`, unique per process so concurrent runs never share a temp file.
    fn temp_path(target: &Path) -> PathBuf {
        let mut name = target.as_os_str().to_owned();
        name.push(format!(".{}.{COVER_TEMP_EXTENSION}", std::process::id()));
        PathBuf::from(name)
    }

    /// Flattens transparency onto the cover background (JPEG has no alpha).
    fn flatten(image: &DynamicImage) -> RgbImage {
        let mut flat = RgbImage::new(image.width(), image.height());
        for (target, source) in flat.pixels_mut().zip(image.to_rgba8().pixels()) {
            let alpha = u32::from(source[3]);
            for channel in 0..3 {
                let blended = u32::from(source[channel]) * alpha
                    + u32::from(COVER_BACKGROUND_RGB[channel]) * (255 - alpha);
                target[channel] = ((blended + 127) / 255) as u8;
            }
        }
        flat
    }

    fn encode_to(path: &Path, image: &DynamicImage) -> Result<(), AppError> {
        let mut writer = BufWriter::new(File::create(path)?);
        JpegEncoder::new_with_quality(&mut writer, COVER_JPEG_QUALITY)
            .encode_image(&Self::flatten(image))
            .map_err(|e| AppError::Decode(e.to_string()))?;
        writer.flush()?;
        Ok(())
    }
}
