use std::io;
use std::path::Path;
use std::sync::{Arc, Mutex};

use dropify_lib::desktop::{CommandRunner, FileManager, FileUri};

type Calls = Arc<Mutex<Vec<(String, Vec<String>)>>>;

/// Records calls; never starts a program. `fail_gdbus` makes the D-Bus call fail.
struct RecordingRunner {
    calls: Calls,
    fail_gdbus: bool,
    fail_all: bool,
}

impl CommandRunner for RecordingRunner {
    fn run(&self, program: &str, args: &[String]) -> io::Result<bool> {
        self.calls
            .lock()
            .unwrap()
            .push((program.to_owned(), args.to_vec()));
        Ok(!(self.fail_all || (self.fail_gdbus && program == "gdbus")))
    }
}

fn manager(fail_gdbus: bool, fail_all: bool) -> (FileManager, Calls) {
    let calls: Calls = Arc::default();
    let runner = RecordingRunner {
        calls: calls.clone(),
        fail_gdbus,
        fail_all,
    };
    (FileManager::new(Box::new(runner)), calls)
}

#[test]
fn show_selects_the_file_through_dbus_with_plain_arguments() {
    let (manager, calls) = manager(false, false);
    manager.show(Path::new("/music/a b/it's.mp3")).unwrap();
    let calls = calls.lock().unwrap();
    assert_eq!(calls.len(), 1);
    assert_eq!(calls[0].0, "gdbus");
    let expected: Vec<String> = [
        "call",
        "--session",
        "--dest",
        "org.freedesktop.FileManager1",
        "--object-path",
        "/org/freedesktop/FileManager1",
        "--method",
        "org.freedesktop.FileManager1.ShowItems",
        "['file:///music/a%20b/it%27s.mp3']",
        "",
    ]
    .iter()
    .map(|part| (*part).to_owned())
    .collect();
    assert_eq!(calls[0].1, expected);
}

#[test]
fn show_falls_back_to_opening_the_folder() {
    let (manager, calls) = manager(true, false);
    manager.show(Path::new("/music/song.mp3")).unwrap();
    let calls = calls.lock().unwrap();
    assert_eq!(calls.len(), 2);
    assert_eq!(calls[1], ("xdg-open".to_owned(), vec!["/music".to_owned()]));
}

#[test]
fn show_fails_when_both_attempts_fail() {
    let (manager, _) = manager(true, true);
    assert!(manager.show(Path::new("/music/song.mp3")).is_err());
}

#[test]
fn uri_encodes_persian_names() {
    let uri = FileUri::from_path(Path::new("/m/آهنگ.mp3"));
    assert_eq!(uri, "file:///m/%D8%A2%D9%87%D9%86%DA%AF.mp3");
}
