use crate::{Backend, Handler, KeyboardBackend, PlatformError};

impl KeyboardBackend for Backend {
    fn run(self, _handler: Handler) -> Result<(), PlatformError> {
        Err(PlatformError::Unsupported)
    }
}

/// Return an unsupported-platform error for text replacement.
pub fn send_output(_backspaces: usize, _text: &str) -> Result<(), PlatformError> {
    Err(PlatformError::Unsupported)
}

/// Return the foreground app when supported.
pub fn foreground_app() -> Option<String> {
    None
}
