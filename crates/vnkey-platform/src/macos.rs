use std::{
    cell::{Cell, RefCell},
    ffi::c_void,
    panic::{catch_unwind, AssertUnwindSafe},
    ptr,
};

use core_foundation::{
    base::TCFType,
    mach_port::{CFMachPort, CFMachPortInvalidate, CFMachPortRef},
    runloop::{kCFRunLoopCommonModes, CFRunLoop},
};
use core_graphics::{
    event::{
        CGEvent, CGEventFlags, CGEventTapLocation, CGEventTapOptions, CGEventTapPlacement,
        CGEventTapProxy, CGEventType, EventField, KeyCode,
    },
    event_source::{CGEventSource, CGEventSourceStateID},
    sys::CGEventRef,
};

use crate::{Backend, Handler, KeyAction, KeyEvent, KeyEventKind, KeyboardBackend, PlatformError};

const OUTPUT_MARKER: i64 = 0x564E_4B59;
const KEY_DOWN: u32 = CGEventType::KeyDown as u32;
const LEFT_DOWN: u32 = CGEventType::LeftMouseDown as u32;
const RIGHT_DOWN: u32 = CGEventType::RightMouseDown as u32;
const OTHER_DOWN: u32 = CGEventType::OtherMouseDown as u32;
const TAP_TIMED_OUT: u32 = CGEventType::TapDisabledByTimeout as u32;
const TAP_DISABLED: u32 = CGEventType::TapDisabledByUserInput as u32;
const EVENT_MASK: u64 = (1 << KEY_DOWN) | (1 << LEFT_DOWN) | (1 << RIGHT_DOWN) | (1 << OTHER_DOWN);

thread_local! {
    static RUNNING: Cell<bool> = const { Cell::new(false) };
}

struct Running;

impl Drop for Running {
    fn drop(&mut self) {
        RUNNING.with(|running| running.set(false));
    }
}

struct TapState {
    handler: RefCell<Handler>,
    port: Cell<CFMachPortRef>,
    handler_panicked: Cell<bool>,
    needs_reset: Cell<bool>,
}

struct Tap(CFMachPort);

impl Drop for Tap {
    fn drop(&mut self) {
        // SAFETY: The wrapper owns the port and it remains live during invalidation.
        unsafe { CFMachPortInvalidate(self.0.as_concrete_TypeRef()) };
    }
}

impl KeyboardBackend for Backend {
    fn run(self, handler: Handler) -> Result<(), PlatformError> {
        if RUNNING.with(|running| running.replace(true)) {
            return Err(PlatformError::AlreadyRunning);
        }
        let _running = Running;
        let state = Box::new(TapState {
            handler: RefCell::new(handler),
            port: Cell::new(ptr::null_mut()),
            handler_panicked: Cell::new(false),
            needs_reset: Cell::new(false),
        });
        // SAFETY: The context points to a stable allocation. The tap is invalidated
        // on this thread before the context is dropped, and the callback has the C ABI.
        let port = unsafe {
            CGEventTapCreate(
                CGEventTapLocation::Session,
                CGEventTapPlacement::HeadInsertEventTap,
                CGEventTapOptions::Default,
                EVENT_MASK,
                tap_callback,
                ptr::from_ref(state.as_ref()).cast(),
            )
        };
        if port.is_null() {
            return Err(native_error(
                "CGEventTapCreate",
                "could not create a session tap (check Accessibility permissions)",
            ));
        }
        // SAFETY: CGEventTapCreate returned a non-null port with ownership.
        let tap = Tap(unsafe { CFMachPort::wrap_under_create_rule(port) });
        state.port.set(port);
        let source = tap.0.create_runloop_source(0).map_err(|()| {
            native_error(
                "CFMachPortCreateRunLoopSource",
                "could not create a run-loop source",
            )
        })?;
        let run_loop = CFRunLoop::get_current();
        // SAFETY: The mode is an immutable system constant and the port remains live.
        let mode = unsafe { kCFRunLoopCommonModes };
        run_loop.add_source(&source, mode);
        // SAFETY: The tap guard still owns this port.
        unsafe { CGEventTapEnable(port, true) };
        CFRunLoop::run_current();
        run_loop.remove_source(&source, mode);
        if state.handler_panicked.get() {
            return Err(PlatformError::HandlerPanicked);
        }
        Ok(())
    }
}

// core-graphics 0.24 maps a callback result of None to the original event.
// A raw callback can return a null pointer to suppress the event.
extern "C" {
    fn CGEventTapCreate(
        location: CGEventTapLocation,
        placement: CGEventTapPlacement,
        options: CGEventTapOptions,
        mask: u64,
        callback: extern "C" fn(CGEventTapProxy, u32, CGEventRef, *const c_void) -> CGEventRef,
        user_info: *const c_void,
    ) -> CFMachPortRef;
    fn CGEventTapEnable(tap: CFMachPortRef, enable: bool);
    fn CGEventGetFlags(event: CGEventRef) -> u64;
    fn CGEventGetIntegerValueField(event: CGEventRef, field: u32) -> i64;
    fn CGEventKeyboardGetUnicodeString(
        event: CGEventRef,
        max_len: usize,
        actual_len: *mut usize,
        text: *mut u16,
    );
}

