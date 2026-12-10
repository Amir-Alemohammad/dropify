use std::path::{Component, Path, PathBuf};

use crate::types::{AudioFormat, ContextKind, OpenAction, PlayContext, Track};

/// Decides how to play a file opened from the file manager (FR-010-3): within its folder when it
/// is a library track, alone when it is outside the library, and not at all when it is not a
/// supported audio file.
pub struct OpenFileHandler;

impl OpenFileHandler {
    /// The action for the first of `paths` that is a supported, existing audio file. `tracks`
    /// are the present library tracks, in the order the library lists them.
    pub fn resolve(paths: &[PathBuf], watched_folder: &Path, tracks: &[Track]) -> OpenAction {
        paths
            .iter()
            .find(|path| Self::is_playable_file(path))
            .map_or(OpenAction::Ignore, |path| {
                Self::action_for(path, watched_folder, tracks)
            })
    }

    fn action_for(path: &Path, watched_folder: &Path, tracks: &[Track]) -> OpenAction {
        let library_track = Self::relative_to(path, watched_folder).and_then(|rel_path| {
            tracks
                .iter()
                .find(|track| Path::new(&track.rel_path) == rel_path)
        });
        match library_track {
            Some(track) => OpenAction::PlayInFolder {
                context: Self::folder_context(track, tracks),
                start: track.id,
            },
            None => OpenAction::PlayExternal {
                path: path.to_path_buf(),
            },
        }
    }

    /// The tracks that share `track`'s folder, newest first: the order the library's default
    /// sort ("added") gives them, which a stable sort keeps among equal times.
    fn folder_context(track: &Track, tracks: &[Track]) -> PlayContext {
        let folder = Path::new(&track.rel_path).parent();
        let mut siblings: Vec<&Track> = tracks
            .iter()
            .filter(|other| Path::new(&other.rel_path).parent() == folder)
            .collect();
        siblings.sort_by_key(|sibling| std::cmp::Reverse(sibling.first_seen_at));
        PlayContext {
            kind: ContextKind::All,
            label: Self::folder_label(folder),
            track_ids: siblings.iter().map(|sibling| sibling.id).collect(),
        }
    }

    /// The name of the folder, or empty for the watched folder itself.
    fn folder_label(folder: Option<&Path>) -> String {
        folder
            .and_then(Path::file_name)
            .map_or_else(String::new, |name| name.to_string_lossy().into_owned())
    }

    /// `path` below `watched_folder`, compared after resolving links when both exist.
    fn relative_to(path: &Path, watched_folder: &Path) -> Option<PathBuf> {
        let real_path = path.canonicalize().unwrap_or_else(|_| path.to_path_buf());
        let real_folder = watched_folder
            .canonicalize()
            .unwrap_or_else(|_| watched_folder.to_path_buf());
        let relative = real_path.strip_prefix(real_folder).ok()?;
        let plain = relative
            .components()
            .all(|component| matches!(component, Component::Normal(_)));
        plain.then(|| relative.to_path_buf())
    }

    fn is_playable_file(path: &Path) -> bool {
        path.is_file() && Self::has_supported_extension(path)
    }

    fn has_supported_extension(path: &Path) -> bool {
        path.extension()
            .and_then(|extension| AudioFormat::from_extension(&extension.to_string_lossy()))
            .is_some()
    }
}
