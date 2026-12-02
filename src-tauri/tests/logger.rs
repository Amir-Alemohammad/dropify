mod common;

use common::TempHome;
use dropify_lib::app::Logger;
use dropify_lib::paths::AppPaths;

#[test]
fn init_writes_the_start_line_with_the_version() {
    let home = TempHome::new();
    let paths = AppPaths::with_root(home.path());
    paths.ensure_dirs().expect("ensure_dirs");

    let guard = Logger::init(&paths).expect("init logger");
    drop(guard);

    // Daily rotation names the file `dropify.<date>.log`.
    let log_file = std::fs::read_dir(paths.state_dir())
        .expect("read state dir")
        .map(|entry| entry.expect("entry").path())
        .find(|path| {
            let name = path.file_name().unwrap().to_string_lossy().into_owned();
            name.starts_with("dropify.") && name.ends_with(".log")
        })
        .expect("log file exists");
    let content = std::fs::read_to_string(log_file).expect("read log");
    let first_line = content.lines().next().expect("log has a line");

    assert!(
        first_line.contains(&format!("Dropify {} starting", env!("CARGO_PKG_VERSION"))),
        "unexpected first line: {first_line}"
    );
}
