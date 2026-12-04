use std::panic::{catch_unwind, AssertUnwindSafe};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::channel;
use std::sync::Arc;
use std::thread;
use std::time::{Duration, Instant};

use dropify_lib::errors::AppError;
use dropify_lib::library::ScanGate;
use dropify_lib::types::ScanReport;

const WAIT: Duration = Duration::from_secs(10);

fn report(total: u32) -> ScanReport {
    ScanReport {
        added: 0,
        updated: 0,
        missing: 0,
        restored: 0,
        total,
        finished_at: 0,
    }
}

fn wait_for_waiting(gate: &ScanGate, count: usize) {
    let started = Instant::now();
    while gate.waiting() < count {
        assert!(started.elapsed() < WAIT, "nothing started waiting");
        thread::sleep(Duration::from_millis(5));
    }
}

/// Runs `work` on another thread and fails the test if it does not finish in time (a gate
/// left locked would hang it forever).
fn finishes_in_time<T: Send + 'static>(work: impl FnOnce() -> T + Send + 'static) -> T {
    let (done, finished) = channel();
    thread::spawn(move || done.send(work()).unwrap());
    finished.recv_timeout(WAIT).expect("the gate stayed locked")
}

#[test]
fn a_scan_asked_for_during_an_exclusive_run_waits_then_runs_itself() {
    let gate = Arc::new(ScanGate::new());
    let (entered, in_edit) = channel();
    let (release, released) = channel::<()>();
    let editing = Arc::new(AtomicBool::new(false));
    let edit = {
        let (gate, editing) = (gate.clone(), editing.clone());
        thread::spawn(move || {
            gate.run_exclusive(|| {
                editing.store(true, Ordering::SeqCst);
                entered.send(()).unwrap();
                released.recv_timeout(WAIT).unwrap();
                editing.store(false, Ordering::SeqCst);
                Ok(())
            })
        })
    };
    in_edit.recv_timeout(WAIT).unwrap();
    let scan = {
        let (gate, editing) = (gate.clone(), editing.clone());
        thread::spawn(move || {
            gate.run_or_join(|| {
                assert!(
                    !editing.load(Ordering::SeqCst),
                    "the scan ran beside the edit"
                );
                Ok(report(7))
            })
        })
    };
    wait_for_waiting(&gate, 1);
    assert!(!scan.is_finished());

    release.send(()).unwrap();

    edit.join().unwrap().unwrap();
    assert_eq!(scan.join().unwrap().unwrap().total, 7);
    assert_eq!(gate.waiting(), 0);
}

#[test]
fn a_panic_inside_an_exclusive_run_leaves_the_gate_usable() {
    let gate = Arc::new(ScanGate::new());

    let outcome = catch_unwind(AssertUnwindSafe(|| {
        gate.run_exclusive::<()>(|| panic!("the edit panicked"))
    }));

    assert!(outcome.is_err());
    let after = gate.clone();
    let scanned = finishes_in_time(move || after.run_or_join(|| Ok(report(1))));
    assert_eq!(scanned.unwrap().total, 1);
    let edited = finishes_in_time(move || gate.run_exclusive(|| Ok::<_, AppError>(3)));
    assert_eq!(edited.unwrap(), 3);
}

#[test]
fn a_panicking_scan_leaves_the_gate_usable() {
    let gate = Arc::new(ScanGate::new());

    let outcome = catch_unwind(AssertUnwindSafe(|| {
        gate.run_or_join(|| panic!("the scan panicked"))
    }));

    assert!(outcome.is_err());
    let scanned = finishes_in_time(move || gate.run_after_current(|| Ok(report(2))));
    assert_eq!(scanned.unwrap().total, 2);
}
