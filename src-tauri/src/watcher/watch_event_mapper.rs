use notify::event::{AccessKind, AccessMode, CreateKind, ModifyKind};
use notify::{Event, EventKind};

use crate::types::{FileActivity, WatchChange};

/// Turns one file-system event into the changes the watcher acts on.
pub struct WatchEventMapper;

impl WatchEventMapper {
    pub fn map(event: &Event) -> Vec<WatchChange> {
        match event.kind {
            EventKind::Create(CreateKind::Folder) => vec![WatchChange::RescanNeeded],
            EventKind::Create(_) | EventKind::Modify(ModifyKind::Data(_) | ModifyKind::Any) => {
                Self::activity(event, FileActivity::Written)
            }
            EventKind::Access(AccessKind::Close(AccessMode::Write)) => {
                Self::activity(event, FileActivity::Closed)
            }
            EventKind::Modify(ModifyKind::Name(_)) | EventKind::Remove(_) => Self::gone(event),
            _ => Vec::new(),
        }
    }

    fn activity(event: &Event, activity: FileActivity) -> Vec<WatchChange> {
        event
            .paths
            .iter()
            .map(|path| WatchChange::Activity(path.clone(), activity))
            .collect()
    }

    fn gone(event: &Event) -> Vec<WatchChange> {
        let mut changes: Vec<_> = event.paths.iter().cloned().map(WatchChange::Gone).collect();
        changes.push(WatchChange::RescanNeeded);
        changes
    }
}
