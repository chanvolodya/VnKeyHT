use std::{
    cell::RefCell,
    mem::size_of,
    panic::{catch_unwind, AssertUnwindSafe},
};

use windows::{
    core::{Error, PCWSTR, PWSTR},
    Win32::{
        Foundation::{CloseHandle, HINSTANCE, HWND, LPARAM, LRESULT, WPARAM},
        System::{
            LibraryLoader::GetModuleHandleW,
            Threading::{
                OpenProcess, QueryFullProcessImageNameW, PROCESS_NAME_FORMAT,
                PROCESS_QUERY_LIMITED_INFORMATION,
            },
        },
        UI::{Input::KeyboardAndMouse::*, WindowsAndMessaging::*},
    },
};

use crate::{Backend, Handler, KeyAction, KeyEvent, KeyEventKind, KeyboardBackend, PlatformError};

const OUTPUT_MARKER: usize = 0x564E_4B59;
const NO_STATE_CHANGE: u32 = 0x4;
const LOCK_KEYS: [VIRTUAL_KEY; 3] = [VK_CAPITAL, VK_NUMLOCK, VK_SCROLL];

thread_local! {
    static STATE: RefCell<Option<HookState>> = const { RefCell::new(None) };
}

struct HookState {
    handler: Handler,
    hotkey: Option<CtrlShift>,
    keyboard: [u8; 256],
    stateless_translation: bool,
    dead_key_pending: bool,
    foreground: Option<Foreground>,
    handler_panicked: bool,
}

impl KeyboardBackend for Backend {
    fn run(self, handler: Handler) -> Result<(), PlatformError> {
        STATE.with(|slot| {
            let mut slot = slot
                .try_borrow_mut()
                .map_err(|_| PlatformError::AlreadyRunning)?;
            if slot.is_some() {
                return Err(PlatformError::AlreadyRunning);
            }
            *slot = Some(HookState {
                handler,
                hotkey: self.ctrl_shift_hotkey.then(CtrlShift::default),
                keyboard: initial_keyboard_state(),
                stateless_translation: supports_stateless_translation(),
                dead_key_pending: false,
                foreground: None,
                handler_panicked: false,
            });
            Ok(())
        })?;

        let result = message_loop();
        let state = STATE.with(|slot| slot.borrow_mut().take());
        if state.is_some_and(|state| state.handler_panicked) {
            return Err(PlatformError::HandlerPanicked);
        }
        result
    }
}

struct Hook(HHOOK);

impl Drop for Hook {
    fn drop(&mut self) {
        // SAFETY: This guard owns the installed hook and runs on its installing thread.
        let _ = unsafe { UnhookWindowsHookEx(self.0) };
    }
}

fn message_loop() -> Result<(), PlatformError> {
    // SAFETY: A null module name selects the current executable, which remains loaded
    // throughout the lifetime of both callbacks.
    let module = unsafe { GetModuleHandleW(PCWSTR::null()) }
        .map_err(|error| native_error("GetModuleHandleW", error))?;
    let instance = Some(HINSTANCE(module.0));
    // SAFETY: The callbacks have the required ABI, and the installing thread pumps messages
    // until both hooks are removed by their guards.
    let _keyboard = Hook(
        unsafe { SetWindowsHookExW(WH_KEYBOARD_LL, Some(keyboard_hook), instance, 0) }
            .map_err(|error| native_error("SetWindowsHookExW(WH_KEYBOARD_LL)", error))?,
    );
    // SAFETY: Same lifetime and thread guarantees as the keyboard hook.
    let _mouse = Hook(
        unsafe { SetWindowsHookExW(WH_MOUSE_LL, Some(mouse_hook), instance, 0) }
            .map_err(|error| native_error("SetWindowsHookExW(WH_MOUSE_LL)", error))?,
    );
    let mut message = MSG::default();
    loop {
        // SAFETY: The output buffer is a writable MSG, and no window handle is required.
        match unsafe { GetMessageW(&mut message, None, 0, 0) }.0 {
            -1 => return Err(native_error("GetMessageW", Error::from_win32())),
            0 => return Ok(()),
            _ => {
                // SAFETY: GetMessageW initialized this message on this thread.
                unsafe {
                    let _ = TranslateMessage(&message);
                    DispatchMessageW(&message);
                }
            }
        }
    }
}

