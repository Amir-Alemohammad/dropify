use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::thread::{self, JoinHandle};

use tracing::{info, warn};

use super::{
    FolderStatusReader, KnownArtistsSync, LibraryDeps, OverrideRepository, ScanGate, ScanOptions,
    ScanRunner, TrackCatalog, TrackEditor, TrackFileWriter, TrackRepository,
};
use crate::constants::events::{FOLDER_STATUS, LIBRARY_CHANGED, SETTINGS_CHANGED};
use crate::errors::AppError;
use crate::events::EventEmitter;
use crate::metadata::TagWriter;
use crate::settings::SettingsStore;
use crate::types::{
    FolderStatus, LibraryChanged, ScanReport, TagEdit, Track, TrackDetails, TrackId,
};

/// The library as the commands see it: loads tracks, reports the folder, scans on request.
/// No lock is held across a scan except the gate's flag, so reads never wait for a scan.
pub struct LibraryService {
    settings: Arc<SettingsStore>,
    events: EventEmitter,
    catalog: Arc<TrackCatalog>,
    status: Arc<FolderStatusReader>,
    runner: ScanRunner,
    editor: TrackEditor,
    gate: Arc<ScanGate>,
    /// A different folder was chosen and no scan of it has finished yet. Only touched inside
    /// the gate, so it never changes while a scan runs.
    first_scan_pending: AtomicBool,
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
            deps.watch_health.clone(),
        ));
        let gate = Arc::new(ScanGate::new());
        let editor = TrackEditor::new(
            OverrideRepository::new(deps.db.clone()),
            catalog.clone(),
            KnownArtistsSync::new(deps.db.clone(), deps.known_artists.clone()),
            deps.events.clone(),
            gate.clone(),
            TrackFileWriter::new(
                TagWriter::new(deps.backup_dir.clone()),
                TrackRepository::new(deps.db.clone()),
                OverrideRepository::new(deps.db.clone()),
                deps.metadata.clone(),
                deps.covers.clone(),
                deps.settings.clone(),
                deps.clock.clone(),
            ),
        );
        Self {
            runner: ScanRunner::new(&deps, catalog.clone(), status.clone()),
            editor,
            settings: deps.settings,
            events: deps.events,
            catalog,
            status,
            gate,
            first_scan_pending: AtomicBool::new(false),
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

    /// The library's view of tracks, for services that announce track changes.
    pub fn catalog(&self) -> Arc<TrackCatalog> {
        self.catalog.clone()
    }

    pub fn list_tracks(&self) -> Result<Vec<Track>, AppError> {
        self.catalog.all()
    }

    pub fn track_details(&self, id: TrackId) -> Result<TrackDetails, AppError> {
        let folder = PathBuf::from(self.settings.get().watched_folder);
        self.catalog.details(id, &folder)
    }

    pub fn save_tag_edit(&self, edit: TagEdit) -> Result<Track, AppError> {
        self.editor.save(&edit)
    }

    pub fn reset_tag_edit(&self, id: TrackId) -> Result<Track, AppError> {
        self.editor.reset(id)
    }

    pub fn folder_status(&self) -> Result<FolderStatus, AppError> {
        self.status.read()
    }

    /// Sends the current folder status to the UI (the watcher's health changed).
    pub fn publish_folder_status(&self) {
        match self.folder_status() {
            Ok(status) => self.events.emit(FOLDER_STATUS, &status),
            Err(error) => warn!(%error, "cannot read the folder status"),
        }
    }

    /// Requests waiting behind a running scan (for tests and diagnostics).
    pub fn waiting_scans(&self) -> usize {
        self.gate.waiting()
    }

    /// Scans the watched folder. During a running scan this waits for it and returns its report.
    pub fn rescan(&self) -> Result<ScanReport, AppError> {
        self.gate.run_or_join(|| {
            let folder = self.watched_folder()?;
            self.scan_folder(&folder)
        })
    }

    /// Scans the watched folder for the folder watcher and returns the ids of the tracks that
    /// scan added (R93). It waits for a running scan and then scans itself rather than joining
    /// it: a joined scan may have skipped the very download the watcher just released.
    pub fn scan_for_watcher(&self) -> Result<Vec<TrackId>, AppError> {
        let mut added = Vec::new();
        self.gate.run_after_current(|| {
            let folder = self.watched_folder()?;
            let (report, ids) = self.scan_folder_collecting(&folder)?;
            added = ids;
            Ok(report)
        })?;
        Ok(added)
    }

    /// Makes `path` the watched folder (nothing is cleared) and scans it. Until a scan of a
    /// different folder has finished, scans run with path reuse off, so its files never take
    /// over another folder's tracks. The switch happens inside the gate, after any running scan.
    pub fn choose_folder(&self, path: &str) -> Result<FolderStatus, AppError> {
        let folder = Self::validated_folder(path)?;
        self.gate.run_after_current(|| {
            if self.save_folder(path)? {
                self.first_scan_pending.store(true, Ordering::SeqCst);
            }
            self.scan_folder(&folder)
        })?;
        self.folder_status()
    }

    fn scan_folder(&self, folder: &Path) -> Result<ScanReport, AppError> {
        self.scan_folder_collecting(folder)
            .map(|(report, _)| report)
    }

    fn scan_folder_collecting(
        &self,
        folder: &Path,
    ) -> Result<(ScanReport, Vec<TrackId>), AppError> {
        let options = ScanOptions {
            allow_path_reuse: !self.first_scan_pending.load(Ordering::SeqCst),
        };
        let outcome = self.runner.run_collecting(folder, options)?;
        self.first_scan_pending.store(false, Ordering::SeqCst);
        Ok(outcome)
    }

    /// Stores `path` as the watched folder; true when that changed it.
    fn save_folder(&self, path: &str) -> Result<bool, AppError> {
        let current = self.settings.get();
        if Path::new(&current.watched_folder) == Path::new(path) {
            return Ok(false);
        }
        let saved = self.settings.update_folder(path)?;
        self.events.emit(SETTINGS_CHANGED, &saved);
        Ok(true)
    }

    /// The folder as a path, if it is absolute and exists.
    pub fn validated_folder(path: &str) -> Result<PathBuf, AppError> {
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