extern "C" fn tap_callback(
    _proxy: CGEventTapProxy,
    event_type: u32,
    event: CGEventRef,
    context: *const c_void,
) -> CGEventRef {
    // SAFETY: The tap was registered with a live TapState on this run loop. We
    // borrow it immutably to allow callbacks to reenter before the handler returns.
    let state = unsafe { &*context.cast::<TapState>() };
    if matches!(event_type, TAP_TIMED_OUT | TAP_DISABLED) {
        let port = state.port.get();
        if !port.is_null() {
            state.needs_reset.set(true);
            // SAFETY: The run loop still owns this installed tap.
            unsafe { CGEventTapEnable(port, true) };
        }
        return event;
    }
    if event.is_null() || state.handler_panicked.get() {
        return event;
    }
    // SAFETY: A non-null event from Core Graphics is valid for this callback.
    if unsafe { CGEventGetIntegerValueField(event, EventField::EVENT_SOURCE_USER_DATA) }
        == OUTPUT_MARKER
    {
        return event;
    }
    let Ok(mut handler) = state.handler.try_borrow_mut() else {
        return event;
    };
    match catch_unwind(AssertUnwindSafe(|| {
        if state.needs_reset.replace(false) {
            handler(KeyEvent {
                kind: KeyEventKind::ContextReset,
                app_id: None,
            });
        }
        let kind = if event_type == KEY_DOWN {
            // SAFETY: This is a non-null keyboard event supplied by Core Graphics.
            unsafe { keyboard_kind(event) }
        } else {
            KeyEventKind::ContextReset
        };
        let action = handler(KeyEvent { kind, app_id: None });
        matches!(kind, KeyEventKind::Char(_) | KeyEventKind::Backspace)
            && action == KeyAction::Swallow
    })) {
        Ok(true) => ptr::null_mut(),
        Ok(false) => event,
        Err(payload) => {
            // A panic payload can itself panic on drop.
            std::mem::forget(payload);
            state.handler_panicked.set(true);
            CFRunLoop::get_current().stop();
            event
        }
    }
}

unsafe fn keyboard_kind(event: CGEventRef) -> KeyEventKind {
    use KeyEventKind::{Backspace, Char, ContextReset};
    // SAFETY: The caller supplies a live keyboard event.
    let (flags, key) = unsafe {
        (
            CGEventFlags::from_bits_truncate(CGEventGetFlags(event)),
            CGEventGetIntegerValueField(event, EventField::KEYBOARD_EVENT_KEYCODE) as u16,
        )
    };
    if flags.intersects(
        CGEventFlags::CGEventFlagControl
            | CGEventFlags::CGEventFlagCommand
            | CGEventFlags::CGEventFlagAlternate,
    ) {
        return ContextReset;
    }
    match key {
        KeyCode::DELETE => Backspace,
        KeyCode::RETURN => Char('\n'),
        KeyCode::TAB => Char('\t'),
        KeyCode::SPACE => Char(' '),
        _ => {
            let mut units = [0; 8];
            let mut len = 0;
            // SAFETY: The event is live, len is writable, and units has the advertised length.
            unsafe {
                CGEventKeyboardGetUnicodeString(event, units.len(), &mut len, units.as_mut_ptr())
            };
            let Some(units) = units.get(..len) else {
                return ContextReset;
            };
            let mut chars = char::decode_utf16(units.iter().copied());
            match (chars.next(), chars.next()) {
                (Some(Ok(ch)), None)
                    if !ch.is_control() && !(0xF700..=0xF8FF).contains(&(ch as u32)) =>
                {
                    Char(ch)
                }
                _ => ContextReset,
            }
        }
    }
}

/// Send Backspace presses and then text to the current session.
///
/// Line endings and tabs are sent as Return and Tab key presses.
pub fn send_output(backspaces: usize, text: &str) -> Result<(), PlatformError> {
    if backspaces == 0 && text.is_empty() {
        return Ok(());
    }
    let count = backspaces
        .checked_add(crate::output_chars(text).count())
        .and_then(|pairs| pairs.checked_mul(2))
        .ok_or(PlatformError::OutputTooLarge)?;
    let mut events = Vec::new();
    events
        .try_reserve_exact(count)
        .map_err(|_| PlatformError::OutputTooLarge)?;
    let source = CGEventSource::new(CGEventSourceStateID::Private)
        .map_err(|()| native_error("CGEventSourceCreate", "could not create a private source"))?;
    for _ in 0..backspaces {
        push_pair(&mut events, &source, KeyCode::DELETE, &[])?;
    }
    for ch in crate::output_chars(text) {
        match ch {
            '\n' => push_pair(&mut events, &source, KeyCode::RETURN, &[])?,
            '\t' => push_pair(&mut events, &source, KeyCode::TAB, &[])?,
            _ => push_pair(&mut events, &source, 0, ch.encode_utf16(&mut [0; 2]))?,
        }
    }
    for event in events {
        event.post(CGEventTapLocation::Session);
    }
    Ok(())
}

fn push_pair(
    events: &mut Vec<CGEvent>,
    source: &CGEventSource,
    keycode: u16,
    text: &[u16],
) -> Result<(), PlatformError> {
    for down in [true, false] {
        let event = CGEvent::new_keyboard_event(source.clone(), keycode, down).map_err(|()| {
            native_error(
                "CGEventCreateKeyboardEvent",
                "could not allocate a keyboard event",
            )
        })?;
        event.set_flags(CGEventFlags::empty());
        event.set_integer_value_field(EventField::EVENT_SOURCE_USER_DATA, OUTPUT_MARKER);
        if !text.is_empty() {
            event.set_string_from_utf16_unchecked(text);
        }
        events.push(event);
    }
    Ok(())
}

/// Return no application ID on macOS.
pub fn foreground_app() -> Option<String> {
    None
}

fn native_error(operation: &'static str, detail: &str) -> PlatformError {
    PlatformError::Native {
        operation,
        detail: detail.to_owned(),
    }
}