unsafe extern "system" fn keyboard_hook(code: i32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    if code == HC_ACTION as i32 {
        // SAFETY: For HC_ACTION the keyboard hook receives a valid KBDLLHOOKSTRUCT for
        // the duration of this callback.
        let event = unsafe { &*(lparam.0 as *const KBDLLHOOKSTRUCT) };
        if event.dwExtraInfo != OUTPUT_MARKER && handle(|state| state.keyboard_event(event)) {
            return LRESULT(1);
        }
    }
    // SAFETY: These are the original hook arguments and the optional hook handle is ignored.
    unsafe { CallNextHookEx(None, code, wparam, lparam) }
}

unsafe extern "system" fn mouse_hook(code: i32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    if code == HC_ACTION as i32
        && matches!(
            wparam.0 as u32,
            WM_LBUTTONDOWN | WM_RBUTTONDOWN | WM_MBUTTONDOWN | WM_XBUTTONDOWN
        )
    {
        // SAFETY: For HC_ACTION the mouse hook receives a valid MSLLHOOKSTRUCT for this call.
        let event = unsafe { &*(lparam.0 as *const MSLLHOOKSTRUCT) };
        if event.dwExtraInfo != OUTPUT_MARKER {
            handle(|state| {
                if let Some(hotkey) = &mut state.hotkey {
                    hotkey.cancel();
                }
                state.refresh_foreground();
                state.emit(KeyEventKind::ContextReset)
            });
        }
    }
    // SAFETY: These are the original hook arguments and the optional hook handle is ignored.
    unsafe { CallNextHookEx(None, code, wparam, lparam) }
}

fn handle(event: impl FnOnce(&mut HookState) -> bool) -> bool {
    STATE.with(|slot| {
        let Ok(mut slot) = slot.try_borrow_mut() else {
            return false;
        };
        let Some(state) = slot.as_mut().filter(|state| !state.handler_panicked) else {
            return false;
        };
        match catch_unwind(AssertUnwindSafe(|| event(state))) {
            Ok(swallow) => swallow,
            Err(payload) => {
                // A panic payload can itself panic on drop. Keep it out of the FFI stack.
                std::mem::forget(payload);
                state.handler_panicked = true;
                // SAFETY: The callback runs on the thread that owns our message loop.
                unsafe { PostQuitMessage(0) };
                false
            }
        }
    })
}

impl HookState {
    fn keyboard_event(&mut self, event: &KBDLLHOOKSTRUCT) -> bool {
        let Ok(code) = u8::try_from(event.vkCode) else {
            return false;
        };
        let key = VIRTUAL_KEY(u16::from(code));
        let down = !event.flags.contains(LLKHF_UP);
        let index = usize::from(code);
        let was_down = self.keyboard[index] & 0x80 != 0;
        if down && !was_down && LOCK_KEYS.contains(&key) {
            self.keyboard[index] ^= 1;
        }
        self.keyboard[index] = (self.keyboard[index] & 1) | if down { 0x80 } else { 0 };
        update_modifier_groups(&mut self.keyboard);

        if let Some(hotkey) = &mut self.hotkey {
            if hotkey.update(key, down, was_down, &self.keyboard) {
                self.refresh_foreground();
                return self.emit(KeyEventKind::Hotkey);
            }
        }
        if !down || is_modifier(key) {
            return false;
        }

        self.refresh_foreground();
        let shortcuts = [VK_CONTROL, VK_MENU, VK_LWIN, VK_RWIN]
            .into_iter()
            .any(|key| is_down(&self.keyboard, key))
            || event.flags.contains(LLKHF_ALTDOWN);
        let kind = classify_key(key, shortcuts).unwrap_or_else(|| self.translate(event));
        self.emit(kind)
    }

