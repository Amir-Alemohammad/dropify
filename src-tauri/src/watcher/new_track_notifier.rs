use crate::types::Track;

/// Tells the user about new downloads while the window is not in front (FR-004-7). Spec 009
/// provides the real desktop notification.
pub trait NewTrackNotifier: Send + Sync {
    fn notify(&self, tracks: &[Track]);
}

/// Stands in until the desktop notification exists.
pub struct NoopNewTrackNotifier;

impl NewTrackNotifier for NoopNewTrackNotifier {
    fn notify(&self, _tracks: &[Track]) {}
}
