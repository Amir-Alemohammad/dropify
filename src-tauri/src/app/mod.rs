//! Application wiring: shared state and the Tauri builder.

mod app_builder;
mod app_quitter;
mod app_state;
mod logger;
mod logger_slot;
mod service_handle;

pub use app_builder::AppBuilder;
pub use app_quitter::AppQuitter;
pub use app_state::AppState;
pub use logger::{Logger, LoggerGuard};
pub use logger_slot::LoggerSlot;
pub use service_handle::ServiceHandle;
