//! Backup folder, backup file rules and user-facing messages of the tag writer.

/// Folder under the cache directory that holds the copies made before a tag write
/// (FR-003-9: `~/.cache/dropify/tag-backup/`).
pub const TAG_BACKUP_DIR_NAME: &str = "tag-backup";
/// Extension of the small file beside each copy that records the original's path, so a copy
/// left behind by a crash can be matched to its file.
pub const TAG_BACKUP_SIDECAR_EXTENSION: &str = "path";
/// The copy and its sidecar are private to the user, whatever the original's mode is.
pub const TAG_BACKUP_MODE: u32 = 0o600;
/// Bytes compared at a time when checking whether the original still equals its copy.
pub const TAG_BACKUP_COMPARE_CHUNK: usize = 64 * 1024;

/// Every tag-write failure reads `<prefix><reason><suffix>`.
pub const TAG_WRITE_FAILED_PREFIX: &str = "Couldn't save into the file: ";
pub const TAG_WRITE_FAILED_SUFFIX: &str = ". Your change is saved in Dropify.";

pub const TAG_WRITE_READ_ONLY_REASON: &str = "it is read-only";
/// The file on disk is no longer the one the library row describes.
pub const TAG_WRITE_STALE_REASON: &str = "it changed since the last scan. Rescan and try again";
/// lofty could not read every field strictly, so a rewrite could lose some of them.
pub const TAG_WRITE_UNREADABLE_TAGS_REASON: &str = "its tags could not be read completely";
pub const TAG_WRITE_UNSUPPORTED_REASON: &str = "tags cannot be written into this kind of file";
/// A written field did not read back with the written value: "the title <this>".
pub const TAG_WRITE_READ_BACK_REASON: &str = "did not read back as written";

/// Size and magic of an ID3v1 tag, which sits in the last bytes of an MP3.
pub const ID3V1_TAG_LEN: u64 = 128;
pub const ID3V1_MAGIC: &[u8; 3] = b"TAG";
