mod common;

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::{Duration, Instant};

use common::embedded_picture::{embed_picture, garbage_picture};
use common::fake_clock::FakeClock;
use common::fake_metadata_source::FakeMetadataSource;
use common::{copy_fixture, fixture};
use dropify_lib::db::Database;
use dropify_lib::library::{
    Fingerprinter, LibraryScanner, ScanOptions, SystemTickClock, TrackRepository,
};
use dropify_lib::metadata::{CoverCache, KnownArtists, TagReader};
use dropify_lib::types::{FileActivity, ScanLimits, ScanReport};
use dropify_lib::watcher::{DownloadSettler, PendingDownloads, PlayableProbe};
use rusqlite::params;
use tempfile::TempDir;

const START: i64 = 1_700_000_000;

struct Harness {
    dir: TempDir,
    db: Arc<Database>,
    repo: TrackRepository,
    source: Arc<FakeMetadataSource>,
    clock: Arc<FakeClock>,
    scanner: LibraryScanner,
}

impl Harness {
    fn new() -> Self {
        let dir = TempDir::new().unwrap();
        let db = Arc::new(Database::open_in_memory().unwrap());
        let source = Arc::new(FakeMetadataSource::default());
        let clock = Arc::new(FakeClock::new(START));
        let limits = ScanLimits {
            min_bytes: 1,
            ..ScanLimits::default()
        };
        let scanner =
            LibraryScanner::new(db.clone(), source.clone(), limits).with_clock(clock.clone());
        Self {
            repo: TrackRepository::new(db.clone()),
            dir,
            db,
            source,
            clock,
            scanner,
        }
    }

    fn root(&self) -> &Path {
        self.dir.path()
    }

    fn path(&self, rel: &str) -> PathBuf {
        self.root().join(rel)
    }

    fn add(&self, fixture_name: &str, rel: &str) {
        copy_fixture(fixture_name, &self.path(rel));
    }

    fn scan(&self) -> ScanReport {
        self.scanner.scan(self.root(), |_, _| {}).unwrap()
    }

    fn id_at(&self, rel: &str) -> i64 {
        self.repo.find_by_rel_path(rel).unwrap().unwrap().id.0
    }

    fn present_paths(&self) -> Vec<String> {
        let mut paths: Vec<_> = self
            .repo
            .list_present()
            .unwrap()
            .into_iter()
            .map(|r| r.rel_path)
            .collect();
        paths.sort();
        paths
    }
}

fn seed_folder(h: &Harness) {
    for name in [
        "tone-cbr.mp3",
        "tone.flac",
        "tone.m4a",
        "tone.wav",
        "tone.ogg",
        "tagged.mp3",
        "tone-opus.ogg",
    ] {
        h.add(name, name);
    }
    h.add("cover.m4a", "sub/cover.m4a");
}

fn snapshot(root: &Path) -> BTreeMap<String, (u64, std::time::SystemTime)> {
    fn visit(dir: &Path, root: &Path, out: &mut BTreeMap<String, (u64, std::time::SystemTime)>) {
        for item in fs::read_dir(dir).unwrap() {
            let path = item.unwrap().path();
            let meta = fs::metadata(&path).unwrap();
            let name = path.strip_prefix(root).unwrap().display().to_string();
            out.insert(name, (meta.len(), meta.modified().unwrap()));
            if meta.is_dir() {
                visit(&path, root, out);
            }
        }
    }
    let mut out = BTreeMap::new();
    visit(root, root, &mut out);
    out
}

#[test]
fn first_scan_adds_every_supported_file() {
    let h = Harness::new();
    seed_folder(&h);
    let report = h.scan();
    assert_eq!(report.added, 7);
    assert_eq!((report.updated, report.missing, report.restored), (0, 0, 0));
    assert_eq!(report.total, 7);
    assert_eq!(h.present_paths().len(), 7);
    assert!(!h.present_paths().contains(&"tone-opus.ogg".to_owned()));
    assert_eq!(h.repo.last_scan_at().unwrap(), Some(START));
}

#[test]
fn second_scan_changes_nothing_and_reads_no_metadata() {
    let h = Harness::new();
    seed_folder(&h);
    h.scan();
    h.source.reset();
    let report = h.scan();
    assert_eq!(
        (
            report.added,
            report.updated,
            report.missing,
            report.restored
        ),
        (0, 0, 0, 0)
    );
    assert_eq!(report.total, 7);
    assert_eq!(h.source.read_count(), 0);
}

