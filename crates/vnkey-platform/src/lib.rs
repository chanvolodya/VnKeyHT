//! Native keyboard hooks and text replacement for the Vietnamese input engine.
//!
//! [KeyboardBackend::run] installs the hook and runs the event loop on the
//! calling thread. The hook callback delivers a [KeyEvent] to the handler,
//! which can call [send_output] to replace text before returning a [KeyAction].
//! Return promptly from the handler. Windows can remove a low-level keyboard
//! hook if its callback exceeds the system's `LowLevelHooksTimeout`.
//!
//! On an interactive Windows desktop, run the end-to-end example from the
//! workspace root with `cargo run -p vnkey-platform --example e2e_windows`.
#![deny(missing_docs)]

#[cfg_attr(target_os = "windows", path = "windows.rs")]
#[cfg_attr(target_os = "macos", path = "macos.rs")]
#[cfg_attr(
    not(any(target_os = "windows", target_os = "macos")),
    path = "unsupported.rs"
)]
mod native;

#[cfg_attr(windows, path = "notifier_windows.rs")]
#[cfg_attr(not(windows), path = "notifier_repaint.rs")]
mod notifier;
pub use notifier::{MainThreadNotifier, NotifyHandle};

#[cfg(windows)]
mod single_instance;

#[cfg(windows)]
pub use single_instance::{activate_current_instance, activate_existing_instance, InstanceGuard};

/// Show the existing instance's settings window. Currently supported only on Windows.
#[cfg(not(windows))]
pub fn activate_existing_instance() -> bool {
    false
}

pub use native::{foreground_app, send_output};

#[cfg(any(target_os = "windows", target_os = "macos"))]
fn output_chars(text: &str) -> impl Iterator<Item = char> + '_ {
    let mut chars = text.chars().peekable();
    std::iter::from_fn(move || match chars.next()? {
        '\r' => {
            chars.next_if_eq(&'\n');
            Some('\n')
        }
        ch => Some(ch),
    })
}

/// Whether the native hook should pass or suppress the original event.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum KeyAction {
    /// Deliver the original event to its target.
    Pass,
    /// Suppress the original event when it represents editable input.
    Swallow,
}

/// A keyboard or mouse notification delivered by the native backend.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct KeyEvent {
    /// The platform-independent meaning of the event.
    pub kind: KeyEventKind,
    /// The foreground executable name, when available.
    pub app_id: Option<String>,
}

/// Input and context changes that matter to the composer.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum KeyEventKind {
    /// A single character translated using the native keyboard layout.
    Char(char),
    /// The Backspace key without a shortcut modifier.
    Backspace,
    /// An action such as navigation or a shortcut that resets composition and passes through.
    ContextReset,
    /// A configured hotkey gesture. Its native events pass through.
    Hotkey,
}

/// Errors that can occur while running the native backend or sending output.
#[derive(Debug, thiserror::Error)]
pub enum PlatformError {
    /// This OS has no keyboard backend yet.
    #[error("keyboard backend is unsupported on this platform")]
    Unsupported,
    /// A hook is already running on the calling thread.
    #[error("a keyboard backend is already running on this thread")]
    AlreadyRunning,
    /// A native call failed.
    #[error("{operation} failed: {detail}")]
    Native {
        /// Name of the failed operation.
        operation: &'static str,
        /// Platform error information.
        detail: String,
    },
    /// The handler panicked and the backend stopped.
    #[error("keyboard event handler panicked")]
    HandlerPanicked,
    /// There were too many events to prepare in one output batch.
    #[error("output batch is too large")]
    OutputTooLarge,
    /// The platform accepted only a prefix of the output batch.
    #[error("the platform accepted {sent} of {requested} output events")]
    PartialOutput {
        /// Number of accepted events.
        sent: usize,
        /// Number of requested events.
        requested: usize,
    },
}

/// A native keyboard hook that owns its message loop.
pub trait KeyboardBackend {
    /// Install the hook and block on the calling thread while delivering events.
    ///
    /// The handler runs on the hook thread and should return promptly.
    fn run(
        self,
        handler: Box<dyn FnMut(KeyEvent) -> KeyAction + Send>,
    ) -> Result<(), PlatformError>;
}

type Handler = Box<dyn FnMut(KeyEvent) -> KeyAction + Send>;

/// Keyboard backend selected at compile time for the current OS.
#[derive(Default)]
pub struct Backend {
    #[cfg(target_os = "windows")]
    ctrl_shift_hotkey: bool,
}

#[cfg(target_os = "windows")]
impl Backend {
    /// Register a Ctrl+Shift gesture that emits a hotkey after both modifiers are released.
    ///
    /// Pressing another key during the gesture cancels it.
    pub fn with_ctrl_shift_hotkey(mut self) -> Self {
        self.ctrl_shift_hotkey = true;
        self
    }
}

/// Create the keyboard backend for the current OS.
pub fn default_backend() -> Backend {
    Backend::default()
}
