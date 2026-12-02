//! Typed event emitter that pushes backend events to the UI.

mod event_emitter;
mod event_sink;

pub use event_emitter::EventEmitter;
pub use event_sink::EventSink;
