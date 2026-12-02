use std::fs::File;
use std::io::{Read, Seek, SeekFrom};
use std::path::Path;

use xxhash_rust::xxh3::Xxh3;

use crate::constants::limits::FINGERPRINT_CHUNK;
use crate::errors::AppError;

/// Cheap content identity for a track: its size plus a hash of its first and last bytes.
/// Survives renames and moves; never reads more than two chunks of a file.
pub struct Fingerprinter;

impl Fingerprinter {
    /// `"{size:016x}-{xxh3_128:032x}"` (lowercase hex, safe as a file name). Files up to two
    /// chunks long are hashed whole; larger ones hash the first and the last chunk.
    pub fn fingerprint(path: &Path) -> Result<String, AppError> {
        let mut file = File::open(path)?;
        let size = file.metadata()?.len();
        let mut hasher = Xxh3::new();
        let chunk = FINGERPRINT_CHUNK as u64;
        if size <= 2 * chunk {
            Self::feed(&mut hasher, &mut file, size)?;
        } else {
            Self::feed(&mut hasher, &mut file, chunk)?;
            file.seek(SeekFrom::Start(size - chunk))?;
            Self::feed(&mut hasher, &mut file, chunk)?;
        }
        Ok(format!("{size:016x}-{:032x}", hasher.digest128()))
    }

    /// Streams `len` bytes from the file's current position into the hasher.
    fn feed(hasher: &mut Xxh3, file: &mut File, len: u64) -> Result<(), AppError> {
        let mut buffer = Vec::with_capacity(len as usize);
        file.take(len).read_to_end(&mut buffer)?;
        hasher.update(&buffer);
        Ok(())
    }
}
