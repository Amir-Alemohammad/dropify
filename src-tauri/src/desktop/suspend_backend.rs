use crate::errors::AppError;
use crate::types::InhibitHandle;

/// Asks the system not to suspend while music plays, and gives the request back.
pub trait SuspendBackend: Send + Sync {
    fn inhibit(&self) -> Result<InhibitHandle, AppError>;
    fn release(&self, handle: InhibitHandle);
}
