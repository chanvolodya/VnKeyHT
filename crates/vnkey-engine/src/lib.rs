//! Vietnamese input composition independent of the platform and UI.
#![forbid(unsafe_code)]
#![deny(missing_docs)]

mod chars;
mod config;
mod convert;
mod engine;
mod keymap;
mod macros;
mod syllable;
mod tone;

pub use config::{EngineConfig, InputMethod, ToneStyle};
pub use convert::{change_case, convert, remove_diacritics, CaseMode, Charset, ConvertError};
pub use engine::{CompletedWord, Engine, KeyOutput};
pub use macros::{MacroError, MacroTable};
