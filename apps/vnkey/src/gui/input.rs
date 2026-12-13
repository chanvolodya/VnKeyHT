use std::sync::Arc;

use egui::{Event, Id, Key, Modifiers, RawInput};
use vnkey_engine::{Engine, KeyOutput, MacroTable};

use crate::state::AppState;

/// Compose input for this window using its own buffer.
pub(super) struct GuiInput {
    engine: Engine,
    macros: Arc<MacroTable>,
    focused: Option<Id>,
    ctrl_shift: CtrlShift,
}

impl GuiInput {
    /// Initialize from the settings shared with the system hook.
    pub(super) fn new(state: &AppState) -> Self {
        let (config, macros) = state.engine_settings();
        let mut engine = Engine::new(config);
        engine.set_shared_macros(Arc::clone(&macros));
        Self {
            engine,
            macros,
            focused: None,
            ctrl_shift: CtrlShift::default(),
        }
    }

    /// Toggle the shared mode when the settings window receives Ctrl+Shift.
    pub(super) fn toggle_hotkey(&mut self, state: &AppState, input: &RawInput) -> bool {
        if !self.ctrl_shift.update(input) {
            return false;
        }
        state.toggle();
        reset(&mut self.engine);
        true
    }

    /// Rewrite keyboard events before egui delivers them to the focused widget.
    pub(super) fn rewrite(&mut self, state: &AppState, ctx: &egui::Context, input: &mut RawInput) {
        let focused = ctx.memory(|memory| memory.focused());
        if self.focused != focused {
            reset(&mut self.engine);
            self.focused = focused;
        }
        if !input.focused || !ctx.wants_keyboard_input() || !state.enabled() {
            reset(&mut self.engine);
            return;
        }
        if input.events.is_empty() {
            return;
        }
        let (config, macros) = state.engine_settings();
        if self.engine.config() != &config {
            self.engine.set_config(config);
            self.engine.reset_sentence();
        }
        if !Arc::ptr_eq(&self.macros, &macros) {
            self.engine.set_shared_macros(Arc::clone(&macros));
            self.macros = macros;
        }

        input.events = rewrite_events(&mut self.engine, std::mem::take(&mut input.events));
    }
}

#[derive(Default)]
struct CtrlShift {
    chord_pressed: bool,
    cancelled: bool,
}

impl CtrlShift {
    fn update(&mut self, input: &RawInput) -> bool {
        let modifiers = input.modifiers;
        // On Windows and Linux, egui mirrors Ctrl into `command`.
        let other_modifier =
            modifiers.alt || modifiers.mac_cmd || (modifiers.command && !modifiers.ctrl);
        self.cancelled |= !input.focused
            || other_modifier
            || input.events.iter().any(|event| {
                matches!(
                    event,
                    Event::Key { .. }
                        | Event::Text(_)
                        | Event::PointerButton { .. }
                        | Event::Copy
                        | Event::Cut
                        | Event::Paste(_)
                        | Event::WindowFocused(false)
                )
            });

        if modifiers.ctrl || modifiers.shift {
            self.chord_pressed |= modifiers.ctrl && modifiers.shift;
            return false;
        }

        // Other input in the final release frame can have arrived before release.
        let fire = self.chord_pressed && !self.cancelled;
        *self = Self::default();
        fire
    }
}

fn reset(engine: &mut Engine) {
    engine.reset();
    engine.reset_sentence();
}

fn backspace(pressed: bool) -> Event {
    Event::Key {
        key: Key::Backspace,
        physical_key: None,
        pressed,
        repeat: false,
        modifiers: Modifiers::NONE,
    }
}

fn erase(events: &mut Vec<Event>, count: usize) {
    for _ in 0..count {
        events.extend([backspace(true), backspace(false)]);
    }
}

fn emit_text(events: &mut Vec<Event>, text: String) {
    if !text.is_empty() {
        events.push(Event::Text(text));
    }
}

fn emit_edit(events: &mut Vec<Event>, output: KeyOutput) {
    erase(events, output.backspaces);
    emit_text(events, output.insert);
}

