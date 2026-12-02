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
    AppBuilder::new()
        .build(tauri::Builder::default())
        .run(tauri::generate_context!())
        .expect("error while running Dropify");
}
