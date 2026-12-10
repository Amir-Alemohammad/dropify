use std::sync::mpsc::{self, Sender};
use std::thread;

use notify_rust::{Hint, Notification};
use tracing::warn;

use super::NotificationSender;
use crate::constants::notifications::{
    NOTIFICATION_APP_NAME, NOTIFICATION_DESKTOP_ENTRY, NOTIFICATION_ICON,
};
use crate::constants::threads::NOTIFICATIONS_THREAD_NAME;
use crate::types::NotificationMessage;

/// Sends notifications to the desktop's notification service (`org.freedesktop.Notifications`
/// on the session bus; local D-Bus only). The D-Bus calls run on a thread of their own, so the
/// watcher and the observers never wait for the service.
pub struct FreedesktopNotifications {
    messages: Option<Sender<NotificationMessage>>,
}

impl FreedesktopNotifications {
    pub fn start() -> Self {
        let (messages, receiver) = mpsc::channel::<NotificationMessage>();
        let spawned = thread::Builder::new()
            .name(NOTIFICATIONS_THREAD_NAME.to_owned())
            .spawn(move || {
                for message in receiver {
                    Self::show(&message);
                }
            });
        if let Err(error) = &spawned {
            warn!(%error, "cannot start the notifications thread");
        }
        Self {
            messages: spawned.is_ok().then_some(messages),
        }
    }

    fn show(message: &NotificationMessage) {
        let shown = Notification::new()
            .appname(NOTIFICATION_APP_NAME)
            .icon(NOTIFICATION_ICON)
            .hint(Hint::DesktopEntry(NOTIFICATION_DESKTOP_ENTRY.to_owned()))
            .summary(&message.title)
            .body(&message.body)
            .show();
        if let Err(error) = shown {
            warn!(%error, "cannot show a desktop notification");
        }
    }
}

impl NotificationSender for FreedesktopNotifications {
    fn send(&self, message: NotificationMessage) {
        let Some(messages) = &self.messages else {
            return;
        };
        if messages.send(message).is_err() {
            warn!("the notifications thread has ended");
        }
    }
}
