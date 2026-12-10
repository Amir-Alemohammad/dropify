/// How the watcher picks its first source.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WatchStartMode {
    /// Try the OS watch; fall back when it fails.
    Native,
    /// Poll from the start (tests drive the fallback without exhausting inotify).
    Polling,
}
