use vnkey_engine::{Engine, EngineConfig, InputMethod};
use vnkey_platform::{default_backend, send_output, KeyAction, KeyEventKind, KeyboardBackend};

fn main() -> Result<(), vnkey_platform::PlatformError> {
    let backend = default_backend();
    #[cfg(target_os = "windows")]
    let backend = backend.with_ctrl_shift_hotkey();

    let mut engine = Engine::new(EngineConfig {
        method: InputMethod::Telex,
        ..EngineConfig::default()
    });
    let mut enabled = true;
    let mut app_id = None;
    eprintln!("Telex is active. Type in another window. Use Ctrl+Shift on Windows to toggle.");
    backend.run(Box::new(move |event| {
        if event.app_id != app_id {
            engine.reset();
            app_id = event.app_id;
        }
        let output = match event.kind {
            KeyEventKind::Char(ch) if enabled => engine.process_char(ch),
            KeyEventKind::Backspace if enabled => engine.process_backspace(),
            KeyEventKind::Hotkey => {
                enabled = !enabled;
                engine.reset();
                return KeyAction::Pass;
            }
            KeyEventKind::ContextReset => {
                engine.reset();
                return KeyAction::Pass;
            }
            _ => return KeyAction::Pass,
        };

        if !output.handled {
            return KeyAction::Pass;
        }
        match send_output(output.backspaces, &output.insert) {
            Ok(()) => KeyAction::Swallow,
            Err(error) => {
                engine.reset();
                eprintln!("{error}");
                KeyAction::Pass
            }
        }
    }))
}
