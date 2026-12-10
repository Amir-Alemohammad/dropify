use std::path::PathBuf;

/// What the source keeper asks the watch loop to do after a step.
#[derive(Debug, Default)]
pub struct SourceReport {
    /// Files that may be downloads in progress: the settler holds them (R97).
    pub hold: Vec<PathBuf>,
    /// The library should be rescanned.
    pub rescan: bool,
}
