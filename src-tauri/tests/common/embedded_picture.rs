use std::path::Path;

use image::{ImageFormat, Rgba, RgbaImage};
use lofty::config::WriteOptions;
use lofty::picture::{MimeType, Picture, PictureType};
use lofty::tag::{Tag, TagExt, TagType};

/// Writes an ID3v2 tag holding `bytes` as the front cover into the audio file at `path`.
pub fn embed_picture(path: &Path, bytes: Vec<u8>) {
    let picture = Picture::unchecked(bytes)
        .pic_type(PictureType::CoverFront)
        .mime_type(MimeType::Png)
        .build();
    let mut tag = Tag::new(TagType::Id3v2);
    tag.push_picture(picture);
    tag.save_to_path(path, WriteOptions::default()).unwrap();
}

/// Bytes that no image decoder accepts.
pub fn garbage_picture() -> Vec<u8> {
    b"definitely not an image".repeat(8)
}

/// A PNG of the given size filled with one colour.
pub fn png_bytes(width: u32, height: u32, pixel: Rgba<u8>) -> Vec<u8> {
    let image = RgbaImage::from_pixel(width, height, pixel);
    let mut out = std::io::Cursor::new(Vec::new());
    image.write_to(&mut out, ImageFormat::Png).unwrap();
    out.into_inner()
}