fn rewrite_events(engine: &mut Engine, events: Vec<Event>) -> Vec<Event> {
    let mut rewritten = Vec::with_capacity(events.len());
    let mut events = events.into_iter().peekable();
    while let Some(event) = events.next() {
        match event {
            Event::Text(text) => {
                let mut pending = String::with_capacity(text.len());
                for ch in text.chars() {
                    let output = engine.process_char(ch);
                    if output.handled {
                        if output.backspaces != 0 {
                            emit_text(&mut rewritten, std::mem::take(&mut pending));
                            erase(&mut rewritten, output.backspaces);
                        }
                        pending.push_str(&output.insert);
                    } else {
                        pending.push(ch);
                    }
                }
                emit_text(&mut rewritten, pending);
            }
            Event::Key { modifiers, .. }
                if modifiers.ctrl || modifiers.alt || modifiers.command || modifiers.mac_cmd =>
            {
                reset(engine);
                rewritten.push(event);
            }
            Event::Key {
                key, pressed: true, ..
            } => {
                match key {
                    Key::Backspace => {
                        let output = engine.process_backspace();
                        if output.handled {
                            emit_edit(&mut rewritten, output);
                            continue;
                        }
                    }
                    Key::Enter | Key::Tab => {
                        let boundary = if key == Key::Enter { '\n' } else { '\t' };
                        let mut output = engine.process_char(boundary);
                        if output.handled {
                            // TextEdit handles Enter and Tab through the original key event.
                            if output.insert.ends_with(boundary) {
                                output.insert.pop();
                            }
                            emit_edit(&mut rewritten, output);
                        }
                    }
                    Key::Space => {
                        // egui-winit normally emits Text immediately after the Space key.
                        if !matches!(events.peek(), Some(Event::Text(text)) if text.starts_with(' '))
                        {
                            rewritten.push(event);
                            let output = engine.process_char(' ');
                            if output.handled {
                                emit_edit(&mut rewritten, output);
                            } else {
                                rewritten.push(Event::Text(" ".into()));
                            }
                            continue;
                        }
                    }
                    Key::ArrowUp
                    | Key::ArrowDown
                    | Key::ArrowLeft
                    | Key::ArrowRight
                    | Key::Home
                    | Key::End
                    | Key::PageUp
                    | Key::PageDown
                    | Key::Delete
                    | Key::Escape => reset(engine),
                    _ => {}
                }
                rewritten.push(event);
            }
            Event::Paste(_)
            | Event::Copy
            | Event::Cut
            | Event::PointerButton { .. }
            | Event::WindowFocused(_)
            | Event::Ime(_) => {
                reset(engine);
                rewritten.push(event);
            }
            _ => rewritten.push(event),
        }
    }
    rewritten
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::Config;
    use vnkey_engine::InputMethod;

    fn key(key: Key, modifiers: Modifiers) -> Event {
        Event::Key {
            key,
            physical_key: Some(key),
            pressed: true,
            repeat: false,
            modifiers,
        }
    }

    fn text(text: &str) -> Event {
        Event::Text(text.into())
    }

    fn frame(modifiers: Modifiers) -> RawInput {
        RawInput {
            modifiers,
            ..RawInput::default()
        }
    }

    #[test]
    fn ctrl_shift_fires_once_after_a_clean_chord() {
        let ctrl = Modifiers::CTRL | Modifiers::COMMAND;
        let shift = Modifiers::SHIFT;
        let both = ctrl | shift;
        let release = Modifiers::NONE;
        let with_event = |modifiers, event| RawInput {
            events: vec![event],
            ..frame(modifiers)
        };
        let frames = |steps: &[Modifiers]| steps.iter().copied().map(frame).collect::<Vec<_>>();

        for (name, inputs, fires_at) in [
            (
                "Ctrl first",
                frames(&[ctrl, both, release, release]),
                Some(2),
            ),
            ("Shift first", frames(&[shift, both, release]), Some(2)),
            (
                "release separately",
                frames(&[ctrl, both, ctrl, release]),
                Some(3),
            ),
            ("same frame press", frames(&[both, release]), Some(1)),
            ("Ctrl only", frames(&[ctrl, release]), None),
            (
                "held across frames",
                frames(&[both, both, both, shift, shift, release, release]),
                Some(5),
            ),
            (
                "Ctrl+Shift+Z",
                vec![
                    frame(both),
                    with_event(both, key(Key::Z, both)),
                    frame(release),
                ],
                None,
            ),
            (
                "Ctrl+C before Shift",
                vec![with_event(ctrl, Event::Copy), frame(both), frame(release)],
                None,
            ),
            (
                "text batched with release",
                vec![frame(both), with_event(release, text("z"))],
                None,
            ),
            (
                "mouse click",
                vec![
                    frame(both),
                    with_event(
                        both,
                        Event::PointerButton {
                            pos: egui::Pos2::ZERO,
                            button: egui::PointerButton::Primary,
                            pressed: true,
                            modifiers: both,
                        },
                    ),
                    frame(release),
                ],
                None,
            ),
            ("Alt", frames(&[both | Modifiers::ALT, both, release]), None),
            (
                "Command on macOS",
                frames(&[
                    Modifiers::CTRL | shift | Modifiers::MAC_CMD | Modifiers::COMMAND,
                    release,
                ]),
                None,
            ),
            (
                "focus loss and fresh chord",
                vec![
                    frame(both),
                    RawInput {
                        focused: false,
                        ..frame(both)
                    },
                    frame(both),
                    frame(release),
                    frame(both),
                    frame(release),
                ],
                Some(5),
            ),
            (
                "focus loss and return in same frame",
                vec![
                    frame(both),
                    with_event(release, Event::WindowFocused(false)),
                ],
                None,
            ),
        ] {
            let mut hotkey = CtrlShift::default();
            for (index, input) in inputs.iter().enumerate() {
                assert_eq!(
                    hotkey.update(input),
                    fires_at == Some(index),
                    "{name}, frame {index}"
                );
            }
        }
    }

    fn apply_events(events: Vec<Event>) -> String {
        let mut visible = String::new();
        for event in events {
            match event {
                Event::Text(text) => visible.push_str(&text),
                Event::Key {
                    key, pressed: true, ..
                } => match key {
                    Key::Backspace => {
                        visible.pop();
                    }
                    Key::Enter => visible.push('\n'),
                    Key::Tab => visible.push('\t'),
                    _ => {}
                },
                _ => {}
            }
        }
        visible
    }

    #[test]
    fn rewrites_composition_and_boundaries_in_event_order() {
        let mut config = Config::default().engine;
        config.macros_enabled = true;
        let mut macros = MacroTable::new();
        macros.insert("vn", "Việt Nam");
        for (events, expected) in [
            (vec![text("vieetj nam")], "việt nam"),
            (vec![text("tieengs"), backspace(true)], "tiến"),
            (
                vec![text("text"), key(Key::Enter, Modifiers::NONE)],
                "text\n",
            ),
            (
                vec![text("vn"), key(Key::Tab, Modifiers::NONE)],
                "Việt Nam\t",
            ),
            (vec![text("text\nvn\t")], "text\nViệt Nam\t"),
            (
                vec![text("vn"), key(Key::Space, Modifiers::NONE), text(" ")],
                "Việt Nam ",
            ),
            (
                vec![text("vn"), key(Key::Space, Modifiers::NONE)],
                "Việt Nam ",
            ),
        ] {
            let mut engine = Engine::new(config.clone());
            engine.set_macros(macros.clone());
            assert_eq!(apply_events(rewrite_events(&mut engine, events)), expected);
        }

        let mut engine = Engine::new(config);
        let rewritten = rewrite_events(&mut engine, vec![text("oo")]);
        assert_eq!(
            rewritten,
            [text("o"), backspace(true), backspace(false), text("ô")]
        );
    }

    #[test]
    fn shortcut_discards_buffer_before_next_text() {
        let mut engine = Engine::new(Config::default().engine);
        let select_all = key(Key::A, Modifiers::CTRL | Modifiers::COMMAND);
        let rewritten = rewrite_events(
            &mut engine,
            vec![text("tieeng"), select_all.clone(), text("s")],
        );
        assert_eq!(rewritten[rewritten.len() - 2..], [select_all, text("s")]);
        assert_eq!(engine.current_word(), "s");
    }

    #[test]
    fn gui_uses_effective_mode_after_hotkey_and_reloads_settings() {
        let state = AppState::new(
            Config {
                enabled: true,
                remember_per_app: true,
                app_modes: [("editor.exe".into(), false)].into(),
                ..Config::default()
            },
            MacroTable::new(),
        );
        let mut composer = crate::state::Composer::new(&state);
        crate::state::decide(
            &state,
            &mut composer,
            vnkey_platform::KeyEvent {
                kind: vnkey_platform::KeyEventKind::ContextReset,
                app_id: Some("editor.exe".into()),
            },
        );
        assert!(!state.enabled());
        let mut gui = GuiInput::new(&state);
        let ctx = egui::Context::default();
        ctx.memory_mut(|memory| memory.request_focus(Id::new("edit")));
        let mut input = RawInput {
            events: vec![text("vieetj")],
            ..RawInput::default()
        };
        gui.rewrite(&state, &ctx, &mut input);
        assert_eq!(input.events, [text("vieetj")]);

        assert!(!gui.toggle_hotkey(&state, &frame(Modifiers::CTRL | Modifiers::SHIFT)));
        assert!(gui.toggle_hotkey(&state, &frame(Modifiers::NONE)));
        assert!(state.enabled());
        assert!(state.config_to_save().app_modes["editor.exe"]);

        let mut config = state.config();
        config.engine.method = InputMethod::Vni;
        config.engine.macros_enabled = true;
        state.set_config(config);
        let mut macros = MacroTable::new();
        macros.insert("vn", "Việt Nam");
        state.set_macros(macros);
        input.events = vec![text("tie6ng1 vn ")];
        gui.rewrite(&state, &ctx, &mut input);
        assert_eq!(apply_events(input.events), "tiếng Việt Nam ");

        input.events = vec![text("tie6ng")];
        gui.rewrite(&state, &ctx, &mut input);
        assert!(!gui.engine.current_word().is_empty());
        assert!(!gui.toggle_hotkey(&state, &frame(Modifiers::CTRL | Modifiers::SHIFT)));
        assert!(gui.toggle_hotkey(&state, &frame(Modifiers::NONE)));
        assert!(gui.engine.current_word().is_empty());
        assert!(!state.enabled());
        assert!(state.config_to_save().enabled);
        input.events = vec![text("tie6ng1 vn ")];
        gui.rewrite(&state, &ctx, &mut input);
        assert_eq!(input.events, [text("tie6ng1 vn ")]);
    }

    #[test]
    fn feeds_real_egui_text_edit() {
        for (multiline, expected) in [
            (true, "Tôi tên là trần xuân hai text\n"),
            (false, "Tôi tên là trần xuân hai text"),
        ] {
            let state = AppState::new(Config::default(), MacroTable::new());
            let mut gui = GuiInput::new(&state);
            let ctx = egui::Context::default();
            let mut visible = String::new();
            let _ = ctx.run(RawInput::default(), |ctx| {
                egui::CentralPanel::default().show(ctx, |ui| {
                    ui.text_edit_multiline(&mut visible).request_focus();
                });
            });
            let mut input = RawInput {
                events: vec![
                    text("Tooi teen laf traanf xuaan hai text"),
                    key(Key::Enter, Modifiers::NONE),
                ],
                ..RawInput::default()
            };
            gui.rewrite(&state, &ctx, &mut input);
            let _ = ctx.run(input, |ctx| {
                egui::CentralPanel::default().show(ctx, |ui| {
                    let edit = if multiline {
                        egui::TextEdit::multiline(&mut visible)
                    } else {
                        egui::TextEdit::singleline(&mut visible)
                    };
                    ui.add(edit);
                });
            });
            assert_eq!(visible, expected);
        }
    }
}
