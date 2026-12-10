use std::sync::Arc;

use crate::errors::AppError;

/// A service that needs the database, or the reason there is none (the database did not
/// open). Commands read it through [`ServiceHandle::service`], so the app starts either way
/// and the UI gets the startup error (R28).
pub struct ServiceHandle<S> {
    service: Result<Arc<S>, String>,
}

impl<S> ServiceHandle<S> {
    pub fn ready(service: S) -> Self {
        Self::shared(Arc::new(service))
    }

    /// A ready service that is also held elsewhere.
    pub fn shared(service: Arc<S>) -> Self {
        Self {
            service: Ok(service),
        }
    }

    pub fn unavailable(database_error: String) -> Self {
        Self {
            service: Err(database_error),
        }
    }

    /// The service, or an `AppError::Database` carrying the startup error.
    pub fn service(&self) -> Result<&Arc<S>, AppError> {
        self.service
            .as_ref()
            .map_err(|message| AppError::Database(message.clone()))
    }
}

impl<S> Clone for ServiceHandle<S> {
    fn clone(&self) -> Self {
        Self {
            service: self.service.clone(),
        }
    }
}

impl<S> std::fmt::Debug for ServiceHandle<S> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ServiceHandle")
            .field("ready", &self.service.is_ok())
            .finish()
    }
}
