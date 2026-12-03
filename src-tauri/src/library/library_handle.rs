use std::sync::Arc;

use super::LibraryService;
use crate::errors::AppError;

/// The library service, or the reason there is none (the database did not open). Library
/// commands read it through [`LibraryHandle::service`], so the app starts either way and the
/// UI gets the startup error.
#[derive(Clone)]
pub struct LibraryHandle {
    service: Result<Arc<LibraryService>, String>,
}

impl LibraryHandle {
    pub fn ready(service: LibraryService) -> Self {
        Self {
            service: Ok(Arc::new(service)),
        }
    }

    pub fn unavailable(database_error: String) -> Self {
        Self {
            service: Err(database_error),
        }
    }

    /// The service, or an `AppError::Database` carrying the startup error.
    pub fn service(&self) -> Result<&Arc<LibraryService>, AppError> {
        self.service
            .as_ref()
            .map_err(|message| AppError::Database(message.clone()))
    }
}

impl std::fmt::Debug for LibraryHandle {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("LibraryHandle")
            .field("ready", &self.service.is_ok())
            .finish()
    }
}
