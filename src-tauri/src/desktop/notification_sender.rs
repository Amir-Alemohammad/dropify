use crate::types::NotificationMessage;

/// Shows desktop notifications. `send` returns at once; a notification that cannot be shown
/// is logged, never an error for the caller.
pub trait NotificationSender: Send + Sync {
    fn send(&self, message: NotificationMessage);
}
