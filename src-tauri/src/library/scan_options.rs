/// Switches that change how a scan treats edge cases.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ScanOptions {
    /// A different file at the path of a missing track is that track with new content
    /// (restored and refreshed). Off: it is inserted as a new track.
    pub allow_path_reuse: bool,
}

impl Default for ScanOptions {
    fn default() -> Self {
        Self {
            allow_path_reuse: true,
        }
    }
}
