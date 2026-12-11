//! Vietnamese input composition independent of the platform and UI.
#![forbid(unsafe_code)]
#![deny(missing_docs)]

mod chars;
mod config;
mod engine;
mod keymap;
mod syllable;
mod tone;

pub use config::{EngineConfig, InputMethod, ToneStyle};
pub use engine::{Engine, KeyOutput};