    fn refresh_foreground(&mut self) {
        let (window, thread, pid) = foreground_window();
        if self
            .foreground
            .as_ref()
            .is_some_and(|app| app.window == window && app.pid == pid && app.thread == thread)
        {
            return;
        }
        let app_id = match &mut self.foreground {
            Some(app) if app.pid == pid => app.app_id.take(),
            _ => process_name(pid),
        };
        let previous = self.foreground.replace(Foreground {
            window,
            thread,
            pid,
            app_id,
        });
        if previous.is_some() {
            self.dead_key_pending = false;
            self.emit(KeyEventKind::ContextReset);
        }
    }

    fn translate(&mut self, event: &KBDLLHOOKSTRUCT) -> KeyEventKind {
        let Some(app) = &self.foreground else {
            return KeyEventKind::ContextReset;
        };
        if !self.stateless_translation || app.thread == 0 {
            return KeyEventKind::ContextReset;
        }
        let mut units = [0u16; 8];
        // SAFETY: The layout is selected for the foreground thread. The buffers have
        // the required lengths and NO_STATE_CHANGE preserves the native dead-key state.
        let count = unsafe {
            let layout = GetKeyboardLayout(app.thread);
            if layout.0.is_null() {
                return KeyEventKind::ContextReset;
            }
            ToUnicodeEx(
                event.vkCode,
                event.scanCode,
                &self.keyboard,
                &mut units,
                NO_STATE_CHANGE,
                Some(layout),
            )
        };
        if std::mem::replace(&mut self.dead_key_pending, count < 0) {
            return KeyEventKind::ContextReset;
        }
        translated_char(count, &units).map_or(KeyEventKind::ContextReset, KeyEventKind::Char)
    }

    fn emit(&mut self, kind: KeyEventKind) -> bool {
        let action = (self.handler)(KeyEvent {
            kind,
            app_id: self.foreground.as_ref().and_then(|app| app.app_id.clone()),
        });
        matches!(kind, KeyEventKind::Char(_) | KeyEventKind::Backspace)
            && action == KeyAction::Swallow
    }
}

fn initial_keyboard_state() -> [u8; 256] {
    let mut keyboard = [0; 256];
    // SAFETY: GetKeyboardState writes exactly 256 bytes. GetAsyncKeyState takes a
    // virtual-key code by value and supplies up/down state independent of our queue.
    unsafe {
        let _ = GetKeyboardState(&mut keyboard);
        for (key, state) in keyboard.iter_mut().enumerate() {
            *state = (*state & 1)
                | if GetAsyncKeyState(key as i32) < 0 {
                    0x80
                } else {
                    0
                };
        }
    }
    update_modifier_groups(&mut keyboard);
    keyboard
}

fn update_modifier_groups(keyboard: &mut [u8; 256]) {
    for (generic, left, right) in [
        (VK_SHIFT, VK_LSHIFT, VK_RSHIFT),
        (VK_CONTROL, VK_LCONTROL, VK_RCONTROL),
        (VK_MENU, VK_LMENU, VK_RMENU),
    ] {
        keyboard[usize::from(generic.0)] =
            (keyboard[usize::from(left.0)] | keyboard[usize::from(right.0)]) & 0x80;
    }
}

fn is_down(keyboard: &[u8; 256], key: VIRTUAL_KEY) -> bool {
    keyboard[usize::from(key.0)] & 0x80 != 0
}

fn is_ctrl_shift(key: VIRTUAL_KEY) -> bool {
    matches!(
        key,
        VK_CONTROL | VK_LCONTROL | VK_RCONTROL | VK_SHIFT | VK_LSHIFT | VK_RSHIFT
    )
}