#[test]
fn changed_file_is_read_again_and_updated() {
    let h = Harness::new();
    h.add("tone-cbr.mp3", "a.mp3");
    h.scan();
    let id = h.id_at("a.mp3");
    h.add("tone-vbr.mp3", "a.mp3");
    let report = h.scan();
    assert_eq!(report.updated, 1);
    assert_eq!(h.id_at("a.mp3"), id);
    assert_eq!(
        h.repo
            .get(dropify_lib::types::TrackId(id))
            .unwrap()
            .unwrap()
            .size,
        fs::metadata(h.path("a.mp3")).unwrap().len()
    );
}

#[test]
fn moved_out_file_goes_missing_and_returns_with_its_override() {
    let h = Harness::new();
    h.add("tone-cbr.mp3", "a.mp3");
    h.add("tone.flac", "b.flac");
    h.scan();
    let id = h.id_at("a.mp3");
    h.db.with_conn(|c| {
        c.execute(
            "INSERT INTO overrides (track_id, title) VALUES (?1, 'Mine')",
            params![id],
        )?;
        Ok(())
    })
    .unwrap();
    let parking = TempDir::new().unwrap();
    let parked = parking.path().join("a.mp3");
    fs::rename(h.path("a.mp3"), &parked).unwrap();
    let report = h.scan();
    assert_eq!((report.missing, report.total), (1, 1));
    assert_eq!(h.present_paths(), vec!["b.flac"]);
    fs::rename(&parked, h.path("a.mp3")).unwrap();
    let report = h.scan();
    assert_eq!((report.restored, report.added), (1, 0));
    let row = h.repo.find_by_rel_path("a.mp3").unwrap().unwrap();
    assert_eq!(row.id.0, id);
    assert_eq!(row.missing_since, None);
    assert_eq!(row.override_title.as_deref(), Some("Mine"));
}

#[test]
fn renamed_file_keeps_its_id_in_one_scan() {
    let h = Harness::new();
    h.add("tone-cbr.mp3", "old name.mp3");
    h.scan();
    let id = h.id_at("old name.mp3");
    fs::rename(h.path("old name.mp3"), h.path("new name.mp3")).unwrap();
    let report = h.scan();
    assert_eq!((report.added, report.missing, report.restored), (0, 0, 1));
    assert_eq!(report.total, 1);
    assert_eq!(h.present_paths(), vec!["new name.mp3"]);
    assert_eq!(h.id_at("new name.mp3"), id);
}

#[test]
fn file_back_at_its_old_path_with_new_content_is_the_same_track() {
    let h = Harness::new();
    h.add("tone-cbr.mp3", "a.mp3");
    h.scan();
    let id = h.id_at("a.mp3");
    fs::remove_file(h.path("a.mp3")).unwrap();
    h.scan();
    h.add("tone-vbr.mp3", "a.mp3");
    let report = h.scan();
    assert_eq!((report.restored, report.added), (1, 0));
    let row = h.repo.find_by_rel_path("a.mp3").unwrap().unwrap();
    assert_eq!(row.id.0, id);
    assert_eq!(row.missing_since, None);
    assert_eq!(row.size, fs::metadata(h.path("a.mp3")).unwrap().len());
    assert_eq!(
        row.fingerprint,
        Fingerprinter::fingerprint(&h.path("a.mp3")).unwrap()
    );
}

#[test]
fn present_files_with_equal_content_are_never_merged() {
    let h = Harness::new();
    h.add("tone-cbr.mp3", "a.mp3");
    h.add("tone-cbr.mp3", "b.mp3");
    let report = h.scan();
    assert_eq!(report.added, 2);
    assert_ne!(h.id_at("a.mp3"), h.id_at("b.mp3"));
}

#[test]
fn most_recently_missing_track_is_restored_when_several_match() {
    let h = Harness::new();
    h.add("tone-cbr.mp3", "a.mp3");
    h.add("tone-cbr.mp3", "b.mp3");
    h.scan();
    let (a, b) = (h.id_at("a.mp3"), h.id_at("b.mp3"));
    fs::remove_file(h.path("a.mp3")).unwrap();
    h.scan();
    h.clock.advance_days(1);
    fs::remove_file(h.path("b.mp3")).unwrap();
    h.scan();
    h.add("tone-cbr.mp3", "c.mp3");
    let report = h.scan();
    assert_eq!(report.restored, 1);
    assert_eq!(h.id_at("c.mp3"), b);
    assert!(h
        .repo
        .get(dropify_lib::types::TrackId(a))
        .unwrap()
        .unwrap()
        .missing_since
        .is_some());
}

