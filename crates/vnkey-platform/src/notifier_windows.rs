use std::{
    cell::{Cell, RefCell},
    collections::HashMap,
    rc::Rc,
    sync::{Arc, Mutex, OnceLock},
};

use windows::{
    core::{w, Error, PCWSTR},
    Win32::{
        Foundation::{HINSTANCE, HWND, LPARAM, LRESULT, WPARAM},
        System::LibraryLoader::GetModuleHandleW,
        UI::WindowsAndMessaging::{
            CreateWindowExW, DefWindowProcW, DestroyWindow, PostMessageW, RegisterClassW,
            HWND_MESSAGE, WINDOW_EX_STYLE, WINDOW_STYLE, WM_APP, WNDCLASSW,
        },
    },
};

use crate::PlatformError;

const CLASS: PCWSTR = w!("VnKeyHT.MainThreadNotifier");
const WAKE: u32 = WM_APP + 1;

#[derive(Default)]
struct Window {
    hwnd: isize,
    posted: bool,
}

struct Callback {
    window: Arc<Mutex<Window>>,
    run: RefCell<Box<dyn FnMut()>>,
    pending: Cell<bool>,
}

thread_local! {
    static CALLBACKS: RefCell<HashMap<isize, Rc<Callback>>> = RefCell::default();
}

/// Delivers notifications on the creating UI thread through its Win32 message pump.
pub struct MainThreadNotifier {
    hwnd: HWND,
    callback: Rc<Callback>,
}

/// A cloneable cross-thread handle for waking the UI thread.
#[derive(Clone)]
pub struct NotifyHandle(Arc<Mutex<Window>>);

impl MainThreadNotifier {
    /// Create on the UI thread. The repaint fallback is unused on Windows.
    pub fn new(
        callback: impl FnMut() + 'static,
        _wake_fallback: impl Fn() + Send + Sync + 'static,
    ) -> Result<Self, PlatformError> {
        // SAFETY: A null module name selects the current executable.
        let module = unsafe { GetModuleHandleW(None) }
            .map_err(|error| native_error("GetModuleHandleW", &error))?;
        let instance = HINSTANCE(module.0);
        static REGISTERED: OnceLock<Result<(), Error>> = OnceLock::new();
        REGISTERED
            .get_or_init(|| {
                let class = WNDCLASSW {
                    lpfnWndProc: Some(wndproc),
                    hInstance: instance,
                    lpszClassName: CLASS,
                    ..Default::default()
                };
                // SAFETY: The class descriptor lives through registration, and the class
                // name and wndproc remain valid for the life of the process.
                if unsafe { RegisterClassW(&class) } == 0 {
                    Err(Error::from_win32())
                } else {
                    Ok(())
                }
            })
            .as_ref()
            .map_err(|error| native_error("RegisterClassW", error))?;
        // SAFETY: The window class is registered in this module. HWND_MESSAGE creates
        // a message-only window belonging to the calling thread.
        let hwnd = unsafe {
            CreateWindowExW(
                WINDOW_EX_STYLE::default(),
                CLASS,
                w!(""),
                WINDOW_STYLE::default(),
                0,
                0,
                0,
                0,
                Some(HWND_MESSAGE),
                None,
                Some(instance),
                None,
            )
        }
        .map_err(|error| native_error("CreateWindowExW", &error))?;
        let callback = Rc::new(Callback {
            window: Arc::new(Mutex::new(Window {
                hwnd: hwnd.0 as isize,
                posted: false,
            })),
            run: RefCell::new(Box::new(callback)),
            pending: Cell::new(false),
        });
        CALLBACKS.with_borrow_mut(|entries| entries.insert(hwnd.0 as isize, Rc::clone(&callback)));
        Ok(Self { hwnd, callback })
    }

    /// Return a handle that can wake the UI thread from any thread.
    pub fn handle(&self) -> NotifyHandle {
        NotifyHandle(Arc::clone(&self.callback.window))
    }

    /// On Windows the message pump already dispatches pending notifications.
    pub fn dispatch_pending(&self) {}
}

impl NotifyHandle {
    /// Post a wakeup if the window is alive and no wakeup is already queued.
    pub fn notify(&self) {
        let mut window = self.0.lock().expect("notifier lock poisoned");
        if window.hwnd != 0 && !window.posted {
            // SAFETY: Drop must acquire the same lock before invalidating the handle.
            // PostMessageW copies these arguments and does not call the wndproc.
            window.posted = unsafe {
                PostMessageW(Some(HWND(window.hwnd as _)), WAKE, WPARAM(0), LPARAM(0)).is_ok()
            };
        }
    }
}

impl Drop for MainThreadNotifier {
    fn drop(&mut self) {
        self.callback
            .window
            .lock()
            .expect("notifier lock poisoned")
            .hwnd = 0;
        let _ = CALLBACKS.try_with(|entries| entries.borrow_mut().remove(&(self.hwnd.0 as isize)));
        // SAFETY: This guard owns the window and is confined to its creating thread by Rc.
        let _ = unsafe { DestroyWindow(self.hwnd) };
    }
}

extern "system" fn wndproc(hwnd: HWND, msg: u32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    if msg == WAKE {
        let callback = CALLBACKS
            .try_with(|entries| entries.borrow().get(&(hwnd.0 as isize)).cloned())
            .ok()
            .flatten();
        if let Some(callback) = callback {
            callback
                .window
                .lock()
                .expect("notifier lock poisoned")
                .posted = false;
            callback.pending.set(true);
            if let Ok(mut run) = callback.run.try_borrow_mut() {
                // A modal message pump can dispatch another wakeup inside the callback.
                while callback.pending.replace(false) {
                    run();
                }
            }
        }
        return LRESULT(0);
    }
    // SAFETY: The original window message and its arguments are forwarded unchanged.
    unsafe { DefWindowProcW(hwnd, msg, wparam, lparam) }
}

fn native_error(operation: &'static str, error: &Error) -> PlatformError {
    PlatformError::Native {
        operation,
        detail: error.to_string(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::thread;
    use windows::Win32::UI::WindowsAndMessaging::{
        DispatchMessageW, IsWindow, PeekMessageW, MSG, PM_REMOVE,
    };

    #[test]
    fn wakes_owner_thread_and_destroys_window_on_drop() {
        let owner = thread::current().id();
        let calls = Rc::new(Cell::new(0));
        let count = Rc::clone(&calls);
        let notifier = MainThreadNotifier::new(
            move || {
                assert_eq!(thread::current().id(), owner);
                count.set(count.get() + 1);
            },
            || {},
        )
        .unwrap();
        let handle = notifier.handle();
        let worker = handle.clone();
        thread::spawn(move || {
            for _ in 0..10 {
                worker.notify();
            }
        })
        .join()
        .unwrap();
        assert_eq!(calls.get(), 0);
        let hwnd = notifier.hwnd;
        let mut msg = MSG::default();
        // SAFETY: Pump this thread's messages for its live notifier window. PeekMessageW
        // initializes msg before DispatchMessageW reads it.
        unsafe {
            while PeekMessageW(&mut msg, Some(hwnd), 0, 0, PM_REMOVE).as_bool() {
                DispatchMessageW(&msg);
            }
        }
        assert_eq!(calls.get(), 1);
        drop(notifier);
        handle.notify();
        // SAFETY: IsWindow accepts a stale HWND and reports whether it still names a window.
        assert!(!unsafe { IsWindow(Some(hwnd)) }.as_bool());
    }
}
