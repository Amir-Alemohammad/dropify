use std::ffi::{OsStr, OsString};
use std::os::unix::ffi::{OsStrExt, OsStringExt};
use std::path::{Path, PathBuf};

use crate::constants::file_manager::{FILE_URI_PREFIX, LOCALHOST_URI_HOST};

/// Builds `file://` URIs from absolute paths, percent-encoding every byte outside the
/// unreserved set and `/`, so Persian names and quotes are safe inside a D-Bus argument.
pub struct FileUri;

impl FileUri {
    pub fn from_path(path: &Path) -> String {
        let mut uri = String::from(FILE_URI_PREFIX);
        for byte in path.to_string_lossy().bytes() {
            if Self::is_plain(byte) {
                uri.push(byte as char);
            } else {
                uri.push_str(&format!("%{byte:02X}"));
            }
        }
        uri
    }

    /// The local path a `file://` URI names, percent-decoded; `None` for another scheme or a
    /// remote host.
    pub fn to_path(uri: &OsStr) -> Option<PathBuf> {
        let rest = uri.as_bytes().strip_prefix(FILE_URI_PREFIX.as_bytes())?;
        let rest = rest
            .strip_prefix(LOCALHOST_URI_HOST.as_bytes())
            .unwrap_or(rest);
        rest.starts_with(b"/")
            .then(|| PathBuf::from(OsString::from_vec(Self::decode(rest))))
    }

    fn decode(bytes: &[u8]) -> Vec<u8> {
        let mut decoded = Vec::with_capacity(bytes.len());
        let mut index = 0;
        while index < bytes.len() {
            match Self::escaped_byte(bytes, index) {
                Some(byte) => {
                    decoded.push(byte);
                    index += 3;
                }
                None => {
                    decoded.push(bytes[index]);
                    index += 1;
                }
            }
        }
        decoded
    }

    /// The byte of a `%XX` escape starting at `index`.
    fn escaped_byte(bytes: &[u8], index: usize) -> Option<u8> {
        let [b'%', high, low] = bytes.get(index..index + 3)? else {
            return None;
        };
        let digits = [*high, *low].map(|digit| char::from(digit).to_digit(16));
        let [Some(high), Some(low)] = digits else {
            return None;
        };
        u8::try_from(high * 16 + low).ok()
    }

    fn is_plain(byte: u8) -> bool {
        byte.is_ascii_alphanumeric() || matches!(byte, b'/' | b'-' | b'_' | b'.' | b'~')
    }
}
