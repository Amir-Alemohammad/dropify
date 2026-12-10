use std::sync::Arc;

use super::{NotificationSender, NotificationText};
use crate::types::Track;
use crate::watcher::NewTrackNotifier;

/// The desktop notification for new downloads (FR-004-7). `NewTrackAnnouncer` has already
/// checked the setting and the window focus, so this only shows the text.
pub struct DesktopNotifier {
    sender: Arc<dyn NotificationSender>,
}

impl DesktopNotifier {
    pub fn new(sender: Arc<dyn NotificationSender>) -> Self {
        Self { sender }
    }
}

impl NewTrackNotifier for DesktopNotifier {
    fn notify(&self, tracks: &[Track]) {
        if !tracks.is_empty() {
            self.sender.send(NotificationText::new_tracks(tracks));
        }
    }
}