fn is_modifier(key: VIRTUAL_KEY) -> bool {
    is_ctrl_shift(key) || matches!(key, VK_MENU | VK_LMENU | VK_RMENU | VK_LWIN | VK_RWIN)
}

#[derive(Default)]
struct CtrlShift {
    clean: bool,
    chord_pressed: bool,
}

impl CtrlShift {
    fn cancel(&mut self) {
        self.clean = false;
    }

    fn update(
        &mut self,
        key: VIRTUAL_KEY,
        down: bool,
        was_down: bool,
        keyboard: &[u8; 256],
    ) -> bool {
        if !is_ctrl_shift(key) {
            if down {
                self.cancel();
            }
            return false;
        }
        let ctrl = is_down(keyboard, VK_CONTROL);
        let shift = is_down(keyboard, VK_SHIFT);
        if down && !was_down {
            if ctrl && shift {
                self.chord_pressed = true;
            } else if [VK_LCONTROL, VK_RCONTROL, VK_LSHIFT, VK_RSHIFT]
                .into_iter()
                .filter(|key| is_down(keyboard, *key))
                .count()
                == 1
                && !self.chord_pressed
            {
                self.clean = keyboard[8..].iter().enumerate().all(|(index, state)| {
                    state & 0x80 == 0 || is_ctrl_shift(VIRTUAL_KEY((index + 8) as u16))
                });
            }
        }
        if !ctrl && !shift {
            let fire = was_down && self.clean && self.chord_pressed;
            *self = Self::default();
            return fire;
        }
        false
    }
}

fn classify_key(key: VIRTUAL_KEY, shortcut: bool) -> Option<KeyEventKind> {
    use KeyEventKind::{Backspace, Char, ContextReset};
    if shortcut || (VK_F1.0..=VK_F24.0).contains(&key.0) {
        return Some(ContextReset);
    }
    match key {
        VK_BACK => Some(Backspace),
        VK_RETURN => Some(Char('\n')),
        VK_TAB => Some(Char('\t')),
        VK_SPACE => Some(Char(' ')),
        VK_LEFT | VK_RIGHT | VK_UP | VK_DOWN | VK_HOME | VK_END | VK_PRIOR | VK_NEXT
        | VK_DELETE | VK_ESCAPE | VK_INSERT => Some(ContextReset),
        _ => None,
    }
}

fn translated_char(count: i32, units: &[u16]) -> Option<char> {
    let units = units.get(..usize::try_from(count).ok()?)?;
    let mut chars = char::decode_utf16(units.iter().copied());
    let ch = chars.next()?.ok()?;
    (chars.next().is_none() && !ch.is_control()).then_some(ch)
}

#[repr(C)]
struct VersionInfo {
    size: u32,
    major: u32,
    minor: u32,
    build: u32,
    platform: u32,
    service_pack: [u16; 128],
}

#[link(name = "ntdll")]
extern "system" {
    fn RtlGetVersion(info: *mut VersionInfo) -> i32;
}

fn supports_stateless_translation() -> bool {
    let mut version = VersionInfo {
        size: size_of::<VersionInfo>() as u32,
        major: 0,
        minor: 0,
        build: 0,
        platform: 0,
        service_pack: [0; 128],
    };
    // SAFETY: VersionInfo has the RTL_OSVERSIONINFOW ABI and its size field is initialized.
    let status = unsafe { RtlGetVersion(&mut version) };
    status == 0 && (version.major, version.minor, version.build) >= (10, 0, 14393)
}

struct Foreground {
    window: HWND,
    thread: u32,
    pid: u32,
    app_id: Option<String>,
}

fn foreground_window() -> (HWND, u32, u32) {
    let mut pid = 0;
    // SAFETY: The HWND comes from GetForegroundWindow and pid is a writable output.
    unsafe {
        let window = GetForegroundWindow();
        let thread = if window.0.is_null() {
            0
        } else {
            GetWindowThreadProcessId(window, Some(&mut pid))
        };
        (window, thread, pid)
    }
}

