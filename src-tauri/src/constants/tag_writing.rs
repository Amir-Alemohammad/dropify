//! Backup folder and user-facing messages of the tag writer.

/// Folder under the cache directory that holds the copies made before a tag write.
pub const TAG_BACKUP_DIR_NAME: &str = "tag-backups";

pub const TAG_WRITE_READ_ONLY_MESSAGE: &str =
    "Couldn't save into the file: it is read-only. Your change is saved in Dropify.";
pub const TAG_WRITE_FAILED_PREFIX: &str = "Couldn't save into the file: ";
pub const TAG_WRITE_FAILED_SUFFIX: &str = ". Your change is saved in Dropify.";
