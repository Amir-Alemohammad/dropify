use std::collections::HashSet;

use crate::types::{ScanReport, TrackId};

/// Running counts of one scan. A track marked missing and restored in the same scan (a rename
/// or move) is not reported as missing.
pub struct ScanTally {
    report: ScanReport,
    vanished: HashSet<TrackId>,
}

impl ScanTally {
    pub fn new(vanished: Vec<TrackId>) -> Self {
        Self {
            report: ScanReport::default(),
            vanished: vanished.into_iter().collect(),
        }
    }

    pub fn vanished(&mut self, id: TrackId) {
        self.vanished.insert(id);
    }

    pub fn added(&mut self) {
        self.report.added += 1;
    }

    pub fn updated(&mut self) {
        self.report.updated += 1;
    }

    pub fn restored(&mut self, id: TrackId) {
        self.report.restored += 1;
        self.vanished.remove(&id);
    }

    pub fn into_report(mut self, total: u32, finished_at: i64) -> ScanReport {
        self.report.missing = self.vanished.len() as u32;
        self.report.total = total;
        self.report.finished_at = finished_at;
        self.report
    }
}
