use std::path::Path;

use super::command_runner::{CommandRunner, SystemCommandRunner};
use super::file_uri::FileUri;
use crate::constants::file_manager::{
    EMPTY_STARTUP_ID, FILE_MANAGER_DESTINATION, FILE_MANAGER_OBJECT_PATH, GDBUS_PROGRAM,
    SHOW_ITEMS_METHOD, XDG_OPEN_PROGRAM,
};
use crate::errors::AppError;

/// Opens the file manager with a file selected (AC-006-6).
pub struct FileManager {
    runner: Box<dyn CommandRunner>,
}

impl FileManager {
    pub fn new(runner: Box<dyn CommandRunner>) -> Self {
        Self { runner }
    }

    pub fn system() -> Self {
        Self::new(Box::new(SystemCommandRunner))
    }

    /// Selects `path` through the file manager's D-Bus interface; when that fails, opens
    /// the folder that holds it.
    pub fn show(&self, path: &Path) -> Result<(), AppError> {
        if self.show_items(path) {
            return Ok(());
        }
        self.open_folder(path)
    }

    fn show_items(&self, path: &Path) -> bool {
        let uris = format!("['{}']", FileUri::from_path(path));
        let args = Self::strings(&[
            "call",
            "--session",
            "--dest",
            FILE_MANAGER_DESTINATION,
            "--object-path",
            FILE_MANAGER_OBJECT_PATH,
            "--method",
            SHOW_ITEMS_METHOD,
            &uris,
            EMPTY_STARTUP_ID,
        ]);
        matches!(self.runner.run(GDBUS_PROGRAM, &args), Ok(true))
    }

    fn open_folder(&self, path: &Path) -> Result<(), AppError> {
        let folder = path
            .parent()
            .ok_or_else(|| AppError::NotFound(path.display().to_string()))?;
        let args = vec![folder.to_string_lossy().into_owned()];
        match self.runner.run(XDG_OPEN_PROGRAM, &args)? {
            true => Ok(()),
            false => Err(AppError::Internal(format!(
                "{XDG_OPEN_PROGRAM} could not open {}",
                folder.display()
            ))),
        }
    }

    fn strings(parts: &[&str]) -> Vec<String> {
        parts.iter().map(|part| (*part).to_owned()).collect()
    }
}
