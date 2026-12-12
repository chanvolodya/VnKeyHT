//! Lead end-to-end check (Windows only). Developer: do NOT edit.
//!
//! Creates a real EDIT window, installs the hook on a background thread,
//! simulates physical keystrokes with SendInput and verifies the text that
//! the target application actually received.
//!
//! Run: `cargo run -p vnkey-platform --example e2e_windows`

#[cfg(not(target_os = "windows"))]
fn main() {
    eprintln!("e2e_windows only runs on Windows");
}

#[cfg(target_os = "windows")]
fn main() {
    win::run();
}

#[cfg(target_os = "windows")]
mod win {
    use std::{
        mem::size_of,
        thread,
        time::{Duration, Instant},
    };

    use vnkey_engine::{Engine, EngineConfig};
    use vnkey_platform::{default_backend, send_output, KeyAction, KeyEventKind, KeyboardBackend};
    use windows::{
        core::w,
        Win32::{
            Foundation::{HWND, LPARAM, WPARAM},
            System::Threading::{AttachThreadInput, GetCurrentThreadId},
            UI::{Input::KeyboardAndMouse::*, WindowsAndMessaging::*},
        },
    };

    const CASES: &[(&str, &str)] = &[
        ("vieetj nam ", "việt nam "),
        ("Dduowngf ", "Đường "),
        ("text ", "text "),
        ("tieengs\u{8} ", "tiến "),
        ("hoaf.", "hoà."),
        ("google\n", "google\r\n"),
        ("vieetj\n", "việt\r\n"),
        ("text\n", "text\r\n"),
    ];

    pub fn run() {
        let external = std::env::var_os("VNKEY_E2E_EXTERNAL").is_some();
        if !external {
            thread::spawn(|| {
                let mut engine = Engine::new(EngineConfig::default());
                let result = default_backend().run(Box::new(move |event| {
                    let output = match event.kind {
                        KeyEventKind::Char(ch) => engine.process_char(ch),
                        KeyEventKind::Backspace => engine.process_backspace(),
                        _ => {
                            engine.reset();
                            return KeyAction::Pass;
                        }
                    };
                    if !output.handled {
                        return KeyAction::Pass;
                    }
                    match send_output(output.backspaces, &output.insert) {
                        Ok(()) => KeyAction::Swallow,
                        Err(_) => KeyAction::Pass,
                    }
                }));
                if let Err(error) = result {
                    eprintln!("hook error: {error}");
                }
            });
        }
        pump(Duration::from_millis(1000));

        let mut failures = 0;
        for (keys, expected) in CASES {
            let edit = create_edit();
            focus(edit);
            pump(Duration::from_millis(400));
            focus(edit);
            pump(Duration::from_millis(200));
            for ch in keys.chars() {
                tap(ch);
                pump(Duration::from_millis(25));
            }
            pump(Duration::from_millis(250));
            let got = text_of(edit);
            let ok = got == *expected;
            if !ok {
                failures += 1;
            }
            println!(
                "[{}] {:<22} => {:?} (expected {:?})",
                if ok { "PASS" } else { "FAIL" },
                format!("{keys:?}"),
                got,
                expected
            );
            // SAFETY: edit is a window created by this thread.
            unsafe {
                let _ = DestroyWindow(edit);
            }
        }
        println!("{} / {} passed", CASES.len() - failures, CASES.len());
        std::process::exit(if failures == 0 { 0 } else { 1 });
    }

    fn create_edit() -> HWND {
        // SAFETY: Creating a top-level window of the system EDIT class on this thread.
        unsafe {
            CreateWindowExW(
                WS_EX_TOPMOST,
                w!("EDIT"),
                w!(""),
                WS_OVERLAPPEDWINDOW
                    | WS_VISIBLE
                    | WINDOW_STYLE((ES_MULTILINE | ES_WANTRETURN) as u32),
                200,
                200,
                500,
                200,
                None,
                None,
                None,
                None,
            )
            .expect("CreateWindowExW")
        }
    }

    fn focus(hwnd: HWND) {
        // SAFETY: Standard foreground-activation sequence on windows owned by this thread.
        unsafe {
            let fg = GetForegroundWindow();
            let fg_thread = GetWindowThreadProcessId(fg, None);
            let me = GetCurrentThreadId();
            if fg_thread != 0 && fg_thread != me {
                let _ = AttachThreadInput(me, fg_thread, true);
            }
            let _ = ShowWindow(hwnd, SW_SHOW);
            let _ = BringWindowToTop(hwnd);
            let _ = SetForegroundWindow(hwnd);
            let _ = SetFocus(Some(hwnd));
            if fg_thread != 0 && fg_thread != me {
                let _ = AttachThreadInput(me, fg_thread, false);
            }
        }
    }

    fn tap(ch: char) {
        let (vk, shift) = match ch {
            '\u{8}' => (VK_BACK, false),
            '\n' => (VK_RETURN, false),
            ' ' => (VK_SPACE, false),
            '.' => (VK_OEM_PERIOD, false),
            c if c.is_ascii_lowercase() => (VIRTUAL_KEY(c.to_ascii_uppercase() as u16), false),
            c if c.is_ascii_uppercase() => (VIRTUAL_KEY(c as u16), true),
            c => panic!("unsupported test key {c:?}"),
        };
        let mut inputs = Vec::new();
        if shift {
            inputs.push(key(VK_LSHIFT, false));
        }
        inputs.push(key(vk, false));
        inputs.push(key(vk, true));
        if shift {
            inputs.push(key(VK_LSHIFT, true));
        }
        // SAFETY: inputs are fully initialised keyboard INPUT records.
        unsafe {
            SendInput(&inputs, size_of::<INPUT>() as i32);
        }
    }

    fn key(vk: VIRTUAL_KEY, up: bool) -> INPUT {
        INPUT {
            r#type: INPUT_KEYBOARD,
            Anonymous: INPUT_0 {
                ki: KEYBDINPUT {
                    wVk: vk,
                    wScan: 0,
                    dwFlags: if up {
                        KEYEVENTF_KEYUP
                    } else {
                        KEYBD_EVENT_FLAGS(0)
                    },
                    time: 0,
                    dwExtraInfo: 0,
                },
            },
        }
    }

    fn pump(duration: Duration) {
        let end = Instant::now() + duration;
        let mut msg = MSG::default();
        while Instant::now() < end {
            // SAFETY: msg is a valid writable MSG for this thread's queue.
            unsafe {
                while PeekMessageW(&mut msg, None, 0, 0, PM_REMOVE).as_bool() {
                    let _ = TranslateMessage(&msg);
                    DispatchMessageW(&msg);
                }
            }
            thread::sleep(Duration::from_millis(5));
        }
    }

    fn text_of(hwnd: HWND) -> String {
        // SAFETY: Buffer length passed matches the allocation.
        unsafe {
            let len = SendMessageW(hwnd, WM_GETTEXTLENGTH, Some(WPARAM(0)), Some(LPARAM(0))).0;
            let mut buf = vec![0u16; len as usize + 1];
            let n = GetWindowTextW(hwnd, &mut buf);
            String::from_utf16_lossy(&buf[..n as usize])
        }
    }
}