#[test]
fn old_missing_tracks_are_purged_with_their_overrides() {
    let h = Harness::new();
    h.add("tone-cbr.mp3", "a.mp3");
    h.add("tone.flac", "b.flac");
    h.scan();
    let id = h.id_at("a.mp3");
    h.db.with_conn(|c| {
        c.execute(
            "INSERT INTO overrides (track_id, title) VALUES (?1, 'Mine')",
            params![id],
        )?;
        Ok(())
    })
    .unwrap();
    fs::remove_file(h.path("a.mp3")).unwrap();
    h.clock.advance_days(1);
    h.scan();
    h.clock.advance_days(89);
    h.scan();
    assert!(h.repo.find_by_rel_path("a.mp3").unwrap().is_some());
    h.clock.advance_days(2);
    h.scan();
    assert!(h.repo.find_by_rel_path("a.mp3").unwrap().is_none());
    let overrides: i64 =
        h.db.with_conn(|c| Ok(c.query_row("SELECT COUNT(*) FROM overrides", [], |r| r.get(0))?))
            .unwrap();
    assert_eq!(overrides, 0);
}

#[test]
fn file_that_grows_during_the_scan_is_skipped_then_picked_up() {
    let h = Harness::new();
    h.add("tone.flac", "stable.flac");
    h.add("tone-cbr.mp3", "growing.mp3");
    h.source.on_read(|path| {
        if path.ends_with("growing.mp3") {
            use std::io::Write;
            let mut file = fs::OpenOptions::new().append(true).open(path).unwrap();
            file.write_all(b"more bytes").unwrap();
        }
    });
    let report = h.scan();
    assert_eq!((report.added, report.total), (1, 1));
    assert!(h.repo.find_by_rel_path("growing.mp3").unwrap().is_none());
    h.source.clear_hook();
    let report = h.scan();
    assert_eq!((report.added, report.total), (1, 2));
}

#[test]
fn scanning_never_changes_the_folder() {
    let h = Harness::new();
    seed_folder(&h);
    let before = snapshot(h.root());
    h.scan();
    assert_eq!(snapshot(h.root()), before);
    fs::remove_file(h.path("tone.wav")).unwrap();
    let before_second = snapshot(h.root());
    h.scan();
    assert_eq!(snapshot(h.root()), before_second);
    assert_eq!(before.len(), before_second.len() + 1);
}

#[test]
fn progress_reports_each_file_against_the_total() {
    let h = Harness::new();
    seed_folder(&h);
    let calls = std::sync::Mutex::new(Vec::new());
    h.scanner
        .scan(h.root(), |done, total| {
            calls.lock().unwrap().push((done, total))
        })
        .unwrap();
    let calls = calls.into_inner().unwrap();
    assert_eq!(calls.len(), 7);
    assert_eq!(calls.last(), Some(&(7, 7)));
}

#[test]
fn thousand_files_scan_fast_and_rescan_faster() {
    let h = Harness::new();
    let source = fixture("tone-cbr.mp3");
    for i in 0..1_000 {
        let dir = h.path(&format!("d{}", i % 10));
        fs::create_dir_all(&dir).unwrap();
        fs::copy(&source, dir.join(format!("t{i}.mp3"))).unwrap();
    }
    let started = Instant::now();
    let report = h.scan();
    let first = started.elapsed();
    assert_eq!(report.added, 1_000);
    let started = Instant::now();
    let report = h.scan();
    let second = started.elapsed();
    eprintln!("first scan {first:?}, rescan {second:?}");
    assert_eq!(report.total, 1_000);
    assert!(first < Duration::from_secs(20), "first scan took {first:?}");
    assert!(second < Duration::from_secs(2), "rescan took {second:?}");
}

#[test]
fn renamed_onto_a_missing_tracks_old_path_keeps_its_own_identity() {
    let h = Harness::new();
    h.add("tone-cbr.mp3", "x.mp3");
    h.add("tone.flac", "y.mp3");
    h.scan();
    let (a, b) = (h.id_at("x.mp3"), h.id_at("y.mp3"));
    h.db.with_conn(|c| {
        c.execute(
            "INSERT INTO overrides (track_id, title) VALUES (?1, 'Mine')",
            params![b],
        )?;
        Ok(())
    })
    .unwrap();
    fs::remove_file(h.path("x.mp3")).unwrap();
    h.scan();
    fs::rename(h.path("y.mp3"), h.path("x.mp3")).unwrap();
    let report = h.scan();
    assert_eq!((report.added, report.missing, report.restored), (0, 0, 1));
    assert_eq!(report.total, 1);
    let row = h.repo.find_by_rel_path("x.mp3").unwrap().unwrap();
    assert_eq!(row.id.0, b);
    assert_eq!(row.override_title.as_deref(), Some("Mine"));
    let lost = h.repo.get(dropify_lib::types::TrackId(a)).unwrap().unwrap();
    assert!(lost.missing_since.is_some());
    assert_ne!(lost.rel_path, "x.mp3");
}

