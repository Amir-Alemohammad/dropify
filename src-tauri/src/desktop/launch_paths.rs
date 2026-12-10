use std::ffi::{OsStr, OsString};
use std::os::unix::ffi::OsStrExt;
use std::path::{Path, PathBuf};

use super::FileUri;
use crate::constants::file_manager::FILE_URI_PREFIX;
use crate::constants::open_file::FLAG_PREFIX;

/// The files named on a launch command line, from a first start or a second launch.
pub struct LaunchPaths;

impl LaunchPaths {
    /// The paths among `args` (the program name first, as `std::env::args_os` gives it): flags
    /// are skipped, `file://` URIs are decoded and relative paths are resolved against `cwd`.
    /// Arguments need not be UTF-8.
    pub fn from_args(args: &[OsString], cwd: &Path) -> Vec<PathBuf> {
        args.iter()
            .skip(1)
            .filter(|arg| !arg.as_bytes().starts_with(FLAG_PREFIX))
            .filter_map(|arg| Self::to_path(arg, cwd))
            .collect()
    }

    fn to_path(arg: &OsStr, cwd: &Path) -> Option<PathBuf> {
        let path = if arg.as_bytes().starts_with(FILE_URI_PREFIX.as_bytes()) {
            FileUri::to_path(arg)?
        } else {
            PathBuf::from(arg)
        };
        Some(cwd.join(path))
    }
}
