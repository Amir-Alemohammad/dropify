use std::path::Path;

use crate::constants::file_manager::FILE_URI_PREFIX;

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

    fn is_plain(byte: u8) -> bool {
        byte.is_ascii_alphanumeric() || matches!(byte, b'/' | b'-' | b'_' | b'.' | b'~')
    }
}