#[test]
fn total_counts_present_tracks_even_when_an_update_is_skipped() {
    let h = Harness::new();
    h.add("tone-cbr.mp3", "a.mp3");
    h.add("tone.flac", "b.flac");
    h.scan();
    h.add("tone-vbr.mp3", "a.mp3");
    h.source.on_read(|path| {
        use std::io::Write;
        let mut file = fs::OpenOptions::new().append(true).open(path).unwrap();
        file.write_all(b"more bytes").unwrap();
    });
    let report = h.scan();
    assert_eq!((report.updated, report.total), (0, 2));
}

#[test]
fn without_path_reuse_a_different_file_at_a_missing_path_is_a_new_track() {
    let h = Harness::new();
    h.add("tone-cbr.mp3", "x.mp3");
    h.scan();
    let old = h.id_at("x.mp3");
    fs::remove_file(h.path("x.mp3")).unwrap();
    h.scan();
    h.add("tone.flac", "x.mp3");
    let scanner = LibraryScanner::new(h.db.clone(), h.source.clone(), no_min_bytes())
        .with_clock(h.clock.clone())
        .with_options(ScanOptions {
            allow_path_reuse: false,
        });
    let report = scanner.scan(h.root(), |_, _| {}).unwrap();
    assert_eq!((report.added, report.restored), (1, 0));
    assert_ne!(h.id_at("x.mp3"), old);
    let old_row = h
        .repo
        .get(dropify_lib::types::TrackId(old))
        .unwrap()
        .unwrap();
    assert!(old_row.missing_since.is_some());
}

#[test]
fn without_path_reuse_a_different_file_at_a_present_path_replaces_the_track() {
    let h = Harness::new();
    h.add("tone-cbr.mp3", "x.mp3");
    h.scan();
    let old = h.id_at("x.mp3");
    fs::remove_file(h.path("x.mp3")).unwrap();
    h.add("tone.flac", "x.mp3");
    let scanner = LibraryScanner::new(h.db.clone(), h.source.clone(), no_min_bytes())
        .with_clock(h.clock.clone())
        .with_options(ScanOptions {
            allow_path_reuse: false,
        });
    let report = scanner.scan(h.root(), |_, _| {}).unwrap();
    assert_eq!(
        (report.added, report.updated, report.missing, report.total),
        (1, 0, 1, 1)
    );
    assert_ne!(h.id_at("x.mp3"), old);
    let old_row = h
        .repo
        .get(dropify_lib::types::TrackId(old))
        .unwrap()
        .unwrap();
    assert!(old_row.missing_since.is_some());
}

fn no_min_bytes() -> ScanLimits {
    ScanLimits {
        min_bytes: 1,
        ..ScanLimits::default()
    }
}

#[test]
fn scan_with_a_cover_cache_writes_the_cover_for_cover_m4a() {
    let h = Harness::new();
    let cache_dir = TempDir::new().unwrap();
    let cache = Arc::new(CoverCache::new(cache_dir.path()));
    let reader = Arc::new(TagReader::new(Arc::new(KnownArtists::new(Vec::new()))));
    let limits = ScanLimits {
        min_bytes: 1,
        ..ScanLimits::default()
    };
    let scanner = LibraryScanner::new(h.db.clone(), reader, limits).with_cover_cache(cache.clone());
    h.add("cover.m4a", "cover.m4a");
    h.add("tone-cbr.mp3", "tone-cbr.mp3");
    scanner.scan(h.root(), |_, _| {}).unwrap();
    let with_cover = h.repo.find_by_rel_path("cover.m4a").unwrap().unwrap();
    assert!(with_cover.has_cover);
    assert!(cache.path_for(&with_cover.fingerprint).is_file());
    let covers = fs::read_dir(cache_dir.path().join("covers"))
        .unwrap()
        .count();
    assert_eq!(covers, 1);
}