/// Return the foreground executable's file name, if its process can be queried.
pub fn foreground_app() -> Option<String> {
    let (_, _, pid) = foreground_window();
    process_name(pid)
}

pub(crate) fn process_name(pid: u32) -> Option<String> {
    if pid == 0 {
        return None;
    }
    let mut path = [0u16; 1024];
    let mut len = path.len() as u32;
    // SAFETY: OpenProcess returns an owned handle, the buffer length matches len, and
    // CloseHandle releases the handle after the query succeeds or fails.
    let result = unsafe {
        let handle = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid).ok()?;
        let result = QueryFullProcessImageNameW(
            handle,
            PROCESS_NAME_FORMAT(0),
            PWSTR(path.as_mut_ptr()),
            &mut len,
        );
        let _ = CloseHandle(handle);
        result
    };
    result.ok()?;
    let name = path
        .get(..len as usize)?
        .rsplit(|&unit| unit == u16::from(b'\\'))
        .next()?;
    Some(String::from_utf16_lossy(name))
}

fn native_error(operation: &'static str, error: Error) -> PlatformError {
    PlatformError::Native {
        operation,
        detail: error.to_string(),
    }
}

/// Send Backspace presses and then text in one native input batch.
///
/// Line endings and tabs are sent as Return and Tab key presses.
pub fn send_output(backspaces: usize, text: &str) -> Result<(), PlatformError> {
    let inputs = build_inputs(backspaces, text)?;
    if inputs.is_empty() {
        return Ok(());
    }
    // SAFETY: All inputs have the keyboard discriminator and initialized keyboard payloads.
    // Their count fits u32 and the size argument matches the ABI for INPUT.
    let sent = unsafe { SendInput(&inputs, size_of::<INPUT>() as i32) } as usize;
    if sent == 0 {
        return Err(native_error("SendInput", Error::from_win32()));
    }
    if sent != inputs.len() {
        return Err(PlatformError::PartialOutput {
            sent,
            requested: inputs.len(),
        });
    }
    Ok(())
}

fn build_inputs(backspaces: usize, text: &str) -> Result<Vec<INPUT>, PlatformError> {
    let count = backspaces
        .checked_add(crate::output_chars(text).map(char::len_utf16).sum())
        .and_then(|pairs| pairs.checked_mul(2))
        .filter(|&count| u32::try_from(count).is_ok())
        .ok_or(PlatformError::OutputTooLarge)?;
    let mut inputs = Vec::new();
    inputs
        .try_reserve_exact(count)
        .map_err(|_| PlatformError::OutputTooLarge)?;
    for _ in 0..backspaces {
        push_pair(&mut inputs, VK_BACK, 0, KEYBD_EVENT_FLAGS(0));
    }
    for ch in crate::output_chars(text) {
        match ch {
            '\n' => push_pair(&mut inputs, VK_RETURN, 0, KEYBD_EVENT_FLAGS(0)),
            '\t' => push_pair(&mut inputs, VK_TAB, 0, KEYBD_EVENT_FLAGS(0)),
            _ => {
                for &unit in ch.encode_utf16(&mut [0; 2]).iter() {
                    push_pair(&mut inputs, VIRTUAL_KEY(0), unit, KEYEVENTF_UNICODE);
                }
            }
        }
    }
    Ok(inputs)
}

fn push_pair(inputs: &mut Vec<INPUT>, key: VIRTUAL_KEY, scan: u16, flags: KEYBD_EVENT_FLAGS) {
    for flags in [flags, flags | KEYEVENTF_KEYUP] {
        inputs.push(INPUT {
            r#type: INPUT_KEYBOARD,
            Anonymous: INPUT_0 {
                ki: KEYBDINPUT {
                    wVk: key,
                    wScan: scan,
                    dwFlags: flags,
                    time: 0,
                    dwExtraInfo: OUTPUT_MARKER,
                },
            },
        });
    }
}

#[cfg(test)]
#[path = "windows_tests.rs"]
mod tests;
