use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::thread::{self, JoinHandle};

use tracing::{info, warn};

use super::{
    FolderStatusReader, LibraryDeps, ScanGate, ScanOptions, ScanRunner, TrackCatalog,
    TrackRepository,
};
use crate::constants::events::{FOLDER_STATUS, LIBRARY_CHANGED, SETTINGS_CHANGED};
use crate::errors::AppError;
use crate::events::EventEmitter;
use crate::settings::SettingsStore;
use crate::types::{FolderStatus, LibraryChanged, ScanReport, Track};

/// The library as the commands see it: loads tracks, reports the folder, scans on request.
/// No lock is held across a scan except the gate's flag, so reads never wait for a scan.
pub struct LibraryService {
    settings: Arc<SettingsStore>,
    events: EventEmitter,
    catalog: Arc<TrackCatalog>,
    status: Arc<FolderStatusReader>,
    runner: ScanRunner,
    gate: ScanGate,
}

impl LibraryService {
    pub fn new(deps: LibraryDeps) -> Self {
        let catalog = Arc::new(TrackCatalog::new(
            deps.db.clone(),
            deps.covers.clone(),
            deps.clock.clone(),
        ));
        let status = Arc::new(FolderStatusReader::new(
            TrackRepository::new(deps.db.clone()),
            deps.settings.clone(),
        ));
        Self {
            runner: ScanRunner::new(&deps, catalog.clone(), status.clone()),
            settings: deps.settings,
            events: deps.events,
            catalog,
            status,
            gate: ScanGate::new(),
        }
    }

    /// Sends the stored library and the folder status, then scans in the background. A folder
    /// that does not exist is reported through `folder:status` and not scanned.
    pub fn start(self: &Arc<Self>) -> Option<JoinHandle<()>> {
        self.publish_stored_library();
        let status = self.folder_status().ok()?;
        self.events.emit(FOLDER_STATUS, &status);
        if !status.exists {
            info!(path = %status.path, "the watched folder does not exist; not scanning");
            return None;
        }
        let service = Arc::clone(self);
        let spawned = thread::Builder::new()
            .name("library-scan".to_owned())
            .spawn(move || {
                if let Err(error) = service.rescan() {
                    warn!(%error, "the startup scan failed");
                }
            });
        spawned
            .inspect_err(|error| warn!(%error, "cannot start the scan thread"))
            .ok()
    }

    pub fn list_tracks(&self) -> Result<Vec<Track>, AppError> {
        self.catalog.all()
    }

    pub fn folder_status(&self) -> Result<FolderStatus, AppError> {
        self.status.read()
    }

    /// Scans the watched folder. During a running scan this waits for it and returns its report.
    pub fn rescan(&self) -> Result<ScanReport, AppError> {
        let folder = self.watched_folder()?;
        self.gate
            .run_or_join(|| self.runner.run(&folder, ScanOptions::default()))
    }

    /// Makes `path` the watched folder (nothing is cleared) and scans it. A different folder
    /// is scanned with path reuse off, so its files never take over another folder's tracks.
    pub fn choose_folder(&self, path: &str) -> Result<FolderStatus, AppError> {
        let folder = Self::validated_folder(path)?;
        let options = ScanOptions {
            allow_path_reuse: !self.save_folder(path)?,
        };
        self.gate
            .run_after_current(|| self.runner.run(&folder, options))?;
        self.folder_status()
    }

    /// Stores `path` as the watched folder; true when that changed it.
    fn save_folder(&self, path: &str) -> Result<bool, AppError> {
        let current = self.settings.get();
        if Path::new(&current.watched_folder) == Path::new(path) {
            return Ok(false);
        }
        let saved = self.settings.update(crate::types::Settings {
            watched_folder: path.to_owned(),
            ..current
        })?;
        self.events.emit(SETTINGS_CHANGED, &saved);
        Ok(true)
    }

    fn validated_folder(path: &str) -> Result<PathBuf, AppError> {
        let folder = PathBuf::from(path);
        if !folder.is_absolute() {
            return Err(AppError::InvalidInput(format!(
                "the folder path must be absolute: {path}"
            )));
        }
        if !folder.is_dir() {
            return Err(AppError::InvalidInput(format!(
                "not an existing folder: {path}"
            )));
        }
        Ok(folder)
    }

    fn watched_folder(&self) -> Result<PathBuf, AppError> {
        let folder = PathBuf::from(self.settings.get().watched_folder);
        if folder.is_dir() {
            return Ok(folder);
        }
        Err(AppError::Folder(format!(
            "the watched folder does not exist: {}",
            folder.display()
        )))
    }

    fn publish_stored_library(&self) {
        match self.catalog.all() {
            Ok(tracks) => self
                .events
                .emit(LIBRARY_CHANGED, &LibraryChanged::all(tracks)),
            Err(error) => warn!(%error, "cannot load the stored library"),
        }
    }
}