#[test]
fn a_cover_that_cannot_be_cached_still_adds_the_track() {
    let h = Harness::new();
    let cache_dir = TempDir::new().unwrap();
    let cache = Arc::new(CoverCache::new(cache_dir.path()));
    let reader = Arc::new(TagReader::new(Arc::new(KnownArtists::new(Vec::new()))));
    let limits = ScanLimits {
        min_bytes: 1,
        ..ScanLimits::default()
    };
    let scanner = LibraryScanner::new(h.db.clone(), reader, limits).with_cover_cache(cache.clone());
    h.add("tone-cbr.mp3", "broken-cover.mp3");
    embed_picture(&h.path("broken-cover.mp3"), garbage_picture());
    let report = scanner.scan(h.root(), |_, _| {}).unwrap();
    assert_eq!(report.added, 1);
    let row = h
        .repo
        .find_by_rel_path("broken-cover.mp3")
        .unwrap()
        .unwrap();
    assert!(row.has_cover);
    assert!(cache.existing(&row.fingerprint).is_none());
}

#[test]
fn a_wiped_cover_cache_is_rebuilt_for_unchanged_tracks_on_the_next_scan() {
    let h = Harness::new();
    let cache_dir = TempDir::new().unwrap();
    let cache = Arc::new(CoverCache::new(cache_dir.path()));
    let reader = Arc::new(TagReader::new(Arc::new(KnownArtists::new(Vec::new()))));
    let scanner =
        LibraryScanner::new(h.db.clone(), reader, no_min_bytes()).with_cover_cache(cache.clone());
    h.add("cover.m4a", "cover.m4a");
    scanner.scan(h.root(), |_, _| {}).unwrap();
    let row = h.repo.find_by_rel_path("cover.m4a").unwrap().unwrap();
    fs::remove_dir_all(cache_dir.path().join("covers")).unwrap();

    let report = scanner.scan(h.root(), |_, _| {}).unwrap();

    assert_eq!((report.added, report.updated), (0, 0));
    assert!(cache.existing(&row.fingerprint).is_some());
}

/// A pending set holding `rel` of the harness folder, filled the way the watcher does it.
fn pending_with(h: &Harness, rel: &str) -> (PendingDownloads, DownloadSettler) {
    let mut settler =
        DownloadSettler::new(Arc::new(SystemTickClock::new()), Arc::new(PlayableProbe));
    settler.observe(&h.path(rel), FileActivity::Written);
    (settler.pending(), settler)
}

fn pending_scanner(h: &Harness, pending: PendingDownloads) -> LibraryScanner {
    LibraryScanner::new(h.db.clone(), h.source.clone(), no_min_bytes())
        .with_clock(h.clock.clone())
        .with_pending(pending)
}

#[test]
fn a_pending_download_is_not_added_until_it_is_released() {
    let h = Harness::new();
    h.add("tone-cbr.mp3", "download.mp3");
    let (pending, mut settler) = pending_with(&h, "download.mp3");
    let scanner = pending_scanner(&h, pending);
    let report = scanner.scan(h.root(), |_, _| {}).unwrap();
    assert_eq!((report.added, report.total), (0, 0));
    assert_eq!(h.source.read_count(), 0);

    settler.forget(&h.path("download.mp3"));
    let report = scanner.scan(h.root(), |_, _| {}).unwrap();
    assert_eq!((report.added, report.total), (1, 1));
}

#[test]
fn a_track_at_a_pending_path_is_not_marked_missing_or_updated() {
    let h = Harness::new();
    h.add("tone-cbr.mp3", "song.mp3");
    h.scan();
    let id = h.id_at("song.mp3");
    let before = h.repo.find_by_rel_path("song.mp3").unwrap().unwrap();
    h.add("tone.flac", "song.mp3"); // rewritten: a different size
    let (pending, _settler) = pending_with(&h, "song.mp3");
    let report = pending_scanner(&h, pending)
        .scan(h.root(), |_, _| {})
        .unwrap();
    assert_eq!((report.added, report.updated, report.missing), (0, 0, 0));
    let after = h.repo.find_by_rel_path("song.mp3").unwrap().unwrap();
    assert_eq!((after.id.0, after.missing_since), (id, None));
    assert_eq!(after.fingerprint, before.fingerprint);
}

#[test]
fn a_pending_path_whose_file_is_gone_is_still_marked_missing() {
    let h = Harness::new();
    h.add("tone-cbr.mp3", "song.mp3");
    h.scan();
    let (pending, _settler) = pending_with(&h, "song.mp3");
    fs::remove_file(h.path("song.mp3")).unwrap();
    let report = pending_scanner(&h, pending)
        .scan(h.root(), |_, _| {})
        .unwrap();
    assert_eq!(report.missing, 1);
}
