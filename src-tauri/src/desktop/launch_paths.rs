use std::path::{Path, PathBuf};

use super::FileUri;
use crate::constants::file_manager::{FILE_URI_PREFIX, FLAG_PREFIX};

/// The files named on a launch command line, from a first start or a second launch.
pub struct LaunchPaths;

impl LaunchPaths {
    /// The paths among `args` (the program name first, as `std::env::args` gives it): flags are
    /// skipped, `file://` URIs are decoded and relative paths are resolved against `cwd`.
    pub fn from_args(args: &[String], cwd: &Path) -> Vec<PathBuf> {
        args.iter()
            .skip(1)
            .filter(|arg| !arg.starts_with(FLAG_PREFIX))
            .filter_map(|arg| Self::to_path(arg, cwd))
            .collect()
    }

    fn to_path(arg: &str, cwd: &Path) -> Option<PathBuf> {
        let path = if arg.starts_with(FILE_URI_PREFIX) {
            FileUri::to_path(arg)?
        } else {
            PathBuf::from(arg)
        };
        Some(cwd.join(path))
    }
}
