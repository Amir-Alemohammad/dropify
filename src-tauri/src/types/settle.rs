use std::path::PathBuf;

/// What the watcher saw happen to a file.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FileActivity {
    /// Created or modified: someone is writing it.
    Written,
    /// A writer closed it.
    Closed,
}

/// Where a download stands after an observation or a settle pass.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SettleOutcome {
    /// Complete and decodable: safe to list.
    Settled(PathBuf),
    /// Still being watched.
    Pending,
    /// Did not settle in time and is no longer tracked.
    GaveUp(PathBuf),
    /// Not an audio download worth tracking.
    Ignored,
}
