pub mod app;
pub mod commands;
pub mod constants;
pub mod db;
pub mod desktop;
pub mod errors;
pub mod events;
pub mod library;
pub mod metadata;
pub mod paths;
pub mod player;
pub mod playlists;
pub mod search;
pub mod settings;
pub mod types;
pub mod watcher;

use app::AppBuilder;

pub fn run() {
    let app = AppBuilder::new()
        .build(tauri::Builder::default())
        .build(tauri::generate_context!())
        .expect("error while building Dropify");
    app.run(AppBuilder::on_run_event);
}
